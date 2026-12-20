// Altered port of Bullet 2.89 btHeightfieldTerrainShape. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw},
    bullet_array::{Array, method},
    bullet_memory::release,
    shapes::api::{CONCAVE, init_concave},
};
use super::*;
use std::{mem::MaybeUninit, ptr};

#[repr(C)]
pub(in super::super) struct Terrain {
    base: [MaybeUninit<u8>; 32],
    lo: Vector,
    hi: Vector,
    origin: Vector,
    width: i32,
    length: i32,
    min: f32,
    max: f32,
    span_x: f32,
    span_y: f32,
    factor: f32,
    data: *const u8,
    kind: i32,
    flip: bool,
    diamond: bool,
    zigzag: bool,
    winding: bool,
    up: i32,
    scaling: Vector,
    grid: Array<Range>,
    cols: i32,
    rows: i32,
    chunk: i32,
    user: i32,
    value: f32,
    info: Raw,
}
const _: () = {
    assert!(size_of::<Terrain>() == 216);
    assert!(std::mem::offset_of!(Terrain, grid) == 152);
    assert!(std::mem::offset_of!(Terrain, scaling) == 132);
};
bt_class!("25btHeightfieldTerrainShape","14btConcaveShape";18,CONCAVE;
    0=>destroy,1=>dispose,2=>aabb,6=>scale_local,7=>scaling,8=>inertia,9=>name,
    16=>triangles,17=>sample);

impl Terrain {
    fn field(&self) -> Field {
        let p = ptr::from_ref(self).cast();
        Field {
            terrain: p,
            sample: unsafe { method(p, 17) },
            lo: self.lo,
            hi: self.hi,
            origin: self.origin,
            scaling: self.scaling,
            width: self.width,
            length: self.length,
            up: self.up,
            flip: self.flip as i32,
            diamond: self.diamond as i32,
            zigzag: self.zigzag as i32,
            winding: self.winding as i32,
        }
    }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShape10initializeEiiPKvfffi14PHY_ScalarTypeb")]
unsafe extern "C" fn setup(
    p: *mut Terrain,
    width: i32,
    length: i32,
    data: *const u8,
    factor: f32,
    min: f32,
    max: f32,
    up: i32,
    kind: i32,
    flip: bool,
) {
    unsafe {
        let t = &mut *p;
        t.width = width;
        t.length = length;
        t.data = data;
        t.factor = factor;
        t.min = min;
        t.max = max;
        t.up = up;
        t.span_x = (width - 1) as f32;
        t.span_y = (length - 1) as f32;
        t.kind = kind;
        t.flip = flip;
        t.diamond = false;
        t.zigzag = false;
        t.winding = false;
        t.scaling = Vector::new([1.; 3]);
        t.cols = 0;
        t.rows = 0;
        t.chunk = 0;
        lich_hf_bounds(
            t.span_x,
            t.span_y,
            min,
            max,
            up,
            &mut t.lo,
            &mut t.hi,
            &mut t.origin,
        );
    }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeC1EiiPKvfffi14PHY_ScalarTypeb")]
unsafe extern "C" fn init(
    p: *mut Terrain,
    w: i32,
    h: i32,
    data: *const u8,
    k: f32,
    lo: f32,
    hi: f32,
    up: i32,
    kind: i32,
    flip: bool,
) {
    unsafe {
        p.write_bytes(0, 1);
        init_concave(p.cast(), VIRTUALS, 24);
        (*p).grid = Array::default();
        (*p).user = -1;
        setup(p, w, h, data, k, lo, hi, up, kind, flip)
    }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeC2EiiPKvfffi14PHY_ScalarTypeb")]
unsafe extern "C" fn base(
    p: *mut Terrain,
    w: i32,
    h: i32,
    data: *const u8,
    k: f32,
    lo: f32,
    hi: f32,
    up: i32,
    kind: i32,
    flip: bool,
) {
    unsafe { init(p, w, h, data, k, lo, hi, up, kind, flip) }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeC1EiiPKvfibb")]
unsafe extern "C" fn legacy(
    p: *mut Terrain,
    w: i32,
    h: i32,
    data: *const u8,
    hi: f32,
    up: i32,
    float: bool,
    flip: bool,
) {
    unsafe {
        init(
            p,
            w,
            h,
            data,
            hi / 65535.,
            0.,
            hi,
            up,
            if float { 0 } else { 5 },
            flip,
        )
    }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeC2EiiPKvfibb")]
unsafe extern "C" fn old_base(
    p: *mut Terrain,
    w: i32,
    h: i32,
    data: *const u8,
    hi: f32,
    up: i32,
    float: bool,
    flip: bool,
) {
    unsafe { legacy(p, w, h, data, hi, up, float, flip) }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShape15setLocalScalingERK9btVector3")]
extern "C" fn scale_local(t: &mut Terrain, s: &Vector) {
    t.scaling = *s
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShape16buildAcceleratorEi")]
unsafe extern "C" fn build(t: &mut Terrain, chunk: i32) {
    unsafe {
        if chunk <= 0 {
            return clear(t);
        }
        let w = lich_hf_chunks(t.width, chunk);
        let h = lich_hf_chunks(t.length, chunk);
        t.chunk = chunk;
        if (t.cols, t.rows) != (w, h) {
            clear(t);
            t.cols = w;
            t.rows = h
        }
        let Some(size) = w.checked_mul(h).filter(|n| *n > 0) else {
            return;
        };
        let grid = t.grid.resize_raw(size);
        lich_hf_build(&t.field(), chunk, grid)
    }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShape16clearAcceleratorEv")]
unsafe extern "C" fn clear(t: &mut Terrain) {
    unsafe { t.grid.clear() }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeD0Ev")]
unsafe extern "C" fn dispose(p: *mut Terrain) {
    unsafe {
        destroy(p);
        release(p.cast())
    }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeD1Ev")]
unsafe extern "C" fn destroy(p: *mut Terrain) {
    unsafe { clear(&mut *p) }
}
#[unsafe(export_name = "_ZN25btHeightfieldTerrainShapeD2Ev")]
unsafe extern "C" fn drop_base(p: *mut Terrain) {
    unsafe { destroy(p) }
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape14performRaycastEP18btTriangleCallbackRK9btVector3S4_")]
pub(in super::super) unsafe extern "C" fn raycast(t: &Terrain, cb: Raw, a: &Vector, b: &Vector) {
    let ranges = if t.grid.len == 0 {
        ptr::null()
    } else {
        t.grid.data.cast_const()
    };
    unsafe { lich_hf_raycast(&t.field(), a, b, cb, method(cb, 2), ranges, t.chunk) }
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape15getLocalScalingEv")]
extern "C" fn scaling(t: &Terrain) -> &Vector {
    &t.scaling
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape17quantizeWithClampEPiRK9btVector3i")]
unsafe extern "C" fn quantize(t: &Terrain, out: *mut [i32; 3], p: &Vector, _max: i32) {
    unsafe { lich_hf_quantize(&t.field(), p, out) }
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
unsafe extern "C" fn triangles(t: &Terrain, cb: Raw, a: &Vector, b: &Vector) {
    lich_hf_triangles(&t.field(), a, b, cb, unsafe { method(cb, 2) })
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape21calculateLocalInertiaEfR9btVector3")]
unsafe extern "C" fn inertia(_t: &Terrain, _mass: f32, out: *mut Vector) {
    unsafe { out.write(Vector::new([0.; 3])) }
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape22getRawHeightFieldValueEii")]
unsafe extern "C" fn sample(t: &Terrain, x: i32, z: i32) -> f32 {
    unsafe { lich_hf_raw(t.data, t.kind, t.factor, t.width, x, z) }
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape7getAabbERK11btTransformR9btVector3S4_")]
unsafe extern "C" fn aabb(t: &Terrain, transform: &Transform, lo: *mut Vector, hi: *mut Vector) {
    let f = t.field();
    unsafe {
        let margin = method::<extern "C" fn(Object) -> f32>(f.terrain, 12)(f.terrain);
        lich_hf_aabb(&f, transform, margin, lo, hi)
    }
}
#[unsafe(export_name = "_ZNK25btHeightfieldTerrainShape9getVertexEiiR9btVector3")]
unsafe extern "C" fn vertex(t: &Terrain, x: i32, z: i32, out: *mut Vector) {
    unsafe { lich_hf_vertex(&t.field(), x, z, out) }
}
extern "C" fn name(_t: Object) -> *const std::ffi::c_char {
    c"HEIGHTFIELD".as_ptr()
}
