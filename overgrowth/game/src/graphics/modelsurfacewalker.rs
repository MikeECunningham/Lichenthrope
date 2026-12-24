//! Graphics/modelsurfacewalker from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: modelsurfacewalker.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::{
    Ptr,
    collision::{cross, dot, normalize, sub},
    view,
};
const SURFACE_WALKER_DELAY: usize = 28;
const MODEL_SURFACE_WALKER_TRI_INFO: usize = 0;
// The graph uses undeformed points, including duplicate UV seams. The
// drop itself advances on the current frame's skinned triangle.
use std::{array::from_fn, collections::BTreeMap};
type V = [f32; 3];
type P = [f32; 2];
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Info {
    adjacent: [i32; 3],
    length: V,
    swapped: [bool; 3],
}
impl Default for Info {
    fn default() -> Self {
        Self {
            adjacent: [-1; 3],
            length: [0.; 3],
            swapped: [false; 3],
        }
    }
}
#[derive(Default, Debug)]
#[repr(C)]
struct Walker {
    edge: i32,
    face: i32,
    previous: i32,
    pos: V,
}
#[derive(Default, Debug)]
#[repr(C)]
struct Trace {
    face: i32,
    start: V,
    end: V,
}
use crate::blood::Crossing as Result;
fn attach(points: &[V], indices: &[[u32; 3]], out: &mut [Info]) {
    let mut unique = BTreeMap::new();
    let original: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let key = p.map(|v| if v == 0. { 0 } else { v.to_bits() });
            *unique.entry(key).or_insert(i)
        })
        .collect();
    let mut edges = BTreeMap::new();
    out.fill(Info::default());
    for (id, &tri) in indices.iter().enumerate() {
        if tri.iter().any(|&i| i as usize >= points.len()) {
            continue;
        }
        for i in 0..3 {
            let (a, b) = (tri[i] as usize, tri[(i + 1) % 3] as usize);
            let d = sub(points[a], points[b]);
            out[id].length[i] = dot(d, d).sqrt();
            let (a, b) = (original[a], original[b]);
            edges
                .entry((a.min(b), a.max(b)))
                .or_insert_with(Vec::new)
                .push((id, i, a > b));
        }
    }
    // Only exactly two faces sharing an edge yield a valid crossing.
    for list in edges.values() {
        if let [a, b] = list.as_slice() {
            for (&(face, edge, flip), other) in [(a, b.0), (b, a.0)] {
                let k = if face == other { a.1.max(b.1) } else { edge };
                out[face].adjacent[k] = other as i32;
                out[face].swapped[k] = flip;
            }
        }
    }
}
fn dot2(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn norm2(v: P) -> P {
    if v == [0.; 2] {
        return [0.; 2];
    }
    let len = dot2(v, v).sqrt();
    v.map(|x| x / len)
}
fn diff(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn bary([x, y]: P, [[ax, ay], [bx, by], [cx, cy]]: [P; 3]) -> V {
    let divisor = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
    if divisor == 0. {
        return [0.; 3];
    }
    let u = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / divisor;
    let v = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / divisor;
    [u, v, 1. - u - v]
}
fn crossing(a: P, b: P, c: P, d: P) -> Option<f32> {
    let e = diff(d, c);
    let v = diff(b, a);
    let denom = e[1] * v[0] - e[0] * v[1];
    if denom == 0. {
        return None;
    }
    let t = (e[0] * (a[1] - c[1]) - e[1] * (a[0] - c[0])) / denom;
    (0.0..=1.0).contains(&t).then_some(t)
}
fn advance(
    info: &[Info],
    sw: &mut Walker,
    points: [V; 3],
    dir: V,
    distance: f32,
    trace: &mut Trace,
) -> Result {
    let mut result = Result {
        fraction: 1.,
        vertex: -1,
    };
    trace.face = -1;
    let Some(face) = info.get(sw.face as usize) else {
        return result;
    };
    let e = sub(points[1], points[0]);
    let normal = normalize(cross(e, sub(points[2], points[1])));
    let right = normalize(cross(normal, e));
    let up = normalize(e);
    let project = |v| [dot(v, right), dot(v, up)];
    let local = points.map(|p| project(sub(p, points[0])));
    let edges: [P; 3] = from_fn(|i| diff(local[(i + 1) % 3], local[i]));
    let inward = edges.map(|[x, y]| [y, -x]);
    let start: P = from_fn(|k| sw.pos[1] * local[1][k] + sw.pos[2] * local[2][k]);
    let mut heading = norm2(project(dir));
    let mut along = false;
    if let Some(&axis) = inward.get(sw.edge as usize)
        && dot2(heading, axis) <= 0.
    {
        let line = norm2(edges[sw.edge as usize]);
        let scale = dot2(line, heading);
        heading = line.map(|v| v * scale);
        along = true;
    }
    let mut end = from_fn(|k| start[k] + heading[k] * distance);
    let mut hit = None;
    for i in 0..3 {
        if dot2(heading, inward[i]) >= 0. {
            continue;
        }
        let other = from_fn(|k| local[i][k] + edges[i][k]);
        if let Some(t) = crossing(start, end, local[i], other)
            && hit.is_none_or(|(_, old)| t < old)
        {
            hit = Some((i, t));
        }
    }
    if let Some((i, t)) = hit {
        let next = face.adjacent[i];
        let Some(target) = info.get(next as usize) else {
            return result;
        };
        end = from_fn(|k| start[k] + heading[k] * distance * t);
        result.fraction = t;
        if along {
            let [a, b, c] = local.map(|p| {
                let d = diff(end, p);
                dot2(d, d)
            });
            result.vertex = if a < b && a < c {
                0
            } else if b < c {
                1
            } else {
                2
            };
            return result;
        }
        *trace = Trace {
            face: sw.face,
            start: sw.pos,
            end: bary(end, local),
        };
        sw.previous = sw.face;
        sw.face = next;
        let reverse = target.adjacent.iter().rposition(|&id| id == sw.previous);
        let flip = reverse.is_some_and(|j| target.swapped[j] != face.swapped[i]);
        let j = reverse.unwrap_or(0);
        let d = diff(end, local[(i + 1) % 3]);
        let fraction = dot2(d, d).sqrt() / dot2(edges[i], edges[i]).sqrt();
        sw.pos = [0.; 3];
        sw.edge = j as i32;
        sw.pos[j] = if flip { 1. - fraction } else { fraction };
        sw.pos[(j + 1) % 3] = if flip { fraction } else { 1. - fraction };
    } else {
        *trace = Trace {
            face: sw.face,
            start: sw.pos,
            end: bary(end, local),
        };
        sw.pos = trace.end;
        if !along {
            sw.edge = -1;
        }
    }
    result
}

const _: () = {
    use std::mem::offset_of;
    assert!(
        size_of::<Info>() == 28
            && offset_of!(Info, adjacent) == 0
            && offset_of!(Info, length) == 12
            && offset_of!(Info, swapped) == 24
    );
    assert!(
        size_of::<Walker>() == 24
            && offset_of!(Walker, edge) == 0
            && offset_of!(Walker, face) == 4
            && offset_of!(Walker, previous) == 8
            && offset_of!(Walker, pos) == 12
    );
    assert!(
        size_of::<Trace>() == 28
            && offset_of!(Trace, face) == 0
            && offset_of!(Trace, start) == 4
            && offset_of!(Trace, end) == 16
    );
    assert!(
        size_of::<Result>() == 8
            && offset_of!(Result, fraction) == 0
            && offset_of!(Result, vertex) == 4
    );
};

// SDK callers also construct stand-alone records. The final fields of
// SurfaceWalker belong to the particle effect and are outside Walker.

pub(crate) unsafe extern "C" fn initialize_surface_walker_surface_walker(this: Ptr) {
    unsafe {
        this.cast::<Walker>().write(Walker {
            edge: -1,
            face: -1,
            previous: -1,
            pos: [0.; 3],
        });
        *this.add(SURFACE_WALKER_DELAY).cast::<f32>() = 0.;
    }
}

pub(crate) unsafe extern "C" fn bary_coords(
    p: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let points = [a, b, c].map(|point| point.cast::<P>().read());
        crate::view::Components(bary(p.cast::<P>().read(), points))
    }
}

fn connect(points: &[V], indices: &[[u32; 3]], out: &mut [Info]) {
    use super::topology::Cache;
    use std::sync::Mutex;
    // Only the graph belongs to the undeformed mesh. Each actor walks it
    // on its own deformed triangles and owns its liquid and particle state.
    static CACHE: Mutex<Cache<2, Box<[Info]>>> = Mutex::new(Cache::new());
    let key = [bytemuck::cast_slice(points), indices.as_flattened()];
    if let Some(data) = CACHE.lock().unwrap().get(key) {
        out.copy_from_slice(data);
        return;
    }
    attach(points, indices, out);
    CACHE
        .lock()
        .unwrap()
        .insert(key, size_of_val(out), || Box::from(&*out));
}

pub(crate) unsafe extern "C" fn model_surface_walker_attach_to(
    this: Ptr,
    vertices: Ptr,
    faces: Ptr,
) {
    unsafe {
        let (points, _) = view::elements::<4>(vertices)
            .read_slice::<f32>()
            .as_chunks::<3>();
        let (indices, _) = view::elements::<4>(faces)
            .read_slice::<u32>()
            .as_chunks::<3>();
        let target = this.add(MODEL_SURFACE_WALKER_TRI_INFO);
        // All the fields are populated by attach even for incomplete meshes.
        view::element::Ops::plain(size_of::<Info>()).resize(target, indices.len() as u64);
        connect(
            points,
            indices,
            view::elements::<28>(target).write_slice::<Info>(),
        );
    }
}

pub(crate) unsafe extern "C" fn model_surface_walker_move(
    this: Ptr,
    sw: Ptr,
    points: Ptr,
    dir: Ptr,
    dist: f32,
    trace: Ptr,
) -> Result {
    unsafe {
        let mut walker = sw.cast::<Walker>().read();
        let mut line = Trace::default();
        let faces =
            view::elements::<28>(this.add(MODEL_SURFACE_WALKER_TRI_INFO)).read_slice::<Info>();
        let step = advance(
            faces,
            &mut walker,
            points.cast::<[V; 3]>().read(),
            dir.cast::<V>().read(),
            dist,
            &mut line,
        );
        if !trace.is_null() && line.face >= 0 {
            view::element::Ops::plain(size_of::<Trace>()).push(trace, (&raw mut line).cast());
        }
        sw.cast::<Walker>().write(walker);
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const POINTS: [V; 5] = [
        [0.; 3],
        [1., 0., 0.],
        [0., 1., 0.],
        [1., 1., 0.],
        [1., -0., 0.],
    ];
    #[test]
    fn connect_duplicated_positions_and_reverse_winding() {
        let mut info = [Info::default(); 2];
        attach(&POINTS, &[[0, 1, 2], [2, 4, 3]], &mut info);
        assert_eq!(info[0].adjacent, [-1, 1, -1]);
        assert_eq!(info[1].adjacent, [0, -1, -1]);
        let mut sw = Walker {
            edge: -1,
            pos: [0.5, 0.25, 0.25],
            ..Walker::default()
        };
        let mut trace = Trace::default();
        let r = advance(
            &info,
            &mut sw,
            [POINTS[0], POINTS[1], POINTS[2]],
            [1., 1., 0.],
            1.,
            &mut trace,
        );
        assert_eq!((sw.face, sw.edge, trace.face), (1, 0, 0));
        assert!((r.fraction - 0.125f32.sqrt()).abs() < 1e-6);
        assert!((sw.pos[0] - 0.5).abs() < 1e-6);
    }
    #[test]
    fn reused_surface_keeps_private_ownership_and_checks_geometry() {
        let mut points = POINTS;
        let mut faces = [[0, 1, 2], [2, 4, 3]];
        let mut graph = [Info::default(); 2];
        for round in 0..4 {
            if round == 2 {
                points[4][0] = 2.;
            }
            if round == 3 {
                faces[1][1] = 1;
            }
            let mut exact = [Info::default(); 2];
            attach(&points, &faces, &mut exact);
            connect(&points, &faces, &mut graph);
            assert_eq!(graph, exact);
            graph[0].adjacent.fill(-10);
        }
    }
    #[test]
    fn ignore_nonmanifold_edges_and_zero_projection() {
        let mut info = [Info::default(); 3];
        attach(&POINTS, &[[0, 1, 2], [2, 4, 3], [2, 4, 0]], &mut info);
        assert_eq!(info[0].adjacent[1], -1);
        assert_eq!(norm2([0., 0.]), [0.; 2]);
        assert_eq!(bary([2.; 2], [[1.; 2]; 3]), [0.; 3]);
    }
}
