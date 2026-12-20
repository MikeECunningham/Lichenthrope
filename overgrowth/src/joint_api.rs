// Altered Rust port of Bullet 2.89 btTypedConstraint and btPoint2PointConstraint.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, save_name, store, unique},
    bullet_memory::release,
    dynamics::bodies::{self, Rigid},
};
use super::*;
use std::{
    ffi::c_char,
    ptr::{self, null, null_mut},
    sync::OnceLock,
};
type Name = *const c_char;
#[repr(C)]
pub(in super::super) struct Joint {
    pub table: *const (),
    pub kind: i32,
    pub user_kind: i32,
    pub user: Raw,
    pub breaking: f32,
    pub enabled: bool,
    pub feedback: bool,
    pub iterations: i32,
    pub a: *mut Rigid,
    pub b: *mut Rigid,
    pub applied: f32,
    pub size: f32,
    pub report: Raw,
}
const _: () = assert!(size_of::<Joint>() == 72 && std::mem::offset_of!(Joint, a) == 40);
impl Joint {
    pub(in super::super) fn new(table: *const (), kind: i32, a: *mut Rigid, b: *mut Rigid) -> Self {
        Self {
            table,
            kind,
            user_kind: -1,
            user: usize::MAX as Raw,
            breaking: f32::MAX,
            enabled: true,
            feedback: false,
            iterations: -1,
            a,
            b,
            applied: 0.,
            size: 0.05,
            report: null_mut(),
        }
    }
    pub(in super::super) unsafe fn pair(&self) -> (&Rigid, &Rigid) {
        unsafe { (&*self.a, &*self.b) }
    }
}
bt_class!("17btTypedConstraint";11,[];0=>null::<()>(),1=>null::<()>(),2=>ignore,3=>setup,6=>obsolete,9=>bytes::<64>,10=>serialize);
pub(in super::super) extern "C" fn ignore(_p: Raw) {}
extern "C" fn setup(_p: Raw, _rows: Raw, _a: i32, _b: i32, _step: f32) {}
extern "C" fn obsolete(_p: Raw, _a: Raw, _b: Raw, _step: f32) {}
pub(in super::super) extern "C" fn bytes<const N: i32>(_p: Object) -> i32 {
    N
}
pub(in super::super) unsafe extern "C" fn dispose(p: Raw) {
    unsafe { release(p.cast()) }
}
#[unsafe(export_name = "_ZN17btTypedConstraint12getFixedBodyEv")]
pub(in super::super) extern "C" fn fixed() -> *mut Rigid {
    // Keep the anchor at a stable address for process lifetime. Initialize
    // it once, never race other islands by writing its zero mass on reads.
    static BODY: OnceLock<usize> = OnceLock::new();
    *BODY.get_or_init(|| unsafe {
        let p = Box::into_raw(Box::<Rigid>::new_uninit()).cast::<Rigid>();
        bodies::rigid::basic(p, 0., null_mut(), null_mut(), &Vector::new([0.; 3]));
        p as usize
    }) as *mut Rigid
}
#[unsafe(export_name = "_ZN17btTypedConstraint14getMotorFactorEfffff")]
extern "C" fn factor(_p: Object, p: f32, lo: f32, hi: f32, v: f32, t: f32) -> f32 {
    lich_bt_motor_factor(p, lo, hi, v, t)
}
#[unsafe(export_name = "_ZN17btTypedConstraintC1E21btTypedConstraintTypeR11btRigidBody")]
unsafe extern "C" fn one(p: *mut Joint, kind: i32, a: *mut Rigid) {
    unsafe { two(p, kind, a, fixed()) }
}
#[unsafe(export_name = "_ZN17btTypedConstraintC1E21btTypedConstraintTypeR11btRigidBodyS2_")]
unsafe extern "C" fn two(p: *mut Joint, kind: i32, a: *mut Rigid, b: *mut Rigid) {
    unsafe { p.write(Joint::new(VIRTUALS, kind, a, b)) }
}
#[unsafe(export_name = "_ZN17btTypedConstraintC2E21btTypedConstraintTypeR11btRigidBody")]
unsafe extern "C" fn one_base(p: *mut Joint, kind: i32, a: *mut Rigid) {
    unsafe { one(p, kind, a) }
}
#[unsafe(export_name = "_ZN17btTypedConstraintC2E21btTypedConstraintTypeR11btRigidBodyS2_")]
unsafe extern "C" fn two_base(p: *mut Joint, kind: i32, a: *mut Rigid, b: *mut Rigid) {
    unsafe { two(p, kind, a, b) }
}
#[unsafe(export_name = "_ZNK17btTypedConstraint9serializeEPvP12btSerializer")]
pub(in super::super) unsafe extern "C" fn serialize(j: &Joint, out: Raw, s: Raw) -> Name {
    let p = ptr::from_ref(j).cast();
    unsafe {
        store(out, 0, unique(s, j.a.cast()));
        store(out, 8, unique(s, j.b.cast()));
        store(out, 16, save_name(s, p));
        store(
            out,
            24,
            [j.kind, j.user_kind, j.user as i32, i32::from(j.feedback)],
        );
        store(out, 40, [j.applied, j.size]);
        let disabled = [j.a, j.b]
            .into_iter()
            .any(|b| bodies::find(&(*b).constraints, p.cast_mut()).is_some());
        store(out, 48, [i32::from(disabled), j.iterations]);
        store(out, 56, j.breaking);
        store(out, 60, i32::from(j.enabled))
    }
    c"btTypedConstraintFloatData".as_ptr()
}
#[repr(C)]
struct Limit {
    center: f32,
    half: f32,
    softness: f32,
    bias: f32,
    relaxation: f32,
    correction: f32,
    sign: f32,
    solve: bool,
}
#[unsafe(export_name = "_ZN14btAngularLimit3setEfffff")]
extern "C" fn set(l: &mut Limit, lo: f32, hi: f32, s: f32, b: f32, r: f32) {
    lich_bt_angular_range(lo, hi, &mut l.center, &mut l.half);
    l.softness = s;
    l.bias = b;
    l.relaxation = r
}
#[unsafe(export_name = "_ZN14btAngularLimit4testEf")]
extern "C" fn test(l: &mut Limit, a: f32) {
    l.solve = lich_bt_angular_test(a, l.center, l.half, &mut l.correction, &mut l.sign) != 0
}
#[unsafe(export_name = "_ZNK14btAngularLimit3fitERf")]
extern "C" fn fit(l: &Limit, a: &mut f32) {
    *a = lich_bt_angular_fit(*a, l.center, l.half)
}
#[unsafe(export_name = "_ZNK14btAngularLimit6getLowEv")]
extern "C" fn low(l: &Limit) -> f32 {
    lich_bt_wrap(l.center - l.half)
}
#[unsafe(export_name = "_ZNK14btAngularLimit7getHighEv")]
extern "C" fn high(l: &Limit) -> f32 {
    lich_bt_wrap(l.center + l.half)
}
#[unsafe(export_name = "_ZNK14btAngularLimit8getErrorEv")]
extern "C" fn error(l: &Limit) -> f32 {
    l.correction * l.sign
}

// Bullet's obsolete impulse path still builds these rows when asked. It
// computes world-space pivot positions before subtracting the origin.
#[derive(Clone, Copy)]
#[repr(C)]
pub(in super::super) struct Jacobian {
    linear: Vector,
    angular_a: Vector,
    angular_b: Vector,
    weighted_a: Vector,
    weighted_b: Vector,
    diagonal: f32,
}
pub(in super::super) fn point(t: &Transform, p: V) -> V {
    add(apply(rows(&t.basis), p), t.origin.xyz)
}
pub(in super::super) fn offset(t: &Transform, p: V) -> V {
    sub(point(t, p), t.origin.xyz)
}
pub(in super::super) fn jacobian(
    a: &Rigid,
    b: &Rigid,
    axis: V,
    anchors: Option<(V, V)>,
) -> Jacobian {
    let (linear, pa, pb) = if let Some((ra, rb)) = anchors {
        (axis, cross(ra, axis), cross(rb, neg(axis)))
    } else {
        ([0.; 3], axis, neg(axis))
    };
    let va = apply(transpose(rows(&a.co.world.basis)), pa);
    let vb = apply(transpose(rows(&b.co.world.basis)), pb);
    let wa = from_fn(|i| a.inv_local.xyz[i] * va[i]);
    let wb = from_fn(|i| b.inv_local.xyz[i] * vb[i]);
    let diagonal = if anchors.is_some() {
        a.inv_mass + dot(wa, va) + b.inv_mass + dot(wb, vb)
    } else {
        dot(wa, va) + dot(wb, vb)
    };
    Jacobian {
        linear: Vector::new(linear),
        angular_a: Vector::new(va),
        angular_b: Vector::new(vb),
        weighted_a: Vector::new(wa),
        weighted_b: Vector::new(wb),
        diagonal,
    }
}
pub(in super::super) mod point_joint {
    #[cfg(feature = "game")]
    pub(in crate::physics) unsafe fn checkpoint(
        arc: &mut impl crate::physics::checkpoint::Archive,
        joint: *mut Joint,
    ) -> crate::physics::checkpoint::Result<()> {
        use crate::physics::checkpoint::Field;
        let p = unsafe { &mut *joint.cast::<Point>() };
        p.pa.field(arc)?;
        p.pb.field(arc)?;
        p.flags.field(arc)?;
        p.erp.field(arc)?;
        p.cfm.field(arc)?;
        p.old.field(arc)?;
        p.tau.field(arc)?;
        p.damping.field(arc)?;
        p.clamp.field(arc)
    }

    pub(in super::super::super) unsafe fn pivots(j: *const Joint) -> [Vector; 2] {
        unsafe {
            let p = j.cast::<Point>();
            [(*p).pa, (*p).pb]
        }
    }
    use super::*;
    #[repr(C)]
    struct Point {
        joint: Joint,
        jac: MaybeUninit<[Jacobian; 3]>,
        pa: Vector,
        pb: Vector,
        flags: i32,
        erp: f32,
        cfm: f32,
        old: bool,
        tau: f32,
        damping: f32,
        clamp: f32,
    }
    const _: () = assert!(size_of::<Point>() == 384 && std::mem::offset_of!(Point, pa) == 324);
    bt_class!("23btPoint2PointConstraint","17btTypedConstraint";11,super::SLOTS;
        0=>ignore,1=>dispose,2=>build,4=>count,5=>rows_for,7=>set_param,8=>get_param,9=>bytes::<96>,10=>save);
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint13buildJacobianEv")]
    unsafe extern "C" fn build(p: &mut Point) {
        p.joint.applied = 0.;
        let (a, b) = unsafe { p.joint.pair() };
        let anchors = (offset(&a.co.world, p.pa.xyz), offset(&b.co.world, p.pb.xyz));
        p.jac.write(from_fn(|i| {
            let mut axis = [0.; 3];
            axis[i] = 1.;
            jacobian(a, b, axis, Some(anchors))
        }));
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint18getInfo1NonVirtualEPN17btTypedConstraint17btConstraintInfo1E")]
    unsafe extern "C" fn base_count(p: &Point, out: *mut [i32; 2]) {
        unsafe { out.write(if p.old { [0, 0] } else { [3, 3] }) }
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint18getInfo2NonVirtualEPN17btTypedConstraint17btConstraintInfo2ERK11btTransformS5_")]
    extern "C" fn fill(p: &Point, r: &mut Rows, a: &Transform, b: &Transform) {
        lich_bt_point(
            r, a, b, &p.pa.xyz, &p.pb.xyz, p.flags, p.erp, p.cfm, p.clamp, p.damping,
        )
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint8getInfo1EPN17btTypedConstraint17btConstraintInfo1E")]
    unsafe extern "C" fn count(p: &Point, out: *mut [i32; 2]) {
        unsafe { base_count(p, out) }
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint8getInfo2EPN17btTypedConstraint17btConstraintInfo2E")]
    unsafe extern "C" fn rows_for(p: &Point, r: &mut Rows) {
        let (a, b) = unsafe { p.joint.pair() };
        fill(p, r, &a.co.world, &b.co.world)
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint8setParamEifi")]
    extern "C" fn set_param(p: &mut Point, num: i32, v: f32, axis: i32) {
        if axis == -1 {
            match num {
                1 | 2 => {
                    p.flags |= 1;
                    p.erp = v
                }
                3 | 4 => {
                    p.flags |= 2;
                    p.cfm = v
                }
                _ => {}
            }
        }
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraint9updateRHSEf")]
    extern "C" fn rhs(_p: Raw, _dt: f32) {}
    #[unsafe(export_name = "_ZN23btPoint2PointConstraintC1ER11btRigidBodyRK9btVector3")]
    unsafe extern "C" fn world(p: *mut Point, a: *mut Rigid, x: &Vector) {
        unsafe { both(p, a, fixed(), x, &Vector::new(point(&(*a).co.world, x.xyz))) }
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraintC1ER11btRigidBodyS1_RK9btVector3S4_")]
    unsafe extern "C" fn both(p: *mut Point, a: *mut Rigid, b: *mut Rigid, x: &Vector, y: &Vector) {
        unsafe {
            p.write(Point {
                joint: Joint::new(VIRTUALS, 3, a, b),
                jac: MaybeUninit::uninit(),
                pa: *x,
                pb: *y,
                flags: 0,
                erp: 0.,
                cfm: 0.,
                old: false,
                tau: 0.3,
                damping: 1.,
                clamp: 0.,
            })
        }
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraintC2ER11btRigidBodyRK9btVector3")]
    unsafe extern "C" fn world_base(p: *mut Point, a: *mut Rigid, x: &Vector) {
        unsafe { world(p, a, x) }
    }
    #[unsafe(export_name = "_ZN23btPoint2PointConstraintC2ER11btRigidBodyS1_RK9btVector3S4_")]
    unsafe extern "C" fn both_base(
        p: *mut Point,
        a: *mut Rigid,
        b: *mut Rigid,
        x: &Vector,
        y: &Vector,
    ) {
        unsafe { both(p, a, b, x, y) }
    }
    #[unsafe(export_name = "_ZNK23btPoint2PointConstraint8getParamEii")]
    extern "C" fn get_param(p: &Point, num: i32, axis: i32) -> f32 {
        match (axis, num) {
            (-1, 1 | 2) => p.erp,
            (-1, 3 | 4) => p.cfm,
            _ => f32::MAX,
        }
    }
    unsafe extern "C" fn save(p: &Point, out: Raw, s: Raw) -> Name {
        unsafe {
            serialize(&p.joint, out, s);
            store(out, 64, [p.pa, p.pb])
        }
        c"btPoint2PointConstraintFloatData".as_ptr()
    }
    #[cfg(feature = "game")]
    pub mod game {
        use super::*;
        use crate::physics::game::aligned;
        type Ptr = *mut u8;

        /// # Safety
        /// Supply a live rigid body and a local pivot. The result is owned
        /// by the caller. The body must outlive the constraint.
        pub unsafe fn point_anchor(a: Ptr, x: Ptr) -> Ptr {
            let p = aligned::<Point>();
            unsafe { world(p, a.cast(), &*x.cast()) }
            p.cast()
        }

        /// # Safety
        /// Supply two live rigid bodies and their local pivots. The result
        /// is owned by the caller. Both bodies must outlive the constraint.
        pub unsafe fn point_pair(a: Ptr, b: Ptr, x: Ptr, y: Ptr) -> Ptr {
            let p = aligned::<Point>();
            unsafe { both(p, a.cast(), b.cast(), &*x.cast(), &*y.cast()) }
            p.cast()
        }

        /// # Safety
        /// Pass an exclusive point constraint and a readable pivot vector.
        pub unsafe fn set_pivot_b(p: Ptr, position: Ptr) {
            unsafe {
                std::ptr::copy(
                    position.cast::<Vector>(),
                    &raw mut (*p.cast::<Point>()).pb,
                    1,
                )
            }
        }
    }
}
#[path = "hinge_api.rs"]
pub(in super::super) mod pivot;
pub(in super::super) const BASE: [*const (); 11] = SLOTS;
