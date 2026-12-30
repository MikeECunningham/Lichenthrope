// SPDX-License-Identifier: Apache-2.0
//! Check live Rust class descriptors for script casts and widget layout.
//! Scene type tags are serialized data and are not sufficient to downcast
//! an object. Check its runtime class before handing a script a typed view.
use crate::{NULL, Ptr};

use crate::class::Descriptor;

#[inline]
unsafe fn downcast(source: Ptr, from: &Descriptor, to: &Descriptor) -> Ptr {
    if source.is_null() {
        return NULL;
    }
    // SAFETY: the only inputs are live engine objects and IM elements.
    // Each class table stores the address of its static descriptor in the
    // word before method zero. All bases share the same address.
    let actual = unsafe {
        let slots = source.cast::<*const *const Descriptor>().read();
        slots.sub(1).read().as_ref()
    };
    if actual.is_some_and(|class| class.supports(from, to)) { source } else { NULL }
}

pub(crate) unsafe extern "C" fn path_point(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::objects::object::CLASS, &crate::objects::pathpointobject::CLASS) }
}
pub(crate) unsafe extern "C" fn hotspot(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::objects::object::CLASS, &crate::objects::hotspot::CLASS) }
}
pub(crate) unsafe extern "C" fn placeholder(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::objects::object::CLASS, &crate::objects::placeholderobject::CLASS) }
}
pub(crate) unsafe extern "C" fn spacer(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::gui::imui::im_element::INFO, &crate::gui::imui::im_spacer::INFO) }
}
pub(crate) unsafe extern "C" fn widget_container(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::gui::imui::im_element::INFO, &crate::gui::imui::im_container::INFO) }
}
pub(crate) unsafe extern "C" fn widget_divider(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::gui::imui::im_element::INFO, &crate::gui::imui::im_divider::INFO) }
}
pub(crate) unsafe extern "C" fn widget_text_selection_list(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::gui::imui::im_element::INFO, &crate::gui::imui::im_selection_list::INFO) }
}
pub(crate) unsafe extern "C" fn widget_image(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::gui::imui::im_element::INFO, &crate::gui::imui::im_image::INFO) }
}
pub(crate) unsafe extern "C" fn widget_text(source: Ptr) -> Ptr {
    unsafe { downcast(source, &crate::gui::imui::im_element::INFO, &crate::gui::imui::im_text::INFO) }
}
