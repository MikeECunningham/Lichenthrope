//! Stable scene removal, translated from Main/scenegraph.cpp.
//! Copyright 2022 Wolfire Games LLC, Apache-2.0.
//!
//! The shadow cache is positional, while the draw order is a permutation.
//! Neither can use swap_remove. No script or virtual call may run while any
//! of these parallel arrays is being changed.
use crate::Ptr;
use std::{mem::MaybeUninit, ptr};

#[repr(C)]
struct Rows<T> {
    start: *mut T,
    end: *mut T,
    capacity: *mut T,
}

impl<T: Copy> Rows<T> {
    fn len(&self) -> usize {
        // The empty SDK representation also allows three null pointers.
        (self.end.addr() - self.start.addr()) / size_of::<T>()
    }

    unsafe fn position(&self, test: impl Fn(T) -> bool) -> Option<usize> {
        (0..self.len()).find(|&i| test(unsafe { self.start.add(i).read() }))
    }

    unsafe fn erase(&mut self, index: usize) {
        let n = self.len();
        if index < n {
            unsafe {
                let at = self.start.add(index);
                ptr::copy(at.add(1), at, n - index - 1);
                self.end = self.end.sub(1);
            }
        }
    }
}

/// Remove all references to one row and adjust the *values* of the others.
/// A partially built draw list may not contain every mesh yet.
unsafe fn reindex(order: &mut Rows<u32>, removed: usize) {
    let mut count = 0;
    for row in 0..order.len() {
        unsafe {
            let old = order.start.add(row).read() as usize;
            if old != removed {
                let new = old - usize::from(old > removed);
                order.start.add(count).write(new as u32);
                count += 1;
            }
        }
    }
    order.end = order.start.wrapping_add(count);
}

/// The caller already checked the dynamic type. All owners must be distinct,
/// live SDK vectors with no outstanding element references. Padding inside
/// ShadowCacheObjectLightBounds is intentionally copied without inspecting it.
pub(super) unsafe fn detach(
    object: Ptr,
    list: Ptr,
    bounds: Option<Ptr>,
    order: Option<Ptr>,
) -> bool {
    unsafe {
        let objects = &mut *list.cast::<Rows<Ptr>>();
        let Some(index) = objects.position(|p| p == object) else {
            return false;
        };
        objects.erase(index);
        if let Some(storage) = bounds {
            let rows = &mut *storage.cast::<Rows<MaybeUninit<[u8; 20]>>>();
            rows.erase(index);
        }
        if let Some(storage) = order {
            reindex(&mut *storage.cast(), index);
        }
        true
    }
}

pub(super) unsafe fn remove(object: Ptr, list: Ptr) -> bool {
    unsafe { detach(object, list, None, None) }
}
