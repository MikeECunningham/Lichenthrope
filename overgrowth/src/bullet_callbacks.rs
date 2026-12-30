// Altered Rust port of Bullet 2.89 collision interfaces.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Replace the abstract callback and dispatcher translation units directly.
//! These classes use the single-inheritance subset of the x86-64
//! Itanium C++ ABI. Their RTTI must remain usable by native derived classes,
//! even though most of their bodies do nothing. Headers are hash-pinned by
//! native/bullet.py. Data pointers below only refer to immutable static
//! metadata. The runtime supplies its own type descriptors and delete.

use std::ptr;

use lichenthrope_storage::{
    DERIVED as DERIVED_TYPE, Metadata, ROOT as ROOT_TYPE,
};
unsafe fn delete(p: *mut (), bytes: usize) {
    unsafe { lichenthrope_storage::release(p.cast(), bytes) }
}

#[cfg(not(feature = "game"))]
const fn abstract_slots<const N: usize>() -> [*const (); N] {
    let mut slots = [lichenthrope_storage::abstract_method as *const (); N];
    // GCC reserves two null destructor entries for abstract classes.
    slots[0] = ptr::null();
    slots[1] = ptr::null();
    slots
}

#[repr(C)]
struct Algorithm {
    vptr: *const (),
    dispatcher: *mut (),
}

macro_rules! interface {
    ($name:literal,$size:literal,$count:literal,$slots:expr,$type:ident,$bases:literal,$base:expr $(, $gated:meta)?) => {
        const LEN: usize = $name.len() + 1;
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTS",$name)))]
        static NAME: [u8; LEN] = *concat!($name, "\0")
            .as_bytes()
            .first_chunk::<LEN>()
            .unwrap();
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTI",$name)))]
        pub(in crate::physics) static INFO: Metadata<{ 2 + $bases }> = Metadata::prefixed::<$bases>(
            (&raw const $type).cast::<usize>().wrapping_add(2).cast(),
            NAME.as_ptr().cast(),
            $base,
        );
        $(#[$gated])?
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTV",$name)))]
        static VTABLE: Metadata<{ 2 + $count }> =
            Metadata::prefixed::<$count>(ptr::null(), (&raw const INFO).cast(), $slots);
        $(#[$gated])?
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZN",$name,"D1Ev")))]
        extern "C" fn destroy(_object: *mut ()) {}
        $(#[$gated])?
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZN",$name,"D2Ev")))]
        #[cfg(not(feature = "game"))]
        extern "C" fn destroy_base(_object: *mut ()) {}
        $(#[$gated])?
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZN",$name,"D0Ev")))]
        unsafe extern "C" fn destroy_and_free(object: *mut ()) {
            unsafe { delete(object, $size) }
        }
    };
    ($name:literal,$size:literal,$count:literal) => {
        interface!($name, $size, $count, abstract_slots(), ROOT_TYPE, 0, [], cfg(not(feature = "game")));
    };
}

macro_rules! algorithm {
    ($name:literal) => {
        // Each construction info starts with the dispatcher's address.
        // Only read that first word. Its manifold field can be uninitialized.
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZN",$name,"C1ERK36btCollisionAlgorithmConstructionInfo")))]
        unsafe extern "C" fn construct(out: *mut Algorithm, info: *const *mut ()) {
            unsafe {
                out.write(Algorithm {
                    vptr: VTABLE.0.as_ptr().wrapping_add(2).cast(),
                    dispatcher: info.read(),
                })
            }
        }
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZN",$name,"C2ERK36btCollisionAlgorithmConstructionInfo")))]
        #[cfg(not(feature = "game"))]
        unsafe extern "C" fn construct_base(out: *mut Algorithm, info: *const *mut ()) {
            unsafe { construct(out, info) }
        }
    };
}

pub(in crate::physics) mod triangle {
    use super::*;
    interface!("18btTriangleCallback", 8, 3);
}
#[cfg(not(feature = "game"))]
mod indexed_triangle {
    use super::*;
    interface!("31btInternalTriangleIndexCallback", 8, 3);
}
pub(in crate::physics) mod cast {
    use super::*;
    interface!("12btConvexCast", 8, 3);
}
pub(in crate::physics) mod dispatcher {
    use super::*;
    interface!("12btDispatcher", 8, 16);
}
pub(in crate::physics) mod base {
    use super::*;
    interface!("20btCollisionAlgorithm", 16, 5);
    #[cfg(not(feature = "game"))]
    algorithm!("20btCollisionAlgorithm");
}
pub(in crate::physics) mod activating {
    use super::*;
    interface!(
        "30btActivatingCollisionAlgorithm",
        16,
        5,
        abstract_slots(),
        DERIVED_TYPE,
        1,
        [(&raw const base::INFO).cast()],
        cfg(not(feature = "game"))
    );
    #[cfg(not(feature = "game"))]
    algorithm!("30btActivatingCollisionAlgorithm");
    // The two object wrappers are unused in 2.89. Construction alone
    // must never wake either body.
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN30btActivatingCollisionAlgorithmC1ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_")]
    unsafe extern "C" fn with_objects(
        out: *mut Algorithm,
        info: *const *mut (),
        _a: *const (),
        _b: *const (),
    ) {
        unsafe { construct(out, info) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN30btActivatingCollisionAlgorithmC2ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_")]
    unsafe extern "C" fn with_objects_base(
        out: *mut Algorithm,
        info: *const *mut (),
        _a: *const (),
        _b: *const (),
    ) {
        unsafe { construct(out, info) }
    }
}
mod empty {
    use super::*;
    interface!(
        "16btEmptyAlgorithm",
        16,
        5,
        [
            destroy as *const (),
            destroy_and_free as *const (),
            process as *const (),
            impact as *const (),
            manifolds as *const ()
        ],
        DERIVED_TYPE,
        1,
        [(&raw const base::INFO).cast()]
    );
    algorithm!("16btEmptyAlgorithm");
    pub(super) unsafe fn make(out: *mut (), d: *mut ()) {
        unsafe { construct(out.cast(), &d) }
    }

    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN16btEmptyAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult"))]
    extern "C" fn process(
        _obj: *mut Algorithm,
        _a: *const (),
        _b: *const (),
        _info: *const (),
        _result: *mut (),
    ) {
    }
    extern "C" fn impact(
        _obj: *mut Algorithm,
        _a: *mut (),
        _b: *mut (),
        _info: *const (),
        _result: *mut (),
    ) -> f32 {
        1.0
    }
    extern "C" fn manifolds(_obj: *mut Algorithm, _array: *mut ()) {}
}

pub(in crate::physics) mod penetration_depth {
    use super::*;
    interface!("30btConvexPenetrationDepthSolver", 8, 3);
}
pub(super) fn depth_table() -> *const () {
    gjk_depth::table()
}
mod gjk_depth {
    pub(super) fn table() -> *const () {
        VTABLE.0.as_ptr().wrapping_add(2).cast()
    }
    use super::*;
    interface!(
        "30btGjkEpaPenetrationDepthSolver",
        8,
        3,
        [
            destroy as *const (),
            destroy_and_free as *const (),
            super::super::epa::api::solve as *const ()
        ],
        DERIVED_TYPE,
        1,
        [(&raw const penetration_depth::INFO).cast()]
    );
}
pub(in crate::physics) mod closest_points {
    use super::*;
    interface!("36btDiscreteCollisionDetectorInterface", 8, 3);
}
#[cfg(not(feature = "game"))]
pub(in crate::physics) mod parallel_body {
    use super::*;
    interface!("18btIParallelForBody", 8, 3);
}

pub(super) unsafe fn create_empty(out: *mut (), dispatcher: *mut ()) {
    unsafe { empty::make(out, dispatcher) }
}
