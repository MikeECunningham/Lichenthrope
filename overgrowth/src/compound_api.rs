// Altered Rust translation of btCompoundShape.cpp (Bullet 2.89).
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, *},
    bullet_array::{Array, method, new_array},
    bullet_memory::release,
    dbvt::api as tree,
    shapes::{api as shape, lich_shape_cached_bounds},
};
use super::*;
use std::{
    ffi::c_char,
    ptr::{self, null_mut},
};
type Name = *const c_char;
#[repr(C)]
pub(in crate::physics) struct Compound {
    table: *const (),
    kind: i32,
    user: Raw,
    index: i32,
    pub(super) list: Array<Child>,
    local: Bounds,
    pub(super) tree: Raw,
    pub(super) revision: i32,
    margin: f32,
    scaling: Vector,
}
const _: () = {
    assert!(size_of::<Compound>() == 128 && size_of::<Child>() == 88);
    assert!(
        std::mem::offset_of!(Compound, list) == 32 && std::mem::offset_of!(Compound, tree) == 96
    );
};
bt_class!("15btCompoundShape","16btCollisionShape";18,shape::BASE;
    0=>destroy,1=>dispose,2=>bounds,6=>set_scale,7=>scale_local,8=>inertia,
    9=>name,11=>set_margin,12=>margin,13=>bytes,14=>serialize,16=>remove_all,17=>rebuild);

unsafe extern "C" fn query(p: Raw, t: &Transform, pair: &mut Bounds) {
    unsafe { *pair = shape::aabb(p, t) }
}
unsafe extern "C" fn insert(p: Raw, b: &Bounds, i: i32) -> Raw {
    unsafe { tree::insert(&mut *p.cast(), &*ptr::from_ref(b).cast(), i as usize as Raw).cast() }
}
unsafe extern "C" fn update(p: Raw, node: Raw, b: &Bounds) {
    unsafe {
        tree::update(
            &mut *p.cast(),
            node.cast(),
            &mut ptr::from_ref(b).cast::<dbvt::Volume>().read(),
        )
    }
}
unsafe extern "C" fn remove(p: Raw, node: Raw) {
    unsafe { tree::remove(&mut *p.cast(), node.cast()) }
}
unsafe extern "C" fn reindex(node: Raw, i: i32) {
    unsafe { (*node.cast::<dbvt::Node>()).child[0] = i as usize as *mut _ }
}
const OPS: TreeOps = TreeOps {
    bounds: query,
    insert,
    update,
    remove,
    reindex,
};
unsafe extern "C" fn get_child_scale(p: Raw, out: &mut Vector) {
    unsafe { *out = *method::<extern "C" fn(Raw) -> *const Vector>(p, 7)(p) }
}
unsafe extern "C" fn set_child_scale(p: Raw, s: &Vector) {
    unsafe { method::<extern "C" fn(Raw, &Vector)>(p, 6)(p, s) }
}
unsafe extern "C" fn child_inertia(p: Raw, m: f32, v: &mut Vector) {
    unsafe { method::<extern "C" fn(Raw, f32, *mut Vector)>(p, 8)(p, m, v) }
}

extern "C" fn set_margin(t: &mut Compound, m: f32) {
    t.margin = m
}
extern "C" fn margin(t: &Compound) -> f32 {
    t.margin
}
extern "C" fn scale_local(t: &Compound) -> &Vector {
    &t.scaling
}
extern "C" fn name(_t: Object) -> Name {
    c"Compound".as_ptr()
}
extern "C" fn bytes(_t: Object) -> i32 {
    32
}
unsafe fn invalidate(t: &mut Compound) {
    let p = ptr::from_mut(t).cast();
    unsafe { method::<extern "C" fn(Raw)>(p, 17)(p) }
}
#[unsafe(export_name = "_ZN15btCompoundShape13addChildShapeERK11btTransformP16btCollisionShape")]
pub(in crate::physics) unsafe extern "C" fn add_child(
    t: &mut Compound,
    pose: &Transform,
    shape: Raw,
) {
    t.revision = t.revision.wrapping_add(1);
    unsafe {
        let mut child = Child {
            transform: *pose,
            shape,
            kind: read(shape, 8),
            margin: method::<extern "C" fn(Raw) -> f32>(shape, 12)(shape),
            node: null_mut(),
        };
        lich_shape_compound_add(&OPS, t.tree, &mut child, t.list.len, &mut t.local);
        t.list.push(child)
    }
}
#[unsafe(export_name = "_ZN15btCompoundShape15setLocalScalingERK9btVector3")]
unsafe extern "C" fn set_scale(p: *mut Compound, next: *const Vector) {
    unsafe {
        let scale = *next;
        let t = &mut *p;
        lich_shape_compound_scale(
            &OPS,
            t.tree,
            t.list.data,
            t.list.len,
            &t.scaling,
            &scale,
            get_child_scale,
            set_child_scale,
        );
        t.scaling = scale;
        invalidate(t)
    }
}
#[unsafe(export_name = "_ZN15btCompoundShape16removeChildShapeEP16btCollisionShape")]
unsafe extern "C" fn remove_all(t: &mut Compound, p: Raw) {
    unsafe {
        t.list.len = lich_shape_compound_remove(
            &OPS,
            t.tree,
            t.list.data,
            t.list.len,
            -1,
            p,
            &mut t.revision,
        );
        invalidate(t)
    }
}
#[unsafe(export_name = "_ZN15btCompoundShape20recalculateLocalAabbEv")]
unsafe extern "C" fn rebuild(t: &mut Compound) {
    unsafe { lich_shape_compound_recalc(query, t.list.data, t.list.len, &mut t.local) }
}
#[unsafe(export_name = "_ZN15btCompoundShape20updateChildTransformEiRK11btTransformb")]
unsafe extern "C" fn set_child(t: &mut Compound, index: i32, pose: *const Transform, recalc: bool) {
    if (0..t.list.len).contains(&index) {
        unsafe {
            lich_shape_compound_update(&OPS, t.tree, t.list.data.add(index as usize), pose);
            if recalc {
                invalidate(t)
            }
        }
    }
}
#[unsafe(export_name = "_ZN15btCompoundShape23removeChildShapeByIndexEi")]
unsafe extern "C" fn remove_index(t: &mut Compound, index: i32) {
    if (0..t.list.len).contains(&index) {
        unsafe {
            t.list.len = lich_shape_compound_remove(
                &OPS,
                t.tree,
                t.list.data,
                t.list.len,
                index,
                null_mut(),
                &mut t.revision,
            )
        }
    }
}
#[unsafe(export_name = "_ZN15btCompoundShape26createAabbTreeFromChildrenEv")]
unsafe extern "C" fn build(t: &mut Compound) {
    if !t.tree.is_null() {
        return;
    }
    unsafe {
        let root = new_array(1);
        tree::create(root);
        t.tree = root.cast();
        lich_shape_compound_build(&OPS, t.tree, t.list.data, t.list.len)
    }
}
#[unsafe(export_name = "_ZN15btCompoundShapeC1Ebi")]
pub(in crate::physics) unsafe extern "C" fn init(p: *mut Compound, tree: bool, cap: i32) {
    unsafe {
        p.write(Compound {
            table: VIRTUALS,
            kind: 31,
            user: null_mut(),
            index: -1,
            list: Array::default(),
            local: [vector([LARGE; 3]), vector([-LARGE; 3])],
            tree: null_mut(),
            revision: 1,
            margin: 0.,
            scaling: vector([1.; 3]),
        });
        if tree {
            build(&mut *p)
        }
        (*p).list.reserve(cap)
    }
}
#[unsafe(export_name = "_ZN15btCompoundShapeC2Ebi")]
unsafe extern "C" fn init_base(p: *mut Compound, tree: bool, cap: i32) {
    unsafe { init(p, tree, cap) }
}
#[unsafe(export_name = "_ZN15btCompoundShapeD0Ev")]
unsafe extern "C" fn dispose(p: *mut Compound) {
    unsafe {
        destroy(&mut *p);
        release(p.cast())
    }
}
#[unsafe(export_name = "_ZN15btCompoundShapeD1Ev")]
unsafe extern "C" fn destroy(t: &mut Compound) {
    unsafe {
        if !t.tree.is_null() {
            tree::destroy(&mut *t.tree.cast());
            release(t.tree.cast())
        }
        t.list.clear()
    }
}
#[unsafe(export_name = "_ZN15btCompoundShapeD2Ev")]
unsafe extern "C" fn drop_base(t: &mut Compound) {
    unsafe { destroy(t) }
}
fn unit() -> Transform {
    Transform {
        rows: IDENTITY.map(vector),
        origin: vector(ZERO),
    }
}
#[unsafe(export_name = "_ZNK15btCompoundShape21calculateLocalInertiaEfR9btVector3")]
unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
    let mut v = vector(ZERO);
    unsafe {
        lich_shape_compound_inertia(&shape::aabb(p, &unit()), mass, &mut v);
        (*out).0 = v.0
    }
}
#[unsafe(export_name = "_ZNK15btCompoundShape31calculatePrincipalAxisTransformEPKfR11btTransformR9btVector3")]
unsafe extern "C" fn principal(
    t: &Compound,
    masses: *const f32,
    pose: *mut Transform,
    out: *mut Vector,
) {
    let mut frame = unit();
    let mut v = vector(ZERO);
    unsafe {
        lich_shape_compound_principal(
            child_inertia,
            t.list.data,
            t.list.len,
            masses,
            &mut frame,
            &mut v,
        );
        pose.write(frame);
        out.write(v)
    }
}
#[unsafe(export_name = "_ZNK15btCompoundShape7getAabbERK11btTransformR9btVector3S4_")]
unsafe extern "C" fn bounds(t: &Compound, pose: &Transform, lo: *mut Vector, hi: *mut Vector) {
    let p = ptr::from_ref(t).cast();
    let m = unsafe { method::<extern "C" fn(Object) -> f32>(p, 12)(p) };
    let mut pair = [vector(ZERO); 2];
    let local = if t.list.len > 0 { t.local } else { pair };
    lich_shape_cached_bounds(&local, m, pose, &mut pair);
    unsafe {
        lo.write(pair[0]);
        hi.write(pair[1])
    }
}
#[unsafe(export_name = "_ZNK15btCompoundShape9serializeEPvP12btSerializer")]
unsafe extern "C" fn serialize(t: &Compound, out: Raw, s: Raw) -> Name {
    unsafe {
        shape::base::serialize(ptr::from_ref(t).cast(), out, s);
        store(out, 16, null_mut::<c_void>());
        store(out, 24, t.list.len);
        store(out, 28, t.margin);
        if t.list.len > 0 {
            let (chunk, base) = allocate(s, 80, t.list.len);
            store(out, 16, unique(s, base));
            for (i, c) in read_slice(t.list.data, t.list.len).iter().enumerate() {
                let slot = base.add(i * 80);
                store(slot, 76, c.margin);
                store(slot, 64, unique(s, c.shape));
                if method::<extern "C" fn(Raw, Raw) -> Raw>(s, 6)(s, c.shape).is_null() {
                    let n = method::<extern "C" fn(Raw) -> i32>(c.shape, 13)(c.shape);
                    let (child, b) = allocate(s, n as usize, 1);
                    let ty =
                        method::<extern "C" fn(Raw, Raw, Raw) -> Name>(c.shape, 14)(c.shape, b, s);
                    finish(s, child, ty, b"SHAP", c.shape)
                }
                store(slot, 72, c.kind);
                store(slot, 0, c.transform)
            }
            finish(
                s,
                chunk,
                c"btCompoundShapeChildData".as_ptr(),
                b"ARAY",
                base,
            )
        }
    }
    c"btCompoundShapeData".as_ptr()
}
pub(in super::super) unsafe fn query_children(
    p: Raw,
    world: &Transform,
    from: &Transform,
    to: &Transform,
    cast: Raw,
    ctx: Raw,
    visit: extern "C" fn(Raw, i32, Raw, &Transform),
) {
    unsafe {
        let c = p.cast::<Compound>();
        if (*c).list.len == 0 {
            return;
        }
        let tree = (*c).tree;
        let root = if tree.is_null() {
            null_mut()
        } else {
            tree.cast::<*mut dbvt::Node>().read()
        };
        lich_world_children(
            (*c).list.data,
            (*c).list.len,
            root,
            world,
            from,
            to,
            cast,
            query,
            ctx,
            visit,
        )
    }
}
pub(in super::super) unsafe fn each_reverse(
    p: Object,
    t: &Transform,
    mut visit: impl FnMut(Object, &Transform),
) {
    unsafe {
        let c = p.cast::<Compound>();
        for i in (0..(*c).list.len as usize).rev() {
            let child = &*(*c).list.data.add(i);
            visit(child.shape, &compose(t, &child.transform))
        }
    }
}
