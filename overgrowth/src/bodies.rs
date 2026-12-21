// Altered Rust translation of Bullet 2.89 btCollisionObject.cpp and btRigidBody.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{
        self as bt_abi, Object, Pointers, Raw, allocate, field, finish, read, save_name, store,
        unique,
    },
    bullet_array::{Array, method},
    bullet_memory::release,
    bullet_world::{lich_bt_set_state, lich_bt_wake},
    world_runtime::lich_bt_debug_id,
};
use super::*;
use std::{
    ffi::c_char,
    ptr::{self, null_mut},
};
type Name = *const c_char;
const ZERO_V: Vector = Vector::new([0.; 3]);
const ONE: Vector = Vector::new([1.; 3]);
pub(in super::super) const INITIAL: Transform = Transform {
    basis: [
        Vector::new([1., 0., 0.]),
        Vector::new([0., 1., 0.]),
        Vector::new([0., 0., 1.]),
    ],
    origin: ZERO_V,
};

// The Itanium ABI puts the start of the derived tensor inside the base
// class's tail padding at byte 372. Keep the 20 byte suffix separate so
// the prefix can be borrowed by every collision object, including ghosts.
#[repr(C)]
pub(in super::super) struct State {
    pub table: *const (),
    pub world: Transform,
    pub previous: Transform,
    pub interp_lin: Vector,
    pub interp_ang: Vector,
    pub anisotropic: Vector,
    pub friction_mode: i32,
    pub threshold: f32,
    pub proxy: Raw,
    pub shape: Raw,
    pub extension: Raw,
    pub root: Raw,
    pub flags: i32,
    pub island: i32,
    pub companion: i32,
    pub index: i32,
    pub activation: i32,
    pub elapsed: f32,
    pub friction: f32,
    pub restitution: f32,
    pub rolling: f32,
    pub spinning: f32,
    pub contact_damping: f32,
    pub stiffness: f32,
    pub kind: i32,
    pub user: Raw,
    pub user2: i32,
    pub user1: i32,
    pub user3: i32,
    pub hit: f32,
    pub radius: f32,
    pub motion_limit: f32,
    pub check: i32,
    pub excluded: Array<Raw>,
}
#[repr(C)]
pub(in super::super) struct Meta {
    pub revision: i32,
    pub debug: Vector,
}
#[repr(C)]
pub(in super::super) struct Rigid {
    pub co: State,
    pub meta: Meta,
    pub tensor: Basis,
    pub linear: Vector,
    pub angular: Vector,
    pub inv_mass: f32,
    pub factor: Vector,
    pub gravity: Vector,
    pub acceleration: Vector,
    pub inv_local: Vector,
    pub force: Vector,
    pub torque: Vector,
    pub lin_drag: f32,
    pub ang_drag: f32,
    pub extra: bool,
    pub extra_factor: f32,
    pub lin_limit: f32,
    pub ang_limit: f32,
    pub extra_ang: f32,
    pub sleep_l: f32,
    pub sleep_a: f32,
    pub motion: Raw,
    pub constraints: Array<Raw>,
    pub options: i32,
    pub debug_id: i32,
    pub delta_l: Vector,
    pub delta_a: Vector,
    pub ang_factor: Vector,
    pub axes: Vector,
    pub push: Vector,
    pub turn: Vector,
    pub contact_solver: i32,
    pub friction_solver: i32,
}
#[repr(C)]
pub(in super::super) struct Info {
    mass: f32,
    motion: Raw,
    world: Transform,
    shape: Raw,
    inertia: Vector,
    lin_drag: f32,
    ang_drag: f32,
    friction: f32,
    rolling: f32,
    spinning: f32,
    restitution: f32,
    sleep_l: f32,
    sleep_a: f32,
    extra: bool,
    extra_factor: f32,
    lin_limit: f32,
    ang_limit: f32,
    extra_ang: f32,
}
impl Info {
    pub(in super::super) fn new(mass: f32, motion: Raw, shape: Raw, inertia: &Vector) -> Self {
        Self {
            mass,
            motion,
            world: INITIAL,
            shape,
            inertia: *inertia,
            lin_drag: 0.,
            ang_drag: 0.,
            friction: 0.5,
            rolling: 0.,
            spinning: 0.,
            restitution: 0.,
            sleep_l: 0.8,
            sleep_a: 1.,
            extra: false,
            extra_factor: 0.005,
            lin_limit: 0.01,
            ang_limit: 0.01,
            extra_ang: 0.01,
        }
    }
}

const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<State>() == 352 && offset_of!(State, excluded) == 320);
    assert!(offset_of!(State, shape) == 200 && offset_of!(State, activation) == 240);
    assert!(offset_of!(Rigid, tensor) == 372 && offset_of!(Rigid, constraints) == 600);
    assert!(offset_of!(Rigid, ang_factor) == 672 && size_of::<Rigid>() == 744);
    assert!(offset_of!(Info, lin_drag) == 104 && size_of::<Info>() == 160);
};
pub(in super::super) unsafe fn serialize_single(p: Object, s: Raw, code: &[u8; 4]) {
    unsafe {
        let n = method::<extern "C" fn(Object) -> i32>(p, 4)(p);
        let (chunk, data) = allocate(s, n as usize, 1);
        let name = method::<extern "C" fn(Object, Raw, Raw) -> Name>(p, 5)(p, data, s);
        finish(s, chunk, name, code, p)
    }
}
impl State {
    pub(in super::super) fn wake(&mut self, force: bool) {
        lich_bt_wake(&mut self.activation, &mut self.elapsed, self.flags, force)
    }
    pub(in super::super) fn set_activation(&mut self, next: i32) {
        lich_bt_set_state(&mut self.activation, next, false)
    }
}
pub(in super::super) unsafe fn find(items: &Array<Raw>, item: Raw) -> Option<usize> {
    unsafe { (0..items.len as usize).find(|&i| items.data.add(i).read() == item) }
}
pub(in super::super) unsafe fn remove(items: &mut Array<Raw>, item: Raw) -> bool {
    let Some(i) = (unsafe { find(items, item) }) else {
        return false;
    };
    items.len -= 1;
    unsafe {
        items
            .data
            .add(i)
            .write(items.data.add(items.len as usize).read())
    }
    true
}
mod object {
    use super::*;
    bt_class!("17btCollisionObject";7,[];0=>destroy,1=>dispose,2=>set_shape,3=>permits,4=>bytes,5=>serialize,6=>single);
    #[unsafe(export_name = "_ZN17btCollisionObjectC1Ev")]
    pub(super) unsafe extern "C" fn init(p: Raw) {
        unsafe {
            p.write_bytes(0, 372);
            let s = &mut *p.cast::<State>();
            s.table = VIRTUALS;
            s.world = INITIAL;
            s.previous = INITIAL;
            s.anisotropic = ONE;
            s.threshold = 1e18;
            s.flags = STATIC;
            s.island = -1;
            s.companion = -1;
            s.index = -1;
            s.activation = 1;
            s.friction = 0.5;
            s.contact_damping = 0.1;
            s.stiffness = 1e18;
            s.kind = 1;
            s.user1 = -1;
            s.user2 = -1;
            s.user3 = -1;
            s.hit = 1.;
            s.excluded = Array::default();
        }
    }
    #[unsafe(export_name = "_ZN17btCollisionObjectC2Ev")]
    unsafe extern "C" fn base_init(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZN17btCollisionObjectD0Ev")]
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe {
            destroy(&mut *p.cast());
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN17btCollisionObjectD1Ev")]
    pub(super) unsafe extern "C" fn destroy(s: &mut State) {
        unsafe { s.excluded.clear() }
    }
    #[unsafe(export_name = "_ZN17btCollisionObjectD2Ev")]
    unsafe extern "C" fn base_drop(s: &mut State) {
        unsafe { destroy(s) }
    }
    unsafe extern "C" fn set_shape(p: Raw, shape: Raw) {
        unsafe {
            let s = &mut *p.cast::<State>();
            s.shape = shape;
            s.root = shape;
            let m = &mut *field::<Meta>(p, 352);
            m.revision = m.revision.wrapping_add(1)
        }
    }
    unsafe extern "C" fn permits(s: &State, other: Raw) -> bool {
        unsafe { find(&s.excluded, other).is_none() }
    }
    extern "C" fn bytes(_p: Object) -> i32 {
        288
    }
    #[unsafe(export_name = "_ZNK17btCollisionObject18setActivationStateEi")]
    extern "C" fn state(s: &mut State, next: i32) {
        s.set_activation(next)
    }
    #[unsafe(export_name = "_ZNK17btCollisionObject20forceActivationStateEi")]
    extern "C" fn force(s: &mut State, next: i32) {
        lich_bt_set_state(&mut s.activation, next, true)
    }
    #[unsafe(export_name = "_ZNK17btCollisionObject21serializeSingleObjectEP12btSerializer")]
    unsafe extern "C" fn single(p: Object, s: Raw) {
        unsafe { serialize_single(p, s, b"COBJ") }
    }
    #[unsafe(export_name = "_ZNK17btCollisionObject8activateEb")]
    extern "C" fn activate(s: &mut State, force: bool) {
        s.wake(force)
    }
    #[unsafe(export_name = "_ZNK17btCollisionObject9serializeEPvP12btSerializer")]
    pub(super) unsafe extern "C" fn serialize(t: &State, out: Raw, s: Raw) -> Name {
        unsafe {
            store(out, 0, null_mut::<()>());
            store(out, 8, unique(s, t.shape));
            store(out, 16, null_mut::<()>());
            store(out, 24, save_name(s, ptr::from_ref(t).cast()));
            store(out, 32, t.world);
            store(out, 96, t.previous);
            store(out, 160, [t.interp_lin, t.interp_ang, t.anisotropic]);
            store(
                out,
                208,
                [
                    t.threshold,
                    t.elapsed,
                    t.friction,
                    t.rolling,
                    t.contact_damping,
                    t.stiffness,
                    t.restitution,
                    t.hit,
                    t.radius,
                    t.motion_limit,
                ],
            );
            store(
                out,
                248,
                [
                    t.friction_mode,
                    t.flags,
                    t.island,
                    t.companion,
                    t.activation,
                    t.kind,
                    t.check,
                ],
            );
            let filters = if t.proxy.is_null() {
                [0, 0, -1]
            } else {
                read(t.proxy, 8)
            };
            store(out, 276, filters)
        }
        c"btCollisionObjectFloatData".as_ptr()
    }
}

pub(in super::super) mod rigid {
    use super::*;
    bt_class!("11btRigidBody","17btCollisionObject";7,object::SLOTS;
        0=>destroy,1=>dispose,4=>bytes,5=>serialize,6=>single);
    #[unsafe(export_name = "gDeactivationTime")]
    pub(in super::super::super) static DEACTIVATION_TIME: crate::physics::tuning::Float =
        crate::physics::tuning::Float::new(2.);
    #[unsafe(export_name = "gDisableDeactivation")]
    pub(in super::super::super) static DISABLE_DEACTIVATION: crate::physics::tuning::AtomicBool =
        crate::physics::tuning::AtomicBool::new(false);

    unsafe extern "C" fn destroy(b: &mut Rigid) {
        unsafe {
            b.constraints.clear();
            object::destroy(&mut b.co)
        }
    }
    unsafe extern "C" fn dispose(p: *mut Rigid) {
        unsafe {
            destroy(&mut *p);
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBody10setDampingEff")]
    pub(super) extern "C" fn damping(b: &mut Rigid, linear: f32, angular: f32) {
        b.lin_drag = linear.clamp(0., 1.);
        b.ang_drag = angular.clamp(0., 1.)
    }
    #[unsafe(export_name = "_ZN11btRigidBody10setGravityERK9btVector3")]
    pub(in super::super::super) unsafe extern "C" fn set_gravity(
        p: *mut Rigid,
        acc: *const Vector,
    ) {
        unsafe {
            let next = *acc;
            let b = &mut *p;
            lich_bt_set_gravity(b.inv_mass, &next.xyz, &mut b.gravity);
            b.acceleration = next;
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBody12applyDampingEf")]
    pub(in super::super::super) extern "C" fn damp(b: &mut Rigid, dt: f32) {
        lich_bt_damp(
            &mut b.linear,
            &mut b.angular,
            dt,
            b.lin_drag,
            b.ang_drag,
            b.extra,
            b.extra_factor,
            b.lin_limit,
            b.ang_limit,
        )
    }
    #[unsafe(export_name = "_ZN11btRigidBody12applyGravityEv")]
    pub(in super::super::super) extern "C" fn gravity(b: &mut Rigid) {
        lich_bt_apply_gravity(
            b.co.flags,
            false,
            &b.gravity.xyz,
            &b.factor.xyz,
            &mut b.force.xyz,
        )
    }
    #[unsafe(export_name = "_ZN11btRigidBody12clearGravityEv")]
    extern "C" fn clear_gravity(b: &mut Rigid) {
        lich_bt_apply_gravity(
            b.co.flags,
            true,
            &b.gravity.xyz,
            &b.factor.xyz,
            &mut b.force.xyz,
        )
    }
    #[unsafe(export_name = "_ZN11btRigidBody12setMassPropsEfRK9btVector3")]
    unsafe extern "C" fn mass(p: *mut Rigid, m: f32, inertia: *const Vector) {
        unsafe {
            let local = (*inertia).xyz;
            let b = &mut *p;
            let (mut inv, mut axes, mut il, mut gravity) = (
                MaybeUninit::uninit(),
                MaybeUninit::uninit(),
                MaybeUninit::uninit(),
                MaybeUninit::uninit(),
            );
            lich_bt_mass(
                m,
                &local,
                &b.factor.xyz,
                &b.acceleration.xyz,
                &mut b.co.flags,
                &mut inv,
                &mut il,
                &mut axes,
                &mut gravity,
            );
            b.inv_mass = inv.assume_init();
            b.inv_local = il.assume_init();
            b.axes = axes.assume_init();
            b.gravity = gravity.assume_init()
        }
    }
    unsafe fn sample(b: &mut Rigid) {
        unsafe {
            method::<extern "C" fn(Raw, *mut Transform)>(b.motion, 2)(b.motion, &mut b.co.world)
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBody14setupRigidBodyERKNS_27btRigidBodyConstructionInfoE")]
    unsafe extern "C" fn setup(p: *mut Rigid, c: &Info) {
        unsafe {
            let b = &mut *p;
            b.co.kind = 2;
            b.linear = ZERO_V;
            b.angular = ZERO_V;
            b.factor = ONE;
            b.ang_factor = ONE;
            b.gravity = ZERO_V;
            b.acceleration = ZERO_V;
            b.force = ZERO_V;
            b.torque = ZERO_V;
            damping(b, c.lin_drag, c.ang_drag);
            b.sleep_l = c.sleep_l;
            b.sleep_a = c.sleep_a;
            b.motion = c.motion;
            b.contact_solver = 0;
            b.friction_solver = 0;
            b.extra = c.extra;
            b.extra_factor = c.extra_factor;
            b.lin_limit = c.lin_limit;
            b.ang_limit = c.ang_limit;
            b.extra_ang = c.extra_ang;
            if b.motion.is_null() {
                b.co.world = c.world
            } else {
                sample(b)
            }
            b.co.previous = b.co.world;
            b.co.interp_lin = ZERO_V;
            b.co.interp_ang = ZERO_V;
            b.co.friction = c.friction;
            b.co.rolling = c.rolling;
            b.co.spinning = c.spinning;
            b.co.restitution = c.restitution;
            method::<extern "C" fn(Raw, Raw)>(p.cast(), 2)(p.cast(), c.shape);
            let b = &mut *p;
            b.debug_id = lich_bt_debug_id();
            mass(b, c.mass, &c.inertia);
            update_tensor(b);
            b.options = 8;
            b.delta_l = ZERO_V;
            b.delta_a = ZERO_V;
            b.push = ZERO_V;
            b.turn = ZERO_V;
        }
    }
    // A body pair may be linked by several different constraints. Each
    // distinct link owns one exclusion and releases only its own occurrence.
    unsafe fn edit(b: &mut Rigid, c: Raw, add: bool) {
        unsafe {
            if add {
                if find(&b.constraints, c).is_some() {
                    return;
                }
                b.constraints.push(c)
            } else if !remove(&mut b.constraints, c) {
                return;
            }
            let a: Raw = read(c, 40);
            let other = if a == ptr::from_mut(b).cast() {
                read(c, 48)
            } else {
                a
            };
            if add {
                b.co.excluded.push(other)
            } else {
                remove(&mut b.co.excluded, other);
            }
            b.co.check = i32::from(b.co.excluded.len > 0);
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBody16addConstraintRefEP17btTypedConstraint")]
    pub(in super::super::super) unsafe extern "C" fn attach(b: &mut Rigid, c: Raw) {
        unsafe { edit(b, c, true) }
    }
    #[unsafe(export_name = "_ZN11btRigidBody18proceedToTransformERK11btTransform")]
    pub(in super::super::super) unsafe extern "C" fn proceed(b: *mut Rigid, t: *const Transform) {
        unsafe { center(b, t) }
    }
    #[unsafe(export_name = "_ZN11btRigidBody18saveKinematicStateEf")]
    pub(in super::super::super) unsafe extern "C" fn kinematic(b: &mut Rigid, dt: f32) {
        if dt == 0. {
            return;
        }
        if !b.motion.is_null() {
            unsafe { sample(b) }
        }
        lich_bt_kinematic(
            &mut b.co.previous,
            &b.co.world,
            dt,
            &mut b.linear,
            &mut b.angular,
            &mut b.co.interp_lin,
            &mut b.co.interp_ang,
        )
    }
    #[unsafe(export_name = "_ZN11btRigidBody19integrateVelocitiesEf")]
    extern "C" fn step(b: &mut Rigid, dt: f32) {
        lich_bt_velocities(
            b.co.flags,
            &mut b.linear.xyz,
            &mut b.angular.xyz,
            &b.force.xyz,
            &b.torque.xyz,
            b.inv_mass,
            &b.tensor,
            dt,
        )
    }
    #[unsafe(export_name = "_ZN11btRigidBody19removeConstraintRefEP17btTypedConstraint")]
    pub(in super::super::super) unsafe extern "C" fn detach(b: &mut Rigid, c: Raw) {
        unsafe { edit(b, c, false) }
    }
    #[unsafe(export_name = "_ZN11btRigidBody19updateInertiaTensorEv")]
    extern "C" fn update_tensor(b: &mut Rigid) {
        b.tensor = tensor(rows(&b.co.world.basis), b.inv_local.xyz).map(Vector::new)
    }
    #[unsafe(export_name = "_ZN11btRigidBody24setCenterOfMassTransformERK11btTransform")]
    unsafe extern "C" fn center(p: *mut Rigid, t: *const Transform) {
        let mut tensor = MaybeUninit::uninit();
        unsafe {
            lich_bt_center(
                (*p).co.flags,
                &raw mut (*p).co.world,
                &raw mut (*p).co.previous,
                t,
                &(*p).linear,
                &(*p).angular,
                &mut (*p).co.interp_lin,
                &mut (*p).co.interp_ang,
                &(*p).inv_local.xyz,
                &mut tensor,
            );
            (*p).tensor = tensor.assume_init()
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBody26predictIntegratedTransformEfR11btTransform")]
    pub(in super::super::super) unsafe extern "C" fn predict(
        b: *const Rigid,
        dt: f32,
        out: *mut Transform,
    ) {
        unsafe {
            out.write(integrate(
                (*b).co.world,
                (*b).linear.xyz,
                (*b).angular.xyz,
                dt,
            ))
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBodyC1ERKNS_27btRigidBodyConstructionInfoE")]
    pub(in super::super::super) unsafe extern "C" fn init(p: *mut Rigid, c: &Info) {
        unsafe {
            p.write_bytes(0, 1);
            object::init(p.cast());
            (*p).co.table = VIRTUALS;
            (*p).constraints = Array::default();
            setup(p, c)
        }
    }
    #[unsafe(export_name = "_ZN11btRigidBodyC1EfP13btMotionStateP16btCollisionShapeRK9btVector3")]
    pub(in super::super::super) unsafe extern "C" fn basic(
        p: *mut Rigid,
        mass: f32,
        motion: Raw,
        shape: Raw,
        inertia: &Vector,
    ) {
        let c = Info::new(mass, motion, shape, inertia);
        unsafe { init(p, &c) }
    }
    #[unsafe(export_name = "_ZN11btRigidBodyC2ERKNS_27btRigidBodyConstructionInfoE")]
    unsafe extern "C" fn init_base(p: *mut Rigid, c: &Info) {
        unsafe { init(p, c) }
    }
    #[unsafe(export_name = "_ZN11btRigidBodyC2EfP13btMotionStateP16btCollisionShapeRK9btVector3")]
    unsafe extern "C" fn basic_base(p: *mut Rigid, m: f32, motion: Raw, shape: Raw, i: &Vector) {
        unsafe { basic(p, m, motion, shape, i) }
    }
    #[unsafe(export_name = "_ZNK11btRigidBody14getOrientationEv")]
    extern "C" fn quaternion(b: &Rigid) -> Vector {
        let [x, y, z, w] = orientation(rows(&b.co.world.basis));
        Vector {
            xyz: [x, y, z],
            extra: MaybeUninit::new(w),
        }
    }
    #[unsafe(export_name = "_ZNK11btRigidBody15getLocalInertiaEv")]
    extern "C" fn local(b: &Rigid) -> Vector {
        Vector::new(b.inv_local.xyz.map(reciprocal))
    }
    #[unsafe(export_name = "_ZNK11btRigidBody21serializeSingleObjectEP12btSerializer")]
    unsafe extern "C" fn single(p: Object, s: Raw) {
        unsafe { serialize_single(p, s, b"RBDY") }
    }
    #[unsafe(export_name = "_ZNK11btRigidBody28calculateSerializeBufferSizeEv")]
    extern "C" fn bytes(_p: Object) -> i32 {
        520
    }
    fn gyro(b: &Rigid, mode: i32, dt: f32) -> Vector {
        let mut out = MaybeUninit::uninit();
        lich_bt_gyro(
            mode,
            &b.co.world.basis,
            &b.inv_local.xyz,
            &b.angular.xyz,
            dt,
            &mut out,
        );
        unsafe { out.assume_init() }
    }
    #[unsafe(export_name = "_ZNK11btRigidBody30computeGyroscopicForceExplicitEf")]
    extern "C" fn explicit(b: &Rigid, limit: f32) -> Vector {
        gyro(b, 2, limit)
    }
    #[unsafe(export_name = "_ZNK11btRigidBody37computeGyroscopicImpulseImplicit_BodyEf")]
    extern "C" fn body_impulse(b: &Rigid, dt: f32) -> Vector {
        gyro(b, 8, dt)
    }
    #[unsafe(export_name = "_ZNK11btRigidBody38computeGyroscopicImpulseImplicit_WorldEf")]
    extern "C" fn world_impulse(b: &Rigid, dt: f32) -> Vector {
        gyro(b, 4, dt)
    }
    #[unsafe(export_name = "_ZNK11btRigidBody7getAabbER9btVector3S1_")]
    unsafe extern "C" fn aabb(b: &Rigid, lo: *mut Vector, hi: *mut Vector) {
        let s = b.co.shape;
        unsafe {
            method::<extern "C" fn(Raw, &Transform, *mut Vector, *mut Vector)>(s, 2)(
                s,
                &b.co.world,
                lo,
                hi,
            )
        }
    }
    #[unsafe(export_name = "_ZNK11btRigidBody9serializeEPvP12btSerializer")]
    unsafe extern "C" fn serialize(b: &Rigid, out: Raw, s: Raw) -> Name {
        unsafe {
            object::serialize(&b.co, out, s);
            store(out, 288, b.tensor);
            store(
                out,
                336,
                [
                    b.linear,
                    b.angular,
                    b.ang_factor,
                    b.factor,
                    b.gravity,
                    b.acceleration,
                    b.inv_local,
                    b.force,
                    b.torque,
                ],
            );
            store(
                out,
                480,
                [
                    b.inv_mass,
                    b.lin_drag,
                    b.ang_drag,
                    b.extra_factor,
                    b.lin_limit,
                    b.ang_limit,
                    b.extra_ang,
                    b.sleep_l,
                    b.sleep_a,
                ],
            );
            store(out, 516, i32::from(b.extra));
        }
        c"btRigidBodyFloatData".as_ptr()
    }
}
