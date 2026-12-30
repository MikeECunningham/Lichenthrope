// Altered Rust port of Bullet 2.89 btDefaultCollisionConfiguration.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, store},
    bullet_array::{method, new_array},
    bullet_callbacks::{create_empty, depth_table},
    bullet_memory::{allocate, release},
    compound::collision,
    convex_pair::api::factory,
    manifold::{
        algorithms::{self, Info},
        api::Wrapper,
    },
    mesh_bvh::concave,
    minkowski,
};
use super::*;
use std::ptr::null_mut;
use std::sync::atomic::AtomicI32;
#[repr(C)]
pub(super) struct Pool {
    pub size: i32,
    pub count: i32,
    pub remaining: i32,
    pub head: Raw,
    pub start: *mut u8,
    pub mutex: AtomicI32,
}
#[repr(C)]
struct Construction {
    contacts: *mut Pool,
    algorithms: *mut Pool,
    contact_capacity: i32,
    algorithm_capacity: i32,
    custom: i32,
    epa: i32,
}
#[repr(C)]
struct Configuration {
    table: *const (),
    capacity: i32,
    contacts: *mut Pool,
    own_contacts: bool,
    algorithms: *mut Pool,
    own_algorithms: bool,
    depth: Raw,
    factories: [Raw; 15],
}
const _: () = assert!(size_of::<Pool>() == 40 && size_of::<Configuration>() == 176);
unsafe fn pool(existing: *mut Pool, size: i32, count: i32) -> *mut Pool {
    if !existing.is_null() {
        return existing;
    }
    unsafe {
        let p = new_array::<Pool>(1);
        let n = count.max(0);
        let start = if n == 0 {
            null_mut()
        } else {
            allocate(size as usize * n as usize, 16)
        };
        let mut head = null_mut();
        if !start.is_null() {
            for i in (0..n).rev() {
                let slot = start.add(size as usize * i as usize);
                slot.cast::<Raw>().write(head);
                head = slot.cast()
            }
        }
        p.write(Pool {
            size,
            count: n,
            remaining: if head.is_null() { 0 } else { n },
            head,
            start,
            mutex: AtomicI32::new(0),
        });
        p
    }
}
unsafe fn free(p: *mut Pool) {
    unsafe {
        release((*p).start);
        release(p.cast())
    }
}

// Pool blocks share one first-fit order. The class-specific constructors
// still receive the same shared manifold and swap flags as in Bullet.
type Body = *const Wrapper;
unsafe extern "C" fn create<const KIND: i32>(f: Object, ci: &Info, a: Body, b: Body) -> Raw {
    let size = match KIND {
        0 => 16,
        1 | 4 => 32,
        2 => 40,
        5 => 48,
        8 | 9 => 120,
        10 => 184,
        _ => 136,
    };
    unsafe {
        let p = method::<extern "C" fn(Raw, i32) -> Raw>(ci.dispatcher, 14)(ci.dispatcher, size);
        if p.is_null() {
            return p;
        }
        match KIND {
            0 => create_empty(p.cast(), ci.dispatcher.cast()),
            1 | 2 | 4 | 5 => algorithms::create::<KIND>(p, f, ci, a, b),
            8 | 9 => concave::create(p, ci, a, b, KIND == 9),
            _ => collision::create(p, ci, a, b, KIND == 12, KIND == 10),
        }
        p
    }
}
extern "C" fn destroy_factory(_: Raw) {}
unsafe extern "C" fn dispose_factory<const N: usize>(p: Raw) {
    unsafe { bt_abi::delete(p.cast(), N) }
}
macro_rules! factory_type{
    ($name:ident,$id:literal,$index:literal,$size:literal)=>{
        mod $name{use super::*;
            bt_class!($id, crate::physics::convex_pair::api::creator_base::INFO;3,[];0=>destroy_factory,1=>dispose_factory::<$size>,2=>create::<$index>);
        }
    }
}
factory_type!(empty, "N16btEmptyAlgorithm10CreateFuncE", 0, 16);
factory_type!(
    spheres,
    "N32btSphereSphereCollisionAlgorithm10CreateFuncE",
    1,
    16
);
factory_type!(
    triangle,
    "N34btSphereTriangleCollisionAlgorithm10CreateFuncE",
    2,
    16
);
factory_type!(boxes, "N26btBoxBoxCollisionAlgorithm10CreateFuncE", 4, 16);
factory_type!(
    plane,
    "N31btConvexPlaneCollisionAlgorithm10CreateFuncE",
    5,
    24
);
factory_type!(
    mesh,
    "N33btConvexConcaveCollisionAlgorithm10CreateFuncE",
    8,
    16
);
factory_type!(
    swapped_mesh,
    "N33btConvexConcaveCollisionAlgorithm17SwappedCreateFuncE",
    9,
    16
);
factory_type!(
    both,
    "N36btCompoundCompoundCollisionAlgorithm10CreateFuncE",
    10,
    16
);
factory_type!(
    first,
    "N28btCompoundCollisionAlgorithm10CreateFuncE",
    11,
    16
);
factory_type!(
    second,
    "N28btCompoundCollisionAlgorithm17SwappedCreateFuncE",
    12,
    16
);
unsafe fn make(v: *const (), swap: bool) -> Raw {
    unsafe {
        let flat = v == plane::VIRTUALS;
        let p = allocate(if flat { 24 } else { 16 }, 16).cast();
        store(p, 0, v);
        store(p, 8, swap);
        if flat {
            store(p, 12, [1_i32, 0])
        }
        p
    }
}
impl Configuration {
    fn lookup(&self, a: i32, b: i32, closest: bool) -> Raw {
        // Field order in btDefaultCollisionConfiguration includes two
        // unused sphere-box slots. Those pairs use the convex algorithm.
        const INDEX: [usize; 13] = [6, 7, 11, 12, 10, 14, 13, 0, 1, 2, 4, 3, 5];
        self.factories[INDEX[lich_bt_factory(a, b, closest) as usize]]
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN31btDefaultCollisionConfiguration31getCollisionAlgorithmCreateFuncEii"))]
extern "C" fn contact(p: &Configuration, a: i32, b: i32) -> Raw {
    p.lookup(a, b, false)
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN31btDefaultCollisionConfiguration34setPlaneConvexMultipointIterationsEii")]
unsafe extern "C" fn planes(p: &Configuration, n: i32, min: i32) {
    unsafe {
        for i in [13, 14] {
            store(p.factories[i], 12, [n, min])
        }
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN31btDefaultCollisionConfiguration35getClosestPointsAlgorithmCreateFuncEii"))]
extern "C" fn closest(p: &Configuration, a: i32, b: i32) -> Raw {
    p.lookup(a, b, true)
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN31btDefaultCollisionConfiguration35setConvexConvexMultipointIterationsEii")]
unsafe extern "C" fn convex(p: &Configuration, n: i32, min: i32) {
    unsafe {
        let f = &mut *p.factories[0].cast::<factory::Factory>();
        f.iterations = n;
        f.min = min
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN31btDefaultCollisionConfigurationC1ERK34btDefaultCollisionConstructionInfo"))]
unsafe extern "C" fn init(p: *mut Configuration, ci: &Construction) {
    unsafe {
        let solver = new_array::<*const ()>(1);
        solver.write(if ci.epa != 0 {
            depth_table()
        } else {
            minkowski::api::table()
        });
        let depth = solver.cast();
        let convex = new_array::<factory::Factory>(1);
        factory::init(convex, depth);
        let mut f = [null_mut(); 15];
        f[0] = convex.cast();
        for (i, t, swapped) in [
            (1, mesh::VIRTUALS, false),
            (2, swapped_mesh::VIRTUALS, false),
            (3, first::VIRTUALS, false),
            (4, both::VIRTUALS, false),
            (5, second::VIRTUALS, false),
            (6, empty::VIRTUALS, false),
            (7, spheres::VIRTUALS, false),
            (11, triangle::VIRTUALS, false),
            (12, triangle::VIRTUALS, true),
            (10, boxes::VIRTUALS, false),
            (14, plane::VIRTUALS, false),
            (13, plane::VIRTUALS, true),
        ] {
            f[i] = make(t, swapped)
        }
        let stride = tables::lich_bt_algorithm_stride(120, 120, 136, 184, ci.custom);
        p.write(Configuration {
            table: VIRTUALS,
            capacity: ci.contact_capacity,
            contacts: pool(ci.contacts, 880, ci.contact_capacity),
            own_contacts: ci.contacts.is_null(),
            algorithms: pool(ci.algorithms, stride, ci.algorithm_capacity),
            own_algorithms: ci.algorithms.is_null(),
            depth,
            factories: f,
        })
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN31btDefaultCollisionConfigurationC2ERK34btDefaultCollisionConstructionInfo")]
unsafe extern "C" fn base(p: *mut Configuration, ci: &Construction) {
    unsafe { init(p, ci) }
}

unsafe extern "C" fn dispose(p: *mut Configuration) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), 176)
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN31btDefaultCollisionConfigurationD1Ev"))]
unsafe extern "C" fn destroy(p: *mut Configuration) {
    unsafe {
        let c = &*p;
        if c.own_algorithms {
            free(c.algorithms)
        }
        if c.own_contacts {
            free(c.contacts)
        }
        for i in [0, 1, 2, 3, 4, 5, 6, 7, 11, 12, 10, 14, 13] {
            let f = c.factories[i];
            method::<extern "C" fn(Raw)>(f, 0)(f);
            release(f.cast())
        }
        method::<extern "C" fn(Raw)>(c.depth, 0)(c.depth);
        release(c.depth.cast())
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN31btDefaultCollisionConfigurationD2Ev")]
unsafe extern "C" fn destroy_base(p: *mut Configuration) {
    unsafe { destroy(p) }
}
extern "C" fn contacts(c: &Configuration) -> *mut Pool {
    c.contacts
}
extern "C" fn algorithms(c: &Configuration) -> *mut Pool {
    c.algorithms
}
mod abstract_base {
    use super::*;
    bt_meta!("24btCollisionConfiguration");
}
bt_class!("31btDefaultCollisionConfiguration", abstract_base::INFO;6,[];0=>destroy,1=>dispose,2=>contacts,3=>algorithms,4=>contact,5=>closest);

/// Default collision algorithm and persistent contact pools are separately
/// owned. Use the same sizes, custom algorithm policy and EPA switch as
/// btDefaultCollisionConstructionInfo.
#[cfg(feature = "game")]
pub fn new_config() -> *mut u8 {
    config(4096)
}

/// A private character query world handles sweeps and rays against one rig.
/// A small free list suffices. As in the level dispatcher, exhaustion falls
/// back to the aligned allocator and cannot cap contacts or bone count.
#[cfg(feature = "game")]
pub fn new_query_config() -> *mut u8 {
    config(32)
}

#[cfg(feature = "game")]
fn config(capacity: i32) -> *mut u8 {
    let p = crate::physics::game::ordinary::<Configuration>();
    let defaults = Construction {
        contacts: null_mut(),
        algorithms: null_mut(),
        contact_capacity: capacity,
        algorithm_capacity: capacity,
        custom: 0,
        epa: 1,
    };
    unsafe { init(p, &defaults) }
    p.cast()
}
