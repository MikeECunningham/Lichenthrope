// Altered Rust port of Bullet 2.89 btInternalEdgeUtility and the btHashInt
// map backing btTriangleInfoMap. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{Object, Pointers, Raw, field, read, store},
    bullet_array::{Array, method},
    mesh_bvh::striding,
    pair_cache::int_hash,
};
use super::*;
use std::ptr::{null, null_mut};
#[cfg(feature = "game")]
#[path = "game_edges.rs"]
pub mod game;

#[repr(C)]
struct Map {
    table: *const (),
    heads: Array<i32>,
    next: Array<i32>,
    values: Array<Info>,
    keys: Array<i32>,
    convex: f32,
    planar: f32,
    equal: f32,
    distance: f32,
    max_angle: f32,
    area: f32,
}
const _: () = assert!(size_of::<Map>() == 160 && std::mem::offset_of!(Map, convex) == 136);
impl Map {
    fn bucket(&self, key: i32) -> usize {
        int_hash(key as u32) as usize & (self.values.cap - 1) as usize
    }
    unsafe fn find(&self, key: i32) -> *mut Info {
        let b = self.bucket(key);
        unsafe {
            if let Some(&first) = self.heads.get(b) {
                let mut i = first;
                while (0..self.values.len).contains(&i) {
                    if self.keys.data.add(i as usize).read() == key {
                        return self.values.data.add(i as usize);
                    }
                    i = self.next.data.add(i as usize).read()
                }
            }
        }
        null_mut()
    }
    unsafe fn link(&mut self, i: i32) {
        unsafe {
            let key = self.keys.data.add(i as usize).read();
            let b = self.bucket(key);
            self.next
                .data
                .add(i as usize)
                .write(self.heads.data.add(b).replace(i))
        }
    }
    unsafe fn get(&mut self, key: i32) -> *mut Info {
        unsafe {
            let old = self.find(key);
            if !old.is_null() {
                return old;
            }
            let n = self.values.len;
            self.values.push(Info {
                flags: 0,
                angles: [std::f32::consts::TAU; 3],
            });
            self.keys.push(key);
            let size = self.values.cap;
            if self.heads.len < size {
                self.heads.resize_raw(size).write_bytes(0xff, size as usize);
                self.next.resize_raw(size).write_bytes(0xff, size as usize);
                for i in 0..n {
                    self.link(i)
                }
            }
            self.link(n);
            self.values.data.add(n as usize)
        }
    }
}
extern "C" fn info(map: Raw, key: i32) -> *mut Info {
    unsafe { (*map.cast::<Map>()).get(key) }
}
#[repr(C)]
struct Context {
    table: *const (),
    shape: Raw,
    map: *mut Map,
    query: *const Query,
}
type Process = unsafe extern "C" fn(Raw, Raw, &Vector, &Vector);

unsafe extern "C" fn connect(ctx: &Context, vertices: &[Vector; 3], part: i32, face: i32) {
    unsafe {
        lich_edges_connect(
            &*ctx.query,
            vertices,
            part,
            face,
            (*ctx.map).equal,
            (*ctx.map).planar,
            ctx.map.cast(),
            info,
        )
    }
}
extern "C" fn search(p: Raw, q: &Query) {
    static CONNECT: Pointers<3> = Pointers([null(), null(), connect as *const ()]);
    unsafe {
        let t = &*p.cast::<Context>();
        let mut cb = Context {
            table: CONNECT.0.as_ptr().cast(),
            shape: t.shape,
            map: t.map,
            query: q,
        };
        method::<Process>(t.shape, 16)(t.shape, (&raw mut cb).cast(), &q.minimum, &q.maximum)
    }
}
#[cfg(not(feature = "game"))]
unsafe extern "C" fn source(c: Raw, vertices: &[Vector; 3], part: i32, face: i32) {
    lich_edges_terrain(vertices, part, face, c, search)
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z13btClampNormalRK9btVector3S1_S1_fRS_")]
unsafe extern "C" fn clamp(
    edge: *const V,
    n: *const V,
    contact: *const V,
    angle: f32,
    out: *mut Vector,
) -> bool {
    unsafe { lich_edge_clamp(edge, n, contact, angle, out) != 0 }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_Z26btGenerateInternalEdgeInfoP22btBvhTriangleMeshShapeP17btTriangleInfoMap"))]
unsafe extern "C" fn from_mesh(shape: Raw, map: *mut Map) {
    unsafe {
        if !read::<Raw>(shape, 80).is_null() {
            return;
        }
        store(shape, 80, map);
        let mesh = read::<Object>(shape, 64);
        let scale = field(mesh.cast_mut(), 8);
        let mut ctx = Context {
            table: null(),
            shape,
            map,
            query: null(),
        };
        for part in 0..striding::parts(mesh) {
            let data = striding::lock(mesh, part, &*scale);
            let view = MeshPart {
                vertices: data.vertices,
                indices: data.faces,
                vertex_count: data.vertex_count,
                face_count: data.face_count,
                vertex_stride: data.vertex_stride,
                index_stride: data.index_stride,
                scalar_bytes: match data.vertex_type {
                    0 => 4,
                    1 => 8,
                    _ => 0,
                },
                index_bytes: match data.index_type {
                    2 => 4,
                    3 => 2,
                    5 => 1,
                    _ => 0,
                },
            };
            lich_edges_mesh(&view, &*scale.cast(), part, (&raw mut ctx).cast(), search);
            striding::unlock(mesh, part);
        }
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z26btGenerateInternalEdgeInfoP25btHeightfieldTerrainShapeP17btTriangleInfoMap")]
unsafe extern "C" fn from_field(shape: Raw, map: *mut Map) {
    static POINTS: Pointers<3> = Pointers([null(), null(), source as *const ()]);
    unsafe {
        if !read::<Raw>(shape, 208).is_null() {
            return;
        }
        store(shape, 208, map);
        let mut ctx = Context {
            table: POINTS.0.as_ptr().cast(),
            shape,
            map,
            query: null(),
        };
        method::<Process>(shape, 16)(
            shape,
            (&raw mut ctx).cast(),
            &Vector::new([-LARGE; 3]),
            &Vector::new([LARGE; 3]),
        );
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z27btNearestPointInLineSegmentRK9btVector3S1_S1_RS_")]
unsafe extern "C" fn nearest(
    p: *const Vector,
    a: *const Vector,
    b: *const Vector,
    out: *mut Vector,
) {
    unsafe { lich_edge_nearest(p, a, b, out) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z28btAdjustInternalEdgeContactsR15btManifoldPointPK24btCollisionObjectWrapperS3_iii")]
unsafe extern "C" fn adjust(
    cp: Raw,
    object: Object,
    _other: Object,
    part: i32,
    face: i32,
    flags: i32,
) {
    unsafe {
        let tri = read::<Raw>(object, 8);
        if read::<i32>(tri, 8) != 1 {
            return;
        }
        let shape = read::<Object>(read(object, 16), 200);
        let map: *const Map = match read::<i32>(shape, 8) {
            24 => read(shape, 208),
            22 => read(read(shape, 48), 80),
            21 => read(shape, 80),
            _ => return,
        };
        let Some(map) = map.as_ref() else { return };
        let Some(edge) = map.find(lich_edge_key(part, face)).as_ref() else {
            return;
        };
        let cfg = Settings {
            convex_epsilon: map.convex,
            distance: map.distance,
            max_angle: map.max_angle,
            flags,
        };
        lich_edges_adjust(
            &*field(tri, 80),
            edge,
            &cfg,
            &*read::<*const Transform>(object, 24),
            &mut *field(cp, 64),
            &mut *field(cp, 16),
            field(cp, 48),
            read(cp, 80),
            field(cp, 32),
        )
    }
}
#[test]
fn growing_map_keeps_first_insert_and_chains() {
    let mut map = Map {
        table: null(),
        heads: Array::default(),
        next: Array::default(),
        values: Array::default(),
        keys: Array::default(),
        convex: 0.,
        planar: 0.,
        equal: 0.,
        distance: 0.,
        max_angle: 0.,
        area: 0.,
    };
    unsafe {
        for i in -300..600 {
            (*map.get(i * 1013)).flags = i;
        }
        for i in (-300..600).rev() {
            assert_eq!((*map.get(i * 1013)).flags, i)
        }
        assert_eq!(map.values.len, 900);
        map.heads.clear();
        map.next.clear();
        map.keys.clear();
        map.values.clear();
    }
}
