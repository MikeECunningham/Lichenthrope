// Altered Rust port of Bullet 2.89 btConeTwistConstraint.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, store},
    bullet_array::method,
    dynamics::bodies::Rigid,
    joints::api::{self, Jacobian, Joint, bytes, dispose, ignore},
};
use super::*;
use std::ffi::c_char;
#[repr(C)]
struct Cone {
    joint: Joint,
    jac: MaybeUninit<[Jacobian; 3]>,
    a: Transform,
    b: Transform,
    softness: f32,
    bias: f32,
    relax: f32,
    damping: f32,
    span_a: f32,
    span_b: f32,
    span_twist: f32,
    fix: f32,
    swing_axis: Vector,
    twist_axis: Vector,
    k_swing: f32,
    k_twist: f32,
    sign: f32,
    swing_error: f32,
    twist_error: f32,
    angle: f32,
    swing_impulse: f32,
    twist_impulse: f32,
    angular_only: bool,
    twist: bool,
    swing: bool,
    old: bool,
    swing_ratio: f32,
    twist_ratio: f32,
    axis_a: Vector,
    motor: bool,
    normalized: bool,
    target: Quaternion,
    max: f32,
    impulse: Vector,
    flags: i32,
    lin_cfm: f32,
    lin_erp: f32,
    ang_cfm: f32,
}
const _: () = assert!(size_of::<Cone>() == 632 && std::mem::offset_of!(Cone, flags) == 616);
bt_class!("21btConeTwistConstraint","17btTypedConstraint";12,api::BASE;0=>ignore,1=>dispose,2=>build,4=>count,5=>fill,
    6=>obsolete,7=>set,8=>get,9=>bytes::<224>,10=>serialize,11=>frames);
impl Cone {
    fn limits(&self) -> Limits {
        Limits {
            a: self.span_a,
            b: self.span_b,
            twist: self.span_twist,
            softness: self.softness,
            fix: self.fix,
        }
    }
    fn feedback(&mut self) -> Feedback<'_> {
        // Every output is initialized on construction. The kernel only
        // overwrites active values (a powered joint retains its twist angle).
        fn slot<T>(v: &mut T) -> &mut MaybeUninit<T> {
            unsafe { &mut *std::ptr::from_mut(v).cast() }
        }
        Feedback {
            swing: slot(&mut self.swing),
            twist: slot(&mut self.twist),
            swing_axis: slot(&mut self.swing_axis),
            twist_axis: slot(&mut self.twist_axis),
            twist_axis_a: slot(&mut self.axis_a),
            swing_correction: slot(&mut self.swing_error),
            twist_correction: slot(&mut self.twist_error),
            twist_angle: slot(&mut self.angle),
            sign: slot(&mut self.sign),
            k_swing: slot(&mut self.k_swing),
            k_twist: slot(&mut self.k_twist),
            swing_ratio: slot(&mut self.swing_ratio),
            twist_ratio: slot(&mut self.twist_ratio),
        }
    }
    fn bodies(&self) -> (*mut Rigid, *mut Rigid) {
        (self.joint.a, self.joint.b)
    }
}
// The pinned game builds with CONETWIST_USE_OBSOLETE_SOLVER false. All
// constraints are solved through getInfo1 / getInfo2 in that configuration.
#[unsafe(export_name = "_ZN21btConeTwistConstraint13buildJacobianEv")]
extern "C" fn build(_p: Object) {}
#[unsafe(export_name = "_ZN21btConeTwistConstraint23solveConstraintObsoleteER12btSolverBodyS1_f")]
extern "C" fn obsolete(_p: Raw, _a: Raw, _b: Raw, _dt: f32) {}
#[unsafe(export_name = "_ZN21btConeTwistConstraint13calcAngleInfoEv")]
unsafe extern "C" fn legacy(c: &mut Cone) {
    unsafe {
        let (a, b) = c.bodies();
        lich_cone_legacy(
            &c.limits(),
            &(*a).co.world,
            &(*b).co.world,
            &c.a.clone(),
            &c.b.clone(),
            &mut c.feedback(),
        )
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint14calcAngleInfo2ERK11btTransformS2_RK11btMatrix3x3S5_")]
extern "C" fn angles(c: &mut Cone, a: &Transform, b: &Transform, ia: &Basis, ib: &Basis) {
    let (x, y, q) = (c.a, c.b, c.target);
    lich_cone_angles(
        &c.limits(),
        a,
        b,
        &x,
        &y,
        ia,
        ib,
        c.motor.then_some(&q),
        &mut c.feedback(),
    )
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint14setMotorTargetERK12btQuaternion")]
unsafe extern "C" fn motor(p: *mut Cone, q: *const Quaternion) {
    unsafe {
        let v = *q;
        let c = &mut *p;
        lich_cone_target(&c.limits(), &v, Some(&c.a), Some(&c.b), &mut c.target)
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint18getInfo1NonVirtualEPN17btTypedConstraint17btConstraintInfo1E")]
unsafe extern "C" fn direct_count(_p: Object, out: *mut [i32; 2]) {
    unsafe { out.write([6, 0]) }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint18getInfo2NonVirtualEPN17btTypedConstraint17btConstraintInfo2ERK11btTransformS5_RK11btMatrix3x3S8_")]
extern "C" fn direct(c: &mut Cone, r: &Rows, a: &Transform, b: &Transform, ia: &Basis, ib: &Basis) {
    angles(c, a, b, ia, ib);
    let params = Params {
        flags: c.flags,
        motor: i32::from(c.motor),
        bias: c.bias,
        relax: c.relax,
        lin_cfm: c.lin_cfm,
        lin_erp: c.lin_erp,
        ang_cfm: c.ang_cfm,
        max_impulse: c.max,
    };
    lich_cone_rows(
        r,
        &c.limits(),
        &params,
        a,
        b,
        &c.a,
        &c.b,
        c.swing.then_some(&c.swing_axis),
        c.twist.then_some(&c.twist_axis),
        c.swing_error,
        if c.twist { c.twist_error } else { 0. },
    )
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint20computeConeLimitInfoERK12btQuaternionRfR9btVector3S3_")]
extern "C" fn compute_swing(
    c: &Cone,
    q: &Quaternion,
    a: &mut MaybeUninit<f32>,
    v: &mut MaybeUninit<Vector>,
    l: &mut MaybeUninit<f32>,
) {
    lich_cone_swing(c.span_a, c.span_b, q, a, v, l)
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint21computeTwistLimitInfoERK12btQuaternionRfR9btVector3")]
extern "C" fn compute_twist(
    _p: Object,
    q: &Quaternion,
    a: &mut MaybeUninit<f32>,
    v: &mut MaybeUninit<Vector>,
) {
    lich_cone_twist(q, a, v)
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint31setMotorTargetInConstraintSpaceERK12btQuaternion")]
unsafe extern "C" fn motor_local(p: *mut Cone, q: *const Quaternion) {
    unsafe {
        let v = *q;
        let c = &mut *p;
        lich_cone_target(&c.limits(), &v, None, None, &mut c.target)
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint4initEv")]
extern "C" fn init(c: &mut Cone) {
    c.angular_only = false;
    c.twist = false;
    c.swing = false;
    c.motor = false;
    c.max = -1.;
    c.span_a = 1e18;
    c.span_b = 1e18;
    c.span_twist = 1e18;
    c.softness = 1.;
    c.bias = 0.3;
    c.relax = 1.;
    c.damping = 0.01;
    c.fix = DEFAULT_FIX;
    c.flags = 0;
    c.lin_cfm = 0.;
    c.lin_erp = 0.7;
    c.ang_cfm = 0.
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint8getInfo1EPN17btTypedConstraint17btConstraintInfo1E")]
unsafe extern "C" fn count(c: &mut Cone, out: *mut [i32; 2]) {
    unsafe {
        let (a, b) = c.bodies();
        angles(
            c,
            &(*a).co.world,
            &(*b).co.world,
            &(*a).tensor,
            &(*b).tensor,
        );
        let n = lich_cone_count(&c.limits(), c.swing, c.twist);
        out.write([n, 6 - n])
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint8getInfo2EPN17btTypedConstraint17btConstraintInfo2E")]
unsafe extern "C" fn fill(c: &mut Cone, r: &Rows) {
    unsafe {
        let (a, b) = c.bodies();
        direct(
            c,
            r,
            &(*a).co.world,
            &(*b).co.world,
            &(*a).tensor,
            &(*b).tensor,
        )
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint8setParamEifi")]
extern "C" fn set(c: &mut Cone, n: i32, v: f32, axis: i32) {
    match (n, axis) {
        (1 | 2, 0..=2) => {
            c.lin_erp = v;
            c.flags |= 2
        }
        (1 | 2, _) => c.bias = v,
        (3 | 4, 0..=2) => {
            c.lin_cfm = v;
            c.flags |= 1
        }
        (3 | 4, _) => {
            c.ang_cfm = v;
            c.flags |= 4
        }
        _ => {}
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint9setFramesERK11btTransformS2_")]
unsafe extern "C" fn frames(p: *mut Cone, a: *const Transform, b: *const Transform) {
    unsafe {
        (*p).a = *a;
        (*p).b = *b;
        method::<extern "C" fn(*mut Cone)>(p.cast(), 2)(p)
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraint9updateRHSEf")]
extern "C" fn rhs(_p: Raw, _dt: f32) {}
#[unsafe(export_name = "_ZN21btConeTwistConstraintC1ER11btRigidBodyRK11btTransform")]
unsafe extern "C" fn single(p: *mut Cone, a: *mut Rigid, x: &Transform) {
    let mut y = *x;
    y.origin = Vector::new([0.; 3]);
    unsafe { both(p, a, api::fixed(), x, &y) }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraintC1ER11btRigidBodyS1_RK11btTransformS4_")]
unsafe extern "C" fn both(
    p: *mut Cone,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Transform,
    y: &Transform,
) {
    unsafe {
        p.write_bytes(0, 1);
        (*p).joint = Joint::new(VIRTUALS, 5, a, b);
        (*p).a = *x;
        (*p).b = *y;
        (*p).target = [0., 0., 0., 1.];
        init(&mut *p)
    }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraintC2ER11btRigidBodyRK11btTransform")]
unsafe extern "C" fn single_base(p: *mut Cone, a: *mut Rigid, x: &Transform) {
    unsafe { single(p, a, x) }
}
#[unsafe(export_name = "_ZN21btConeTwistConstraintC2ER11btRigidBodyS1_RK11btTransformS4_")]
unsafe extern "C" fn both_base(
    p: *mut Cone,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Transform,
    y: &Transform,
) {
    unsafe { both(p, a, b, x, y) }
}
#[unsafe(export_name = "_ZNK21btConeTwistConstraint16GetPointForAngleEff")]
extern "C" fn at(c: &Cone, theta: f32, len: f32) -> Vector {
    let mut v = MaybeUninit::uninit();
    lich_cone_point(c.span_a, c.span_b, theta, len, &mut v);
    unsafe { v.assume_init() }
}
#[unsafe(export_name = "_ZNK21btConeTwistConstraint33adjustSwingAxisToUseEllipseNormalER9btVector3")]
extern "C" fn adjust(c: &Cone, v: &mut Vector) {
    lich_cone_normal(c.span_a, c.span_b, v)
}
#[unsafe(export_name = "_ZNK21btConeTwistConstraint8getParamEii")]
extern "C" fn get(c: &Cone, n: i32, axis: i32) -> f32 {
    match (n, axis) {
        (1 | 2, 0..=2) => c.lin_erp,
        (1 | 2, 3..=5) => c.bias,
        (3 | 4, 0..=2) => c.lin_cfm,
        (3 | 4, 3..=5) => c.ang_cfm,
        _ => 0.,
    }
}
unsafe extern "C" fn serialize(c: &Cone, out: Raw, s: Raw) -> *const c_char {
    unsafe {
        api::serialize(&c.joint, out, s);
        store(out, 64, [c.a, c.b]);
        store(
            out,
            192,
            [
                c.span_a,
                c.span_b,
                c.span_twist,
                c.softness,
                c.bias,
                c.relax,
                c.damping,
                0.,
            ],
        )
    }
    c"btConeTwistConstraintData".as_ptr()
}

pub(in super::super) unsafe fn draw_info(j: *const Joint) -> ([Transform; 2], f32, f32) {
    unsafe {
        let p = &*j.cast::<Cone>();
        ([p.a, p.b], p.angle, p.span_twist)
    }
}
pub(in super::super) unsafe fn draw_point(j: *const Joint, theta: f32, len: f32) -> Vector {
    unsafe { at(&*j.cast::<Cone>(), theta, len) }
}
