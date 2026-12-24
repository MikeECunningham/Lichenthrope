// Altered Rust port of Bullet 2.89 btDiscreteDynamicsWorld.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! The world holds borrowed scene objects. The solver, island manager and
//! scratch arrays have different ownership and are released independently.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers, Raw, read},
    bullet_array::{Array, method, new_array},
    bullet_memory::release,
    bullet_threads::Floating,
    collision_world::{self as collision, World as Scene},
    dynamics::{
        self, Transform, Vector,
        bodies::{self, Rigid, State, rigid},
    },
    impulse::api::{self as solver, Info},
    islands::{api as groups, world_solver::*},
    joints::api::Joint,
    manifold::api::{self as contacts, Manifold},
    world_runtime::*,
};
use super::*;
use std::{mem::MaybeUninit, ptr::null_mut};
type W = *mut Discrete;
type B = *mut Rigid;
type Obj = *mut State;
type C = *mut Joint;
type M = *mut Manifold;
type Callback = extern "C" fn(W, f32);
#[repr(C)]
pub(in super::super) struct Discrete {
    pub(in super::super) scene: Scene,
    after: Option<Callback>,
    before: Option<Callback>,
    user: Raw,
    info: Info,
    sorted: Array<C>,
    callback: *mut IslandCallback,
    solver: Raw,
    groups: *mut groups::Manager,
    pub(in super::super) joints: Array<C>,
    pub(in super::super) dynamic: Array<B>,
    gravity: Vector,
    pub(in super::super) local: f32,
    pub(in super::super) fixed: f32,
    owns_groups: bool,
    owns_solver: bool,
    sync_all: bool,
    restitution: bool,
    actions: Array<Raw>,
    profile: i32,
    latency: bool,
    predicted: Array<M>,
    lock: AtomicI32,
}
const _: () = assert!(
    size_of::<Discrete>() == 504
        && std::mem::offset_of!(Discrete, sorted) == 272
        && std::mem::offset_of!(Discrete, predicted) == 464
);
mod base {
    use super::*;
    bt_class!("15btDynamicsWorld","16btCollisionWorld";36,collision::SLOTS;);
}
bt_class!("23btDiscreteDynamicsWorld","15btDynamicsWorld";48,base::SLOTS;
 0=>destroy,1=>dispose,6=>draw,9=>add,11=>remove,13=>serialize,14=>step,15=>add_joint,16=>remove_joint,
 17=>add_action,18=>remove_action,19=>set_gravity,20=>gravity,21=>sync,22=>add_rigid,23=>add_filtered,
 24=>remove_rigid,25=>set_solver,26=>get_solver,27=>joint_count,28=>joint,29=>joint_const,
 30=>kind,31=>clear,32=>add_vehicle,33=>remove_vehicle,34=>add_character,35=>remove_character,
 36=>predict,37=>integrate,38=>islands,39=>activate,40=>substep,41=>predict_contacts,42=>save_kinematic,
 43=>solve,44=>draw_joint,45=>apply_gravity,46=>tasks,47=>update_actions);

#[repr(C)]
struct IslandCallback {
    table: *const (),
    solver: Raw,
    d: Raw,
    info: *mut Info,
    debug: Raw,
    queue: *mut Queue,
}
extern "C" fn noop(_: Raw) {}
static PROCESS: Pointers<3> =
    Pointers([noop as *const (), noop as *const (), process as *const ()]);
extern "C" fn submit(
    ctx: Raw,
    b: *mut Raw,
    n: i32,
    contacts: *mut Raw,
    m: i32,
    j: *mut Raw,
    k: i32,
) {
    unsafe {
        let cb = &*ctx.cast::<IslandCallback>();
        type Group = extern "C" fn(
            Raw,
            *mut Raw,
            i32,
            *mut Raw,
            i32,
            *mut Raw,
            i32,
            *mut Info,
            Raw,
            Raw,
        ) -> f32;
        method::<Group>(cb.solver, 3)(cb.solver, b, n, contacts, m, j, k, cb.info, cb.debug, cb.d);
    }
}
extern "C" fn process(ctx: Raw, b: *mut Raw, n: i32, contacts: *mut Raw, m: i32, id: i32) {
    unsafe {
        let cb = ctx.cast::<IslandCallback>();
        lich_bt_queue_add(
            &mut *(*cb).queue,
            ctx,
            submit,
            id,
            (*(*cb).info).minimum,
            b,
            n,
            contacts,
            m,
        );
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorldC1EP12btDispatcherP21btBroadphaseInterfaceP18btConstraintSolverP24btCollisionConfiguration")]
pub(in super::super) unsafe extern "C" fn init(w: W, d: Raw, bp: Raw, s: Raw, config: Raw) {
    unsafe {
        collision::init(w.cast(), d, bp, config);
        (*w).scene.table = VIRTUALS;
        (*w).after = None;
        (*w).before = None;
        (*w).user = null_mut();
        (*w).info = Info::default();
        (*w).sorted = Array::default();
        (*w).dynamic = Array::default();
        (*w).joints = Array::default();
        (*w).actions = Array::default();
        (*w).gravity = Vector::new([0., -10., 0.]);
        (*w).local = 0.;
        (*w).fixed = 0.;
        (*w).owns_solver = s.is_null();
        (*w).solver = if s.is_null() {
            let p = new_array(1);
            solver::init(p);
            p.cast()
        } else {
            s
        };
        (*w).owns_groups = true;
        (*w).groups = new_array(1);
        groups::init((*w).groups);
        (*w).callback = new_array(1);
        (*w).callback.write(IslandCallback {
            table: PROCESS.0.as_ptr().cast(),
            solver: (*w).solver,
            d,
            info: null_mut(),
            debug: null_mut(),
            queue: lich_bt_queue_create(),
        });
        (*w).sync_all = false;
        (*w).restitution = false;
        (*w).profile = 0;
        (*w).latency = true;
        (*w).predicted = Array::default();
        (*w).lock = AtomicI32::new(0);
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorldC2EP12btDispatcherP21btBroadphaseInterfaceP18btConstraintSolverP24btCollisionConfiguration")]
unsafe extern "C" fn init_base(w: W, d: Raw, bp: Raw, s: Raw, c: Raw) {
    unsafe { init(w, d, bp, s, c) }
}
unsafe fn drop_owned(p: Raw) {
    unsafe {
        method::<extern "C" fn(Raw)>(p, 0)(p);
        release(p.cast())
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorldD0Ev")]
unsafe extern "C" fn dispose(w: W) {
    unsafe {
        destroy(w);
        release(w.cast())
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorldD1Ev")]
pub(in super::super) unsafe extern "C" fn destroy(w: W) {
    unsafe {
        (*w).scene.table = VIRTUALS;
        if (*w).owns_groups {
            drop_owned((*w).groups.cast())
        }
        let cb = (*w).callback;
        if !cb.is_null() {
            lich_bt_queue_destroy((*cb).queue);
            release(cb.cast())
        }
        if (*w).owns_solver {
            drop_owned((*w).solver)
        }
        (*w).predicted.clear();
        (*w).actions.clear();
        (*w).dynamic.clear();
        (*w).joints.clear();
        (*w).sorted.clear();
        collision::destroy(w.cast())
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorldD2Ev")]
unsafe extern "C" fn destroy_base(w: W) {
    unsafe { destroy(w) }
}

extern "C" fn kind(_: W) -> i32 {
    2
}
extern "C" fn tasks(_: W, _: i32) {}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld14startProfilingEf")]
extern "C" fn profile(_: W, _dt: f32) {}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld19setConstraintSolverEP18btConstraintSolver")]
unsafe extern "C" fn set_solver(w: W, s: Raw) {
    unsafe {
        if (*w).solver == s {
            return;
        }
        if (*w).owns_solver {
            drop_owned((*w).solver)
        }
        (*w).owns_solver = false;
        (*w).solver = s;
        (*(*w).callback).solver = s;
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld19getConstraintSolverEv")]
unsafe extern "C" fn get_solver(w: W) -> Raw {
    unsafe { (*w).solver }
}
unsafe fn edit<T>(list: &mut Array<*mut T>, item: *mut T, push: bool) {
    unsafe {
        if lich_bt_registry_edit(list.data.cast(), list.len, item.cast(), push, false) {
            if push { list.push(item) } else { list.len -= 1 }
        }
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld9addActionEP17btActionInterface")]
unsafe extern "C" fn add_action(w: W, a: Raw) {
    unsafe { edit(&mut (*w).actions, a, true) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld12removeActionEP17btActionInterface")]
unsafe extern "C" fn remove_action(w: W, a: Raw) {
    unsafe { edit(&mut (*w).actions, a, false) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld10addVehicleEP17btActionInterface")]
unsafe extern "C" fn add_vehicle(w: W, a: Raw) {
    unsafe { method::<extern "C" fn(W, Raw)>(w.cast(), 17)(w, a) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld13removeVehicleEP17btActionInterface")]
unsafe extern "C" fn remove_vehicle(w: W, a: Raw) {
    unsafe { method::<extern "C" fn(W, Raw)>(w.cast(), 18)(w, a) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld12addCharacterEP17btActionInterface")]
unsafe extern "C" fn add_character(w: W, a: Raw) {
    unsafe { add_vehicle(w, a) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld15removeCharacterEP17btActionInterface")]
unsafe extern "C" fn remove_character(w: W, a: Raw) {
    unsafe { remove_vehicle(w, a) }
}
extern "C" fn action(ctx: Raw, i: i32) -> Raw {
    unsafe {
        let list = &(*ctx.cast::<Discrete>()).actions;
        if i < list.len {
            *list.data.add(i as usize)
        } else {
            null_mut()
        }
    }
}
extern "C" fn tick(a: Raw, w: Raw, dt: f32) {
    unsafe { method::<extern "C" fn(Raw, Raw, f32)>(a, 2)(a, w, dt) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld13updateActionsEf")]
extern "C" fn update_actions(w: W, dt: f32) {
    lich_bt_actions(w.cast(), dt, action, tick)
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld13addConstraintEP17btTypedConstraintb")]
unsafe extern "C" fn add_joint(w: W, j: C, disable: bool) {
    unsafe {
        edit(&mut (*w).joints, j, true);
        if disable {
            rigid::attach(&mut *(*j).a, j.cast());
            rigid::attach(&mut *(*j).b, j.cast());
        }
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld16removeConstraintEP17btTypedConstraint")]
unsafe extern "C" fn remove_joint(w: W, j: C) {
    unsafe {
        edit(&mut (*w).joints, j, false);
        rigid::detach(&mut *(*j).a, j.cast());
        rigid::detach(&mut *(*j).b, j.cast());
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld13getConstraintEi")]
unsafe extern "C" fn joint(w: W, i: i32) -> C {
    unsafe { *(*w).joints.data.add(i as usize) }
}
#[unsafe(export_name = "_ZNK23btDiscreteDynamicsWorld13getConstraintEi")]
unsafe extern "C" fn joint_const(w: W, i: i32) -> C {
    unsafe { joint(w, i) }
}
#[unsafe(export_name = "_ZNK23btDiscreteDynamicsWorld17getNumConstraintsEv")]
unsafe extern "C" fn joint_count(w: W) -> i32 {
    unsafe { (*w).joints.len }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld18addCollisionObjectEP17btCollisionObjectii")]
unsafe extern "C" fn add(w: W, b: Obj, g: i32, m: i32) {
    unsafe { collision::add(w.cast(), b, g, m) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld21removeCollisionObjectEP17btCollisionObject")]
unsafe extern "C" fn remove(w: W, b: Obj) {
    unsafe {
        if (*b).kind & 2 != 0 {
            method::<extern "C" fn(W, B)>(w.cast(), 24)(w, b.cast())
        } else {
            collision::remove(w.cast(), b)
        }
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld15removeRigidBodyEP11btRigidBody")]
unsafe extern "C" fn remove_rigid(w: W, b: B) {
    unsafe {
        edit(&mut (*w).dynamic, b, false);
        collision::remove(w.cast(), b.cast())
    }
}
unsafe fn register(w: W, b: B, custom: bool, g: i32, m: i32) {
    unsafe {
        if !(*b).co.proxy.is_null() {
            return;
        }
        let plan = lich_bt_register_body(
            (*b).co.flags,
            (*b).options,
            !(*b).co.shape.is_null(),
            custom,
            g,
            m,
        );
        if plan.gravity != 0 {
            let gravity = method::<extern "C" fn(W) -> Vector>(w.cast(), 20)(w);
            rigid::set_gravity(b, &gravity)
        }
        match plan.list {
            0 => return,
            1 => (*w).dynamic.push(b),
            _ => (*b).co.set_activation(2),
        }
        method::<extern "C" fn(W, Obj, i32, i32)>(w.cast(), 9)(w, b.cast(), plan.group, plan.mask)
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld12addRigidBodyEP11btRigidBody")]
unsafe extern "C" fn add_rigid(w: W, b: B) {
    unsafe { register(w, b, false, 0, 0) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld12addRigidBodyEP11btRigidBodyii")]
unsafe extern "C" fn add_filtered(w: W, b: B, g: i32, m: i32) {
    unsafe { register(w, b, true, g, m) }
}
#[unsafe(export_name = "_ZNK23btDiscreteDynamicsWorld10getGravityEv")]
unsafe extern "C" fn gravity(w: W) -> Vector {
    unsafe { (*w).gravity }
}

struct Range {
    w: W,
    items: *mut B,
    pass: Pass,
}
extern "C" fn read_body(ctx: Raw, i: i32) -> Body {
    unsafe {
        let r = &*ctx.cast::<Range>();
        let b = match r.pass {
            Pass::SaveKinematic | Pass::SynchronizeAll => {
                let objects = &(*r.w).scene.objects;
                let i = i + (*r.w).scene.passive;
                if i >= objects.len {
                    null_mut()
                } else {
                    let b = *objects.data.add(i as usize);
                    if (*b).kind & 2 != 0 {
                        b.cast()
                    } else {
                        null_mut()
                    }
                }
            }
            Pass::Predict => *r.items.add(i as usize),
            _ => {
                let items = &(*r.w).dynamic;
                if i < items.len {
                    *items.data.add(i as usize)
                } else {
                    null_mut()
                }
            }
        };
        if b.is_null() {
            Body {
                ptr: null_mut(),
                activation: 0,
                flags: 0,
                rigid_flags: 0,
            }
        } else {
            Body {
                ptr: b.cast(),
                activation: (*b).co.activation,
                flags: (*b).co.flags,
                rigid_flags: (*b).options,
            }
        }
    }
}
extern "C" fn body_op(ctx: Raw, x: Raw, dt: f32) {
    unsafe {
        let r = &*ctx.cast::<Range>();
        let b = x.cast::<Rigid>();
        match r.pass {
            Pass::SaveKinematic => rigid::kinematic(&mut *b, dt),
            Pass::Gravity => rigid::gravity(&mut *b),
            Pass::Clear => {
                (*b).force = Vector::new([0.; 3]);
                (*b).torque = Vector::new([0.; 3])
            }
            Pass::SetGravity => rigid::set_gravity(b, &raw const (*r.w).gravity),
            Pass::SynchronizeAll | Pass::SynchronizeActive => sync_body(r.w, b),
            Pass::Predict => {
                rigid::damp(&mut *b, dt);
                rigid::predict(b, dt, &raw mut (*b).co.previous)
            }
        }
    }
}
unsafe fn run(w: W, pass: Pass, dt: f32) {
    unsafe {
        let n = match pass {
            Pass::SaveKinematic | Pass::SynchronizeAll => {
                (*w).scene.objects.len - (*w).scene.passive
            }
            _ => (*w).dynamic.len,
        };
        let mut r = Range {
            w,
            items: null_mut(),
            pass,
        };
        lich_bt_body_pass((&raw mut r).cast(), n, pass as i32, dt, read_body, body_op)
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld18saveKinematicStateEf")]
unsafe extern "C" fn save_kinematic(w: W, dt: f32) {
    unsafe { run(w, Pass::SaveKinematic, dt) }
}
// This is the start of a real physics step. Standalone kinematic saves,
// debug queries and worlds with tick callbacks retain the complete walk.
extern "C" fn begin_step(ctx: Raw, dt: f32) {
    unsafe {
        let w = ctx.cast::<Discrete>();
        if (*w).before.is_none() && (*w).after.is_none() && (*w).actions.len == 0 {
            (*w).scene.passive = (*w).scene.passive_prefix();
        }
        timed::<42>(ctx, dt)
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld10setGravityERK9btVector3")]
unsafe extern "C" fn set_gravity(w: W, g: &Vector) {
    unsafe {
        (*w).gravity = *g;
        run(w, Pass::SetGravity, 0.)
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld12applyGravityEv")]
unsafe extern "C" fn apply_gravity(w: W) {
    unsafe { run(w, Pass::Gravity, 0.) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld11clearForcesEv")]
unsafe extern "C" fn clear(w: W) {
    unsafe { run(w, Pass::Clear, 0.) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld28synchronizeSingleMotionStateEP11btRigidBody")]
unsafe extern "C" fn sync_body(w: W, b: B) {
    unsafe {
        let motion = (*b).motion;
        if !motion.is_null() && (*b).co.flags & 3 == 0 {
            let dt = lich_bt_interpolation_time((*w).latency, (*w).fixed, (*w).local, (*b).co.hit);
            let pose = dynamics::integrate(
                (*b).co.previous,
                (*b).co.interp_lin.xyz,
                (*b).co.interp_ang.xyz,
                dt,
            );
            method::<extern "C" fn(Raw, &Transform)>(motion, 3)(motion, &pose);
        }
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld23synchronizeMotionStatesEv")]
unsafe extern "C" fn sync(w: W) {
    unsafe {
        run(
            w,
            if (*w).sync_all {
                Pass::SynchronizeAll
            } else {
                Pass::SynchronizeActive
            },
            0.,
        )
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_bullet_predict_range(items: *mut B, n: i32, dt: f32) {
    let mut r = Range {
        w: null_mut(),
        items,
        pass: Pass::Predict,
    };
    lich_bt_body_pass(
        (&raw mut r).cast(),
        n,
        Pass::Predict as i32,
        dt,
        read_body,
        body_op,
    )
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld25predictUnconstraintMotionEf")]
unsafe extern "C" fn predict(w: W, dt: f32) {
    unsafe { lich_bullet_predict_range((*w).dynamic.data, (*w).dynamic.len, dt) }
}
extern "C" fn read_sleep(ctx: Raw, i: i32, s: &mut Rest) -> Raw {
    unsafe {
        let b = *(*ctx.cast::<Discrete>()).dynamic.data.add(i as usize);
        if !b.is_null() {
            *s = Rest {
                time: (*b).co.elapsed,
                linear_threshold: (*b).sleep_l,
                angular_threshold: (*b).sleep_a,
                state: (*b).co.activation,
                flags: (*b).co.flags,
                linear: &raw const (*b).linear.xyz,
                angular: &raw const (*b).angular.xyz,
            }
        }
        b.cast()
    }
}
extern "C" fn sleep(ctx: Raw, time: f32, state: i32, stop: bool) {
    unsafe {
        let b = ctx.cast::<Rigid>();
        (*b).co.elapsed = time;
        (*b).co.set_activation(state);
        if stop {
            (*b).angular = Vector::new([0.; 3]);
            (*b).linear = Vector::new([0.; 3]);
            (*b).meta.revision = (*b).meta.revision.wrapping_add(2)
        }
    }
}
unsafe fn drawer(w: W) -> Raw {
    unsafe { method::<extern "C" fn(W) -> Raw>(w.cast(), 5)(w) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld21updateActivationStateEf")]
unsafe extern "C" fn activate(w: W, dt: f32) {
    unsafe {
        let debug = drawer(w);
        let off = if debug.is_null() {
            rigid::DISABLE_DEACTIVATION.load(crate::physics::tuning::ORDER)
        } else {
            collision::display::mode(debug) & 16 != 0
        };
        lich_bt_deactivate(
            w.cast(),
            (*w).dynamic.len,
            dt,
            rigid::DEACTIVATION_TIME.get(),
            off,
            read_sleep,
            sleep,
        )
    }
}
extern "C" fn link(ctx: Raw, joint: bool, i: i32) -> IslandLink {
    unsafe {
        let w = ctx.cast::<Discrete>();
        let [a, b] = if joint {
            let j = *(*w).joints.data.add(i as usize);
            if !(*j).enabled {
                return IslandLink {
                    left: -1,
                    right: -1,
                    flags: 0,
                };
            }
            [(*j).a.cast::<State>(), (*j).b.cast::<State>()]
        } else {
            let m = *(*w).predicted.data.add(i as usize);
            (*m).bodies.map(|b| b.cast::<State>())
        };
        if a.is_null() || b.is_null() {
            return IslandLink {
                left: -1,
                right: -1,
                flags: 0,
            };
        }
        IslandLink {
            left: (*a).island,
            right: (*b).island,
            flags: (*a).flags | (*b).flags,
        }
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld26calculateSimulationIslandsEv")]
unsafe extern "C" fn islands(w: W) {
    unsafe {
        (*w).scene.check_passive();
        let p = (*w).groups;
        let ctx = p.cast();
        method::<extern "C" fn(Raw, W, Raw)>(ctx, 2)(ctx, w, (*w).scene.dispatcher);
        let n = (*p).tree.len;
        if n > 0 {
            lich_bt_island_links(
                w.cast(),
                (*p).tree.data,
                n as usize,
                (*w).predicted.len,
                (*w).joints.len,
                link,
            )
        }
        method::<extern "C" fn(Raw, W)>(ctx, 3)(ctx, w);
        (*w).scene.passive = 0;
    }
}
extern "C" fn tags(j: Raw) -> Tags {
    unsafe {
        let j = j.cast::<Joint>();
        Tags {
            a: (*(*j).a).co.island,
            b: (*(*j).b).co.island,
        }
    }
}
unsafe fn solve_start(w: W) {
    unsafe {
        let d = (*w).scene.dispatcher;
        let s = (*w).solver;
        let count = method::<extern "C" fn(Raw) -> i32>(d, 9)(d);
        method::<extern "C" fn(Raw, i32, i32)>(s, 2)(s, (*w).scene.objects.len, count)
    }
}
unsafe fn solve_finish(w: W, q: *mut Info) {
    unsafe {
        let s = (*w).solver;
        method::<extern "C" fn(Raw, *mut Info, Raw)>(s, 4)(s, q, (*w).scene.debug)
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld16solveConstraintsER19btContactSolverInfo")]
unsafe extern "C" fn solve(w: W, q: *mut Info) {
    unsafe {
        let cb = (*w).callback;
        (*cb).info = q;
        (*cb).debug = drawer(w);
        lich_bt_queue_reset(
            &mut *(*cb).queue,
            (*w).joints.data.cast(),
            (*w).joints.len,
            tags,
        );
        solve_start(w);
        groups::build_and_process((*w).groups, (*w).scene.dispatcher, w.cast(), cb.cast());
        lich_bt_queue_finish(&mut *(*cb).queue, cb.cast(), submit);
        solve_finish(w, q)
    }
}
// Keep callbacks at the exact engine boundaries. They can change the world
// list, replace the solver, or change gravity even in the first substep.
extern "C" fn configure(ctx: Raw, local: f32, fixed: f32) {
    unsafe {
        let w = ctx.cast::<Discrete>();
        (*w).local = local;
        (*w).fixed = fixed
    }
}
extern "C" fn timed<const SLOT: usize>(ctx: Raw, dt: f32) {
    unsafe { method::<extern "C" fn(Raw, f32)>(ctx, SLOT)(ctx, dt) }
}
extern "C" fn untimed<const SLOT: usize>(ctx: Raw, _dt: f32) {
    unsafe { method::<extern "C" fn(Raw)>(ctx, SLOT)(ctx) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld14stepSimulationEfif")]
unsafe extern "C" fn step(w: W, dt: f32, maximum: i32, fixed: f32) -> i32 {
    let _fp = Floating::canonical();
    static HOOKS: WorldHooks = WorldHooks {
        configure,
        save_kinematics: begin_step,
        apply_gravity: untimed::<45>,
        substep: timed::<40>,
        synchronize: untimed::<21>,
        clear: untimed::<31>,
    };
    unsafe {
        let result = lich_bt_step(
            w.cast(),
            &HOOKS,
            (*w).local,
            dt,
            maximum,
            fixed,
            (*w).latency,
        );
        (*w).scene.passive = 0;
        result
    }
}
extern "C" fn tick_before(ctx: Raw, dt: f32) {
    unsafe {
        let w = ctx.cast::<Discrete>();
        if let Some(f) = (*w).before {
            f(w, dt)
        }
    }
}
extern "C" fn tick_after(ctx: Raw, dt: f32) {
    unsafe {
        let w = ctx.cast::<Discrete>();
        if let Some(f) = (*w).after {
            f(w, dt)
        }
    }
}
extern "C" fn dispatch(ctx: Raw, dt: f32) {
    unsafe {
        let w = ctx.cast::<Discrete>();
        let debug = drawer(w);
        (*w).scene.info.time = dt;
        (*w).scene.info.step = 0;
        (*w).scene.info.debug = debug;
    }
}
extern "C" fn constraints(ctx: Raw, dt: f32) {
    unsafe {
        let w = ctx.cast::<Discrete>();
        (*w).info.dt = dt;
        method::<extern "C" fn(W, *mut Info)>(ctx, 43)(w, &raw mut (*w).info)
    }
}
extern "C" fn actions(ctx: Raw, dt: f32) {
    update_actions(ctx.cast(), dt)
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld28internalSingleStepSimulationEf")]
extern "C" fn substep(w: W, dt: f32) {
    static HOOKS: SubstepHooks = SubstepHooks {
        before_tick: tick_before,
        predict_motion: timed::<36>,
        set_dispatch: dispatch,
        predict_contacts: timed::<41>,
        detect: untimed::<12>,
        islands: untimed::<38>,
        solve: constraints,
        integrate: timed::<37>,
        actions,
        update_sleep: timed::<39>,
        after_tick: tick_after,
    };
    lich_bt_substep(w.cast(), &HOOKS, dt)
}

#[path = "world_motion.rs"]
mod motion;
use motion::{integrate, predict_contacts};
#[path = "world_debug.rs"]
mod debug;
use debug::{draw, draw_joint};

#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld20serializeRigidBodiesEP12btSerializer")]
unsafe extern "C" fn save_bodies(w: W, s: Raw) {
    unsafe {
        for i in 0..(*w).scene.objects.len as usize {
            let b = *(*w).scene.objects.data.add(i);
            if (*b).kind & 2 != 0 {
                bodies::serialize_single(b.cast(), s, b"RBDY")
            }
        }
        for i in 0..(*w).joints.len as usize {
            let j = *(*w).joints.data.add(i);
            let n = method::<extern "C" fn(C) -> i32>(j.cast(), 9)(j);
            let (chunk, data) = bt_abi::allocate(s, n as usize, 1);
            let name = method::<extern "C" fn(C, Raw, Raw) -> *const std::ffi::c_char>(
                j.cast(),
                10,
            )(j, data, s);
            bt_abi::finish(s, chunk, name, b"CONS", j.cast())
        }
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld26serializeDynamicsWorldInfoEP12btSerializer")]
unsafe extern "C" fn save_world(w: W, s: Raw) {
    unsafe {
        let (chunk, data) = bt_abi::allocate(s, 104, 1);
        let q = &(*w).info;
        let values = [
            q.tau,
            q.damping,
            q.friction,
            q.dt,
            q.restitution,
            q.max_error,
            q.sor,
            q.erp,
            q.erp2,
            q.cfm,
            q.split_threshold,
            q.turn,
            q.slop,
            q.warm,
            0.,
            q.gyro,
            q.rolling,
        ];
        let flags = [q.iterations, q.mode, q.resting, q.minimum, q.split];
        bt_abi::store(data, 0, values);
        bt_abi::store(data, 68, flags);
        bt_abi::store(data, 88, (*w).gravity);
        bt_abi::finish(
            s,
            chunk,
            c"btDynamicsWorldFloatData".as_ptr(),
            b"DWLD",
            data,
        )
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld9serializeEP12btSerializer")]
unsafe extern "C" fn serialize(w: W, s: Raw) {
    unsafe {
        method::<extern "C" fn(Raw)>(s, 8)(s);
        save_world(w, s);
        collision::save_objects(w.cast(), s);
        save_bodies(w, s);
        collision::save_manifolds(w.cast(), s);
        method::<extern "C" fn(Raw)>(s, 9)(s)
    }
}

#[path = "discrete_mt.rs"]
pub(in crate::physics) mod mt;
