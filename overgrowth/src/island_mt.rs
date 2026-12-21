// Altered Rust port of Bullet 2.89 btSimulationIslandManagerMt.
// Copyright Erwin Coumans, Randall Bull and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::{bullet_threads, joints::api::Joint};
use super::*;
type I = *mut Island;
type Pool = *mut Threaded;
type P = *const Params;
type Joints = *mut Array<*mut Joint>;
#[repr(C)]
struct Island {
    bodies: Array<Body>,
    contacts: Array<*mut Manifold>,
    joints: Array<*mut Joint>,
    id: i32,
    sleeping: bool,
}
#[repr(C)]
pub(in super::super::super) struct Params {
    pub pool: Raw,
    pub parallel: Raw,
    pub info: Raw,
    pub debug: Raw,
    pub dispatcher: Raw,
}
#[repr(C)]
pub(in super::super::super) struct Threaded {
    base: Manager,
    allocated: Array<I>,
    active: Array<I>,
    free: Array<I>,
    lookup: Array<I>,
    batch: I,
    pub minimum: i32,
    min_bodies: i32,
    dispatch: unsafe extern "C" fn(*mut Array<I>, P),
}
const _: () = assert!(size_of::<Threaded>() == 264 && size_of::<Island>() == 104);
bt_class!("27btSimulationIslandManagerMt","25btSimulationIslandManager";12,super::SLOTS;0=>destroy,1=>dispose,4=>allocate,5=>init_pools,6=>bodies,7=>contacts,8=>joints,9=>merge,10=>solve,11=>build);
use crate::physics::bullet_abi::allocate_record;

#[unsafe(export_name = "_ZN27btSimulationIslandManagerMtC1Ev")]
pub(in super::super::super) unsafe extern "C" fn init(p: Pool) {
    unsafe {
        super::init(p.cast());
        (*p).base.table = VIRTUALS;
        (*p).allocated = Array::default();
        (*p).active = Array::default();
        (*p).free = Array::default();
        (*p).lookup = Array::default();
        (*p).batch = null_mut();
        (*p).minimum = 128 * 8;
        (*p).min_bodies = 32;
        (*p).dispatch = parallel;
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMtC2Ev")]
unsafe extern "C" fn init_base(p: Pool) {
    unsafe { init(p) }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMtD0Ev")]
unsafe extern "C" fn dispose(p: Pool) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), size_of::<Threaded>())
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMtD1Ev")]
unsafe extern "C" fn destroy(p: Pool) {
    unsafe {
        (*p).base.table = VIRTUALS;
        for i in 0..(*p).allocated.len as usize {
            let x = *(*p).allocated.data.add(i);
            (*x).joints.clear();
            (*x).contacts.clear();
            (*x).bodies.clear();
            bt_abi::delete(x.cast(), size_of::<Island>());
        }
        (*p).lookup.clear();
        (*p).free.clear();
        (*p).active.clear();
        (*p).allocated.clear();
        super::destroy(p.cast())
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMtD2Ev")]
unsafe extern "C" fn destroy_base(p: Pool) {
    unsafe { destroy(p) }
}

#[unsafe(export_name = "_Z16btIsBodyInIslandRKN27btSimulationIslandManagerMt6IslandEPK17btCollisionObject")]
unsafe extern "C" fn contains(x: I, b: Body) -> bool {
    unsafe { (0..(*x).bodies.len as usize).any(|i| *(*x).bodies.data.add(i) == b) }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt6Island6appendERKS0_")]
unsafe extern "C" fn combine(x: I, y: I) {
    unsafe {
        for i in 0..(*y).bodies.len as usize {
            (*x).bodies.push(*(*y).bodies.data.add(i))
        }
        for i in 0..(*y).contacts.len as usize {
            (*x).contacts.push(*(*y).contacts.data.add(i))
        }
        for i in 0..(*y).joints.len as usize {
            (*x).joints.push(*(*y).joints.data.add(i))
        }
    }
}
extern "C" fn capacity(x: Ptr) -> i32 {
    unsafe { (*x.cast::<Island>()).bodies.cap }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt15initIslandPoolsEv")]
unsafe extern "C" fn init_pools(p: Pool) {
    unsafe {
        let n = (*p).base.tree.len;
        let slots = (*p).lookup.resize_raw(n);
        (*p).batch = null_mut();
        (*p).active.len = 0;
        let pool = (*p).allocated.data;
        let len = (*p).allocated.len;
        lich_bt_recycle_islands(
            slots.cast(),
            n as usize,
            pool.cast(),
            len as usize,
            capacity,
        );
        let free = (*p).free.resize_raw(len);
        for i in 0..len as usize {
            let x = *pool.add(i);
            (*x).bodies.len = 0;
            (*x).contacts.len = 0;
            (*x).joints.len = 0;
            (*x).id = -1;
            (*x).sleeping = true;
            free.add(i).write(x);
        }
    }
}
extern "C" fn free_capacity(p: Ptr, i: i32) -> i32 {
    unsafe { capacity((*(*p.cast::<Threaded>()).free.data.add(i as usize)).cast()) }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt14allocateIslandEii")]
unsafe extern "C" fn allocate(p: Pool, id: i32, n: i32) -> I {
    unsafe {
        let batch = (*p).batch;
        let queued = if batch.is_null() {
            -1
        } else {
            (*batch).bodies.len
        };
        let plan = lich_bt_allocate_island(
            n,
            (*p).min_bodies,
            queued,
            (*p).free.len,
            p.cast(),
            free_capacity,
        );
        let slot = (*p).lookup.data.add(id as usize);
        if plan.index == -2 {
            *slot = batch;
            if plan.batch == 0 {
                (*p).batch = null_mut()
            }
            return batch;
        }
        let x = if plan.index < 0 {
            let x = allocate_record(size_of::<Island>()).cast::<Island>();
            x.write(Island {
                bodies: Array::default(),
                contacts: Array::default(),
                joints: Array::default(),
                id,
                sleeping: true,
            });
            (*x).bodies.reserve(plan.capacity);
            (*p).allocated.push(x);
            x
        } else {
            let first = (*p).free.data.add(plan.index as usize);
            let x = *first;
            (*p).free.len -= 1;
            std::ptr::copy(first.add(1), first, ((*p).free.len - plan.index) as usize);
            x
        };
        (*x).id = id;
        *slot = x;
        if plan.batch != 0 {
            (*p).batch = x
        }
        (*p).active.push(x);
        x
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt9getIslandEi")]
unsafe extern "C" fn lookup(p: Pool, id: i32) -> I {
    unsafe {
        if id < 0 || id >= (*p).lookup.len {
            return null_mut();
        }
        let slot = (*p).lookup.data.add(id as usize);
        if (*slot).is_null() {
            for i in 0..(*p).active.len as usize {
                let x = *(*p).active.data.add(i);
                if (*x).id == id {
                    *slot = x;
                    break;
                }
            }
        }
        *slot
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt12buildIslandsEP12btDispatcherP16btCollisionWorld")]
unsafe extern "C" fn build(p: Pool, _d: Raw, w: W) {
    unsafe { settle_world(p.cast(), w) }
}
extern "C" fn start_group(p: Ptr, id: i32, n: i32) -> Ptr {
    unsafe {
        let x = method::<extern "C" fn(Ptr, i32, i32) -> I>(p, 4)(p, id, n);
        (*x).sleeping = false;
        x.cast()
    }
}
extern "C" fn include_body(x: Ptr, objects: Ptr, i: i32) {
    unsafe {
        (*x.cast::<Island>())
            .bodies
            .push(*objects.cast::<Body>().add(i as usize))
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt18addBodiesToIslandsEP16btCollisionWorld")]
unsafe extern "C" fn bodies(p: Pool, w: W) {
    unsafe {
        let tree = &(*p).base.tree;
        lich_bt_add_bodies(
            tree.data,
            tree.len as usize,
            (*w).objects.data.cast(),
            actor,
            p.cast(),
            start_group,
            include_body,
        );
    }
}
extern "C" fn joint_tags(j: Ptr) -> JointTags {
    unsafe {
        let j = j.cast::<Joint>();
        if !(*j).enabled {
            return JointTags { a: -1, b: -1 };
        }
        JointTags {
            a: (*(*j).a).co.island,
            b: (*(*j).b).co.island,
        }
    }
}
extern "C" fn include_joint(p: Ptr, id: i32, j: Ptr) {
    unsafe {
        let x = lookup(p.cast(), id);
        if !x.is_null() {
            (*x).joints.push(j.cast())
        }
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt23addConstraintsToIslandsER20btAlignedObjectArrayIP17btTypedConstraintE")]
unsafe extern "C" fn joints(p: Pool, j: Joints) {
    unsafe {
        lich_bt_assign_joints(
            (*j).data.cast(),
            (*j).len,
            p.cast(),
            joint_tags,
            include_joint,
        )
    }
}
extern "C" fn include_contact(p: Ptr, m: Ptr) {
    unsafe {
        let x = lookup(p.cast(), key(m, false).island);
        if !x.is_null() {
            (*x).contacts.push(m.cast())
        }
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt21addManifoldsToIslandsEP12btDispatcher")]
unsafe extern "C" fn contacts(p: Pool, d: Raw) {
    unsafe {
        lich_bt_collect_contacts(
            d,
            count(d),
            false,
            true,
            p.cast(),
            get_contact,
            state,
            flags,
            wake,
            responds,
            include_contact,
        )
    }
}
extern "C" fn sizes(x: Ptr) -> Batch {
    unsafe {
        let x = x.cast::<Island>();
        Batch {
            bodies: (*x).bodies.len,
            manifolds: (*x).contacts.len,
            constraints: (*x).joints.len,
        }
    }
}
extern "C" fn reserve(x: Ptr, n: Batch) {
    unsafe {
        let x = x.cast::<Island>();
        (*x).bodies.reserve(n.bodies);
        (*x).contacts.reserve(n.manifolds);
        (*x).joints.reserve(n.constraints)
    }
}
extern "C" fn append_group(x: Ptr, y: Ptr) {
    unsafe { combine(x.cast(), y.cast()) }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt12mergeIslandsEv")]
unsafe extern "C" fn merge(p: Pool) {
    unsafe {
        let n = (*p).active.len;
        if n >= 2 {
            (*p).active.len = lich_bt_merge(
                (*p).active.data.cast(),
                n as usize,
                (*p).minimum,
                sizes,
                reserve,
                append_group,
            ) as i32
        }
    }
}
type Solve =
    extern "C" fn(Raw, Bodies, i32, Contacts, i32, *mut *mut Joint, i32, Raw, Raw, Raw) -> f32;
unsafe fn group(s: Raw, b: *mut Array<Body>, m: Contacts, n: i32, j: Joints, q: P) {
    unsafe {
        let bd = if (*b).len == 0 { null_mut() } else { (*b).data };
        let jd = if (*j).len == 0 { null_mut() } else { (*j).data };
        method::<Solve>(s, 3)(
            s,
            bd,
            (*b).len,
            m,
            n,
            jd,
            (*j).len,
            (*q).info,
            (*q).debug,
            (*q).dispatcher,
        );
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt11solveIslandEP18btConstraintSolverRNS_6IslandERKNS_12SolverParamsE")]
unsafe extern "C" fn solve_island(s: Raw, x: I, q: P) {
    unsafe {
        let n = (*x).contacts.len;
        let m = if n == 0 {
            null_mut()
        } else {
            (*x).contacts.data
        };
        group(s, &raw mut (*x).bodies, m, n, &raw mut (*x).joints, q);
    }
}
extern "C" fn solve_one(s: Ptr, x: Ptr, q: Ptr) {
    unsafe { solve_island(s, x.cast(), q.cast()) }
}
extern "C" fn manifolds(x: Ptr) -> i32 {
    sizes(x).manifolds
}
#[repr(C)]
struct Work {
    v: *const (),
    islands: *mut Ptr,
    params: P,
}
extern "C" fn noop(_: Ptr) {}
extern "C" fn execute(p: *const Work, first: i32, end: i32) {
    unsafe {
        let q = (*p).params;
        lich_bt_solve_range(
            (*p).islands,
            first,
            end,
            (*q).pool,
            q.cast_mut().cast(),
            solve_one,
        )
    }
}
static RUN: Pointers<3> = Pointers([noop as *const (), noop as *const (), execute as *const ()]);
unsafe fn dispatch(a: *mut Array<I>, q: P, parallel: bool) {
    unsafe {
        let n = (*a).len;
        let islands = (*a).data.cast();
        let first = lich_bt_dispatch_islands(
            islands,
            n,
            (*q).pool,
            (*q).parallel,
            q.cast_mut().cast(),
            parallel,
            super::super::super::impulse::api::mt::MIN_CONTACTS.load(crate::physics::tuning::ORDER),
            manifolds,
            solve_one,
        );
        if first < n {
            let work = Work {
                v: RUN.0.as_ptr().cast(),
                islands,
                params: q,
            };
            bullet_threads::parallel(first, n, 1, (&raw const work).cast());
        }
    }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt20serialIslandDispatchEP20btAlignedObjectArrayIPNS_6IslandEERKNS_12SolverParamsE")]
unsafe extern "C" fn serial(a: *mut Array<I>, q: P) {
    unsafe { dispatch(a, q, false) }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt22parallelIslandDispatchEP20btAlignedObjectArrayIPNS_6IslandEERKNS_12SolverParamsE")]
unsafe extern "C" fn parallel(a: *mut Array<I>, q: P) {
    unsafe { dispatch(a, q, true) }
}
#[unsafe(export_name = "_ZN27btSimulationIslandManagerMt22buildAndProcessIslandsEP12btDispatcherP16btCollisionWorldR20btAlignedObjectArrayIP17btTypedConstraintERKNS_12SolverParamsE")]
unsafe extern "C" fn solve(p: Pool, d: Raw, w: W, j: Joints, q: P) {
    unsafe {
        let v = p.cast();
        method::<extern "C" fn(Pool, Raw, W)>(v, 11)(p, d, w);
        if !(*p).base.split {
            let m = method::<extern "C" fn(Raw) -> Contacts>(d, 11)(d);
            let n = count(d);
            lich_bt_collect_contacts(
                d,
                n,
                false,
                false,
                null_mut(),
                get_contact,
                state,
                flags,
                wake,
                responds,
                include_contact,
            );
            let s = if (*q).parallel.is_null() {
                (*q).pool
            } else {
                (*q).parallel
            };
            group(s, &raw mut (*w).objects, m, n, j, q);
            return;
        }
        method::<extern "C" fn(Pool)>(v, 5)(p);
        method::<extern "C" fn(Pool, W)>(v, 6)(p, w);
        method::<extern "C" fn(Pool, Raw)>(v, 7)(p, d);
        method::<extern "C" fn(Pool, Joints)>(v, 8)(p, j);
        if (*p).minimum > 1 {
            method::<extern "C" fn(Pool)>(v, 9)(p)
        }
        ((*p).dispatch)(&raw mut (*p).active, q);
    }
}
