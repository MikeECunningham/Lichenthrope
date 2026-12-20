//! Node handles for translated readers. Cast to the document's concrete
//! node and attribute types here, never by linking a second declaration
//! with a different signature. Child handles borrow their document.
use crate::Ptr;

pub(crate) unsafe fn after(p: Ptr, after: Ptr) -> Ptr {
    unsafe { super::after(p.cast(), after.cast()).cast() }
}

pub(crate) unsafe fn assign_document(p: Ptr, src: Ptr) -> Ptr {
    unsafe { super::assign_document(p.cast(), src.cast()).cast() }
}

pub(crate) unsafe fn attribute(p: Ptr, key: Ptr) -> Ptr {
    unsafe { super::attribute(p.cast(), key) }
}

pub(crate) unsafe fn child(p: Ptr, name: Ptr) -> Ptr {
    unsafe { super::child(p.cast(), name).cast() }
}

pub(crate) unsafe fn document(p: Ptr) {
    unsafe { super::document(p.cast()) }
}

pub(crate) unsafe fn document_named(p: Ptr, name: Ptr) {
    unsafe { super::document_named(p.cast(), name) }
}

pub(crate) unsafe fn first_element(p: Ptr) -> Ptr {
    unsafe { super::first_element(p.cast()).cast() }
}

pub(crate) unsafe fn first_named(p: Ptr, name: Ptr) -> Ptr {
    unsafe { super::first_named(p.cast(), name).cast() }
}

pub(crate) unsafe fn first_text(p: Ptr) -> Ptr {
    unsafe { super::first_text(p.cast()) }
}

pub(crate) unsafe fn link(p: Ptr, child: Ptr) -> Ptr {
    unsafe { super::link(p.cast(), child.cast()).cast() }
}

pub(crate) unsafe fn named_after(p: Ptr, name: Ptr, last: Ptr) -> Ptr {
    unsafe { super::named_after(p.cast(), name, last.cast()).cast() }
}

pub(crate) unsafe fn next(a: Ptr) -> Ptr {
    unsafe { super::next(a.cast()).cast() }
}

pub(crate) unsafe fn next_element(p: Ptr) -> Ptr {
    unsafe { super::next_element(p.cast()).cast() }
}

pub(crate) unsafe fn query_double(p: Ptr, key: Ptr, out: Ptr) -> i32 {
    unsafe { super::query_double(p.cast(), key, out) }
}

pub(crate) unsafe fn query_int(p: Ptr, key: Ptr, out: Ptr) -> i32 {
    unsafe { super::query_int(p.cast(), key, out) }
}

pub(crate) unsafe fn save(p: Ptr, path: Ptr) -> bool {
    unsafe { super::file::save(p.cast(), path) }
}

pub(crate) unsafe fn set_int(p: Ptr, key: Ptr, value: i32) {
    unsafe { super::set_int(p.cast(), key, value) }
}

pub(crate) unsafe fn set_number(p: Ptr, key: Ptr, value: f64) {
    unsafe { super::set_number(p.cast(), key, value) }
}

pub(crate) unsafe fn set_text(p: Ptr, key: Ptr, value: Ptr) {
    unsafe { super::set_text(p.cast(), key, value) }
}

pub(crate) unsafe fn sibling(p: Ptr, name: Ptr) -> Ptr {
    unsafe { super::sibling(p.cast(), name).cast() }
}
