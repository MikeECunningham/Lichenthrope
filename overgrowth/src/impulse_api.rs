// Altered Rust port of Bullet 2.89 btSequentialImpulseConstraintSolver.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Each solver owns its scratch pools. Kinematic bodies may participate
//! in several islands and are indexed locally. Only dynamic bodies receive
//! a companion ID and updated velocity.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers, Raw},
    bullet_array::{Array, method},
    bullet_memory::release,
    dynamics::bodies::{INITIAL, Rigid, State},
    joints::api::Joint,
    manifold::api::Manifold,
};
use super::*;
use setup::Point;
use std::ptr::{addr_of, null_mut};
type S = *mut Solver;
type B = *mut Body;
type R = *mut Row;
type Obj = *mut State;
type Bodies = *mut Obj;
type Contacts = *mut *mut Manifold;
type Joints = *mut *mut Joint;
type Q = *const Info;
#[repr(C)]
pub(in super::super) struct Info {
    pub tau: f32,
    pub damping: f32,
    pub friction: f32,
    pub dt: f32,
    pub restitution: f32,
    pub iterations: i32,
    pub max_error: f32,
    pub sor: f32,
    pub erp: f32,
    pub erp2: f32,
    pub deformable_erp: f32,
    pub cfm: f32,
    pub friction_erp: f32,
    pub friction_cfm: f32,
    pub split: i32,
    pub split_threshold: f32,
    pub turn: f32,
    pub slop: f32,
    pub warm: f32,
    pub articulated: f32,
    pub mode: i32,
    pub resting: i32,
    pub minimum: i32,
    pub gyro: f32,
    pub rolling: f32,
    pub threshold: f32,
    pub speed_threshold: f32,
    pub world_space: bool,
    pub frame: bool,
    pub report: i32,
}
impl Default for Info {
    fn default() -> Self {
        Self {
            tau: 0.6,
            damping: 1.,
            friction: 0.3,
            dt: 1. / 60.,
            restitution: 0.,
            iterations: 10,
            max_error: 20.,
            sor: 1.,
            erp: 0.2,
            erp2: 0.2,
            deformable_erp: 0.,
            cfm: 0.,
            friction_erp: 0.2,
            friction_cfm: 0.,
            split: 1,
            split_threshold: -0.04,
            turn: 0.1,
            slop: 0.,
            warm: 0.85,
            articulated: 0.85,
            mode: 4 | 256,
            resting: 2,
            minimum: 128,
            gyro: 100.,
            rolling: 1e30,
            threshold: 0.,
            speed_threshold: 0.2,
            world_space: false,
            frame: false,
            report: 0,
        }
    }
}
impl Info {
    fn settings(&self) -> Settings {
        Settings {
            dt: self.dt,
            relaxation: self.sor,
            cfm: self.cfm,
            erp: self.erp2,
            slop: self.slop,
            warm_factor: self.warm,
            split_threshold: self.split_threshold,
            speed_threshold: self.speed_threshold,
            warm: self.mode & 4,
            split: self.split,
        }
    }
}
#[repr(C)]
struct Stats {
    island: i32,
    bodies: i32,
    contacts: i32,
    calls: i32,
    used: i32,
    residual: f64,
}
#[repr(C)]
pub(in super::super) struct Solver {
    table: *const (),
    bodies: Array<Body>,
    contacts: Array<Row>,
    joints: Array<Row>,
    friction: Array<Row>,
    rolling: Array<Row>,
    contact_order: Array<i32>,
    joint_order: Array<i32>,
    friction_order: Array<i32>,
    sizes: Array<joints::Size>,
    maximum: AtomicI32,
    fixed: i32,
    kinematic: Array<i32>,
    generic: CustomRow,
    lower: CustomRow,
    split: CustomRow,
    mode: i32,
    residual: f32,
    seed: c_ulong,
    stats: Stats,
}
const _: () = assert!(
    size_of::<Solver>() == 408
        && size_of::<Info>() == 116
        && std::mem::offset_of!(Solver, seed) == 368
);
mod base {
    use super::*;
    bt_class!("18btConstraintSolver";7,[];0=>noop,1=>noop,2=>prepare,4=>done);
    extern "C" fn noop(_: Raw) {}
    extern "C" fn prepare(_: Raw, _: i32, _: i32) {}
    extern "C" fn done(_: Raw, _: Q, _: Raw) {}
}
bt_class!("35btSequentialImpulseConstraintSolver","18btConstraintSolver";15,base::SLOTS;
 0=>destroy,1=>dispose,3=>solve,5=>reset,6=>kind,7=>convert_contacts,8=>convert_joints,9=>convert_bodies,
 10=>split_iterations,11=>finish,12=>iteration,13=>prepare,14=>iterations);
#[unsafe(export_name = "gNumSplitImpulseRecoveries")]
static RECOVERIES: AtomicI32 = AtomicI32::new(0);
// Only the isolated solver regression links this constructor. The
// reference object owns its own vtable, pools and destructor.
#[cfg(lich_solver_control)]
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolverC1Ev")]
pub(in super::super) unsafe extern "C" fn init(p: S) {
    unsafe extern "C" {
        fn lich_differential_solver(storage: *mut u8);
    }
    unsafe { lich_differential_solver(p.cast()) }
}
#[cfg(not(lich_solver_control))]
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolverC1Ev")]
pub(in super::super) unsafe extern "C" fn init(p: S) {
    unsafe {
        p.write(Solver {
            table: VIRTUALS,
            bodies: Array::default(),
            contacts: Array::default(),
            joints: Array::default(),
            friction: Array::default(),
            rolling: Array::default(),
            contact_order: Array::default(),
            joint_order: Array::default(),
            friction_order: Array::default(),
            sizes: Array::default(),
            maximum: AtomicI32::new(0),
            fixed: -1,
            kinematic: Array::default(),
            generic,
            lower,
            split,
            mode: 0,
            residual: 0.,
            seed: 0,
            stats: Stats {
                island: -2,
                bodies: 0,
                contacts: 0,
                calls: 0,
                used: -1,
                residual: -1.,
            },
        })
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolverC2Ev")]
unsafe extern "C" fn init_base(p: S) {
    unsafe { init(p) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolverD0Ev")]
unsafe extern "C" fn dispose(p: S) {
    unsafe {
        destroy(p);
        release(p.cast())
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolverD1Ev")]
pub(in super::super) unsafe extern "C" fn destroy(p: S) {
    unsafe {
        (*p).table = VIRTUALS;
        (*p).kinematic.clear();
        (*p).sizes.clear();
        (*p).friction_order.clear();
        (*p).joint_order.clear();
        (*p).contact_order.clear();
        (*p).rolling.clear();
        (*p).friction.clear();
        (*p).joints.clear();
        (*p).contacts.clear();
        (*p).bodies.clear();
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolverD2Ev")]
unsafe extern "C" fn destroy_base(p: S) {
    unsafe { destroy(p) }
}
extern "C" fn kind(_: S) -> i32 {
    1
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver5resetEv")]
unsafe extern "C" fn reset(p: S) {
    unsafe { (*p).seed = 0 }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver7btRand2Ev")]
unsafe extern "C" fn random_long(p: S) -> c_ulong {
    unsafe { lich_impulse_random(&mut (*p).seed, 0) as c_ulong }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver10btRandInt2Ei")]
unsafe extern "C" fn random_int(p: S, n: i32) -> i32 {
    unsafe { lich_impulse_random(&mut (*p).seed, n as u32) as i32 }
}
unsafe extern "C" fn generic(a: B, b: B, r: R) -> f32 {
    unsafe { lich_impulse_row(a, b, r, 0, &RECOVERIES) }
}
unsafe extern "C" fn lower(a: B, b: B, r: R) -> f32 {
    unsafe { lich_impulse_row(a, b, r, 1, &RECOVERIES) }
}
unsafe extern "C" fn split(a: B, b: B, r: R) -> f32 {
    unsafe { lich_impulse_row(a, b, r, 2, &RECOVERIES) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver20setupSolverFunctionsEb")]
unsafe extern "C" fn functions(p: S, _simd: bool) {
    unsafe {
        (*p).generic = generic;
        (*p).lower = lower;
        (*p).split = split;
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver35getScalarConstraintRowSolverGenericEv")]
extern "C" fn generic_fn(_: S) -> CustomRow {
    generic
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver38getScalarConstraintRowSolverLowerLimitEv")]
extern "C" fn lower_fn(_: S) -> CustomRow {
    lower
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver33resolveSingleConstraintRowGenericER12btSolverBodyS1_RK18btSolverConstraint")]
unsafe extern "C" fn run_generic(p: S, a: B, b: B, r: R) -> f32 {
    unsafe { ((*p).generic)(a, b, r) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver37resolveSingleConstraintRowGenericSIMDER12btSolverBodyS1_RK18btSolverConstraint")]
unsafe extern "C" fn run_generic_simd(p: S, a: B, b: B, r: R) -> f32 {
    unsafe { run_generic(p, a, b, r) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver36resolveSingleConstraintRowLowerLimitER12btSolverBodyS1_RK18btSolverConstraint")]
unsafe extern "C" fn run_lower(p: S, a: B, b: B, r: R) -> f32 {
    unsafe { ((*p).lower)(a, b, r) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver40resolveSingleConstraintRowLowerLimitSIMDER12btSolverBodyS1_RK18btSolverConstraint")]
unsafe extern "C" fn run_lower_simd(p: S, a: B, b: B, r: R) -> f32 {
    unsafe { run_lower(p, a, b, r) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver16restitutionCurveEfff")]
extern "C" fn restitution(_: S, v: f32, k: f32, t: f32) -> f32 {
    lich_impulse_restitution(v, k, t)
}

unsafe fn rigid(b: Obj) -> *mut Rigid {
    if !b.is_null() && unsafe { (*b).kind & 2 != 0 } {
        b.cast()
    } else {
        null_mut()
    }
}
unsafe fn endpoint<'a>(body: B, r: *mut Rigid) -> Endpoint<'a> {
    unsafe {
        if r.is_null() {
            Endpoint {
                body,
                tensor: None,
                factor: None,
                linear: None,
                angular: None,
                inv_mass: 0.,
            }
        } else {
            Endpoint {
                body,
                tensor: Some(&*addr_of!((*r).tensor).cast::<Tensor>()),
                factor: Some(&(*r).ang_factor.xyz),
                linear: Some(&(*r).linear.xyz),
                angular: Some(&(*r).angular.xyz),
                inv_mass: (*r).inv_mass,
            }
        }
    }
}
unsafe fn ends<'a>(p: S, a: i32, b: i32) -> [Endpoint<'a>; 2] {
    unsafe {
        [a, b].map(|i| {
            let s = (*p).bodies.data.add(i as usize);
            endpoint(s, (*s).original.cast())
        })
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver14initSolverBodyEP12btSolverBodyP17btCollisionObjectf")]
unsafe extern "C" fn init_body(_: S, out: B, b: Obj, dt: f32) {
    unsafe {
        let r = rigid(b);
        let ep = endpoint(out, r);
        let pose = if r.is_null() {
            lich_impulse_init(&ep, null_mut(), None, None, None, dt);
            INITIAL
        } else {
            lich_impulse_init(
                &ep,
                r.cast(),
                Some(&(*r).factor.xyz),
                Some(&(*r).force.xyz),
                Some(&(*r).torque.xyz),
                dt,
            );
            (*r).co.world
        };
        (*out).transform.write(pose);
    }
}
unsafe fn expand<T>(a: *mut Array<T>, n: i32) -> *mut T {
    unsafe {
        let begin = (*a).len;
        let end = begin + n;
        if end > (*a).cap {
            let mut cap = (*a).cap.max(1);
            while cap < end {
                cap = cap.checked_mul(2).expect("solver pool capacity")
            }
            (*a).reserve(cap)
        }
        (*a).len = end;
        (*a).data.add(begin as usize)
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver19getOrInitSolverBodyER17btCollisionObjectf")]
unsafe extern "C" fn body_id(p: S, b: Obj, dt: f32) -> i32 {
    unsafe {
        let id = (*b).index;
        let table = &raw mut (*p).kinematic;
        let slot = lich_impulse_body_slot(
            rigid(b).cast(),
            (*b).flags,
            (*b).companion,
            id,
            (*p).fixed,
            (*table).data,
            (*table).len,
            (*p).bodies.data,
            (*p).bodies.len,
        );
        if slot.action == EXISTING {
            return slot.index;
        }
        let out = expand(&raw mut (*p).bodies, 1);
        init_body(
            p,
            out,
            if slot.action == FIXED { null_mut() } else { b },
            dt,
        );
        match slot.action {
            DYNAMIC => (*b).companion = slot.index,
            FIXED => (*p).fixed = slot.index,
            KINEMATIC => {
                if id >= (*table).len {
                    let first = (*table).len;
                    let a = (*table).resize_raw(id + 1);
                    a.add(first as usize)
                        .write_bytes(0xff, (id + 1 - first) as usize);
                }
                *(*table).data.add(id as usize) = slot.index;
            }
            _ => (),
        }
        slot.index
    }
}
unsafe fn gyro(s: B, b: Obj, q: Q) {
    unsafe {
        let r = rigid(b);
        if !r.is_null() && (*r).inv_mass != 0. {
            dynamics::lich_solver_gyro(
                &mut (*s).external.angular.0,
                (*r).options,
                &(*r).co.world.basis,
                &(*r).inv_local.xyz,
                &(*r).tensor,
                &(*r).angular.xyz,
                (*q).gyro,
                (*q).dt,
            );
        }
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver13convertBodiesEPP17btCollisionObjectiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_bodies(p: S, b: Bodies, n: i32, q: Q) {
    unsafe {
        for i in 0..n as usize {
            let o = *b.add(i);
            if (*o).flags & 3 == 0 {
                (*o).companion = -1
            }
        }
        (*p).kinematic.len = 0;
        (*p).bodies.reserve(n + 1);
        (*p).bodies.len = 0;
        for i in 0..n as usize {
            let o = *b.add(i);
            let id = body_id(p, o, (*q).dt);
            gyro((*p).bodies.data.add(id as usize), o, q)
        }
    }
}

unsafe fn surface<'a>(b: Obj, mask: i32) -> Surface<'a> {
    unsafe {
        if b.is_null() || (*b).friction_mode & mask == 0 {
            return Surface {
                basis: None,
                factors: None,
            };
        }
        Surface {
            basis: Some(&*addr_of!((*b).world.basis).cast::<Tensor>()),
            factors: Some(&(*b).anisotropic.xyz),
        }
    }
}
unsafe fn view<'a>(
    p: S,
    objects: [Obj; 2],
    origin: [&'a V; 2],
    ids: [i32; 2],
    q: Q,
) -> setup::Setup<'a> {
    unsafe {
        setup::Setup {
            ends: ends(p, ids[0], ids[1]),
            slide: objects.map(|b| surface(b, 1)),
            roll: objects.map(|b| surface(b, 2)),
            origin,
            settings: (*q).settings(),
            ids,
            mode: (*q).mode,
            friction_erp: (*q).friction_erp,
        }
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver24applyAnisotropicFrictionEP17btCollisionObjectR9btVector3i")]
unsafe extern "C" fn anisotropy(b: Obj, v: *mut Vector, mode: i32) {
    unsafe {
        let s = surface(b, mode);
        if let (Some(basis), Some(factors)) = (s.basis, s.factors) {
            lich_impulse_anisotropy(&mut (*v).0, basis, factors);
            (*v).1.write(0.);
        }
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver22setupContactConstraintER18btSolverConstraintiiR15btManifoldPointRK19btContactSolverInfoRfRK9btVector3SA_")]
unsafe extern "C" fn contact(
    p: S,
    r: R,
    a: i32,
    b: i32,
    cp: *const Point,
    q: Q,
    relax: &mut f32,
    x: &V,
    y: &V,
) {
    unsafe {
        let settings = (*q).settings();
        *relax = settings.relaxation;
        let c = Contact {
            distance: (*cp).distance,
            friction: (*cp).friction,
            restitution: (*cp).restitution,
            previous: (*cp).previous,
            cfm: (*cp).cfm,
            erp: (*cp).erp,
            flags: (*cp).flags,
        };
        lich_impulse_contact(r, &ends(p, a, b), &(*cp).normal.0, x, y, &c, &settings);
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver23setupFrictionConstraintER18btSolverConstraintRK9btVector3iiR15btManifoldPointS4_S4_P17btCollisionObjectS8_fRK19btContactSolverInfoff")]
unsafe extern "C" fn slide(
    p: S,
    r: R,
    axis: &V,
    a: i32,
    b: i32,
    cp: *const Point,
    x: &V,
    y: &V,
    _o: Obj,
    _t: Obj,
    relaxation: f32,
    q: Q,
    velocity: f32,
    cfm: f32,
) {
    unsafe {
        (*r).ids = [a, b];
        (*r).source = null_mut();
        let anchor = (*cp).flags & 16 != 0;
        lich_impulse_friction(
            r,
            &ends(p, a, b),
            axis,
            x,
            y,
            relaxation,
            velocity,
            cfm,
            (*cp).friction,
            anchor.then(|| &(*cp).world_a.0),
            anchor.then(|| &(*cp).world_b.0),
            (*q).friction_erp,
            (*q).dt,
            0,
        );
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver21addFrictionConstraintERK9btVector3iiiR15btManifoldPointS2_S2_P17btCollisionObjectS6_fRK19btContactSolverInfoff")]
unsafe extern "C" fn push_slide(
    p: S,
    axis: &V,
    a: i32,
    b: i32,
    index: i32,
    cp: *const Point,
    x: &V,
    y: &V,
    o: Obj,
    t: Obj,
    relaxation: f32,
    q: Q,
    velocity: f32,
    cfm: f32,
) -> R {
    unsafe {
        let r = expand(&raw mut (*p).friction, 1);
        (*r).friction_index = index;
        slide(
            p, r, axis, a, b, cp, x, y, o, t, relaxation, q, velocity, cfm,
        );
        r
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver32setupTorsionalFrictionConstraintER18btSolverConstraintRK9btVector3iiR15btManifoldPointfS4_S4_P17btCollisionObjectS8_fff")]
unsafe extern "C" fn twist(
    p: S,
    r: R,
    axis: &V,
    a: i32,
    b: i32,
    _cp: *const Point,
    k: f32,
    x: &V,
    y: &V,
    _o: Obj,
    _t: Obj,
    relaxation: f32,
    velocity: f32,
    cfm: f32,
) {
    unsafe {
        (*r).ids = [a, b];
        (*r).source = null_mut();
        lich_impulse_friction(
            r,
            &ends(p, a, b),
            axis,
            x,
            y,
            relaxation,
            velocity,
            cfm,
            k,
            None,
            None,
            0.,
            0.,
            1,
        );
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver30addTorsionalFrictionConstraintERK9btVector3iiiR15btManifoldPointfS2_S2_P17btCollisionObjectS6_fff")]
unsafe extern "C" fn push_twist(
    p: S,
    axis: &V,
    a: i32,
    b: i32,
    index: i32,
    cp: *const Point,
    k: f32,
    x: &V,
    y: &V,
    o: Obj,
    t: Obj,
    relaxation: f32,
    velocity: f32,
    cfm: f32,
) -> R {
    unsafe {
        let r = expand(&raw mut (*p).rolling, 1);
        (*r).friction_index = index;
        twist(
            p, r, axis, a, b, cp, k, x, y, o, t, relaxation, velocity, cfm,
        );
        r
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver28setFrictionConstraintImpulseER18btSolverConstraintiiR15btManifoldPointRK19btContactSolverInfo")]
unsafe extern "C" fn zero_slide(p: S, r: R, _a: i32, _b: i32, _cp: *mut Point, q: Q) {
    unsafe {
        let first = (*p).friction.data.add((*r).friction_index as usize);
        (*first).kernel.applied = 0.;
        if (*q).mode & 16 != 0 {
            (*first.add(1)).kernel.applied = 0.
        }
    }
}
extern "C" fn append(p: Raw, which: i32, n: i32, first: &mut i32) -> R {
    unsafe {
        let p = p.cast::<Solver>();
        let rows = match which {
            0 => &raw mut (*p).contacts,
            1 => &raw mut (*p).friction,
            _ => &raw mut (*p).rolling,
        };
        *first = (*rows).len;
        expand(rows, n)
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver14convertContactEP20btPersistentManifoldRK19btContactSolverInfo")]
unsafe extern "C" fn convert_contact(p: S, m: *mut Manifold, q: Q) {
    unsafe {
        let objects = (*m).bodies.map(|b| b.cast::<State>());
        let ids = objects.map(|b| body_id(p, b, (*q).dt));
        let setup = view(p, objects, objects.map(|b| &(*b).world.origin.xyz), ids, q);
        setup::lich_solver_manifold(
            &setup,
            addr_of!((*m).points).cast_mut().cast(),
            (*m).count,
            (*m).processing,
            p.cast(),
            append,
        );
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver15convertContactsEPP20btPersistentManifoldiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_contacts(p: S, m: Contacts, n: i32, q: Q) {
    unsafe {
        for i in 0..n as usize {
            convert_contact(p, *m.add(i), q)
        }
    }
}

extern "C" fn enabled(j: Raw) -> bool {
    unsafe { (*j.cast::<Joint>()).enabled }
}
extern "C" fn build(j: Raw) {
    unsafe {
        method::<extern "C" fn(Raw)>(j, 2)(j);
        (*j.cast::<Joint>()).applied = 0.
    }
}
extern "C" fn feedback(j: Raw) -> *mut [Velocity; 2] {
    unsafe { (*j.cast::<Joint>()).report.cast() }
}
extern "C" fn measure(j: Raw, out: *mut joints::Size) {
    unsafe { method::<extern "C" fn(Raw, *mut joints::Size)>(j, 4)(j, out) }
}
extern "C" fn fill(j: Raw, info: &mut joints::RowInfo) {
    unsafe { method::<extern "C" fn(Raw, &mut joints::RowInfo)>(j, 5)(j, info) }
}
extern "C" fn breaking(j: Raw) -> f32 {
    unsafe { (*j.cast::<Joint>()).breaking }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver12convertJointEP18btSolverConstraintP17btTypedConstraintRKNS2_17btConstraintInfo1EiiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_joint(
    p: S,
    r: R,
    j: *mut Joint,
    size: *const joints::Size,
    a: i32,
    b: i32,
    q: Q,
) {
    unsafe {
        let data = (*p).bodies.data;
        let ep = [
            endpoint(data.add(a as usize), (*j).a),
            endpoint(data.add(b as usize), (*j).b),
        ];
        joints::lich_solver_joint_rows(
            r,
            (*size).rows,
            a,
            b,
            (*j).iterations,
            (*q).iterations,
            &(*p).maximum,
            (*q).dt,
            (*q).erp,
            (*q).cfm,
            (*q).damping,
            j.cast(),
            fill,
            &ep,
            breaking,
        );
    }
}
struct JointPass {
    p: S,
    j: Joints,
    q: Q,
    resolve: unsafe fn(S, Obj, f32) -> i32,
}
extern "C" fn reserve(ctx: Raw, n: i32) {
    unsafe {
        let p = (*ctx.cast::<JointPass>()).p;
        (*p).joints.resize_raw(n);
    }
}
extern "C" fn resolve_joint(ctx: Raw, j: Raw, second: bool) -> i32 {
    unsafe {
        let pass = &*ctx.cast::<JointPass>();
        let j = j.cast::<Joint>();
        let o = if second { (*j).b } else { (*j).a };
        (pass.resolve)(pass.p, o.cast(), (*pass.q).dt)
    }
}
extern "C" fn emit(ctx: Raw, i: i32, r: i32, a: i32, b: i32) {
    unsafe {
        let pass = &*ctx.cast::<JointPass>();
        let p = pass.p;
        convert_joint(
            p,
            (*p).joints.data.add(r as usize),
            *pass.j.add(i as usize),
            (*p).sizes.data.add(i as usize),
            a,
            b,
            pass.q,
        )
    }
}
extern "C" fn schedule(
    first: i32,
    end: i32,
    grain: i32,
    job: *const c_void,
    work: unsafe extern "C" fn(*const c_void, i32, i32),
) {
    unsafe { solver_for(first, end, grain, job, work) }
}
unsafe fn serial_id(p: S, b: Obj, dt: f32) -> i32 {
    unsafe { body_id(p, b, dt) }
}
unsafe fn joint_pass(
    p: S,
    j: Joints,
    n: i32,
    q: Q,
    resolve: unsafe fn(S, Obj, f32) -> i32,
    parallel: bool,
) {
    unsafe {
        let mut pass = JointPass { p, j, q, resolve };
        let api = joints::Access {
            enabled,
            build,
            feedback,
            measure,
        };
        let set = joints::Joints {
            objects: j.cast(),
            sizes: (*p).sizes.resize_raw(n),
            api: &api,
        };
        let convert = joints::Convert {
            ctx: (&raw mut pass).cast(),
            reserve,
            body: resolve_joint,
            emit,
        };
        joints::lich_solver_joints(&set, n, &convert, parallel.then_some(schedule));
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver13convertJointsEPP17btTypedConstraintiRK19btContactSolverInfo")]
unsafe extern "C" fn convert_joints(p: S, j: Joints, n: i32, q: Q) {
    unsafe { joint_pass(p, j, n, q, serial_id, false) }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver17writeBackContactsEiiRK19btContactSolverInfo")]
unsafe extern "C" fn write_contacts(p: S, a: i32, b: i32, q: Q) {
    unsafe { lich_impulse_cache((*p).contacts.data, (*p).friction.data, a, b, (*q).mode & 16) }
}
extern "C" fn read_joint(j: Raw) -> joints::Feedback {
    unsafe {
        let joint = j.cast::<Joint>();
        let a = (*joint).a;
        let b = (*joint).b;
        joints::Feedback {
            storage: feedback(j),
            factors: [
                &raw const (*a).factor.xyz,
                &raw const (*a).ang_factor.xyz,
                &raw const (*b).factor.xyz,
                &raw const (*b).ang_factor.xyz,
            ],
            threshold: (*joint).breaking,
        }
    }
}
extern "C" fn set_joint(j: Raw, v: f32, broken: bool) {
    unsafe {
        let j = j.cast::<Joint>();
        (*j).applied = v;
        if broken {
            (*j).enabled = false
        }
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver15writeBackJointsEiiRK19btContactSolverInfo")]
unsafe extern "C" fn write_joints(p: S, a: i32, b: i32, q: Q) {
    unsafe {
        joints::lich_solver_write_joints((*p).joints.data, a, b, (*q).dt, read_joint, set_joint)
    }
}
extern "C" fn flags(b: Raw) -> i32 {
    unsafe { (*b.cast::<State>()).flags }
}
extern "C" fn set_body(b: Raw, v: &[Vector; 2], pose: *const dynamics::Transform) {
    unsafe {
        let r = b.cast::<Rigid>();
        (*r).linear = dynamics::Vector::new(v[0].0);
        (*r).angular = dynamics::Vector::new(v[1].0);
        (*r).meta.revision = (*r)
            .meta
            .revision
            .wrapping_add(2 + (!pose.is_null()) as i32);
        if !pose.is_null() {
            (*r).co.world = *pose
        }
        (*r).co.companion = -1;
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver15writeBackBodiesEiiRK19btContactSolverInfo")]
unsafe extern "C" fn write_bodies(p: S, a: i32, b: i32, q: Q) {
    unsafe {
        joints::lich_solver_write_bodies(
            (*p).bodies.data,
            a,
            b,
            (*q).split,
            (*q).turn,
            (*q).dt,
            flags,
            set_body,
        )
    }
}
struct Commit {
    p: S,
    q: Q,
}
extern "C" fn write(ctx: Raw, kind: i32, a: i32, b: i32) {
    unsafe {
        let c = &*ctx.cast::<Commit>();
        match kind {
            CONTACTS => write_contacts(c.p, a, b, c.q),
            JOINTS => write_joints(c.p, a, b, c.q),
            _ => write_bodies(c.p, a, b, c.q),
        }
    }
}
unsafe fn commit(p: S, q: Q, mt: bool) {
    unsafe {
        let mut c = Commit { p, q };
        parallel::lich_solver_commit(
            (&raw mut c).cast(),
            write,
            mt.then_some(schedule),
            (*p).contacts.len,
            (*p).joints.len,
            (*p).bodies.len,
            (*q).mode & 4 != 0,
        );
        (*p).contacts.len = 0;
        (*p).joints.len = 0;
        (*p).friction.len = 0;
        (*p).rolling.len = 0;
        (*p).bodies.len = 0;
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver29solveGroupCacheFriendlyFinishEPP17btCollisionObjectiRK19btContactSolverInfo")]
unsafe extern "C" fn finish(p: S, _b: Bodies, _n: i32, q: Q) -> f32 {
    unsafe { commit(p, q, false) };
    0.
}

unsafe fn pools(p: S) -> Pools {
    unsafe {
        Pools {
            bodies: (*p).bodies.data,
            joints: (*p).joints.data,
            contacts: (*p).contacts.data,
            friction: (*p).friction.data,
            rolling: (*p).rolling.data,
            rolling_count: (*p).rolling.len,
            generic: (!std::ptr::fn_addr_eq((*p).generic, generic as CustomRow))
                .then_some((*p).generic),
            lower: (!std::ptr::fn_addr_eq((*p).lower, lower as CustomRow)).then_some((*p).lower),
            recoveries: &RECOVERIES,
        }
    }
}
unsafe fn orders(p: S, prepare: bool) -> [RowOrder; 3] {
    unsafe {
        [
            RowOrder {
                indices: (*p).joint_order.data,
                count: (*p).joints.len,
            },
            RowOrder {
                indices: (*p).contact_order.data,
                count: if prepare {
                    (*p).contact_order.len
                } else {
                    (*p).contacts.len
                },
            },
            RowOrder {
                indices: (*p).friction_order.data,
                count: (*p).friction.len,
            },
        ]
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver28solveGroupCacheFriendlySetupEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn prepare(
    p: S,
    b: Bodies,
    n: i32,
    m: Contacts,
    nm: i32,
    j: Joints,
    nj: i32,
    q: Q,
    _debug: Raw,
) -> f32 {
    unsafe {
        (*p).fixed = -1;
        if (*q).mode != (*p).mode {
            functions(p, (*q).mode & 256 != 0);
            (*p).mode = (*q).mode
        }
        (*p).maximum.store(0, Ordering::Relaxed);
        method::<extern "C" fn(S, Bodies, i32, Q)>(p.cast(), 9)(p, b, n, q);
        method::<extern "C" fn(S, Joints, i32, Q)>(p.cast(), 8)(p, j, nj, q);
        method::<extern "C" fn(S, Contacts, i32, Q)>(p.cast(), 7)(p, m, nm, q);
        (*p).joint_order.resize_raw((*p).joints.len);
        (*p).contact_order
            .resize_raw((*p).contacts.len * if (*q).mode & 16 != 0 { 2 } else { 1 });
        (*p).friction_order.resize_raw((*p).friction.len);
        lich_impulse_prepare(&orders(p, true));
    }
    0.
}
struct Legacy {
    p: S,
    j: Joints,
    n: i32,
    dt: f32,
}
unsafe extern "C" fn legacy(ctx: Raw, update: *mut Pools) {
    unsafe {
        let Legacy { p, j, n, dt } = *ctx.cast::<Legacy>();
        for i in 0..n as usize {
            let joint = *j.add(i);
            if !(*joint).enabled {
                continue;
            }
            let a = body_id(p, (*joint).a.cast(), dt);
            let b = body_id(p, (*joint).b.cast(), dt);
            let bodies = (*p).bodies.data;
            method::<extern "C" fn(*mut Joint, B, B, f32)>(joint.cast(), 6)(
                joint,
                bodies.add(a as usize),
                bodies.add(b as usize),
                dt,
            )
        }
        update.write(pools(p))
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver20solveSingleIterationEiPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn iteration(
    p: S,
    i: i32,
    _b: Bodies,
    _n: i32,
    _m: Contacts,
    _nm: i32,
    j: Joints,
    nj: i32,
    q: Q,
    _debug: Raw,
) -> f32 {
    unsafe {
        let mut ctx = Legacy {
            p,
            j,
            n: nj,
            dt: (*q).dt,
        };
        lich_impulse_step(
            &mut pools(p),
            &orders(p, false),
            &raw mut (*p).seed,
            i,
            (*q).iterations,
            (*q).mode,
            (&raw mut ctx).cast(),
            (nj > 0).then_some(legacy),
        )
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver45solveGroupCacheFriendlySplitImpulseIterationsEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn split_iterations(
    p: S,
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
            lich_impulse_split_passes(
                &pools(p),
                (*p).contact_order.data,
                (*p).contacts.len,
                (*q).iterations,
                (*q).threshold,
            )
        }
    }
}
struct Pass {
    p: S,
    b: Bodies,
    n: i32,
    m: Contacts,
    nm: i32,
    j: Joints,
    nj: i32,
    q: Q,
    debug: Raw,
}
type Iterate = extern "C" fn(S, i32, Bodies, i32, Contacts, i32, Joints, i32, Q, Raw) -> f32;
type Split = extern "C" fn(S, Bodies, i32, Contacts, i32, Joints, i32, Q, Raw);
type Group = extern "C" fn(S, Bodies, i32, Contacts, i32, Joints, i32, Q, Raw) -> f32;
unsafe extern "C" fn visit(ctx: Raw, i: i32) -> f32 {
    unsafe {
        let Pass {
            p,
            b,
            n,
            m,
            nm,
            j,
            nj,
            q,
            debug,
        } = *ctx.cast::<Pass>();
        let v = method::<Iterate>(p.cast(), 12)(p, i, b, n, m, nm, j, nj, q, debug);
        (*p).residual = v;
        v
    }
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver33solveGroupCacheFriendlyIterationsEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDraw")]
unsafe extern "C" fn iterations(
    p: S,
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
        method::<Split>(p.cast(), 10)(p, b, n, m, nm, j, nj, q, debug);
        let mut pass = Pass {
            p,
            b,
            n,
            m,
            nm,
            j,
            nj,
            q,
            debug,
        };
        let used = lich_impulse_iterations(
            (&raw mut pass).cast(),
            visit,
            (*q).iterations,
            (*p).maximum.load(Ordering::Relaxed),
            (*q).threshold,
        );
        if used > 0 {
            (*p).stats = Stats {
                island: if n > 0 { (**b).companion } else { -2 },
                bodies: n,
                contacts: nm,
                calls: (*p).stats.calls.wrapping_add(1),
                used,
                residual: (*p).residual as f64,
            };
        }
    }
    0.
}
#[unsafe(export_name = "_ZN35btSequentialImpulseConstraintSolver10solveGroupEPP17btCollisionObjectiPP20btPersistentManifoldiPP17btTypedConstraintiRK19btContactSolverInfoP12btIDebugDrawP12btDispatcher")]
unsafe extern "C" fn solve(
    p: S,
    b: Bodies,
    n: i32,
    m: Contacts,
    nm: i32,
    j: Joints,
    nj: i32,
    q: Q,
    debug: Raw,
    _dispatcher: Raw,
) -> f32 {
    unsafe {
        method::<Group>(p.cast(), 13)(p, b, n, m, nm, j, nj, q, debug);
        method::<Group>(p.cast(), 14)(p, b, n, m, nm, j, nj, q, debug);
        method::<extern "C" fn(S, Bodies, i32, Q) -> f32>(p.cast(), 11)(p, b, n, q);
    }
    0.
}
#[path = "solver_mt.rs"]
pub(in super::super) mod mt;
