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
    DERIVED as DERIVED_TYPE, ROOT as ROOT_TYPE, abstract_method as __cxa_pure_virtual,
};
unsafe fn delete(p: *mut (), bytes: usize) {
    unsafe { lichenthrope_storage::release(p.cast(), bytes) }
}
#[repr(C)]
struct TypeInfo<const BASES: usize> {
    kind: *const (),
    name: *const u8,
    base: [*const (); BASES],
}
unsafe impl<const N: usize> Sync for TypeInfo<N> {}

#[repr(C)]
struct Table<const N: usize> {
    top: isize,
    info: *const (),
    slots: [*const (); N],
}
unsafe impl<const N: usize> Sync for Table<N> {}

const fn abstract_slots<const N: usize>() -> [*const (); N] {
    let mut slots = [__cxa_pure_virtual as *const (); N];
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
    ($name:literal,$size:literal,$count:literal,$slots:expr,$type:ident,$bases:literal,$base:expr) => {
        const LEN: usize = $name.len() + 1;
        #[unsafe(export_name=concat!("_ZTS",$name))]
        static NAME: [u8; LEN] = *concat!($name, "\0")
            .as_bytes()
            .first_chunk::<LEN>()
            .unwrap();
        #[unsafe(export_name=concat!("_ZTI",$name))]
        pub(super) static INFO: TypeInfo<$bases> = TypeInfo {
            kind: (&raw const $type).cast::<usize>().wrapping_add(2).cast(),
            name: NAME.as_ptr(),
            base: $base,
        };
        #[unsafe(export_name=concat!("_ZTV",$name))]
        static VTABLE: Table<$count> = Table {
            top: 0,
            info: (&raw const INFO).cast(),
            slots: $slots,
        };
        #[unsafe(export_name=concat!("_ZN",$name,"D1Ev"))]
        extern "C" fn destroy(_object: *mut ()) {}
        #[unsafe(export_name=concat!("_ZN",$name,"D2Ev"))]
        extern "C" fn destroy_base(_object: *mut ()) {}
        #[unsafe(export_name=concat!("_ZN",$name,"D0Ev"))]
        unsafe extern "C" fn destroy_and_free(object: *mut ()) {
            unsafe { delete(object, $size) }
        }
    };
    ($name:literal,$size:literal,$count:literal) => {
        interface!($name, $size, $count, abstract_slots(), ROOT_TYPE, 0, []);
    };
}

macro_rules! algorithm {
    ($name:literal) => {
        // Each construction info starts with the dispatcher's address.
        // Only read that first word. Its manifold field can be uninitialized.
        #[unsafe(export_name=concat!("_ZN",$name,"C1ERK36btCollisionAlgorithmConstructionInfo"))]
        unsafe extern "C" fn construct(out: *mut Algorithm, info: *const *mut ()) {
            unsafe {
                out.write(Algorithm {
                    vptr: VTABLE.slots.as_ptr().cast(),
                    dispatcher: info.read(),
                })
            }
        }
        #[unsafe(export_name=concat!("_ZN",$name,"C2ERK36btCollisionAlgorithmConstructionInfo"))]
        unsafe extern "C" fn construct_base(out: *mut Algorithm, info: *const *mut ()) {
            unsafe { construct(out, info) }
        }
    };
}

mod triangle {
    use super::*;
    interface!("18btTriangleCallback", 8, 3);
}
mod indexed_triangle {
    use super::*;
    interface!("31btInternalTriangleIndexCallback", 8, 3);
}
mod cast {
    use super::*;
    interface!("12btConvexCast", 8, 3);
}
mod dispatcher {
    use super::*;
    interface!("12btDispatcher", 8, 16);
}
mod base {
    use super::*;
    interface!("20btCollisionAlgorithm", 16, 5);
    algorithm!("20btCollisionAlgorithm");
}
mod activating {
    use super::*;
    interface!(
        "30btActivatingCollisionAlgorithm",
        16,
        5,
        abstract_slots(),
        DERIVED_TYPE,
        1,
        [(&raw const base::INFO).cast()]
    );
    algorithm!("30btActivatingCollisionAlgorithm");
    // The two object wrappers are unused in 2.89. Construction alone
    // must never wake either body.
    #[unsafe(export_name = "_ZN30btActivatingCollisionAlgorithmC1ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_")]
    unsafe extern "C" fn with_objects(
        out: *mut Algorithm,
        info: *const *mut (),
        _a: *const (),
        _b: *const (),
    ) {
        unsafe { construct(out, info) }
    }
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

    #[unsafe(export_name = "_ZN16btEmptyAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn process(
        _obj: *mut Algorithm,
        _a: *const (),
        _b: *const (),
        _info: *const (),
        _result: *mut (),
    ) {
    }
    #[unsafe(export_name = "_ZN16btEmptyAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(
        _obj: *mut Algorithm,
        _a: *mut (),
        _b: *mut (),
        _info: *const (),
        _result: *mut (),
    ) -> f32 {
        1.0
    }
    #[unsafe(export_name = "_ZN16btEmptyAlgorithm22getAllContactManifoldsER20btAlignedObjectArrayIP20btPersistentManifoldE")]
    extern "C" fn manifolds(_obj: *mut Algorithm, _array: *mut ()) {}
}

mod penetration_depth {
    use super::*;
    interface!("30btConvexPenetrationDepthSolver", 8, 3);
}
pub(super) fn depth_table() -> *const () {
    gjk_depth::table()
}
mod gjk_depth {
    pub(super) fn table() -> *const () {
        VTABLE.slots.as_ptr().cast()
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
mod closest_points {
    use super::*;
    interface!("36btDiscreteCollisionDetectorInterface", 8, 3);
}
mod parallel_body {
    use super::*;
    interface!("18btIParallelForBody", 8, 3);
}

pub(super) unsafe fn create_empty(out: *mut (), dispatcher: *mut ()) {
    unsafe { empty::make(out, dispatcher) }
}
