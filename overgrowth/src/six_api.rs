// Altered Rust port of Bullet 2.89 btGeneric6DofConstraint.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::{
    bullet_abi::{self as bt_abi, Pointers, Raw, store},
    bullet_array::method,
    dynamics::bodies::Rigid,
};
use super::super::api::{self as joint, Jacobian, Joint, bytes, dispose, ignore, jacobian};
use super::*;
use std::ffi::c_char;
#[repr(C)]
struct Six {
    joint: Joint,
    local_a: Transform,
    local_b: Transform,
    lin_jac: [MaybeUninit<Jacobian>; 3],
    ang_jac: [MaybeUninit<Jacobian>; 3],
    linear: Linear,
    angular: [Angular; 3],
    dt: f32,
    a: Transform,
    b: Transform,
    angles: Vector,
    axes: Basis,
    delta: Vector,
    fa: f32,
    fb: f32,
    has_static: bool,
    anchor: Vector,
    ref_a: bool,
    offset: bool,
    flags: i32,
    old: bool,
}
const _: () = assert!(
    size_of::<Six>() == 1336
        && std::mem::offset_of!(Six, linear) == 704
        && std::mem::offset_of!(Six, angles) == 1216
);
bt_class!("23btGeneric6DofConstraint", super::super::api::INFO;13,joint::BASE;0=>ignore,1=>dispose,2=>build,
    4=>count,5=>fill,7=>set,8=>get,9=>bytes::<264>,10=>save,11=>anchor,12=>flags);
impl Six {
    fn projected(
        &mut self,
        r: &mut Rows,
        start: i32,
        mask: i32,
        world: [&Transform; 2],
        velocity: [&V; 4],
    ) -> i32 {
        let [x, y] = world;
        let [v, w, u, z] = velocity;
        lich_bt_six_rows(
            r,
            start,
            mask,
            x,
            y,
            &self.a,
            &self.b,
            v,
            w,
            u,
            z,
            &self.axes,
            &self.linear,
            &mut self.angular,
            self.flags,
            self.offset,
            self.offset && self.has_static,
            if self.offset { self.fa } else { 0. },
            if self.offset { self.fb } else { 0. },
        )
    }
    fn active(&mut self) -> i32 {
        lich_bt_six_active(&self.linear, &mut self.angular, &self.angles.xyz)
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN23btGeneric6DofConstraintC1ER11btRigidBodyS1_RK11btTransformS4_b"))]
unsafe extern "C" fn new(
    p: *mut Six,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Transform,
    y: &Transform,
    ref_a: bool,
) {
    unsafe {
        p.write_bytes(0, 1);
        let t = &mut *p;
        t.joint = Joint::new(VIRTUALS, 6, a, b);
        t.local_a = *x;
        t.local_b = *y;
        t.ref_a = ref_a;
        t.offset = true;
        t.linear.stop_erp = Vector::new([0.2; 3]);
        t.linear.softness = 0.7;
        t.linear.damping = 1.;
        t.linear.restitution = 0.5;
        for motor in &mut t.angular {
            motor.max_force = 6.;
            motor.max_limit = 300.;
            motor.lo = 1.;
            motor.hi = -1.;
            motor.stop_erp = 0.2;
            motor.damping = 1.;
            motor.softness = 0.5;
        }
        transforms(t);
    }
}

unsafe extern "C" fn one(p: *mut Six, b: *mut Rigid, y: &Transform, ref_a: bool) {
    unsafe { new(p, joint::fixed(), b, &frame(&(*b).co.world, y), y, ref_a) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraintC2ER11btRigidBodyRK11btTransformb")]
unsafe extern "C" fn one_base(p: *mut Six, b: *mut Rigid, y: &Transform, ref_a: bool) {
    unsafe { one(p, b, y, ref_a) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraintC2ER11btRigidBodyS1_RK11btTransformS4_b")]
unsafe extern "C" fn new_base(
    p: *mut Six,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Transform,
    y: &Transform,
    ref_a: bool,
) {
    unsafe { new(p, a, b, x, y, ref_a) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z15btGetMatrixElemRK11btMatrix3x3i")]
extern "C" fn element(m: &Basis, i: i32) -> f32 {
    let i = i as usize;
    m[i % 3].xyz[i / 3]
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z16matrixToEulerXYZRK11btMatrix3x3R9btVector3")]
unsafe extern "C" fn to_angles(m: &Basis, out: *mut Vector) -> bool {
    let (v, ok) = euler(rows(m));
    unsafe { (*out).xyz = v };
    ok
}

extern "C" fn angle_info(t: &mut Six) {
    let mut diff = MaybeUninit::uninit();
    let mut axes = MaybeUninit::uninit();
    lich_bt_six_angles(&t.a, &t.b, &mut diff, &mut axes);
    unsafe {
        t.angles.xyz = diff.assume_init();
        t.axes = axes.assume_init()
    }
}

extern "C" fn linear_info(t: &mut Six) {
    let mut delta = MaybeUninit::uninit();
    lich_bt_six_linear(&t.a, &t.b, &mut delta);
    t.delta = unsafe { delta.assume_init() };
    lich_bt_six_translate(&mut t.linear, &t.delta)
}

unsafe extern "C" fn update(t: &mut Six, x: &Transform, y: &Transform) {
    t.a = frame(x, &t.local_a);
    t.b = frame(y, &t.local_b);
    linear_info(t);
    angle_info(t);
    if t.offset {
        let (a, b) = unsafe { t.joint.pair() };
        (t.fa, t.fb, t.has_static) = weights(a.inv_mass, b.inv_mass);
    }
}

unsafe extern "C" fn transforms(t: &mut Six) {
    unsafe { update(t, &(*t.joint.a).co.world, &(*t.joint.b).co.world) }
}

unsafe extern "C" fn anchor(t: &mut Six) {
    let (a, b) = unsafe { t.joint.pair() };
    let mut x = MaybeUninit::uninit();
    lich_bt_anchor(
        &t.a.origin.xyz,
        &t.b.origin.xyz,
        a.inv_mass,
        b.inv_mass,
        &mut x,
    );
    t.anchor = unsafe { x.assume_init() }
}

extern "C" fn test_axis(t: &mut Six, i: i32) -> bool {
    lich_bt_six_angular(&mut t.angular[i as usize], t.angles.xyz[i as usize])
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint7setAxisERK9btVector3S2_")]
unsafe extern "C" fn axes(p: *mut Six, u: *const Vector, v: *const Vector) {
    unsafe {
        let (u, v) = ((*u).xyz, (*v).xyz);
        let t = &mut *p;
        let (a, b) = t.joint.pair();
        lich_bt_six_axes(
            &a.co.world,
            &b.co.world,
            &u,
            &v,
            &mut t.local_a,
            &mut t.local_b,
        );
        transforms(t)
    }
}

unsafe extern "C" fn build(t: &mut Six) {
    if !t.old {
        return;
    }
    t.linear.accumulated = Vector::new([0.; 3]);
    for axis in &mut t.angular {
        axis.accumulated = 0.
    }
    unsafe {
        transforms(t);
        method::<extern "C" fn(&mut Six)>((t as *mut Six).cast(), 11)(t);
        let a = &*t.joint.a;
        let b = &*t.joint.b;
        let anchors = (
            sub(t.anchor.xyz, a.co.world.origin.xyz),
            sub(t.anchor.xyz, b.co.world.origin.xyz),
        );
        for i in 0..3 {
            if t.linear.hi.xyz[i] >= t.linear.lo.xyz[i] {
                let normal = column(if t.ref_a { &t.a } else { &t.b }, i);
                t.lin_jac[i].write(jacobian(a, b, normal, Some(anchors)));
            }
        }
        for i in 0..3 {
            if test_axis(t, i as i32) {
                t.ang_jac[i].write(jacobian(a, b, t.axes[i].xyz, None));
            }
        }
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint19buildLinearJacobianER15btJacobianEntryRK9btVector3S4_S4_")]
unsafe extern "C" fn linear_jacobian(p: *const Six, out: *mut Jacobian, normal: &V, x: &V, y: &V) {
    unsafe {
        let (a, b) = (*p).joint.pair();
        out.write(jacobian(
            a,
            b,
            *normal,
            Some((
                sub(*x, a.co.world.origin.xyz),
                sub(*y, b.co.world.origin.xyz),
            )),
        ))
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint20buildAngularJacobianER15btJacobianEntryRK9btVector3")]
unsafe extern "C" fn angular_jacobian(p: *const Six, out: *mut Jacobian, normal: &V) {
    unsafe {
        let (a, b) = (*p).joint.pair();
        out.write(jacobian(a, b, *normal, None))
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint15setLinearLimitsEPN17btTypedConstraint17btConstraintInfo2EiRK11btTransformS5_RK9btVector3S8_S8_S8_")]
extern "C" fn linear_limits(
    t: &mut Six,
    r: &mut Rows,
    i: i32,
    a: &Transform,
    b: &Transform,
    v: &V,
    w: &V,
    u: &V,
    z: &V,
) -> i32 {
    t.projected(r, i, 1, [a, b], [v, w, u, z])
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint16setAngularLimitsEPN17btTypedConstraint17btConstraintInfo2EiRK11btTransformS5_RK9btVector3S8_S8_S8_")]
extern "C" fn angular_limits(
    t: &mut Six,
    r: &mut Rows,
    i: i32,
    a: &Transform,
    b: &Transform,
    v: &V,
    w: &V,
    u: &V,
    z: &V,
) -> i32 {
    t.projected(r, i, 2, [a, b], [v, w, u, z])
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint18getInfo1NonVirtualEPN17btTypedConstraint17btConstraintInfo1E")]
unsafe extern "C" fn count_all(t: &Six, out: *mut [i32; 2]) {
    unsafe { out.write(if t.old { [0; 2] } else { [6, 0] }) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint18getInfo2NonVirtualEPN17btTypedConstraint17btConstraintInfo2ERK11btTransformS5_RK9btVector3S8_S8_S8_")]
unsafe extern "C" fn direct(
    t: &mut Six,
    r: &mut Rows,
    a: &Transform,
    b: &Transform,
    v: &V,
    w: &V,
    u: &V,
    z: &V,
) {
    unsafe { update(t, a, b) };
    t.active();
    t.projected(r, 0, 3, [a, b], [v, w, u, z]);
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint21get_limit_motor_info2EP22btRotationalLimitMotorRK11btTransformS4_RK9btVector3S7_S7_S7_PN17btTypedConstraint17btConstraintInfo2EiRS5_ii")]
extern "C" fn limit_row(
    t: &Six,
    m: &Angular,
    a: &Transform,
    b: &Transform,
    v: &V,
    w: &V,
    u: &V,
    z: &V,
    r: &mut Rows,
    i: i32,
    axis: &V,
    rotation: i32,
    allow: i32,
) -> i32 {
    if m.limit == 0 && !m.enabled {
        return 0;
    }
    let motor = Motor {
        lo: m.lo,
        hi: m.hi,
        position: unsafe { m.position.assume_init() },
        error: m.error,
        target: m.target,
        max_force: m.max_force,
        bounce: m.bounce,
        normal_cfm: m.normal_cfm,
        stop_cfm: m.stop_cfm,
        stop_erp: m.stop_erp,
        limit: m.limit,
        enabled: m.enabled,
    };
    let (x, y) = if rotation != 0 { (u, z) } else { (v, w) };
    lich_bt_six_motor(
        r,
        i,
        &motor,
        axis,
        rotation != 0,
        a,
        b,
        &t.a,
        &t.b,
        x,
        y,
        t.offset,
        t.offset && t.has_static,
        allow != 0,
        if t.offset { t.fa } else { 0. },
        if t.offset { t.fb } else { 0. },
    )
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN23btGeneric6DofConstraint8getInfo1EPN17btTypedConstraint17btConstraintInfo1E"))]
unsafe extern "C" fn count(t: &mut Six, out: *mut [i32; 2]) {
    unsafe {
        if t.old {
            return out.write([0; 2]);
        }
        transforms(t);
        let active = t.active();
        out.write([active, 6 - active])
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN23btGeneric6DofConstraint8getInfo2EPN17btTypedConstraint17btConstraintInfo2E"))]
unsafe extern "C" fn fill(t: &mut Six, r: &mut Rows) {
    let (a, b) = unsafe { (&*t.joint.a, &*t.joint.b) };
    t.projected(
        r,
        0,
        3,
        [&a.co.world, &b.co.world],
        [&a.linear.xyz, &b.linear.xyz, &a.angular.xyz, &b.angular.xyz],
    );
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN23btGeneric6DofConstraint8setParamEifi"))]
extern "C" fn set(t: &mut Six, n: i32, v: f32, axis: i32) {
    lich_bt_six_set(&mut t.linear, &mut t.angular, &mut t.flags, n, axis, v)
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint9setFramesERK11btTransformS2_")]
unsafe extern "C" fn frames(t: *mut Six, x: *const Transform, y: *const Transform) {
    unsafe {
        (*t).local_a = *x;
        (*t).local_b = *y;
        method::<extern "C" fn(*mut Six)>(t.cast(), 2)(t);
        transforms(&mut *t)
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btGeneric6DofConstraint9updateRHSEf")]
extern "C" fn rhs(_p: Raw, _dt: f32) {}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK23btGeneric6DofConstraint24getRelativePivotPositionEi")]
extern "C" fn position(t: &Six, i: i32) -> f32 {
    t.delta.xyz[i as usize]
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK23btGeneric6DofConstraint7getAxisEi"))]
extern "C" fn direction(t: &Six, i: i32) -> Vector {
    t.axes[i as usize]
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK23btGeneric6DofConstraint8getAngleEi")]
extern "C" fn angle(t: &Six, i: i32) -> f32 {
    t.angles.xyz[i as usize]
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK23btGeneric6DofConstraint8getParamEii"))]
extern "C" fn get(t: &Six, n: i32, axis: i32) -> f32 {
    lich_bt_six_get(&t.linear, &t.angular, n, axis)
}
extern "C" fn flags(t: &Six) -> i32 {
    t.flags
}
unsafe extern "C" fn save(t: &Six, out: Raw, s: Raw) -> *const c_char {
    let lo = Vector::new(from_fn(|i| t.angular[i].lo));
    let hi = Vector::new(from_fn(|i| t.angular[i].hi));
    unsafe {
        joint::serialize(&t.joint, out, s);
        store(out, 64, [t.local_a, t.local_b]);
        store(out, 192, [t.linear.hi, t.linear.lo, hi, lo]);
        store(out, 256, [t.ref_a as i32, t.offset as i32])
    }
    c"btGeneric6DofConstraintData".as_ptr()
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN22btRotationalLimitMotor14testLimitValueEf")]
extern "C" fn angular_test(m: &mut Angular, v: f32) -> i32 {
    let mut error = MaybeUninit::new(m.error);
    m.limit = lich_bt_six_limit(true, v, m.lo, m.hi, &mut error);
    m.error = unsafe { error.assume_init() };
    m.limit
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN25btTranslationalLimitMotor14testLimitValueEif")]
extern "C" fn linear_test(m: &mut Linear, i: i32, v: f32) -> i32 {
    let i = i as usize;
    let mut error = MaybeUninit::new(0.);
    let k = lich_bt_six_limit(false, v, m.lo.xyz[i], m.hi.xyz[i], &mut error);
    unsafe {
        (*m.error.as_mut_ptr()).xyz[i] = error.assume_init();
        (*m.limit.as_mut_ptr())[i] = k;
    }
    k
}
#[cfg(not(feature = "game"))]
fn torque(b: &mut Rigid, push: V) {
    let v = apply(rows(&b.tensor), push);
    b.angular.xyz = from_fn(|i| b.angular.xyz[i] + v[i] * b.ang_factor.xyz[i])
}
#[cfg(not(feature = "game"))]
fn impulse(b: &mut Rigid, push: V, delta: V) {
    if b.inv_mass != 0. {
        let v = from_fn(|i| push[i] * b.factor.xyz[i]);
        b.linear.xyz = add(b.linear.xyz, scale(v, b.inv_mass));
        torque(b, cross(delta, v));
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN22btRotationalLimitMotor18solveAngularLimitsEfR9btVector3fP11btRigidBodyS3_")]
unsafe extern "C" fn solve_rotation(
    m: &mut Angular,
    dt: f32,
    axis: &V,
    jac: f32,
    a: *mut Rigid,
    b: *mut Rigid,
) -> f32 {
    if !m.enabled && m.limit == 0 {
        return 0.;
    }
    unsafe {
        let value = lich_bt_six_torque(m, dt, jac, axis, &(*a).angular.xyz, &(*b).angular.xyz);
        if value != 0. {
            let v = scale(*axis, value);
            torque(&mut *a, v);
            torque(&mut *b, neg(v))
        }
        value
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN25btTranslationalLimitMotor15solveLinearAxisEffR11btRigidBodyRK9btVector3S1_S4_iS4_S4_")]
unsafe extern "C" fn solve_linear(
    m: &mut Linear,
    dt: f32,
    jac: f32,
    a: *mut Rigid,
    x: &V,
    b: *mut Rigid,
    y: &V,
    i: i32,
    axis: &V,
    center: &V,
) -> f32 {
    let velocity = |b: &Rigid, r| add(b.linear.xyz, cross(b.angular.xyz, r));
    unsafe {
        let u = sub(*center, (*a).co.world.origin.xyz);
        let v = sub(*center, (*b).co.world.origin.xyz);
        let value = lich_bt_six_push(
            m,
            i,
            dt,
            jac,
            axis,
            x,
            y,
            &velocity(&*a, u),
            &velocity(&*b, v),
        );
        if value != 0. {
            let p = scale(*axis, value);
            impulse(&mut *a, p, u);
            impulse(&mut *b, neg(p), v);
        }
        value
    }
}

pub(in super::super::super) struct DrawInfo {
    pub a: Transform,
    pub b: Transform,
    pub angle: Vector,
    pub limits: [[f32; 2]; 3],
    pub linear: [Vector; 2],
}
pub(in super::super::super) unsafe fn draw_info(j: *const Joint) -> DrawInfo {
    unsafe {
        let p = &*j.cast::<Six>();
        DrawInfo {
            a: p.a,
            b: p.b,
            angle: p.angles,
            limits: std::array::from_fn(|i| [p.angular[i].lo, p.angular[i].hi]),
            linear: [p.linear.lo, p.linear.hi],
        }
    }
}

#[cfg(feature = "game")]
pub(in crate::physics) unsafe fn checkpoint(
    arc: &mut impl crate::physics::checkpoint::Archive,
    joint: *mut Joint,
) -> crate::physics::checkpoint::Result<()> {
    use crate::physics::checkpoint::Field;
    let s = unsafe { &mut *joint.cast::<Six>() };
    s.local_a.field(arc)?;
    s.local_b.field(arc)?;
    s.flags.field(arc)?;
    let l = &mut s.linear;
    l.lo.field(arc)?;
    l.hi.field(arc)?;
    l.softness.field(arc)?;
    l.damping.field(arc)?;
    l.restitution.field(arc)?;
    l.normal_cfm.field(arc)?;
    l.stop_erp.field(arc)?;
    l.stop_cfm.field(arc)?;
    l.target.field(arc)?;
    l.max_force.field(arc)?;
    l.accumulated.field(arc)?;
    l.enabled.field(arc)?;
    for m in &mut s.angular {
        m.lo.field(arc)?;
        m.hi.field(arc)?;
        m.target.field(arc)?;
        m.max_force.field(arc)?;
        m.max_limit.field(arc)?;
        m.damping.field(arc)?;
        m.softness.field(arc)?;
        m.normal_cfm.field(arc)?;
        m.stop_erp.field(arc)?;
        m.stop_cfm.field(arc)?;
        m.bounce.field(arc)?;
        m.enabled.field(arc)?;
    }
    Ok(())
}

#[cfg(feature = "game")]
pub(in crate::physics) unsafe fn rebuild_axes(joint: *mut Joint) {
    unsafe { transforms(&mut *joint.cast()) }
}

#[cfg(feature = "game")]
pub mod game {
    use super::*;
    use crate::physics::{game::aligned, joints::lich_bt_wrap};
    type Ptr = *mut u8;

    /// # Safety
    /// Supply two live rigid bodies and readable local frames. Both bodies
    /// must outlive the new caller-owned six-degree-of-freedom constraint.
    pub unsafe fn six_pair(a: Ptr, b: Ptr, x: Ptr, y: Ptr, use_a: bool) -> Ptr {
        let p = aligned::<Six>();
        unsafe { new(p, a.cast(), b.cast(), &*x.cast(), &*y.cast(), use_a) }
        p.cast()
    }

    /// # Safety
    /// Supply a live body and a readable local frame. The body must outlive
    /// the new caller-owned constraint against the world's fixed body.
    pub unsafe fn six_anchor(body: Ptr, frame: Ptr, use_a: bool) -> Ptr {
        let p = aligned::<Six>();
        unsafe { one(p, body.cast(), &*frame.cast(), use_a) }
        p.cast()
    }

    /// # Safety
    /// The constraint must remain live and unmoved during the borrow.
    pub unsafe fn frame_a(p: Ptr) -> Ptr {
        unsafe { (&raw mut (*p.cast::<Six>()).local_a).cast() }
    }

    /// # Safety
    /// The constraint must remain live and unmoved during the borrow.
    pub unsafe fn frame_b(p: Ptr) -> Ptr {
        unsafe { (&raw mut (*p.cast::<Six>()).local_b).cast() }
    }

    /// # Safety
    /// The constraint must remain live and unmoved during the borrow.
    pub unsafe fn linear_motor(p: Ptr) -> Ptr {
        unsafe { (&raw mut (*p.cast::<Six>()).linear).cast() }
    }

    /// # Safety
    /// The constraint must remain live and unmoved during the borrow.
    pub unsafe fn angular_motor(p: Ptr, i: i32) -> Ptr {
        assert!((0..3).contains(&i));
        unsafe { (&raw mut (*p.cast::<Six>()).angular[i as usize]).cast() }
    }

    /// # Safety
    /// Pass an initialized constraint and writable vector storage.
    pub unsafe fn axis(dst: Ptr, p: Ptr, i: i32) {
        assert!((0..3).contains(&i));
        unsafe { dst.cast::<Vector>().write(direction(&*p.cast(), i)) }
    }

    macro_rules! bounds {
        ($side:ident, $linear:ident, $get:ident, $set:ident) => {
            /// # Safety
            /// Pass an exclusive six-DOF constraint and a readable vector.
            pub unsafe fn $linear(p: Ptr, v: Ptr) {
                unsafe {
                    std::ptr::copy(
                        v.cast::<Vector>(),
                        &raw mut (*p.cast::<Six>()).linear.$side,
                        1,
                    )
                }
            }

            /// # Safety
            /// Pass an initialized six-DOF constraint and writable vector.
            /// As in Bullet, leave the destination's fourth lane alone.
            pub unsafe fn $get(p: Ptr, dst: Ptr) {
                for i in 0..3 {
                    unsafe {
                        dst.cast::<f32>()
                            .add(i)
                            .write((*p.cast::<Six>()).angular[i].$side);
                    }
                }
            }

            /// # Safety
            /// Pass an exclusive six-DOF constraint and a readable vector.
            pub unsafe fn $set(p: Ptr, v: Ptr) {
                for i in 0..3 {
                    unsafe {
                        let radians = v.cast::<f32>().add(i).read();
                        (*p.cast::<Six>()).angular[i].$side = lich_bt_wrap(radians);
                    }
                }
            }
        };
    }
    bounds!(lo, set_linear_min, angular_min, set_angular_min);
    bounds!(hi, set_linear_max, angular_max, set_angular_max);
}
