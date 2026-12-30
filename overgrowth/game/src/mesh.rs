//! Geometry from Source/Graphics/model.cpp, Wolfire Games LLC, Apache-2.0.
//! C++ owns the vectors. Their contents are lent to one invocation at a time.
//! No vector resize, asset lookup or graphics callback occurs while borrowed.
use crate::collision::{cross, dot, lich_line_facet, lich_sphere_line, normalize, sub};
use std::array::from_fn;
type V = [f32; 3];
type Face = [u32; 3];

#[repr(C)]
pub(crate) struct RawMesh {
    positions: *const V,
    count: usize,
    indices: *const Face,
    triangles: usize,
    tex: *const [f32; 2],
    tex_count: usize,
}
struct Mesh<'a> {
    positions: &'a [V],
    indices: &'a [Face],
    tex: &'a [[f32; 2]],
}

pub(crate) unsafe fn input<'a, T>(p: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(p, len) }
    }
}
pub(crate) unsafe fn output<'a, T>(p: *mut T, len: usize) -> &'a mut [T] {
    if len == 0 {
        &mut []
    } else {
        unsafe { std::slice::from_raw_parts_mut(p, len) }
    }
}
impl RawMesh {
    unsafe fn borrow(&self) -> Mesh<'_> {
        unsafe {
            Mesh {
                positions: input(self.positions, self.count),
                indices: input(self.indices, self.triangles),
                tex: input(self.tex, self.tex_count),
            }
        }
    }
}
fn edges([a, b, c]: [V; 3]) -> [V; 2] {
    [sub(b, a), sub(c, a)]
}
fn squared(v: V) -> f32 {
    dot(v, v)
}
impl Mesh<'_> {
    fn triangle(&self, face: Face) -> Option<[V; 3]> {
        let [i, j, k] = face.map(|id| id as usize);
        Some([
            *self.positions.get(i)?,
            *self.positions.get(j)?,
            *self.positions.get(k)?,
        ])
    }
    fn measure(&self, density: bool) -> f32 {
        let mut length = 0.;
        let mut texture = 0.;
        let mut samples = 0usize;
        for &face in self.indices {
            let Some(v) = self.triangle(face) else {
                continue;
            };
            for i in 0..3 {
                let j = (i + 1) % 3;
                let d = squared(sub(v[i], v[j])).sqrt();
                if d == 0. {
                    continue;
                }
                if density {
                    let Some(a) = self.tex.get(face[i] as usize) else {
                        continue;
                    };
                    let Some(b) = self.tex.get(face[j] as usize) else {
                        continue;
                    };
                    let (s, t) = (a[0] - b[0], a[1] - b[1]);
                    texture += (s * s + t * t).sqrt();
                }
                length += d;
                samples += 1;
            }
        }
        if density {
            texture / length
        } else {
            length / samples as f32
        }
    }
    fn normals(&self, faces: &mut [V], mut vertices: Option<&mut [V]>) {
        if let Some(out) = vertices.as_mut() {
            out.fill([0.; 3]);
        }
        for (&face, normal) in self.indices.iter().zip(faces) {
            *normal = [0.; 3];
            let Some(v) = self.triangle(face) else {
                continue;
            };
            let [a, b] = edges(v);
            let raw = cross(a, b);
            // calcFaceNormals returns the unnormalized cross product.
            // calcNormals uses its magnitude to weight each vertex.
            *normal = if let Some(out) = vertices.as_mut() {
                for index in face {
                    let target = &mut out[index as usize];
                    *target = from_fn(|k| target[k] + raw[k]);
                }
                normalize(raw)
            } else {
                raw
            };
        }
        if let Some(out) = vertices {
            for n in out {
                *n = normalize(*n);
            }
        }
    }
    fn tangents(&self, normals: &[V], s: &mut [V], t: &mut [V]) {
        s.fill([0.; 3]);
        t.fill([0.; 3]);
        // The old OpenMP critical section did not specify the order in
        // which faces landed on a shared vertex. Reduce in index order.
        for &face in self.indices {
            let Some(v) = self.triangle(face) else {
                continue;
            };
            if face.iter().any(|&i| i as usize >= self.tex.len()) {
                continue;
            }
            let [a, b, c] = face.map(|i| self.tex[i as usize]);
            let (s1, s2, t1, t2) = (b[0] - a[0], c[0] - a[0], b[1] - a[1], c[1] - a[1]);
            let denom = s1 * t2 - s2 * t1;
            let r = if denom != 0. { 1. / denom } else { 99999. };
            let [e1, e2] = edges(v);
            let ds: V = from_fn(|k| (t2 * e1[k] - t1 * e2[k]) * r);
            let dt: V = from_fn(|k| (s1 * e2[k] - s2 * e1[k]) * r);
            for idx in face.map(|i| i as usize) {
                s[idx] = from_fn(|k| s[idx][k] + ds[k]);
                t[idx] = from_fn(|k| t[idx][k] + dt[k]);
            }
        }
        for dst in [s, t] {
            for (v, &n) in dst.iter_mut().zip(normals) {
                let projection = dot(n, *v);
                *v = normalize(from_fn(|i| v[i] - n[i] * projection));
            }
        }
    }
    fn nearest(&self, normals: &[V], a: &V, b: &V) -> Option<(usize, V, V)> {
        let mut nearest = None;
        let mut end = *b;
        let mut best = 0.;
        let mut point = [0.; 3];
        for (index, (&face, n)) in self.indices.iter().zip(normals).enumerate() {
            let Some([p, q, r]) = self.triangle(face) else {
                continue;
            };
            // Both original model entry points use the two-sided test.
            if lich_line_facet(a, &end, &p, &q, &r, Some(n), false, &mut point) == 1 {
                let d = squared(sub(point, *a));
                if nearest.is_none() || d < best {
                    best = d;
                    nearest = Some((index, point, *n));
                    end = point;
                }
            }
        }
        nearest
    }
}
fn bounds(positions: &[V]) -> [V; 3] {
    let mut low = positions.first().copied().unwrap_or_default();
    let mut high = low;
    for p in positions {
        for k in 0..3 {
            if p[k] < low[k] {
                low[k] = p[k]
            }
            if p[k] > high[k] {
                high[k] = p[k]
            }
        }
    }
    [low, high, from_fn(|k| (low[k] + high[k]) / 2.)]
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_bounds(
    p: *mut V,
    count: usize,
    center: bool,
    low: &mut V,
    high: &mut V,
    mid: &mut V,
) {
    let positions = unsafe { output(p, count) };
    if center {
        for v in &mut *positions {
            *v = sub(*v, *mid);
        }
    }
    [*low, *high, *mid] = bounds(positions);
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_radius(p: *const V, count: usize, origin: &V) -> f32 {
    unsafe { input(p, count) }
        .iter()
        .map(|&v| squared(sub(*origin, v)))
        .fold(0., f32::max)
        .sqrt()
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_measure(m: &RawMesh, density: bool) -> f32 {
    unsafe { m.borrow() }.measure(density)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_normals(
    m: &RawMesh,
    faces: *mut V,
    vertices: *mut V,
    normalize_faces: bool,
) {
    let view = unsafe { m.borrow() };
    view.normals(
        unsafe { output(faces, m.triangles) },
        normalize_faces.then(|| unsafe { output(vertices, m.count) }),
    )
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_tangents(
    m: &RawMesh,
    n: *const V,
    len: usize,
    s: *mut V,
    t: *mut V,
) {
    unsafe {
        m.borrow()
            .tangents(input(n, len), output(s, m.count), output(t, m.count))
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_hit(
    m: &RawMesh,
    n: *const V,
    len: usize,
    origin: &V,
    radius: f32,
    a: &V,
    b: &V,
    p: &mut V,
    normal: &mut V,
) -> i32 {
    if lich_sphere_line(a, b, origin, radius, None) == 0 {
        return -1;
    }
    if let Some((idx, point, surface)) = unsafe { m.borrow().nearest(input(n, len), a, b) } {
        *p = point;
        *normal = surface;
        idx as i32
    } else {
        -1
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_mesh_compact(p: *mut Face, len: usize) -> usize {
    let indices = unsafe { output(p, len) };
    let mut count = 0;
    for i in 0..len {
        let [a, b, c] = indices[i];
        if a != b && a != c && b != c {
            indices[count] = indices[i];
            count += 1;
        }
    }
    count
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_mesh_back_to_front(
    p: *mut Face,
    len: usize,
    v: *const V,
    count: usize,
    camera: &V,
) {
    let positions = unsafe { input(v, count) };
    let indices = unsafe { output(p, len) };
    let mut ranked = Vec::with_capacity(len);
    for &face in indices.iter() {
        let [a, b, c] = face.map(|i| positions.get(i as usize).copied().unwrap_or_default());
        let center = from_fn(|i| (a[i] + b[i] + c[i]) / 3.);
        ranked.push((squared(sub(center, *camera)), face));
    }
    // Equal-depth faces keep their incoming order across platforms.
    ranked.sort_by(|x, y| y.0.total_cmp(&x.0));
    for (dst, (_, face)) in indices.iter_mut().zip(ranked) {
        *dst = face;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TRI: [V; 3] = [[0., 0., 0.], [2., 0., 0.], [0., 3., 0.]];
    #[test]
    fn face_and_vertex_outputs_use_different_lengths() {
        let m = Mesh {
            positions: &TRI,
            indices: &[[0, 1, 2], [1, 1, 2]],
            tex: &[[0., 0.], [2., 0.], [0., 3.]],
        };
        let mut f = [[0.; 3]; 2];
        m.normals(&mut f, None);
        assert_eq!(f, [[0., 0., 6.], [0.; 3]]);
        let mut n = [[0.; 3]; 3];
        m.normals(&mut f, Some(&mut n));
        assert_eq!(n, [[0., 0., 1.]; 3]);
        assert_eq!(f[0], n[0]);
        let (mut s, mut t) = ([[0.; 3]; 3], [[0.; 3]; 3]);
        m.tangents(&n, &mut s, &mut t);
        assert_eq!(s, [[1., 0., 0.]; 3]);
        assert_eq!(t, [[0., 1., 0.]; 3]);
        assert_eq!(m.measure(true), 1.);
        assert_eq!(bounds(&TRI)[2], [1., 1.5, 0.]);
    }
    #[test]
    fn hit_uses_nearest_and_retains_first_face_on_tie() {
        let m = Mesh {
            positions: &TRI,
            indices: &[[0, 1, 2], [0, 1, 2]],
            tex: &[],
        };
        let start = [0.4, 0.4, -1.];
        let end = [0.4, 0.4, 1.];
        let (id, p, _) = m.nearest(&[[0., 0., 1.]; 2], &start, &end).unwrap();
        assert_eq!(id, 0);
        assert_eq!(p, [0.4, 0.4, 0.]);
    }
    #[test]
    fn compaction_drops_repeated_indices_in_place() {
        let mut indices = [[1, 2, 2], [1, 2, 3], [4, 4, 4], [3, 2, 1]];
        assert_eq!(unsafe { lich_mesh_compact(indices.as_mut_ptr(), 4) }, 2);
        assert_eq!(indices[..2], [[1, 2, 3], [3, 2, 1]]);
    }
}
