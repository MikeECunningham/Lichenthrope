//! Source/Graphics/terrain.cpp, Wolfire Games LLC, Apache-2.0.
//! The terrain asset owns the heightmap, texture handles and model vectors.
//! A patch only contains face IDs, ordered exactly as in the source mesh.
use crate::collision::{cross, lich_barycentric, normalize, sub};
use crate::mesh::{input, output};
use std::{array::from_fn, collections::BTreeMap};
#[cfg(any(lich_reference, not(lich_client)))]
use std::ffi::c_void;
type V = [f32; 3];
type Face = [u32; 3];
type Tex = [f32; 2];

#[cfg(any(lich_reference, not(lich_client)))]
#[unsafe(export_name = "lich_terrain_vertices")]
unsafe extern "C" fn fixture_vertices(out:*mut V,n:usize,src:*const c_void, height:extern "C" fn(*const c_void,i32,i32)->f32) {
    unsafe { lich_terrain_vertices(out,n,|x,z|height(src,x,z)) }
}

pub(crate) unsafe fn lich_terrain_vertices(out:*mut V,n:usize,height:impl Fn(i32,i32)->f32) {
    if n == 0 {
        return;
    }
    let scale = 512. / n as f32;
    let coord = |i: usize| (i as i32 - (n / 2) as i32) as f32 * 2. * scale;
    let positions = unsafe { output(out, n * n) };
    for (x, row) in positions.chunks_exact_mut(n).enumerate() {
        for (z, p) in row.iter_mut().enumerate() {
            *p = [
                coord(x),
                height(x as i32, z as i32) * 0.1 * 2.,
                coord(z),
            ];
        }
    }
}
#[cfg_attr(any(lich_reference, not(lich_client)), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_terrain_faces(out: *mut [Face; 2], n: usize) {
    if n < 2 {
        return;
    }
    let indices = unsafe { output(out, (n - 1) * (n - 1)) };
    for (i, row) in indices.chunks_exact_mut(n - 1).enumerate() {
        for (j, quad) in row.iter_mut().enumerate() {
            let a = (i + j * n) as u32;
            let b = a + n as u32;
            *quad = [[a, a + 1, b + 1], [a, b + 1, b]];
        }
    }
}
#[cfg_attr(any(lich_reference, not(lich_client)), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_terrain_texture(
    vertices: *const V,
    len: usize,
    size: f32,
    uv: *mut Tex,
    second: *mut Tex,
) {
    let (vertices, uv, second) =
        unsafe { (input(vertices, len), output(uv, len), output(second, len)) };
    for ((&[x, _, z], tex), detail) in vertices.iter().zip(uv).zip(second) {
        *tex = [x / size + 0.5, z / size + 0.5];
        *detail = [x, z];
    }
}

fn mark_doubles(faces: &mut [Face], normals: &[V]) {
    let mut first = BTreeMap::new();
    let mut counts = BTreeMap::new();
    let mut candidates = Vec::new();
    for (i, &tri) in faces.iter().enumerate() {
        let mut key = tri;
        key.sort_unstable();
        for (idx, v) in key.iter().enumerate() {
            if idx == 0 || key[idx - 1] != *v {
                *counts.entry(*v).or_insert(0usize) += 1;
            }
        }
        let entry = first.entry(key).or_insert((i, false));
        if entry.0 != i {
            if !entry.1 {
                candidates.push(entry.0);
                entry.1 = true;
            }
            candidates.push(i);
        }
    }
    // Original uses the candidate's ordinal (not its triangle ID) for the
    // connection test. Preserve this quirk so existing terrain caches agree.
    let mut remove = Vec::new();
    for (ordinal, id) in candidates.into_iter().enumerate() {
        if faces[ordinal].iter().any(|v| counts[v] <= 2)
            || normals.get(id).is_some_and(|v| v[1] < 0.)
        {
            remove.push(id);
        }
    }
    for id in remove {
        faces[id] = [0; 3];
    }
}
#[cfg_attr(any(lich_reference, not(lich_client)), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_terrain_doubles(
    tri: *mut Face,
    len: usize,
    normals: *const V,
    count: usize,
) {
    unsafe { mark_doubles(output(tri, len), input(normals, count)) }
}
#[cfg_attr(any(lich_reference, not(lich_client)), unsafe(no_mangle))]
extern "C" fn lich_terrain_alpha(p: &V) -> f32 {
    let [x, _, z] = *p;
    let edge = |d: f32| (d * 0.02).min(1.);
    (edge(500. - x) * edge(x + 500.) * edge(500. - z) * edge(z + 500.)).max(0.)
}
fn patch(points: [V; 3], low: &V, high: &V) -> (usize, bool) {
    let index = |k: usize| {
        let center = (points[0][k] + points[1][k] + points[2][k]) * (1. / 3.);
        let unit = (center - low[k]) / (high[k] - low[k]);
        ((unit * 5.99) as usize).min(5)
    };
    let edge = points.iter().any(|p| lich_terrain_alpha(p) != 1.);
    (index(0) * 6 + index(2), edge)
}
#[cfg(any(lich_reference, not(lich_client)))]
#[unsafe(export_name = "lich_terrain_patches")]
unsafe extern "C" fn fixture_patches(v:*const V,count:usize,f:*const Face,len:usize,low:&V,high:&V,ctx:*mut c_void,deliver:extern "C" fn(*mut c_void,usize,bool,*const i32,usize)) {
    unsafe { lich_terrain_patches(v,count,f,len,low,high,|i,e,ids| deliver(ctx,i,e,ids.as_ptr(),ids.len())) }
}

pub(crate) unsafe fn lich_terrain_patches(v:*const V,count:usize,f:*const Face,len:usize,low:&V,high:&V,mut deliver:impl FnMut(usize,bool,&[i32])) {
    let (points, faces) = unsafe { (input(v, count), input(f, len)) };
    let mut patches: [[Vec<i32>; 2]; 36] = from_fn(|_| Default::default());
    for (i, &face) in faces.iter().enumerate() {
        if face.iter().any(|&id| id as usize >= count) {
            continue;
        }
        let (index, edge) = patch(face.map(|id| points[id as usize]), low, high);
        patches[index][usize::from(edge)].push(i as i32);
    }
    for (index, bucket) in patches.iter().enumerate() {
        for (edge, ids) in bucket.iter().enumerate() {
            if !ids.is_empty() {
                deliver(index, edge == 1, ids);
            }
        }
    }
}
fn interpolate(point: &V, [a, b, c]: [V; 3], uv: [Tex; 3]) -> Tex {
    let n = normalize(cross(sub(b, a), sub(c, a)));
    let mut weights = [0.; 3];
    lich_barycentric(point, &n, &a, &b, &c, &mut weights);
    for w in &mut weights {
        *w = if w.is_nan() { 0. } else { w.clamp(0., 1.) };
    }
    let total = weights[0] + weights[1] + weights[2];
    let [r, s, t] = if total == 0. {
        [1. / 3.; 3]
    } else {
        weights.map(|w| w * (1. / total))
    };
    from_fn(|i| uv[0][i] * r + uv[1][i] * s + uv[2][i] * t)
}
#[cfg_attr(any(lich_reference, not(lich_client)), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_terrain_uv(
    vertices: *const V,
    count: usize,
    texture: *const Tex,
    len: usize,
    face: &Face,
    point: &V,
    out: &mut Tex,
) {
    *out = [0.; 2];
    if face.iter().any(|&i| i as usize >= count.min(len)) {
        return;
    }
    let (vertices, uv) = unsafe { (input(vertices, count), input(texture, len)) };
    *out = interpolate(
        point,
        face.map(|i| vertices[i as usize]),
        face.map(|i| uv[i as usize]),
    );
}
#[cfg_attr(any(lich_reference, not(lich_client)), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_terrain_material(weights: &[f32; 4]) -> i32 {
    let mut best = 0;
    for i in 1..4 {
        if weights[i] > weights[best] {
            best = i
        }
    }
    best as i32
}

pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Terrain",
        winding_and_grid_order,
        patch_extents_flat_axis_and_fade,
        sample_clamped_uv_and_resolve_ties,
        duplicate_candidates_checked_before_marking,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn winding_and_grid_order() {
        let mut quads = [[[0; 3]; 2]; 4];
        unsafe { lich_terrain_faces(quads.as_mut_ptr(), 3) };
        assert_eq!(quads[0], [[0, 1, 4], [0, 4, 3]]);
        assert_eq!(quads[1], [[3, 4, 7], [3, 7, 6]]);
        assert_eq!(quads[3], [[4, 5, 8], [4, 8, 7]]);
    }
    #[cfg_attr(test, test)]
    fn patch_extents_flat_axis_and_fade() {
        let lo = [-500., 0., -500.];
        let hi = [500., 0., 500.];
        assert_eq!(patch([lo; 3], &lo, &hi), (0, true));
        assert_eq!(patch([hi; 3], &lo, &hi), (35, true));
        assert_eq!(patch([[0.; 3]; 3], &lo, &hi), (14, false));
        assert_eq!(lich_terrain_alpha(&[475., 0., 200.]), 0.5);
    }
    #[cfg_attr(test, test)]
    fn sample_clamped_uv_and_resolve_ties() {
        let v = [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.]];
        let uv = [[0., 0.], [1., 0.], [0., 1.]];
        assert_eq!(interpolate(&[0.25, 1., 0.25], v, uv), [0.25; 2]);
        assert_eq!(interpolate(&[2., 0., 0.], v, uv), [1., 0.]);
        assert_eq!(lich_terrain_material(&[0., 0.5, 0.5, 0.]), 1);
    }
    #[cfg_attr(test, test)]
    fn duplicate_candidates_checked_before_marking() {
        let mut faces = [[0, 1, 2], [2, 1, 0], [2, 3, 5]];
        mark_doubles(&mut faces, &[[0., 1., 0.]; 3]);
        assert_eq!(faces, [[0; 3], [0; 3], [2, 3, 5]]);
    }
}
