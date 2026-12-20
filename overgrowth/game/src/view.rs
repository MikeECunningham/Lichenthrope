//! Short-lived views of native vectors, strings and engine math types.
use crate::Ptr;
pub(crate) mod allocations;
pub(crate) mod borrow;
pub(crate) mod buffers;
#[cfg(test)]
pub(crate) mod callback;
pub(crate) mod construct;
mod contiguous;
pub(crate) mod counted;
pub(crate) mod delete;
pub(crate) mod deque;
pub(crate) mod deque_ops;
pub(crate) mod element;
pub(crate) mod factory;
pub(crate) mod fields;
pub(crate) mod fixed;
pub(crate) mod flat;
pub(crate) mod globals;
pub(crate) mod handles;
pub(crate) mod hash;
pub(crate) mod hash_ops;
pub(crate) mod initial;
pub(crate) mod iter;
pub(crate) mod list;
pub(crate) mod list_ops;
pub(crate) mod nodes;
pub(crate) mod order;
pub(crate) mod order_ops;
pub(crate) mod owners;
pub(crate) mod pair;
pub(crate) mod records;
pub(crate) mod release;
pub(crate) mod scan;
pub(crate) mod scan_ops;
pub(crate) mod select_ops;
pub(crate) mod shared;
pub(crate) mod strings;
pub(crate) mod sync;
pub(crate) mod tree;
pub(crate) mod tree_ops;
pub(crate) mod unique;
pub(crate) mod vector;
pub(crate) use contiguous::{Elements, elements};
#[inline]
pub(super) unsafe fn characters(object: Ptr) -> Elements<1> {
    unsafe {
        let first = object.cast::<Ptr>().read();
        let len = object.add(size_of::<Ptr>()).cast::<usize>().read();
        Elements {
            first,
            last: first.wrapping_add(len),
        }
    }
}
#[inline]
pub(super) unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}
#[inline]
pub(super) unsafe fn advance_cursor(it: Ptr, bytes: isize) -> Ptr {
    unsafe {
        it.cast::<Ptr>().write(cursor(it).wrapping_offset(bytes));
    }
    it
}
#[inline]
pub(super) unsafe fn set_pointer(place: Ptr, value: Ptr) {
    unsafe { place.cast::<Ptr>().write(value) }
}

mod components;
pub(crate) use components::Components;

impl From<crate::movement::Vec3> for Components<3> {
    fn from(crate::movement::Vec3(x, y, z): crate::movement::Vec3) -> Self {
        Self([x, y, z])
    }
}

impl From<Components<3>> for crate::movement::Vec3 {
    fn from(Components([x, y, z]): Components<3>) -> Self {
        Self(x, y, z)
    }
}

/// The documented inline storage of fixed strings and mathematical vectors
/// starts at offset zero in the SDK. Borrow the first element, never a copy.
#[inline]
pub(crate) unsafe fn first_component(value: Ptr) -> Ptr {
    value
}

/// The SDK expects an rvalue reference. Conversion to an rvalue by itself
/// does not move the object. Its receiving constructor performs the move.
#[inline]
pub(crate) unsafe extern "C" fn moved(value: Ptr) -> Ptr {
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_operations_keep_the_homogeneous_component() {
        let v = Components([1.0, 2.0, 3.0, 1.0]);
        let w = Components([2.0, 3.0, 5.0, 7.0]);
        assert_eq!(v.dot(w), 23.0);
        assert_eq!(v.add(w).0, [3., 5., 8., 1.]);
        assert_eq!(w.mul(v).0, [2., 6., 15., 7.]);
        assert_eq!(v.length_squared(), 14.0);
        assert_eq!(
            Components([1., 0., 0.]).cross(Components([0., 1., 0.])).0,
            [0., 0., 1.]
        );
    }

    #[test]
    fn cursors_keep_element_stride_with_an_empty_range() {
        let nil = crate::NULL;
        let mut range = [nil, nil, nil];
        let empty = unsafe { elements::<4>(range.as_mut_ptr().cast()) };
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        let mut entries = [11u32, 22, 33];
        let base = entries.as_mut_ptr().cast::<u8>();
        range = [base, base.wrapping_add(12), base.wrapping_add(12)];
        let view = unsafe { elements::<4>(range.as_mut_ptr().cast()) };
        assert_eq!(view.len(), 3);
        assert_eq!(view.get(2), view.back());
        assert_eq!(unsafe { view.get(1).cast::<u32>().read() }, 22);
        let mut it = base;
        unsafe {
            advance_cursor((&raw mut it).cast(), 8);
            assert_eq!(it, view.back());
        }
    }
}

// ivec2 crosses the SDK boundary in integer registers, unlike vec2.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WindowSize(pub(crate) [i32; 2]);

// Editor ray and atlas entries are passed by value, including the platform
// padding before the atlas node pointer.
#[repr(C)]
pub(crate) struct LineSegment {
    pub start: Components<3>,
    pub end: Components<3>,
}

#[repr(C)]
pub(crate) struct AtlasNodeRef {
    pub tree_id: i32,
    pub node: crate::Ptr,
}

const _: () = {
    assert!(size_of::<LineSegment>() == 24);
    assert!(size_of::<AtlasNodeRef>() == 16);
    assert!(std::mem::offset_of!(AtlasNodeRef, node) == 8);
};

pub(crate) mod cast;

// Four ska::flat_hash_map entries, three open buckets followed by
// the iteration stop. Never write to the shared sentinel.
unsafe fn empty_bone_table() -> Ptr {
    #[repr(align(8))]
    struct Empty([[u8; 48]; 4]);
    const FREE: [u8; 48] = {
        let mut row = [0; 48];
        row[0] = 255;
        row
    };
    static TABLE: Empty = Empty([FREE, FREE, FREE, [0; 48]]);
    TABLE.0.as_ptr().cast_mut().cast()
}
