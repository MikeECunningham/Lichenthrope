// Altered Rust port of btConvexPolyhedron.cpp, Bullet 2.89.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_array::{Array, new_array},
    bullet_memory::release,
    dynamics,
};
use super::*;
#[repr(C)]
pub(in super::super) struct Face {
    pub(in super::super) indices: Array<i32>,
    pub(in super::super) plane: Plane,
}
#[repr(C)]
pub(in super::super) struct Hull {
    pub(in super::super) table: *const (),
    pub(in super::super) vertices: Array<Vector>,
    pub(in super::super) faces: Array<Face>,
    pub(in super::super) edges: Array<Vector>,
    pub(in super::super) center: MaybeUninit<Vector>,
    pub(in super::super) extents: MaybeUninit<Vector>,
    pub(in super::super) radius: MaybeUninit<f32>,
    pub(in super::super) sum: MaybeUninit<Vector>,
    pub(in super::super) span: MaybeUninit<Vector>,
}
const _: () = assert!(size_of::<Hull>() == 176 && size_of::<Face>() == 48);
bt_table!("18btConvexPolyhedron";destroy,dispose);
impl Hull {
    pub(in super::super) unsafe fn create() -> *mut Self {
        unsafe {
            let p = new_array(1);
            new(p);
            p
        }
    }
    pub(in super::super) unsafe fn copy_from(&mut self, src: &Self) {
        unsafe {
            self.vertices.replace(src.vertices.data, src.vertices.len);
            self.edges.replace(src.edges.data, src.edges.len);
            for i in 0..self.faces.len {
                (*self.faces.data.add(i as usize)).indices.clear()
            }
            self.faces.len = 0;
            for f in array(src.faces.data, src.faces.len) {
                let mut indices = Array::default();
                indices.replace(f.indices.data, f.indices.len);
                self.faces.push(Face {
                    indices,
                    plane: f.plane,
                })
            }
        }
        self.center = src.center;
        self.extents = src.extents;
        self.sum = src.sum;
        self.span = src.span;
        self.radius = src.radius;
    }
}
pub(in super::super) extern "C" fn vertices(
    p: *mut c_void,
    data: *const dynamics::Vector,
    len: i32,
) {
    unsafe { (*p.cast::<Hull>()).vertices.replace(data.cast(), len) }
}
pub(in super::super) extern "C" fn face(p: *mut c_void, data: *const i32, len: i32, plane: &Plane) {
    unsafe {
        let mut indices = Array::default();
        indices.replace(data, len);
        (*p.cast::<Hull>()).faces.push(Face {
            indices,
            plane: *plane,
        })
    }
}
unsafe extern "C" fn read(p: *const c_void, i: i32) -> RawFace {
    let f = unsafe { &*(*p.cast::<Hull>()).faces.data.add(i as usize) };
    RawFace {
        indices: f.indices.data,
        count: f.indices.len,
        plane: f.plane,
    }
}
unsafe extern "C" fn append(p: *mut c_void, data: *const Vector, count: usize) {
    unsafe {
        let edges = &mut (*p.cast::<Hull>()).edges;
        for i in 0..count {
            edges.push(*data.add(i))
        }
    }
}
unsafe fn measure_hull(h: *mut Hull, add: Option<Append>) {
    let mut result = MaybeUninit::uninit();
    unsafe {
        lich_polyhedron_initialize(
            h.cast(),
            (*h).vertices.data,
            (*h).vertices.len,
            (*h).edges.data,
            (*h).edges.len,
            (*h).faces.len,
            read,
            add,
            result.as_mut_ptr(),
        );
        let b = result.assume_init();
        (*h).center.write(b.center);
        (*h).extents.write(b.extents);
        (*h).radius.write(b.radius);
        (*h).sum.write(b.sum);
        (*h).span.write(b.span);
    }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedron10initializeEv")]
pub(in super::super) unsafe extern "C" fn init(h: *mut Hull) {
    unsafe { measure_hull(h, Some(append)) }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedron11initialize2Ev")]
pub(in super::super) unsafe extern "C" fn init_bounds(h: *mut Hull) {
    unsafe { measure_hull(h, None) }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedronC1Ev")]
unsafe extern "C" fn new(h: *mut Hull) {
    unsafe {
        h.write(Hull {
            table: VIRTUALS,
            vertices: Array::default(),
            faces: Array::default(),
            edges: Array::default(),
            center: MaybeUninit::uninit(),
            extents: MaybeUninit::uninit(),
            radius: MaybeUninit::uninit(),
            sum: MaybeUninit::uninit(),
            span: MaybeUninit::uninit(),
        })
    }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedronC2Ev")]
unsafe extern "C" fn new_base(h: *mut Hull) {
    unsafe { new(h) }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedronD0Ev")]
pub(in super::super) unsafe extern "C" fn dispose(h: *mut Hull) {
    unsafe {
        destroy(&mut *h);
        release(h.cast())
    }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedronD1Ev")]
unsafe extern "C" fn destroy(h: &mut Hull) {
    unsafe {
        h.edges.clear();
        for i in 0..h.faces.len {
            (*h.faces.data.add(i as usize)).indices.clear()
        }
        h.faces.clear();
        h.vertices.clear()
    }
}
#[unsafe(export_name = "_ZN18btConvexPolyhedronD2Ev")]
unsafe extern "C" fn destroy_base(h: &mut Hull) {
    unsafe { destroy(h) }
}
#[unsafe(export_name = "_ZNK18btConvexPolyhedron15testContainmentEv")]
unsafe extern "C" fn test(h: &Hull) -> bool {
    unsafe {
        lich_polyhedron_contains(
            std::ptr::from_ref(h).cast(),
            h.faces.len,
            read,
            h.center.assume_init_ref(),
            h.extents.assume_init_ref(),
        )
    }
}
#[unsafe(export_name = "_ZNK18btConvexPolyhedron7projectERK11btTransformRK9btVector3RfS6_RS3_S7_")]
unsafe extern "C" fn project(
    h: &Hull,
    t: &Transform,
    d: &Vector,
    min: *mut f32,
    max: *mut f32,
    near: *mut Vector,
    far: *mut Vector,
) {
    unsafe { lich_polyhedron_project(h.vertices.data, h.vertices.len, t, d, min, max, near, far) }
}
