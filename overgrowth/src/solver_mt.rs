// Altered Rust port of Bullet 2.89 btSequentialImpulseConstraintSolverMt.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Resolve IDs in world order before publishing jobs. Parallel workers get
//! nonoverlapping, preallocated output ranges, never a shared append cursor.
use super::super::super::bullet_abi::{self as bt_abi, Pointers};
use super::*;
use batches::Batches;
use parallel::Manifold as Cache;

#[repr(C)]
pub(in super::super::super) struct Parallel {
    base: Solver,
    contacts: Batches,
    joints: Batches,
    directions: i32,
    batched: bool,
    obsolete: bool,
    cached: Array<Cache>,
    torques: Array<i32>,
    lock: AtomicI32,
    padding: [MaybeUninit<u8>; 64],
    fixed_lock: AtomicI32,
    scratch: Array<u8>,
}
type Mt = *mut Parallel;
const _: () = assert!(size_of::<Parallel>() == 920 && std::mem::offset_of!(Parallel, lock) == 816);
bt_class!("37btSequentialImpulseConstraintSolverMt","35btSequentialImpulseConstraintSolver";23,super::SLOTS;
 0=>destroy,1=>dispose,7=>convert_contacts,8=>convert_joints,9=>convert_bodies,10=>split_iterations,11=>finish,
 12=>iteration,13=>prepare,15=>randomize,16=>all_joints,17=>all_contacts,18=>all_friction,
 19=>interleaved,20=>all_rolling,21=>batch_contacts,22=>batch_joints);
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt29s_allowNestedParallelForLoopsE")]
pub(in super::super) static NESTED: crate::physics::tuning::AtomicBool =
    crate::physics::tuning::AtomicBool::new(false);
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt36s_minimumContactManifoldsForBatchingE")]
pub(in super::super::super) static MIN_CONTACTS: crate::physics::tuning::AtomicI32 =
    crate::physics::tuning::AtomicI32::new(250);
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt14s_maxBatchSizeE")]
static MAX_BATCH: crate::physics::tuning::AtomicI32 = crate::physics::tuning::AtomicI32::new(100);
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt14s_minBatchSizeE")]
static MIN_BATCH: crate::physics::tuning::AtomicI32 = crate::physics::tuning::AtomicI32::new(50);
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt21s_jointBatchingMethodE")]
static JOINT_METHOD: crate::physics::tuning::AtomicI32 = crate::physics::tuning::AtomicI32::new(0);
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt23s_contactBatchingMethodE")]
static CONTACT_METHOD: crate::physics::tuning::AtomicI32 =
    crate::physics::tuning::AtomicI32::new(0);

#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMtC1Ev")]
pub(in super::super::super) unsafe extern "C" fn init(t: Mt) {
    unsafe {
        super::init(t.cast());
        (*t).base.table = VIRTUALS;
        (*t).contacts = Batches::default();
        (*t).joints = Batches::default();
        (*t).directions = 1;
        (*t).batched = false;
        (*t).obsolete = false;
        (*t).cached = Array::default();
        (*t).torques = Array::default();
        (*t).lock = AtomicI32::new(0);
        (*t).fixed_lock = AtomicI32::new(0);
        (*t).scratch = Array::default();
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMtC2Ev")]
unsafe extern "C" fn init_base(t: Mt) {
    unsafe { init(t) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMtD0Ev")]
unsafe extern "C" fn dispose(t: Mt) {
    unsafe {
        destroy(t);
        release(t.cast())
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMtD1Ev")]
unsafe extern "C" fn destroy(t: Mt) {
    unsafe {
        (*t).base.table = VIRTUALS;
        (*t).scratch.clear();
        (*t).torques.clear();
        (*t).cached.clear();
        for b in [&mut (*t).joints, &mut (*t).contacts] {
            b.order.clear();
            b.grains.clear();
            b.phases.clear();
            b.batches.clear();
            b.rows.clear();
        }
        super::destroy(t.cast())
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMtD2Ev")]
unsafe extern "C" fn destroy_base(t: Mt) {
    unsafe { destroy(t) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt29getOrInitSolverBodyThreadsafeER17btCollisionObjectf")]
unsafe extern "C" fn locked_id(t: Mt, b: Obj, dt: f32) -> i32 {
    unsafe {
        let lock = &(*t).lock;
        while lock.swap(1, Ordering::Acquire) != 0 {
            std::hint::spin_loop()
        }
        let id = body_id(t.cast(), b, dt);
        lock.store(0, Ordering::Release);
        id
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt28solveGroupCacheFriendlySetupEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn prepare(
    t: Mt,
    b: Bodies,
    n: i32,
    m: Contacts,
    nm: i32,
    j: Joints,
    nj: i32,
    q: Q,
    debug: Raw,
) -> f32 {
    unsafe {
        (*t).directions = if (*q).mode & 16 != 0 { 2 } else { 1 };
        (*t).batched = nm >= MIN_CONTACTS.load(crate::physics::tuning::ORDER);
        if (*t).batched {
            (*t).contacts.debug = debug;
            (*t).joints.debug = debug;
        }
        super::prepare(t.cast(), b, n, m, nm, j, nj, q, debug)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt21internalConvertBodiesEPP17btCollisionObjectiiRK19btContactSolverInfo")]
unsafe extern "C" fn init_range(t: Mt, b: Bodies, first: i32, end: i32, q: Q) {
    unsafe {
        let slots = (*t).base.bodies.data;
        for i in first..end {
            let obj = *b.add(i as usize);
            if (*obj).flags & 3 == 0 {
                (*obj).companion = i
            }
            let slot = slots.add(i as usize);
            init_body(t.cast(), slot, obj, (*q).dt);
            gyro(slot, obj, q);
        }
    }
}
struct BodyTask {
    t: Mt,
    b: Bodies,
    q: Q,
}
unsafe extern "C" fn init_worker(ctx: *const c_void, a: i32, b: i32) {
    unsafe {
        let task = &*ctx.cast::<BodyTask>();
        init_range(task.t, task.b, a, b, task.q)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt13convertBodiesEPP17btCollisionObjectiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_bodies(t: Mt, b: Bodies, n: i32, q: Q) {
    unsafe {
        (*t).base.kinematic.len = 0;
        let slots = (*t).base.bodies.resize_raw(n + 1);
        (*t).base.fixed = n;
        init_body(t.cast(), slots.add(n as usize), null_mut(), (*q).dt);
        let task = BodyTask { t, b, q };
        solver_for(0, n, 40, (&raw const task).cast(), init_worker)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt26internalInitMultipleJointsEPP17btTypedConstraintii")]
unsafe extern "C" fn init_joints(t: Mt, j: Joints, first: i32, end: i32) {
    unsafe {
        for i in first as usize..end as usize {
            let c = (*j.add(i)).cast();
            let size = (*t).base.sizes.data.add(i);
            if enabled(c) {
                build(c);
                let f = feedback(c);
                if !f.is_null() {
                    f.write([Velocity::default(); 2])
                }
                measure(c, size)
            } else {
                size.write_bytes(0, 1)
            }
        }
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt29internalConvertMultipleJointsERK20btAlignedObjectArrayINS_11JointParamsEEPP17btTypedConstraintiiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_range(
    t: Mt,
    params: *const Array<[i32; 3]>,
    j: Joints,
    first: i32,
    end: i32,
    q: Q,
) {
    unsafe {
        for i in first as usize..end as usize {
            let info = (*params).data.add(i).cast::<i32>();
            let row = *info;
            if row >= 0 {
                convert_joint(
                    t.cast(),
                    (*t).base.joints.data.add(row as usize),
                    *j.add(i),
                    (*t).base.sizes.data.add(i),
                    *info.add(1),
                    *info.add(2),
                    q,
                )
            }
        }
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt13convertJointsEPP17btTypedConstraintiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_joints(t: Mt, j: Joints, n: i32, q: Q) {
    unsafe {
        if !(*t).batched {
            return super::convert_joints(t.cast(), j, n, q);
        }
        joint_pass(t.cast(), j, n, q, serial_id, true);
        method::<extern "C" fn(Mt)>(t.cast(), 22)(t)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt28setupBatchedJointConstraintsEv")]
unsafe extern "C" fn batch_joints(t: Mt) {
    unsafe {
        batches::setup(
            &raw mut (*t).joints,
            &raw mut (*t).base.joints,
            &raw const (*t).base.bodies,
            JOINT_METHOD.load(crate::physics::tuning::ORDER),
            MIN_BATCH.load(crate::physics::tuning::ORDER),
            MAX_BATCH.load(crate::physics::tuning::ORDER),
            (&raw mut (*t).scratch).cast(),
        )
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt30setupBatchedContactConstraintsEv")]
unsafe extern "C" fn batch_contacts(t: Mt) {
    unsafe {
        batches::setup(
            &raw mut (*t).contacts,
            &raw mut (*t).base.contacts,
            &raw const (*t).base.bodies,
            CONTACT_METHOD.load(crate::physics::tuning::ORDER),
            MIN_BATCH.load(crate::physics::tuning::ORDER),
            MAX_BATCH.load(crate::physics::tuning::ORDER),
            (&raw mut (*t).scratch).cast(),
        )
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt40internalCollectContactManifoldCachedInfoEPNS_27btContactManifoldCachedInfoEPP20btPersistentManifoldiRK19btContactSolverInfo")]
unsafe extern "C" fn collect(t: Mt, out: *mut Cache, m: Contacts, n: i32, q: Q) {
    unsafe {
        for i in 0..n as usize {
            let manifold = *m.add(i);
            let [a, b] = (*manifold)
                .bodies
                .map(|x| body_id(t.cast(), x.cast(), (*q).dt));
            parallel::lich_mt_collect(
                &mut *out.add(i).cast(),
                a,
                b,
                (&raw mut (*manifold).points).cast(),
                (*manifold).count,
                (*manifold).processing,
            )
        }
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt31internalAllocContactConstraintsEPKNS_27btContactManifoldCachedInfoEi")]
unsafe extern "C" fn allocate_rows(t: Mt, cache: *const Cache, n: i32) {
    unsafe {
        parallel::lich_mt_allocate(
            cache,
            n,
            (*t).directions,
            (*t).base.contacts.data,
            (*t).base.friction.data,
            (*t).base.rolling.data,
            (*t).torques.data,
        );
    }
}
struct AllocTask {
    t: Mt,
    cache: *const Cache,
}
unsafe extern "C" fn allocate_worker(ctx: *const c_void, a: i32, b: i32) {
    unsafe {
        let task = &*ctx.cast::<AllocTask>();
        allocate_rows(task.t, task.cache.add(a as usize), b - a)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt26allocAllContactConstraintsEPP20btPersistentManifoldiRK19btContactSolverInfo")]
unsafe extern "C" fn allocate_all(t: Mt, m: Contacts, n: i32, q: Q) {
    if n <= 0 {
        return;
    }
    unsafe {
        let cache = (*t).cached.resize_raw(n);
        collect(t, cache, m, n, q);
        let counts = parallel::lich_mt_offsets(cache, n);
        let k = counts.contacts;
        let r = counts.rolling;
        let dirs = (*t).directions;
        if (*t).base.contacts.cap < k {
            let extra = k / 16;
            (*t).base.contacts.reserve(k + extra);
            (*t).torques.reserve(k + extra);
            (*t).base.friction.reserve((k + extra) * dirs);
            (*t).base.rolling.reserve(r + extra);
        }
        (*t).base.contacts.resize_raw(k);
        (*t).torques.resize_raw(k);
        (*t).base.friction.resize_raw(k * dirs);
        (*t).base.rolling.resize_raw(r);
        let task = AllocTask { t, cache };
        solver_for(0, n, 200, (&raw const task).cast(), allocate_worker);
        (*t).cached.len = 0;
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt31internalSetupContactConstraintsEiRK19btContactSolverInfo")]
unsafe extern "C" fn setup_row(t: Mt, k: i32, q: Q) {
    unsafe {
        let r = (*t).base.contacts.data.add(k as usize);
        let ids = (*r).ids;
        let slots = ids.map(|id| (*t).base.bodies.data.add(id as usize));
        let objects = slots.map(|s| (*s).original.cast());
        let origins = slots.map(|s| &(*s).transform.assume_init_ref().origin.xyz);
        let setup = view(t.cast(), objects, origins, ids, q);
        let index = *(*t).torques.data.add(k as usize);
        let roll = if index < 0 {
            null_mut()
        } else {
            (*t).base.rolling.data.add(index as usize)
        };
        setup::lich_solver_batched_contact(
            &setup,
            k,
            r,
            (*t).base.friction.data.add((*r).friction_index as usize),
            roll,
        )
    }
}
unsafe fn graph(t: Mt, g: *const Batches) -> parallel::Schedule {
    unsafe {
        parallel::Schedule {
            indices: (*g).rows.data,
            batches: (*g).batches.data,
            order: (*g).order.data,
            phases: (*g).phases.data,
            grain: (*g).grains.data,
            count: (*g).phases.len,
            contacts: (*t).base.contacts.len,
            torques: (*t).torques.data,
            directions: (*t).directions,
            parallel: schedule,
        }
    }
}
extern "C" fn make_row(ctx: Raw, i: i32) {
    unsafe {
        let c = &*ctx.cast::<Commit>();
        setup_row(c.p.cast(), i, c.q)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt26setupAllContactConstraintsERK19btContactSolverInfo")]
unsafe extern "C" fn setup_all(t: Mt, q: Q) {
    unsafe {
        let mut c = Commit { p: t.cast(), q };
        parallel::lich_mt_contact_setup(
            &graph(t, &raw const (*t).contacts),
            (*t).batched,
            (&raw mut c).cast(),
            make_row,
        )
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt15convertContactsEPP20btPersistentManifoldiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_contacts(t: Mt, m: Contacts, n: i32, q: Q) {
    unsafe {
        if !(*t).batched {
            return super::convert_contacts(t.cast(), m, n, q);
        }
        if n <= 0 {
            return;
        }
        if (*t).base.fixed < 0 {
            (*t).base.fixed = (*t).base.bodies.len;
            let b = expand(&raw mut (*t).base.bodies, 1);
            init_body(t.cast(), b, null_mut(), (*q).dt);
        }
        allocate_all(t, m, n, q);
        method::<extern "C" fn(Mt)>(t.cast(), 21)(t);
        setup_all(t, q);
    }
}

unsafe fn batch(t: Mt, indices: *const Array<i32>, first: i32, end: i32, op: i32, i: i32) -> f32 {
    if first == end {
        return 0.;
    }
    unsafe {
        lich_impulse_batch(
            &pools(t.cast()),
            op,
            (*indices).data.add(first as usize),
            end - first,
            i,
            (*t).directions,
            ptr::null(),
            (*t).torques.data,
            1,
            0.,
        )
    }
}
unsafe fn phases(t: Mt, op: i32, i: i32) -> f32 {
    unsafe {
        let g = if op == JOINTS {
            &raw const (*t).joints
        } else {
            &raw const (*t).contacts
        };
        parallel::lich_mt_phases(&graph(t, g), &pools(t.cast()), op, i)
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt31resolveMultipleJointConstraintsERK20btAlignedObjectArrayIiEiii")]
unsafe extern "C" fn joint_batch(
    t: Mt,
    indices: *const Array<i32>,
    first: i32,
    end: i32,
    i: i32,
) -> f32 {
    unsafe { batch(t, indices, first, end, JOINTS, i) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt26resolveAllJointConstraintsEi")]
unsafe extern "C" fn all_joints(t: Mt, i: i32) -> f32 {
    unsafe { phases(t, JOINTS, i) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt33resolveMultipleContactConstraintsERK20btAlignedObjectArrayIiEii")]
unsafe extern "C" fn contact_batch(t: Mt, indices: *const Array<i32>, first: i32, end: i32) -> f32 {
    unsafe { batch(t, indices, first, end, CONTACTS, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt28resolveAllContactConstraintsEv")]
unsafe extern "C" fn all_contacts(t: Mt) -> f32 {
    unsafe { phases(t, CONTACTS, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt41resolveMultipleContactFrictionConstraintsERK20btAlignedObjectArrayIiEii")]
unsafe extern "C" fn friction_batch(
    t: Mt,
    indices: *const Array<i32>,
    first: i32,
    end: i32,
) -> f32 {
    unsafe { batch(t, indices, first, end, FRICTION, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt36resolveAllContactFrictionConstraintsEv")]
unsafe extern "C" fn all_friction(t: Mt) -> f32 {
    unsafe { phases(t, FRICTION, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt44resolveMultipleContactConstraintsInterleavedERK20btAlignedObjectArrayIiEii")]
unsafe extern "C" fn mixed_batch(t: Mt, indices: *const Array<i32>, first: i32, end: i32) -> f32 {
    unsafe { batch(t, indices, first, end, INTERLEAVED, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt39resolveAllContactConstraintsInterleavedEv")]
unsafe extern "C" fn interleaved(t: Mt) -> f32 {
    unsafe { phases(t, INTERLEAVED, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt48resolveMultipleContactRollingFrictionConstraintsERK20btAlignedObjectArrayIiEii")]
unsafe extern "C" fn rolling_batch(t: Mt, indices: *const Array<i32>, first: i32, end: i32) -> f32 {
    unsafe { batch(t, indices, first, end, ROLLING, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt36resolveAllRollingFrictionConstraintsEv")]
unsafe extern "C" fn all_rolling(t: Mt) -> f32 {
    unsafe { phases(t, ROLLING, 0) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt56resolveMultipleContactSplitPenetrationImpulseConstraintsERK20btAlignedObjectArrayIiEii")]
unsafe extern "C" fn split_batch(t: Mt, indices: *const Array<i32>, first: i32, end: i32) -> f32 {
    unsafe { batch(t, indices, first, end, PUSH, 0) }
}
extern "C" fn split_pass(ctx: Raw) -> f32 {
    unsafe {
        let t = ctx.cast::<Parallel>();
        if (*t).batched {
            phases(t, PUSH, 0)
        } else {
            split_batch(
                t,
                &raw const (*t).base.contact_order,
                0,
                (*t).base.contacts.len,
            )
        }
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt45solveGroupCacheFriendlySplitImpulseIterationsEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn split_iterations(
    t: Mt,
    _b: Bodies,
    _n: i32,
    _m: Contacts,
    _nm: i32,
    _j: Joints,
    _nj: i32,
    q: Q,
    _debug: Raw,
) {
    unsafe {
        if (*q).split != 0 {
            parallel::lich_mt_split(t.cast(), (*q).iterations, (*q).threshold, split_pass)
        }
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt34randomizeBatchedConstraintOrderingEP20btBatchedConstraints")]
unsafe extern "C" fn shuffle(t: Mt, g: *mut Batches) {
    unsafe {
        batches::lich_batches_shuffle(
            &mut (*t).base.seed,
            (*g).order.data,
            (*g).order.len,
            (*g).rows.data,
            (*g).batches.data,
            (*g).batches.len,
        )
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt27randomizeConstraintOrderingEii")]
unsafe extern "C" fn randomize(t: Mt, i: i32, n: i32) {
    unsafe {
        shuffle(t, &raw mut (*t).joints);
        if i < n {
            shuffle(t, &raw mut (*t).contacts)
        }
    }
}
struct Step {
    old: Legacy,
    i: i32,
    n: i32,
}
extern "C" fn operation(ctx: Raw, op: i32) -> f32 {
    unsafe {
        let c = ctx.cast::<Step>();
        let t = (*c).old.p.cast::<Parallel>();
        let i = (*c).i;
        match op {
            -1 => {
                method::<extern "C" fn(Mt, i32, i32)>(t.cast(), 15)(t, i, (*c).n);
                0.
            }
            -2 => {
                let mut pool = pools(t.cast());
                legacy((&raw mut (*c).old).cast(), &raw mut pool);
                0.
            }
            JOINTS => method::<extern "C" fn(Mt, i32) -> f32>(t.cast(), 16)(t, i),
            _ => {
                let slot = match op {
                    CONTACTS => 17,
                    FRICTION => 18,
                    INTERLEAVED => 19,
                    ROLLING => 20,
                    _ => return 0.,
                };
                method::<extern "C" fn(Mt) -> f32>(t.cast(), slot)(t)
            }
        }
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt20solveSingleIterationEiPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn iteration(
    t: Mt,
    i: i32,
    b: Bodies,
    n: i32,
    m: Contacts,
    nm: i32,
    j: Joints,
    nj: i32,
    q: Q,
    debug: Raw,
) -> f32 {
    unsafe {
        if !(*t).batched {
            return super::iteration(t.cast(), i, b, n, m, nm, j, nj, q, debug);
        }
        let mut c = Step {
            old: Legacy {
                p: t.cast(),
                j,
                n: nj,
                dt: (*q).dt,
            },
            i,
            n: (*q).iterations,
        };
        parallel::lich_mt_iteration(
            (&raw mut c).cast(),
            operation,
            i,
            (*q).iterations,
            (*q).mode,
            (*t).obsolete,
        )
    }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt25internalWriteBackContactsEiiRK19btContactSolverInfo")]
unsafe extern "C" fn writeback_contacts(t: Mt, a: i32, b: i32, q: Q) {
    unsafe { write_contacts(t.cast(), a, b, q) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt23internalWriteBackJointsEiiRK19btContactSolverInfo")]
unsafe extern "C" fn writeback_joints(t: Mt, a: i32, b: i32, q: Q) {
    unsafe { write_joints(t.cast(), a, b, q) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt23internalWriteBackBodiesEiiRK19btContactSolverInfo")]
unsafe extern "C" fn writeback_bodies(t: Mt, a: i32, b: i32, q: Q) {
    unsafe { write_bodies(t.cast(), a, b, q) }
}
#[unsafe(export_name = "_ZN37btSequentialImpulseConstraintSolverMt29solveGroupCacheFriendlyFinishEPP17btCollisionObjectiRK19btContactSolverInfo")]
unsafe extern "C" fn finish(t: Mt, _b: Bodies, _n: i32, q: Q) -> f32 {
    unsafe { commit(t.cast(), q, true) };
    0.
}
