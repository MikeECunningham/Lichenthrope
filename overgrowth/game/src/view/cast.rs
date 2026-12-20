// SPDX-License-Identifier: Apache-2.0
//! Check live Rust class descriptors for script casts and widget layout.
//! Scene type tags are serialized data and are not sufficient to downcast
//! an object. Check its runtime class before handing a script a typed view.
use crate::{NULL, Ptr};

unsafe extern "C" {
    #[link_name = "_ZTI6Object"]
    static OBJECT: u8;
    #[link_name = "_ZTI15PathPointObject"]
    static PATH: u8;
    #[link_name = "_ZTI7Hotspot"]
    static HOTSPOT: u8;
    #[link_name = "_ZTI17PlaceholderObject"]
    static PLACEHOLDER: u8;
    #[link_name = "_ZTI9IMElement"]
    static ELEMENT: u8;
    #[link_name = "_ZTI8IMSpacer"]
    static SPACER: u8;
}

#[inline]
unsafe fn downcast(source: Ptr, from: *const u8, to: *const u8) -> Ptr {
    if source.is_null() {
        return NULL;
    }
    // All supported types have a single, public base at offset zero.
    // Traverse descriptor links, never a serialized or user-set type ID.
    let tag = (&raw const crate::class::DERIVED)
        .cast::<usize>()
        .wrapping_add(2)
        .cast::<u8>();
    unsafe {
        let slots = source.cast::<*const *const u8>().read();
        let mut info = slots.sub(1).read();
        let mut found = false;
        while !info.is_null() {
            found |= info == to;
            if info == from {
                return if found { source } else { NULL };
            }
            let fields = info.cast::<*const u8>();
            if fields.read() != tag {
                break;
            }
            info = fields.add(2).read();
        }
    }
    NULL
}
pub(crate) unsafe extern "C" fn path_point(source: Ptr) -> Ptr {
    unsafe { downcast(source, &raw const OBJECT, &raw const PATH) }
}
pub(crate) unsafe extern "C" fn hotspot(source: Ptr) -> Ptr {
    unsafe { downcast(source, &raw const OBJECT, &raw const HOTSPOT) }
}
pub(crate) unsafe extern "C" fn placeholder(source: Ptr) -> Ptr {
    unsafe { downcast(source, &raw const OBJECT, &raw const PLACEHOLDER) }
}
pub(crate) unsafe extern "C" fn spacer(source: Ptr) -> Ptr {
    unsafe { downcast(source, &raw const ELEMENT, &raw const SPACER) }
}

pub(crate) unsafe extern "C" fn widget_container(source: Ptr) -> Ptr {
    unsafe extern "C" {
        #[link_name = "_ZTI11IMContainer"]
        static TARGET: u8;
    }
    unsafe { downcast(source, &raw const ELEMENT, &raw const TARGET) }
}

pub(crate) unsafe extern "C" fn widget_divider(source: Ptr) -> Ptr {
    unsafe extern "C" {
        #[link_name = "_ZTI9IMDivider"]
        static TARGET: u8;
    }
    unsafe { downcast(source, &raw const ELEMENT, &raw const TARGET) }
}

pub(crate) unsafe extern "C" fn widget_text_selection_list(source: Ptr) -> Ptr {
    unsafe extern "C" {
        #[link_name = "_ZTI19IMTextSelectionList"]
        static TARGET: u8;
    }
    unsafe { downcast(source, &raw const ELEMENT, &raw const TARGET) }
}

pub(crate) unsafe extern "C" fn widget_image(source: Ptr) -> Ptr {
    unsafe extern "C" {
        #[link_name = "_ZTI7IMImage"]
        static TARGET: u8;
    }
    unsafe { downcast(source, &raw const ELEMENT, &raw const TARGET) }
}

pub(crate) unsafe extern "C" fn widget_text(source: Ptr) -> Ptr {
    unsafe extern "C" {
        #[link_name = "_ZTI6IMText"]
        static TARGET: u8;
    }
    unsafe { downcast(source, &raw const ELEMENT, &raw const TARGET) }
}
