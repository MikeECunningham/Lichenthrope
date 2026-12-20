// Altered Rust port of Bullet 2.89 btHingeConstraint.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::*;
#[repr(C)]
struct Pivot {
    j: Joint,
    linear: MaybeUninit<[Jacobian; 3]>,
    angular: MaybeUninit<[Jacobian; 3]>,
    a: Transform,
    b: Transform,
    target: f32,
    max: f32,
    limit: Limit,
    k: f32,
    limit_impulse: f32,
    angle: f32,
    reference: f32,
    angular_only: bool,
    powered: bool,
    old: bool,
    offset: bool,
    reverse: bool,
    motor_impulse: f32,
    flags: i32,
    cfm: f32,
    erp: f32,
    stop_cfm: f32,
    stop_erp: f32,
}
const _: () = assert!(size_of::<Pivot>() == 792 && std::mem::offset_of!(Pivot, flags) == 772);
bt_class!("17btHingeConstraint","17btTypedConstraint";12,super::SLOTS;0=>ignore,1=>dispose,2=>build,4=>count,
    5=>fill,7=>set_param,8=>get_param,9=>bytes::<232>,10=>save,11=>flags);
impl Pivot {
    fn new(a: *mut Rigid, b: *mut Rigid, fa: Transform, fb: Transform, reverse: bool) -> Self {
        Self {
            j: Joint::new(VIRTUALS, 4, a, b),
            linear: MaybeUninit::uninit(),
            angular: MaybeUninit::uninit(),
            a: fa,
            b: fb,
            target: 0.,
            max: 0.,
            limit: Limit {
                center: 0.,
                half: -1.,
                softness: 0.9,
                bias: 0.3,
                relaxation: 1.,
                correction: 0.,
                sign: 0.,
                solve: false,
            },
            k: 0.,
            limit_impulse: 0.,
            angle: 0.,
            reference: if reverse { -1. } else { 1. },
            angular_only: false,
            powered: false,
            old: false,
            offset: true,
            reverse,
            motor_impulse: 0.,
            flags: 0,
            cfm: 0.,
            erp: 0.,
            stop_cfm: 0.,
            stop_erp: 0.,
        }
    }
    unsafe fn around(
        a: *mut Rigid,
        b: *mut Rigid,
        pa: &Vector,
        ax: &Vector,
        other: Option<(&Vector, &Vector)>,
        reverse: bool,
    ) -> Self {
        let (mut first, mut second) = (MaybeUninit::uninit(), MaybeUninit::uninit());
        unsafe {
            lich_bt_hinge_frames(
                &(*a).co.world,
                pa,
                &ax.xyz,
                other.map(|v| v.0),
                other.map(|v| &v.1.xyz),
                &mut first,
                &mut second,
            );
            Self::new(a, b, first.assume_init(), second.assume_init(), reverse)
        }
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC1ER11btRigidBodyRK11btTransformb")]
unsafe extern "C" fn anchored(p: *mut Pivot, a: *mut Rigid, t: &Transform, rev: bool) {
    unsafe {
        let mut other = *t;
        other.origin = Vector::new(point(&(*a).co.world, t.origin.xyz));
        p.write(Pivot::new(a, fixed(), *t, other, rev))
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC1ER11btRigidBodyRK9btVector3S4_b")]
unsafe extern "C" fn anchor_axis(
    p: *mut Pivot,
    a: *mut Rigid,
    x: &Vector,
    axis: &Vector,
    rev: bool,
) {
    unsafe { p.write(Pivot::around(a, fixed(), x, axis, None, rev)) }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC1ER11btRigidBodyS1_RK11btTransformS4_b")]
unsafe extern "C" fn paired(
    p: *mut Pivot,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Transform,
    y: &Transform,
    rev: bool,
) {
    unsafe { p.write(Pivot::new(a, b, *x, *y, rev)) }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC1ER11btRigidBodyS1_RK9btVector3S4_S4_S4_b")]
unsafe extern "C" fn axes(
    p: *mut Pivot,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Vector,
    y: &Vector,
    u: &Vector,
    v: &Vector,
    rev: bool,
) {
    unsafe { p.write(Pivot::around(a, b, x, u, Some((y, v)), rev)) }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC2ER11btRigidBodyRK11btTransformb")]
unsafe extern "C" fn anchored_base(p: *mut Pivot, a: *mut Rigid, t: &Transform, rev: bool) {
    unsafe { anchored(p, a, t, rev) }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC2ER11btRigidBodyRK9btVector3S4_b")]
unsafe extern "C" fn axis_base(p: *mut Pivot, a: *mut Rigid, x: &Vector, u: &Vector, rev: bool) {
    unsafe { anchor_axis(p, a, x, u, rev) }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC2ER11btRigidBodyS1_RK11btTransformS4_b")]
unsafe extern "C" fn paired_base(
    p: *mut Pivot,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Transform,
    y: &Transform,
    rev: bool,
) {
    unsafe { paired(p, a, b, x, y, rev) }
}
#[unsafe(export_name = "_ZN17btHingeConstraintC2ER11btRigidBodyS1_RK9btVector3S4_S4_S4_b")]
unsafe extern "C" fn axes_base(
    p: *mut Pivot,
    a: *mut Rigid,
    b: *mut Rigid,
    x: &Vector,
    y: &Vector,
    u: &Vector,
    v: &Vector,
    rev: bool,
) {
    unsafe { axes(p, a, b, x, y, u, v, rev) }
}
#[unsafe(export_name = "_ZN17btHingeConstraint13buildJacobianEv")]
unsafe extern "C" fn build(p: &mut Pivot) {
    if !p.old {
        return;
    }
    p.j.applied = 0.;
    p.motor_impulse = 0.;
    unsafe {
        let (a, b) = (&*p.j.a, &*p.j.b);
        let ta = &a.co.world;
        let tb = &b.co.world;
        if !p.angular_only {
            let x = point(ta, p.a.origin.xyz);
            let y = point(tb, p.b.origin.xyz);
            let delta = sub(y, x);
            let n = if dot(delta, delta) > f32::EPSILON {
                unit(delta)
            } else {
                [1., 0., 0.]
            };
            let (s, t) = plane(n);
            let anchors = Some((sub(x, ta.origin.xyz), sub(y, tb.origin.xyz)));
            p.linear
                .write([n, s, t].map(|axis| jacobian(a, b, axis, anchors)));
        }
        let z = column(&p.a, 2);
        let (x, y) = plane(z);
        let axes = [x, y, z].map(|n| apply(rows(&ta.basis), n));
        p.angular.write(axes.map(|axis| jacobian(a, b, axis, None)));
        p.limit_impulse = 0.;
        test_limit(p, ta, tb);
        let k = |b: &Rigid| dot(axes[2], apply(transpose(rows(&b.tensor)), axes[2]));
        p.k = 1. / (k(a) + k(b));
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraint13getHingeAngleERK11btTransformS2_")]
extern "C" fn angle(p: &Pivot, a: &Transform, b: &Transform) -> f32 {
    lich_bt_hinge_angle(a, b, &p.a, &p.b, p.reference)
}
#[unsafe(export_name = "_ZN17btHingeConstraint13getHingeAngleEv")]
unsafe extern "C" fn current(p: &Pivot) -> f32 {
    let (a, b) = unsafe { p.j.pair() };
    angle(p, &a.co.world, &b.co.world)
}
#[unsafe(export_name = "_ZN17btHingeConstraint14setMotorTargetERK12btQuaternionf")]
unsafe extern "C" fn rotate_to(p: &mut Pivot, q: &Quaternion, dt: f32) {
    unsafe { target(p, lich_bt_hinge_target(&p.a.basis, &p.b.basis, q), dt) }
}
#[unsafe(export_name = "_ZN17btHingeConstraint14setMotorTargetEff")]
unsafe extern "C" fn target(p: &mut Pivot, mut value: f32, dt: f32) {
    fit(&p.limit, &mut value);
    p.target = lich_bt_hinge_velocity(value, unsafe { current(p) }, dt)
}
impl Pivot {
    unsafe fn rows(
        &self,
        r: &mut Rows,
        a: &Transform,
        b: &Transform,
        va: &Vector,
        vb: &Vector,
        offset: bool,
    ) {
        let l = &self.limit;
        let (ra, rb) = unsafe { self.j.pair() };
        let h = Hinge {
            inv_a: ra.inv_mass,
            inv_b: rb.inv_mass,
            reference: self.reference,
            angle: if self.powered { self.angle } else { 0. },
            lo: low(l),
            hi: high(l),
            target: if self.powered { self.target } else { 0. },
            impulse: if self.powered { self.max } else { 0. },
            correction: l.correction,
            bounce: l.relaxation,
            bias: l.bias,
            normal_cfm: self.cfm,
            normal_erp: self.erp,
            stop_cfm: self.stop_cfm,
            stop_erp: self.stop_erp,
            flags: self.flags,
            offset,
            angular_only: self.angular_only,
            powered: self.powered,
            limited: l.solve,
        };
        lich_bt_hinge(r, &h, a, b, &self.a, &self.b, &va.xyz, &vb.xyz)
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraint16getInfo2InternalEPN17btTypedConstraint17btConstraintInfo2ERK11btTransformS5_RK9btVector3S8_")]
unsafe extern "C" fn classic(
    p: &Pivot,
    r: &mut Rows,
    a: &Transform,
    b: &Transform,
    va: &Vector,
    vb: &Vector,
) {
    unsafe { p.rows(r, a, b, va, vb, false) }
}
#[unsafe(export_name = "_ZN17btHingeConstraint18getInfo1NonVirtualEPN17btTypedConstraint17btConstraintInfo1E")]
unsafe extern "C" fn count_all(p: &Pivot, out: *mut [i32; 2]) {
    unsafe { out.write(if p.old { [0; 2] } else { [6, 0] }) }
}
#[unsafe(export_name = "_ZN17btHingeConstraint18getInfo2NonVirtualEPN17btTypedConstraint17btConstraintInfo2ERK11btTransformS5_RK9btVector3S8_")]
unsafe extern "C" fn direct(
    p: &mut Pivot,
    r: &mut Rows,
    a: &Transform,
    b: &Transform,
    va: &Vector,
    vb: &Vector,
) {
    test_limit(p, a, b);
    unsafe { p.rows(r, a, b, va, vb, false) }
}
#[unsafe(export_name = "_ZN17btHingeConstraint32getInfo2InternalUsingFrameOffsetEPN17btTypedConstraint17btConstraintInfo2ERK11btTransformS5_RK9btVector3S8_")]
unsafe extern "C" fn shifted(
    p: &Pivot,
    r: &mut Rows,
    a: &Transform,
    b: &Transform,
    va: &Vector,
    vb: &Vector,
) {
    unsafe { p.rows(r, a, b, va, vb, true) }
}
#[unsafe(export_name = "_ZN17btHingeConstraint8getInfo1EPN17btTypedConstraint17btConstraintInfo1E")]
unsafe extern "C" fn count(p: &mut Pivot, out: *mut [i32; 2]) {
    unsafe {
        if p.old {
            return out.write([0; 2]);
        }
        test_limit(p, &(*p.j.a).co.world, &(*p.j.b).co.world);
        let n = 5 + i32::from(p.limit.solve || p.powered);
        out.write([n, 6 - n])
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraint8getInfo2EPN17btTypedConstraint17btConstraintInfo2E")]
unsafe extern "C" fn fill(p: &Pivot, r: &mut Rows) {
    unsafe {
        let (a, b) = p.j.pair();
        p.rows(
            r,
            &a.co.world,
            &b.co.world,
            &a.angular,
            &b.angular,
            p.offset,
        )
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraint8setParamEifi")]
extern "C" fn set_param(p: &mut Pivot, n: i32, v: f32, axis: i32) {
    if matches!(axis, -1 | 5) {
        match n {
            1 => {
                p.flags |= 8;
                p.erp = v
            }
            2 => {
                p.flags |= 2;
                p.stop_erp = v
            }
            3 => {
                p.flags |= 4;
                p.cfm = v
            }
            4 => {
                p.flags |= 1;
                p.stop_cfm = v
            }
            _ => {}
        }
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraint9setFramesERK11btTransformS2_")]
unsafe extern "C" fn frames(p: *mut Pivot, x: *const Transform, y: *const Transform) {
    unsafe {
        (*p).a = *x;
        (*p).b = *y;
        super::super::super::bullet_array::method::<extern "C" fn(*mut Pivot)>(p.cast(), 2)(p)
    }
}
#[unsafe(export_name = "_ZN17btHingeConstraint9testLimitERK11btTransformS2_")]
extern "C" fn test_limit(p: &mut Pivot, a: &Transform, b: &Transform) {
    p.angle = angle(p, a, b);
    test(&mut p.limit, p.angle)
}
#[unsafe(export_name = "_ZN17btHingeConstraint9updateRHSEf")]
extern "C" fn rhs(_p: Raw, _dt: f32) {}
#[unsafe(export_name = "_ZNK17btHingeConstraint8getParamEii")]
extern "C" fn get_param(p: &Pivot, n: i32, axis: i32) -> f32 {
    if !matches!(axis, -1 | 5) {
        return 0.;
    }
    match n {
        1 => p.erp,
        2 => p.stop_erp,
        3 => p.cfm,
        4 => p.stop_cfm,
        _ => 0.,
    }
}
extern "C" fn flags(p: &Pivot) -> i32 {
    p.flags
}
unsafe extern "C" fn save(p: &Pivot, out: Raw, s: Raw) -> Name {
    unsafe {
        serialize(&p.j, out, s);
        store(out, 64, [p.a, p.b]);
        store(
            out,
            192,
            [p.reverse as i32, p.angular_only as i32, p.powered as i32],
        );
        let l = &p.limit;
        store(
            out,
            204,
            [
                p.target,
                p.max,
                low(l),
                high(l),
                l.softness,
                l.bias,
                l.relaxation,
            ],
        );
    }
    c"btHingeConstraintFloatData".as_ptr()
}
mod accumulated {
    use super::*;
    #[repr(C)]
    struct Accumulated {
        hinge: Pivot,
        total: f32,
    }
    bt_class!("33btHingeAccumulatedAngleConstraint","17btHingeConstraint";12,super::SLOTS;4=>rows);
    #[unsafe(export_name = "_ZN33btHingeAccumulatedAngleConstraint24getAccumulatedHingeAngleEv")]
    unsafe extern "C" fn get(h: &mut Accumulated) -> f32 {
        h.total = lich_bt_accumulate(h.total, unsafe { current(&h.hinge) });
        h.total
    }
    #[unsafe(export_name = "_ZN33btHingeAccumulatedAngleConstraint24setAccumulatedHingeAngleEf")]
    extern "C" fn set(h: &mut Accumulated, value: f32) {
        h.total = value
    }
    #[unsafe(export_name = "_ZN33btHingeAccumulatedAngleConstraint8getInfo1EPN17btTypedConstraint17btConstraintInfo1E")]
    unsafe extern "C" fn rows(h: &mut Accumulated, out: *mut [i32; 2]) {
        unsafe {
            get(h);
            count(&mut h.hinge, out)
        }
    }
}

pub(in super::super::super) unsafe fn draw_info(
    j: *const Joint,
) -> ([Transform; 2], [f32; 2], bool) {
    unsafe {
        let p = &*j.cast::<Pivot>();
        (
            [p.a, p.b],
            [low(&p.limit), high(&p.limit)],
            p.limit.half > 0.,
        )
    }
}

#[cfg(feature = "game")]
pub(in crate::physics) unsafe fn checkpoint(
    arc: &mut impl crate::physics::checkpoint::Archive,
    joint: *mut Joint,
) -> crate::physics::checkpoint::Result<()> {
    use crate::physics::checkpoint::Field;
    let s = unsafe { &mut *joint.cast::<Pivot>() };
    s.a.field(arc)?;
    s.b.field(arc)?;
    s.target.field(arc)?;
    s.max.field(arc)?;
    s.powered.field(arc)?;
    Ok(())
}

#[cfg(feature = "game")]
pub mod game {
    use super::*;
    use crate::physics::game::aligned;
    type Ptr = *mut u8;

    /// # Safety
    /// Supply live bodies and two local pivots and axes. Both bodies must
    /// outlive the new caller-owned hinge.
    pub unsafe fn hinge(a: Ptr, b: Ptr, x: Ptr, y: Ptr, u: Ptr, v: Ptr) -> Ptr {
        let p = aligned::<Pivot>();
        unsafe {
            axes(
                p,
                a.cast(),
                b.cast(),
                &*x.cast(),
                &*y.cast(),
                &*u.cast(),
                &*v.cast(),
                false,
            )
        }
        p.cast()
    }

    /// # Safety
    /// The hinge must remain alive and unmoved during the borrow.
    pub unsafe fn hinge_frame(p: Ptr) -> Ptr {
        unsafe { (&raw mut (*p.cast::<Pivot>()).a).cast() }
    }

    /// # Safety
    /// Supply an exclusive live hinge. The SDK uses the centered limit
    /// representation and these default softness, bias and relaxation terms.
    pub unsafe fn hinge_limit(p: Ptr, low: f32, high: f32) {
        unsafe { super::super::set(&mut (*p.cast::<Pivot>()).limit, low, high, 0.9, 0.3, 1.) }
    }
}
