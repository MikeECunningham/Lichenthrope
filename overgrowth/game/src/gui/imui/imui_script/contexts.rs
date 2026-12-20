//! Menu scripts use integer IDs for immediate-mode draw contexts.
//! The render thread owns the table and is also responsible for releasing
//! GPU resources before GL/Vulkan shutdown.
use super::{NULL, Ptr, ffi};
use std::{cell::RefCell, collections::BTreeMap};

struct Contexts {
    next: i32,
    active: BTreeMap<i32, Ptr>,
}

impl Contexts {
    const fn new() -> Self {
        Self {
            next: 1,
            active: BTreeMap::new(),
        }
    }

    fn insert(&mut self, ptr: Ptr) -> i32 {
        // Preserve monotonically increasing IDs across menu reloads. Zero
        // and negative IDs are sentinels, even after the counter wraps.
        loop {
            let id = self.next;
            self.next = id.checked_add(1).unwrap_or(1);
            if let std::collections::btree_map::Entry::Vacant(slot) = self.active.entry(id) {
                slot.insert(ptr);
                return id;
            }
        }
    }
}

thread_local! {
    static CONTEXTS: RefCell<Contexts> = const { RefCell::new(Contexts::new()) };
}

pub(super) unsafe extern "C" fn as_create_imui_context() -> i32 {
    let context = unsafe { ffi::new_imui_context() };
    CONTEXTS.with_borrow_mut(|entries| entries.insert(context))
}

pub(super) extern "C" fn as_get_imui_context(id: i32) -> Ptr {
    CONTEXTS.with_borrow(|entries| entries.active.get(&id).copied().unwrap_or(NULL))
}

pub(super) unsafe extern "C" fn as_dispose_imui_context(id: i32) {
    // Release the borrow and invalidate the handle before native callbacks.
    if let Some(context) = CONTEXTS.with_borrow_mut(|entries| entries.active.remove(&id)) {
        unsafe { ffi::delete_imui_context(context) };
    }
}

pub(crate) unsafe fn clear_contexts() {
    let remaining = CONTEXTS.with_borrow_mut(|entries| std::mem::take(&mut entries.active));
    for context in remaining.into_values() {
        unsafe { ffi::delete_imui_context(context) };
    }
}

#[test]
fn ids_never_replace_a_live_context_or_use_sentinels() {
    let mut entries = Contexts::new();
    let ptr = std::ptr::dangling_mut();
    assert_eq!(entries.insert(ptr), 1);
    entries.next = i32::MAX;
    assert_eq!(entries.insert(NULL), i32::MAX);
    assert_eq!(entries.insert(NULL), 2);
    assert_eq!(entries.active.remove(&1), Some(ptr));
    assert_eq!(entries.insert(NULL), 3);
}
