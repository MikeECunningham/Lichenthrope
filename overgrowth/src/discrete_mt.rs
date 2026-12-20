// Altered Rust port of Bullet 2.89 btDiscreteDynamicsWorldMt.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::bullet_threads as tasks;
use super::*;

pub(in crate::physics) mod pool {
    use super::*;
    type P = *mut Pool;
    #[repr(C)]
    struct Slot {
        solver: Raw,
        lock: AtomicI32,
        padding: [MaybeUninit<u8>; 116],
    }
    #[repr(C)]
    pub(in crate::physics) struct Pool {
        table: *const (),
        items: Array<Slot>,
        kind: i32,
    }
    const _: () = assert!(size_of::<Pool>() == 48 && size_of::<Slot>() == 128);

    bt_class!("24btConstraintSolverPoolMt","18btConstraintSolver";7,[];0=>destroy,1=>dispose,2=>prepare,3=>solve,4=>finish,5=>reset,6=>kind);
    extern "C" fn prepare(_: P, _: i32, _: i32) {}
    extern "C" fn finish(_: P, _: *mut Info, _: Raw) {}
    unsafe extern "C" fn kind(p: P) -> i32 {
        unsafe { (*p).kind }
    }

    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMt4initEPP18btConstraintSolveri")]
    unsafe extern "C" fn populate(p: P, items: *const Raw, n: i32) {
        unsafe {
            (*p).kind = 1;
            let out = (*p).items.resize_raw(n);
            for i in 0..n as usize {
                out.add(i).write(Slot {
                    solver: *items.add(i),
                    lock: AtomicI32::new(0),
                    padding: [MaybeUninit::uninit(); 116],
                });
            }
            if n > 0 {
                (*p).kind = method::<extern "C" fn(Raw) -> i32>(*items, 6)(*items);
            }
        }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtC1EPP18btConstraintSolveri")]
    unsafe extern "C" fn from_items(p: P, items: *const Raw, n: i32) {
        unsafe {
            (*p).table = VIRTUALS;
            (*p).items = Array::default();
            populate(p, items, n)
        }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtC2EPP18btConstraintSolveri")]
    unsafe extern "C" fn from_base(p: P, items: *const Raw, n: i32) {
        unsafe { from_items(p, items, n) }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtC1Ei")]
    pub(in crate::physics) unsafe extern "C" fn init(p: P, n: i32) {
        unsafe {
            let solvers: Vec<Raw> = (0..n)
                .map(|_| {
                    let x = new_array(1);
                    solver::init(x);
                    x.cast()
                })
                .collect();
            from_items(p, solvers.as_ptr(), n)
        }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtC2Ei")]
    unsafe extern "C" fn init_base(p: P, n: i32) {
        unsafe { init(p, n) }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtD1Ev")]
    unsafe extern "C" fn destroy(p: P) {
        unsafe {
            (*p).table = VIRTUALS;
            for i in 0..(*p).items.len as usize {
                let x = (*(*p).items.data.add(i)).solver;
                if !x.is_null() {
                    method::<extern "C" fn(Raw)>(x, 1)(x)
                }
            }
            (*p).items.clear();
        }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtD2Ev")]
    unsafe extern "C" fn destroy_base(p: P) {
        unsafe { destroy(p) }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMtD0Ev")]
    unsafe extern "C" fn dispose(p: P) {
        unsafe {
            destroy(p);
            bt_abi::delete(p.cast(), size_of::<Pool>())
        }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMt22getAndLockThreadSolverEv")]
    unsafe extern "C" fn checkout(p: P) -> *mut Slot {
        unsafe {
            let n = (*p).items.len as usize;
            let mut i = tasks::index() as usize % n;
            loop {
                let slot = (*p).items.data.add(i);
                if tasks::try_lock(&(*slot).lock) {
                    return slot;
                }
                i = (i + 1) % n;
                std::hint::spin_loop();
            }
        }
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMt10solveGroupEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDrawP12btDispatcher")]
    #[allow(clippy::too_many_arguments)]
    unsafe extern "C" fn solve(
        p: P,
        b: *mut Obj,
        n: i32,
        m: *mut M,
        k: i32,
        j: *mut C,
        l: i32,
        q: *mut Info,
        debug: Raw,
        d: Raw,
    ) -> f32 {
        unsafe {
            let slot = checkout(p);
            let s = (*slot).solver;
            // The identity of the last group run on this worker cannot enter
            // the next group's shuffle. The unmodified stream is a test oracle.
            if !cfg!(lich_bullet_reference)
                && (*q).mode & 1 != 0
                && method::<extern "C" fn(Raw) -> i32>(s, 6)(s) == 1
            {
                method::<extern "C" fn(Raw)>(s, 5)(s)
            }
            type Solve = extern "C" fn(
                Raw,
                *mut Obj,
                i32,
                *mut M,
                i32,
                *mut C,
                i32,
                *mut Info,
                Raw,
                Raw,
            ) -> f32;
            method::<Solve>(s, 3)(s, b, n, m, k, j, l, q, debug, d);
            tasks::unlock(&(*slot).lock);
        }
        0.
    }
    #[unsafe(export_name = "_ZN24btConstraintSolverPoolMt5resetEv")]
    unsafe extern "C" fn reset(p: P) {
        unsafe {
            for i in 0..(*p).items.len as usize {
                let slot = &*(*p).items.data.add(i);
                tasks::lock(&slot.lock);
                method::<extern "C" fn(Raw)>(slot.solver, 5)(slot.solver);
                tasks::unlock(&slot.lock)
            }
        }
    }
}

#[repr(C)]
pub(in crate::physics) struct Threaded {
    world: Discrete,
    parallel: Raw,
}
const _: () = assert!(size_of::<Threaded>() == 512);
bt_class!("25btDiscreteDynamicsWorldMt","23btDiscreteDynamicsWorld";48,super::SLOTS;
 0=>destroy,1=>dispose,14=>step,36=>predict,37=>integrate,41=>predict_contacts,43=>solve);
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMtC1EP12btDispatcherP21btBroadphaseInterfaceP24btConstraintSolverPoolMtP18btConstraintSolverP24btCollisionConfiguration")]
pub(in crate::physics) unsafe extern "C" fn init(
    w: W,
    d: Raw,
    bp: Raw,
    pool: Raw,
    parallel: Raw,
    config: Raw,
) {
    unsafe {
        super::init(w, d, bp, pool, config);
        (*w).scene.table = VIRTUALS;
        if (*w).owns_groups {
            drop_owned((*w).groups.cast())
        }
        let manager = new_array(1);
        groups::mt::init(manager);
        (*manager).minimum = (*w).info.minimum;
        (*w).groups = manager.cast();
        (*w.cast::<Threaded>()).parallel = parallel;
    }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMtC2EP12btDispatcherP21btBroadphaseInterfaceP24btConstraintSolverPoolMtP18btConstraintSolverP24btCollisionConfiguration")]
unsafe extern "C" fn init_base(w: W, d: Raw, bp: Raw, pool: Raw, parallel: Raw, config: Raw) {
    unsafe { init(w, d, bp, pool, parallel, config) }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMtD1Ev")]
unsafe extern "C" fn destroy(w: W) {
    unsafe { super::destroy(w) }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMtD2Ev")]
unsafe extern "C" fn destroy_base(w: W) {
    unsafe { destroy(w) }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMtD0Ev")]
unsafe extern "C" fn dispose(w: W) {
    unsafe {
        destroy(w);
        release(w.cast())
    }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMt16solveConstraintsER19btContactSolverInfo")]
unsafe extern "C" fn solve(w: W, q: *mut Info) {
    unsafe {
        solve_start(w);
        let p = (*w).groups.cast();
        let d = (*w).scene.dispatcher;
        let params = groups::mt::Params {
            pool: (*w).solver,
            parallel: (*w.cast::<Threaded>()).parallel,
            info: q.cast(),
            debug: (*w).scene.debug,
            dispatcher: d,
        };
        type Process = extern "C" fn(Raw, Raw, W, *mut Array<C>, &groups::mt::Params);
        method::<Process>(p, 10)(p, d, w, &raw mut (*w).joints, &params);
        solve_finish(w, q)
    }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMt14stepSimulationEfif")]
unsafe extern "C" fn step(w: W, dt: f32, maximum: i32, fixed: f32) -> i32 {
    unsafe {
        let n = super::step(w, dt, maximum, fixed);
        let scheduler: Raw = tasks::current().cast();
        if !scheduler.is_null() {
            method::<extern "C" fn(Raw)>(scheduler, 7)(scheduler)
        }
        n
    }
}
enum Phase {
    Predict,
    Contacts,
    Integrate,
}
struct Batch {
    phase: Phase,
    world: W,
    items: *mut B,
    dt: f32,
}
extern "C" fn can_sweep(items: Raw, i: i32) -> bool {
    unsafe {
        let t = (**items.cast::<B>().add(i as usize)).co.motion_limit;
        t * t != 0.
    }
}
unsafe extern "C" fn run(ctx: *const c_void, a: i32, b: i32) {
    unsafe {
        let batch = &*ctx.cast::<Batch>();
        let items = batch.items.add(a as usize);
        match batch.phase {
            Phase::Predict => lich_bullet_predict_range(items, b - a, batch.dt),
            Phase::Contacts => motion::predict_range(batch.world, items, b - a, batch.dt),
            Phase::Integrate => motion::integrate_range(batch.world, items, b - a, batch.dt),
        }
    }
}
unsafe fn ranges(w: W, dt: f32, phase: Phase) {
    unsafe {
        let n = (*w).dynamic.len;
        if n <= 0 {
            return;
        }
        let items = (*w).dynamic.data;
        let first = match phase {
            Phase::Predict => 0,
            _ => lich_bt_motion_prefix(items.cast(), n, (*w).scene.info.continuous, can_sweep),
        };
        let batch = Batch {
            phase,
            world: w,
            items,
            dt,
        };
        let ctx = (&raw const batch).cast();
        if first > 0 {
            run(ctx, 0, first)
        }
        if first < n {
            tasks::ranges(first, n, 50, ctx, run)
        }
    }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMt25predictUnconstraintMotionEf")]
unsafe extern "C" fn predict(w: W, dt: f32) {
    unsafe { ranges(w, dt, Phase::Predict) }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMt24createPredictiveContactsEf")]
unsafe extern "C" fn predict_contacts(w: W, dt: f32) {
    unsafe {
        motion::release_contacts(w);
        ranges(w, dt, Phase::Contacts)
    }
}
#[unsafe(export_name = "_ZN25btDiscreteDynamicsWorldMt19integrateTransformsEf")]
unsafe extern "C" fn integrate(w: W, dt: f32) {
    unsafe { ranges(w, dt, Phase::Integrate) }
}
