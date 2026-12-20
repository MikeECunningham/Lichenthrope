// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! MusicXMLParser's diagnostic text. Borrow each record only while printing it.
use super::value::Message;
use crate::{Ptr, view};

pub(crate) unsafe fn segment(out: &mut Message, item: Ptr) {
    unsafe {
        // Both name and path use the original quotation spelling.
        out.bytes(b"<Segment name=\"")
            .c_string(item)
            .bytes(b"\" ")
            .c_string(item.add(32))
            .bytes(b"\"/>\n");
    }
}
pub(crate) unsafe fn song(out: &mut Message, item: Ptr) {
    unsafe {
        out.bytes(b"<Song name = \"")
            .c_string(item)
            .bytes(b"\">\n<Segments>\n");
        for entry in view::elements::<288>(item.add(352)).iter() {
            segment(out, entry);
            out.newline();
        }
        out.bytes(b"</Segments>\n<Layers>\n</Layers>\n</Song>");
    }
}
