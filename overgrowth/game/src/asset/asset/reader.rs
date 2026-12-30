// SPDX-License-Identifier: Apache-2.0
//! Keep the document pinned during the entire read. Only owned results may
//! leave this function, even when a visitor returns early or panics.
use crate::{
    Ptr, Storage, c_text, sdk, text,
    xml::{self, document::ElementRef},
};
use std::ffi::CStr;

fn read<R>(
    load: impl FnOnce(Ptr) -> bool,
    visit: impl for<'doc> FnOnce(ElementRef<'doc>) -> R,
) -> Option<R> {
    let storage = std::pin::pin!(Storage::<{ size_of::<xml::Document>() }>::new(Some(
        sdk::drop_ti_xml_document
    )));
    // SAFETY: this is the only owner. The private loaders initialize, but do
    // not retain, move or destroy this document. Destruction follows visit.
    unsafe {
        let doc = storage.create(|dst| xml::nodes::document(dst));
        if !load(doc) {
            return None;
        }
        (*doc.cast::<xml::Document>()).root().map(visit)
    }
}

/// # Safety
/// The caller must supply a live engine path string for the duration of load.
pub(super) unsafe fn asset<R>(
    path: Ptr,
    kind: &'static CStr,
    visit: impl for<'doc> FnOnce(ElementRef<'doc>) -> R,
) -> Option<R> {
    read(
        // SAFETY: The caller keeps path live and read pins its initialized document during
        // this load. The label is destroyed after use.
        |doc| unsafe {
            let temp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let label = temp.create(|dst| text::from_c(dst, c_text(kind)));
            xml::xml_helper::load_xml_retryable(doc, path, label)
        },
        visit,
    )
}

#[cfg(test)]
pub(crate) fn parse<R>(
    source: &CStr,
    visit: impl for<'doc> FnOnce(ElementRef<'doc>) -> R,
) -> Option<R> {
    read(
        |doc| {
            // SAFETY: parse reads the terminated source during this call only.
            unsafe { sdk::ti_xml_document_parse(doc, source.as_ptr().cast_mut().cast()) };
            true
        },
        visit,
    )
}
