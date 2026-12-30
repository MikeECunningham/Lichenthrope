// Rust adaptation of Recast and Wolfire's navigation geometry.
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//

use crate::collision::{cross, dot, sub};
use crate::nav_chunks::{Mesh, clip, query};
use std::{ffi::c_void, slice};
type V = [f32; 3];
type Face = [i32; 3];

#[derive(Default)]
struct Geometry {
    vertices: Vec<V>,
    faces: Vec<Face>,
    normals: Vec<V>,
}

fn face_index(word: &[u8], count: i32) -> Option<i32> {
    let word = word.split(|&b| b == b'/').next()?;
    if word.is_empty() {
        return None;
    }
    let i = std::str::from_utf8(word)
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    Some(if i < 0 { count + i } else { i - 1 })
}

impl Geometry {
    fn parse(input: &[u8], scale: f32) -> Option<Self> {
        let mut result = Self::default();
        let mut row = Vec::with_capacity(511);
        for &b in input.iter().chain(b"\n".iter()) {
            match b {
                b'\\' | b'\r' => continue,
                b' ' | b'\t' | b'\n' if row.is_empty() => continue,
                b'\n' => (),
                _ => {
                    row.push(b);
                    if row.len() < 511 {
                        continue;
                    }
                }
            }
            result.row(&row, scale)?;
            row.clear();
        }
        Some(result)
    }
    fn row(&mut self, row: &[u8], scale: f32) -> Option<()> {
        match row {
            [b'v', b'n' | b't', ..] => (),
            [b'v', values @ ..] => {
                let mut scalars = std::str::from_utf8(values).ok()?.split_ascii_whitespace();
                let mut v = [0.; 3];
                for value in &mut v {
                    *value = scalars.next()?.parse::<f32>().ok()? * scale;
                    if !value.is_finite() {
                        return None;
                    }
                }
                self.vertices.push(v);
            }
            [b'f', words @ ..] => {
                let count = i32::try_from(self.vertices.len()).ok()?;
                let mut indices = words
                    .split(|&b| b == b' ' || b == b'\t')
                    .filter_map(|w| face_index(w, count))
                    .take(32);
                if let (Some(a), Some(mut b)) = (indices.next(), indices.next()) {
                    for c in indices {
                        let face = [a, b, c];
                        b = c;
                        if face.iter().any(|&i| i < 0 || i >= count) {
                            continue;
                        }
                        let [p, q, r] = face.map(|i| self.vertices[i as usize]);
                        let mut n = cross(sub(q, p), sub(r, p));
                        let d = dot(n, n).sqrt();
                        if d > 0. {
                            let inv = 1. / d;
                            n = n.map(|x| x * inv);
                        }
                        self.normals.push(n);
                        self.faces.push(face);
                    }
                }
            }
            _ => (),
        }
        Some(())
    }
}

type Store = extern "C" fn(*mut c_void, *const V, i32, *const Face, *const V, i32);
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_nav_geometry(
    input: *const u8,
    size: usize,
    scale: f32,
    user: *mut c_void,
    store: Store,
) -> bool {
    if input.is_null() || size == 0 || size > i32::MAX as usize {
        return false;
    }
    let Some(mesh) = Geometry::parse(unsafe { slice::from_raw_parts(input, size) }, scale) else {
        return false;
    };
    if mesh.vertices.is_empty()
        || mesh.vertices.len() > i32::MAX as usize / 3
        || mesh.faces.len() > i32::MAX as usize / 3
    {
        return false;
    }
    store(
        user,
        mesh.vertices.as_ptr(),
        mesh.vertices.len() as i32,
        mesh.faces.as_ptr(),
        mesh.normals.as_ptr(),
        mesh.faces.len() as i32,
    );
    true
}

fn hit(start: V, end: V, [a, b, c]: [V; 3]) -> Option<f32> {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let qp = sub(start, end);
    let normal = cross(ab, ac);
    let d = dot(qp, normal);
    if d <= 0. {
        return None;
    }
    let ap = sub(start, a);
    let t = dot(ap, normal);
    if t < 0. || t > d {
        return None;
    }
    let e = cross(qp, ap);
    let v = dot(ac, e);
    let w = -dot(ab, e);
    if v < 0. || v > d || w < 0. || v + w > d {
        return None;
    }
    Some(t / d)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_nav_raycast(
    mesh: *const Mesh,
    vertices: *const V,
    n: i32,
    lo: *const V,
    hi: *const V,
    p: *const V,
    q: *const V,
    t: *mut f32,
) -> bool {
    if mesh.is_null() || vertices.is_null() || n <= 0 {
        return false;
    }
    let (p, q, lo, hi) = unsafe { (*p, *q, *lo, *hi) };
    let Some((near, far)) = clip(p, q, lo, hi) else {
        return false;
    };
    let (nodes, faces) = unsafe { (*mesh).data() };
    let projected = |f| [0, 2].map(|i| p[i] + (q[i] - p[i]) * f);
    let mut ids = [0; 512];
    let count = query(nodes, projected(near), projected(far), true, &mut ids);
    // If no candidate leaf overlaps, leave the caller's hit fraction intact.
    if count == 0 {
        return false;
    }
    let verts = unsafe { slice::from_raw_parts(vertices, n as usize) };
    let mut best = 1f32;
    let mut found = false;
    for &id in &ids[..count] {
        let node = nodes[id as usize];
        let start = node.index as usize;
        for tri in &faces[start..start + node.count as usize] {
            if let Some(distance) = hit(p, q, tri.map(|i| verts[i as usize])) {
                found = true;
                if distance < best {
                    best = distance;
                }
            }
        }
    }
    unsafe {
        t.write(best);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quad_vertices_and_negative_indices() {
        let data = Geometry::parse(
            b"v 0 0 0\r\nv 0 0 1\nv 1 0 1\nv 1 0 0\nvn 1 1 1\nf -4 -3//3 -2/2 -1\nf 1 7 0\n",
            2.,
        )
        .unwrap();
        assert_eq!(data.vertices.len(), 4);
        assert_eq!(data.vertices[2], [2., 0., 2.]);
        assert_eq!(data.faces, [[0, 1, 2], [0, 2, 3]]);
        assert_eq!(data.normals, [[0., 1., 0.]; 2]);
    }
    #[test]
    fn cull_backfaces_include_edge() {
        let tri = [[0., 0., 0.], [0., 0., 1.], [1., 0., 1.]];
        let a = [0.5, 1., 0.5];
        let b = [0.5, -1., 0.5];
        assert_eq!(hit(a, b, tri), Some(0.5));
        assert_eq!(hit(b, a, tri), None);
        assert_eq!(hit(a, [0.5, 0., 0.5], tri), Some(1.0));
    }
    #[test]
    fn reject_invalid_position() {
        assert!(Geometry::parse(b"v 1 2\n", 1.).is_none());
        assert!(Geometry::parse(b"v inf 2 3\n", 1.).is_none());
    }
}
