// Altered Rust port of btTriangleMesh (Bullet 2.89).
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::*;
#[repr(C)]
struct Triangles {
    base: Mesh,
    padded: Array<Vector>,
    packed: Array<f32>,
    wide: Array<u32>,
    narrow: Array<u16>,
    wide_indices: bool,
    padded_vertices: bool,
    threshold: f32,
}
const _: () = assert!(size_of::<Triangles>() == 240);
bt_class!("14btTriangleMesh", super::buffers::INFO;15,buffers::SLOTS;
0=>destroy,1=>dispose,8=>reserve_vertices,9=>reserve_indices);
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btTriangleMeshC1Ebb")]
unsafe extern "C" fn init(p: *mut Triangles, wide: bool, padded: bool) {
    let mut meshes = Array::default();
    unsafe {
        meshes.push(Indexed {
            index_type: if wide { INTEGER } else { SHORT },
            face_stride: if wide { 12 } else { 6 },
            vertex_stride: if padded { 16 } else { 12 },
            ..Indexed::EMPTY
        });
        p.write(Triangles {
            base: Mesh {
                table: VIRTUALS,
                scale: Vector::new([1.; 3]),
                meshes,
                padding: [MaybeUninit::uninit(); 2],
                cached: 0,
                min: MaybeUninit::uninit(),
                max: MaybeUninit::uninit(),
            },
            padded: Array::default(),
            packed: Array::default(),
            wide: Array::default(),
            narrow: Array::default(),
            wide_indices: wide,
            padded_vertices: padded,
            threshold: 0.,
        });
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btTriangleMeshC2Ebb")]
unsafe extern "C" fn init_base(p: *mut Triangles, w: bool, padded: bool) {
    unsafe { init(p, w, padded) }
}
unsafe extern "C" fn destroy(p: &mut Triangles) {
    unsafe {
        p.narrow.clear();
        p.wide.clear();
        p.packed.clear();
        p.padded.clear();
        p.base.meshes.clear()
    }
}
unsafe extern "C" fn dispose(p: *mut Triangles) {
    unsafe {
        destroy(&mut *p);
        release(p.cast())
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK14btTriangleMesh15getNumTrianglesEv")]
extern "C" fn count(p: &Triangles) -> i32 {
    (if p.wide_indices {
        p.wide.len
    } else {
        p.narrow.len
    }) / 3
}

unsafe extern "C" fn reserve_indices(p: &mut Triangles, n: i32) {
    unsafe {
        (*p.base.meshes.data).faces = if p.wide_indices {
            p.wide.reserve(n);
            p.wide.data.cast()
        } else {
            p.narrow.reserve(n);
            p.narrow.data.cast()
        };
    }
}

unsafe extern "C" fn reserve_vertices(p: &mut Triangles, n: i32) {
    unsafe {
        (*p.base.meshes.data).vertices = if p.padded_vertices {
            p.padded.reserve(n);
            p.padded.data.cast()
        } else {
            p.packed.reserve(n);
            p.packed.data.cast()
        };
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btTriangleMesh8addIndexEi")]
unsafe extern "C" fn add_index(p: &mut Triangles, i: i32) {
    unsafe {
        (*p.base.meshes.data).faces = if p.wide_indices {
            p.wide.push(i as u32);
            p.wide.data.cast()
        } else {
            p.narrow.push(i as u16);
            p.narrow.data.cast()
        };
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btTriangleMesh15findOrAddVertexERK9btVector3b")]
unsafe extern "C" fn add_vertex(p: &mut Triangles, v: &Vector, weld: bool) -> i32 {
    unsafe {
        let mesh = &mut *p.base.meshes.data;
        let n = mesh.vertex_count;
        if weld {
            for i in 0..n as usize {
                let [x, y, z] = mesh
                    .vertices
                    .add(i * mesh.vertex_stride as usize)
                    .cast::<[f32; 3]>()
                    .read();
                let a = x - v.0[0];
                let b = y - v.0[1];
                let c = z - v.0[2];
                if a * a + b * b + c * c <= p.threshold {
                    return i as i32;
                }
            }
        }
        mesh.vertex_count += 1;
        mesh.vertices = if p.padded_vertices {
            p.padded.push(*v);
            p.padded.data.cast()
        } else {
            for f in v.0 {
                p.packed.push(f)
            }
            p.packed.data.cast()
        };
        n
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btTriangleMesh11addTriangleERK9btVector3S2_S2_b")]
unsafe extern "C" fn add(p: &mut Triangles, a: &Vector, b: &Vector, c: &Vector, weld: bool) {
    unsafe {
        (*p.base.meshes.data).count += 1;
        for v in [a, b, c] {
            let i = add_vertex(p, v, weld);
            add_index(p, i)
        }
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN14btTriangleMesh18addTriangleIndicesEiii")]
unsafe extern "C" fn indices(p: &mut Triangles, a: i32, b: i32, c: i32) {
    unsafe {
        (*p.base.meshes.data).count += 1;
        for i in [a, b, c] {
            add_index(p, i)
        }
    }
}
