// Copyright 2022 Wolfire Games LLC, modified by Overgrowth Online and Lichenthrope.
// SPDX-License-Identifier: Apache-2.0
// Collision query base layouts adapted from Bullet 2.89 by Erwin Coumans.
// See overgrowth/BULLET-LICENSE.txt.

//! Game-side btCollisionWorld queries. The Bullet implementation and our own
//! actors both call these through the same four virtual slots. The SDK also
//! constructs these types in third-party code, so preserve their type info
//! and both the in-place and deleting versions of the destructor.
//!
//! Each constructor initializes a new, pinned instance of the given layout.
//! The smooth slide vector and triangle set use the game allocator. Contact
//! reports use Bullet's aligned allocator. A TriList borrows its caller's map.

use crate::{Ptr, physics::body, view};
use lichenthrope_storage::DERIVED;
use lichenthrope_storage::ROOT;
use lichenthrope_storage::release as delete;
use std::ptr::null_mut;
use view::tree::{lookup::Key, mutation::Ops};

use lichenthrope_storage::Metadata;

macro_rules! base {
    ($mod:ident, $class:literal, $group:literal, $filter:ident) => {
        mod $mod {
            use super::*;
            const NAME:&str=concat!("N16btCollisionWorld",$class,"E");
            static TYPE_NAME:[u8;NAME.len()+1]=*concat!("N16btCollisionWorld",$class,"E\0")
                .as_bytes().first_chunk().unwrap();
            pub(super) static INFO:Metadata<2>=Metadata([
                (&raw const ROOT).cast::<usize>().wrapping_add(2).cast(),TYPE_NAME.as_ptr().cast()
            ]);
            pub(super) use body::$filter as filter;
            pub(super) unsafe fn init(dst:Ptr){
                unsafe {
                    dst.add($group).cast::<[i32;2]>().write([1,-1]);
                    if $group!=8 {dst.add(8).cast::<f32>().write(1.);}
                }
            }
        }
    };
}
base!(contact, "21ContactResultCallback", 8, contact_filter);
base!(convex, "20ConvexResultCallback", 12, convex_filter);
base!(ray, "17RayResultCallback", 24, ray_filter);

unsafe fn nothing(_: Ptr) {}
unsafe fn single_sided(dst: Ptr) {
    unsafe {
        dst.add(super::CONTACT_SLIDE_CALLBACK_SINGLE_SIDED)
            .cast::<bool>()
            .write(true);
    }
}
unsafe fn closest(dst: Ptr) {
    unsafe {
        single_sided(dst);
        dst.add(super::SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION)
            .cast::<f32>()
            .write(1.);
    }
}
unsafe fn drop_contacts(dst: Ptr) {
    unsafe { view::owners::free(dst.add(super::CONTACT_SLIDE_CALLBACK_COLLISION_INFO)) }
}
unsafe fn init_report<const OFFSET: usize>(dst: Ptr) {
    unsafe { body::init_array(dst.add(OFFSET)) }
}
unsafe fn drop_report<const OFFSET: usize>(dst: Ptr) {
    unsafe { body::drop_array(dst.add(OFFSET)) }
}

// Mesh pairs are stored inline in the ordered set, after the node links.
unsafe extern "C" fn pair(dst: Ptr, source: Ptr, _: Ptr) {
    unsafe {
        std::ptr::copy_nonoverlapping(source, dst, 8);
    }
}
unsafe extern "C" fn trivial(_: Ptr) {}
const PAIRS: Ops = Ops::owned(40, 0, pair, trivial);
unsafe fn init_pairs(dst: Ptr) {
    unsafe { view::owners::tree(dst.add(super::MESH_COLLISION_CALLBACK_TRI_PAIRS)) }
}
unsafe fn drop_pairs(dst: Ptr) {
    unsafe { PAIRS.free(dst.add(super::MESH_COLLISION_CALLBACK_TRI_PAIRS)) }
}
pub(super) unsafe fn insert(out: Ptr, tree: Ptr, pair: Ptr) {
    unsafe {
        PAIRS.insert(Key::IntPair, out, tree, pair, null_mut(), false);
    }
}
pub(super) unsafe fn append_contact(contacts: Ptr) {
    const CONTACTS: view::vector::Ops =
        view::vector::Ops::initialized(44, view::construct::cleared::<44>);
    unsafe {
        CONTACTS.emplace(contacts);
    }
}

macro_rules! callback {
    ($mod:ident,$class:literal,$size:literal,$base:ident,$add:path,$new:path,$dispose:path) => {
        pub(crate) mod $mod {
            use super::*;
            static NAME: [u8; $class.len() + 1] =
                *concat!($class, "\0").as_bytes().first_chunk().unwrap();
            static INFO: Metadata<3> = Metadata([
                (&raw const DERIVED).cast::<usize>().wrapping_add(2).cast(),
                NAME.as_ptr().cast(),
                (&raw const $base::INFO).cast(),
            ]);
            // Only the standalone Bullet comparison constructs these callbacks from C++.
            #[cfg_attr(lich_reference, unsafe(export_name=concat!("_ZTV", $class)))]
            pub(super) static TABLE: Metadata<6> = Metadata([
                std::ptr::null(),
                (&raw const INFO).cast(),
                destroy as *const (),
                delete_query as *const (),
                $base::filter as *const (),
                $add as *const (),
            ]);
            pub(crate) unsafe extern "C" fn init(dst: Ptr) {
                unsafe {
                    dst.write_bytes(0, $size);
                    dst.cast::<*const ()>()
                        .write(TABLE.0.as_ptr().add(2).cast());
                    $base::init(dst);
                    $new(dst);
                }
            }
            pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
                unsafe {
                    $dispose(dst);
                }
            }
            unsafe extern "C" fn delete_query(dst: Ptr) {
                unsafe {
                    destroy(dst);
                    delete(dst, $size);
                }
            }
        }
    };
}

callback!(
    slide,
    "20ContactSlideCallback",
    56,
    contact,
    super::super::contact_slide_callback_add_single_result,
    single_sided,
    drop_contacts
);
callback!(
    sweep,
    "18SweptSlideCallback",
    88,
    convex,
    super::super::swept_slide_callback_add_single_result,
    closest,
    drop_contacts
);
callback!(
    triangles,
    "15TriListCallback",
    32,
    contact,
    super::super::tri_list_callback_add_single_result,
    nothing,
    nothing
);
callback!(
    mesh,
    "21MeshCollisionCallback",
    72,
    contact,
    super::super::mesh_collision_callback_add_single_result,
    init_pairs,
    drop_pairs
);
callback!(
    contacts,
    "19ContactInfoCallback",
    56,
    contact,
    super::super::contact_info_callback_add_single_result,
    init_report::<24>,
    drop_report::<24>
);
callback!(
    cast,
    "23SimpleRayResultCallback",
    48,
    ray,
    super::super::simple_ray_result_callback_add_single_result,
    nothing,
    nothing
);
callback!(
    feature,
    "26SimpleRayTriResultCallback",
    72,
    ray,
    super::super::simple_ray_tri_result_callback_add_single_result,
    nothing,
    nothing
);
callback!(
    rays,
    "27SimpleRayResultCallbackInfo",
    72,
    ray,
    super::super::simple_ray_result_callback_info_add_single_result,
    init_report::<40>,
    drop_report::<40>
);
callback!(
    binary,
    "21BinaryContactCallback",
    24,
    contact,
    crate::physics::bulletworld::binary_contact_callback_add_single_result,
    nothing,
    nothing
);

pub(crate) unsafe extern "C" fn triangle_list(dst: Ptr, output: Ptr) {
    unsafe {
        triangles::init(dst);
        dst.add(super::TRI_LIST_CALLBACK_TRI_LIST)
            .cast::<Ptr>()
            .write(output);
    }
}

// Ordinary rays do not own an array or any other callback resources. Keep
// the layout used by polymorphic world queries, but keep the result typed
// from construction to consumption. No pin or destructor is needed.
#[repr(C)]
pub(in crate::physics) struct Closest {
    table: *const (),
    pub fraction: f32,
    pub object: Ptr,
    group: i32,
    mask: i32,
    flags: u32,
    pub normal: [f32; 3],
}
const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<Closest>() == 48);
    assert!(offset_of!(Closest, fraction) == super::RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION);
    assert!(offset_of!(Closest, object) == super::RAY_RESULT_CALLBACK_M_COLLISION_OBJECT);
    assert!(offset_of!(Closest, group) == 24 && offset_of!(Closest, mask) == 28);
    assert!(offset_of!(Closest, flags) == 32);
    assert!(offset_of!(Closest, normal) == super::SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL);
};

impl Closest {
    pub(in crate::physics) fn new(mask: i32) -> Self {
        Self {
            table: cast::TABLE.0.as_ptr().wrapping_add(2).cast(),
            fraction: 1.,
            object: null_mut(),
            group: 1,
            mask,
            flags: 0,
            normal: [0.; 3],
        }
    }
}

#[test]
fn direct_ray_preserves_callback_defaults_and_filters() {
    use std::mem::MaybeUninit;
    let mut reference = MaybeUninit::<Closest>::uninit();
    // SAFETY: the legacy constructor fills exactly these 48 bytes.
    let reference = unsafe {
        cast::init(reference.as_mut_ptr().cast());
        reference.assume_init()
    };
    let empty = Closest::new(-1);
    assert_eq!(empty.table, reference.table);
    assert_eq!(empty.object, reference.object);
    assert_eq!(empty.fraction, reference.fraction);
    assert_eq!(empty.normal, reference.normal);
    assert_eq!(
        (empty.group, empty.mask, empty.flags),
        (reference.group, reference.mask, reference.flags)
    );
    assert_eq!(Closest::new(2).mask, 2);
}
