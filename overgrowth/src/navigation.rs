// Port of Source/AI/navmesh.cpp including Overgrowth Online perimeter sampling.
// Copyright 2022 Wolfire Games LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Game navigation queries over the engine's Detour mesh. Each operation
//! borrows the current mesh, search budget and area costs synchronously.
//! The engine owns those objects. No tile or polygon pointer escapes a call.

#[path = "navigation_detour.rs"]
mod detour;
#[cfg(lich_client)]
pub(crate) use detour::{
    Graph, mesh::storage::owned::{Navigation, Payload, OwnedMesh, visit, capacity, tile_at},
    query::query_capacity,
};

/// Editor query entry points. The game and Detour use the same types.
#[cfg(lich_client)]
pub(crate) mod inspector {
    pub(crate) use super::detour::query::{
        lich_query_path as path,
        lich_query_start as start,
        lich_query_advance as advance,
        lich_query_finish as finish,
        lich_query_straight as straight,
        lich_query_nearest as nearest,
        lich_query_height as height,
        lich_query_boundary as boundary,
        lich_query_closest as closest,
        lich_query_endpoints as endpoints,
        lich_query_ray as ray,
    };
    pub(crate) use super::detour::query::area::{
        lich_query_circle as circle,
        lich_query_shape as shape,
        lich_query_wall as wall,
        lich_query_local as local,
        lich_query_move as along_surface,
    };
}

#[cfg(lich_client)]
use crate::precision;
#[cfg(not(lich_client))]
#[rustfmt::skip]
#[path = "../tests/support/native_math.rs"]
mod precision;

use crate::collision::{dot, sub};
use std::{array::from_fn, collections::HashSet};

type V = [f32; 3];

type Poly = u32;
type Status = u32;
const SUCCESS: Status = 1 << 30;
const PARTIAL: Status = 1 << 6;
const EXTENTS: V = [2.0, 4.0, 2.0];
const LIMIT: usize = 256;
const SLICES: usize = 64;
type Corridor = [Poly; LIMIT];

#[repr(C)]
pub struct Path {
    points: [V; LIMIT],
    flags: [u8; LIMIT],
    count: i32,
    flag_count: i32,
}

#[allow(clippy::too_many_arguments)]
trait Routes {
    fn nearest(&self, point: &V, extents: &V) -> (Status, Poly);
    fn path(
        &self,
        first: Poly,
        last: Poly,
        start: &V,
        end: &V,
        out: &mut Corridor,
        count: &mut i32,
    ) -> Status;
    fn straight(&self, start: &V, end: &V, path: &Corridor, n: i32, out: &mut Path) -> Status;
    fn cast(
        &self,
        first: Poly,
        start: &V,
        end: &V,
        t: &mut f32,
        normal: &mut V,
        out: &mut Corridor,
        count: &mut i32,
    ) -> Status;
    fn height(&self, id: Poly, point: &V, out: &mut f32) -> Status;
    fn closest(&self, id: Poly, point: &V, out: &mut V) -> Status;
    fn visit(&self, id: Poly, yield_link: impl FnMut(Poly), surface: &mut Surface);
}

fn complete(status: Status, last: Poly, destination: Poly) -> bool {
    status & SUCCESS != 0 && status & PARTIAL == 0 && last == destination
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_nav_path(
    query: Option<&detour::Graph>,
    start: &V,
    end: &V,
    out: &mut Path,
) -> i32 {
    nav_path(query, start, end, out)
}

fn nav_path(query: Option<&impl Routes>, start: &V, end: &V, out: &mut Path) -> i32 {
    out.count = 0;
    out.flag_count = 0;
    let Some(q) = query else {
        // Without a baked mesh the game accepts the requested point directly.
        out.points[0] = *end;
        out.count = 1;
        return 1;
    };
    let (_, first) = q.nearest(start, &EXTENTS);
    let (_, last) = q.nearest(end, &EXTENTS);
    if first == 0 || last == 0 {
        return 0;
    }
    let mut corridor = [0; LIMIT];
    let mut count = 0;
    let status = q.path(first, last, start, end, &mut corridor, &mut count);
    if status & SUCCESS == 0 || !(1..=LIMIT as i32).contains(&count) {
        return 0;
    }

    // Waypoints from an incomplete route are still available to scripts.
    let status = q.straight(start, end, &corridor, count, out);
    if !(0..=LIMIT as i32).contains(&out.count) {
        out.count = 0;
        return 0;
    }
    out.flag_count = out.count;
    i32::from(complete(status, corridor[count as usize - 1], last))
}

fn cast(q: &impl Routes, mut start: V, mut end: V, mut depth: i32) -> V {
    let mut corridor = [0; LIMIT];
    loop {
        let (_, first) = q.nearest(&start, &EXTENTS);
        if first == 0 {
            return [0.0; 3];
        }
        let (mut t, mut normal, mut count) = (0.0, [0.0; 3], 0);
        let status = q.cast(
            first,
            &start,
            &end,
            &mut t,
            &mut normal,
            &mut corridor,
            &mut count,
        );
        if status != SUCCESS || !(0..=LIMIT as i32).contains(&count) {
            return [0.0; 3];
        }
        let mut point = if t == f32::MAX {
            end
        } else {
            let hit: V = from_fn(|i| start[i] * (1.0 - t) + end[i] * t);
            if depth > 0 {
                // Project the remainder along the wall, then query again
                // from the exact hit point before applying ground height.
                let correction = dot(normal, hit) - dot(normal, end);
                end = from_fn(|i| end[i] + normal[i] * correction);
                start = hit;
                depth -= 1;
                continue;
            }
            hit
        };
        // A slide can land just outside a polygon due to rounding. Detour
        // then succeeds with an empty corridor. Keep the unsnapped hit
        // instead of reading polys[-1] as the native code did.
        if count == 0 {
            return point;
        }
        let mut height = 0.0;
        if q.height(corridor[count as usize - 1], &point, &mut height) == SUCCESS {
            point[1] = height;
        }
        return point;
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_nav_cast(
    query: Option<&detour::Graph>,
    start: &V,
    end: &V,
    depth: i32,
    result: &mut V,
) {
    nav_cast(query, start, end, depth, result)
}

fn nav_cast(query: Option<&impl Routes>, start: &V, end: &V, depth: i32, result: &mut V) {
    *result = query.map_or([0.0; 3], |q| cast(q, *start, *end, depth));
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_nav_point(query: Option<&detour::Graph>, point: &V, result: &mut V) -> i32 {
    nav_point(query, point, result)
}

fn nav_point(query: Option<&impl Routes>, point: &V, result: &mut V) -> i32 {
    *result = [0.0; 3];
    let Some(q) = query else { return 0 };
    let mut nearest = q.nearest(point, &EXTENTS);
    // The wider search is a retry on status failure. A successful query
    // returning polygon zero still goes through closestPointOnPoly.
    if nearest.0 != SUCCESS {
        nearest = q.nearest(point, &[4.0, 16.0, 4.0]);
        if nearest.0 != SUCCESS {
            return 0;
        }
    }
    i32::from(q.closest(nearest.1, point, result) == SUCCESS)
}

struct Surface {
    low: V,
    high: V,
    samples: Vec<V>,
}

impl Surface {
    fn new() -> Self {
        Self {
            low: [f32::MAX; 3],
            high: [-f32::MAX; 3],
            samples: Vec::new(),
        }
    }

    fn add_polygon(&mut self, vertices: &[V]) {
        if vertices.is_empty() {
            return;
        }
        let mut middle = [0.0; 3];
        for v in vertices {
            for axis in 0..3 {
                self.low[axis] = self.low[axis].min(v[axis]);
                self.high[axis] = self.high[axis].max(v[axis]);
                middle[axis] += v[axis];
            }
        }
        let middle = middle.map(|x| x / vertices.len() as f32);
        self.samples.push(middle);
        // Large polygons need samples near the edges as well as the center.
        for (i, a) in vertices.iter().enumerate() {
            let b = vertices[(i + 1) % vertices.len()];
            self.samples
                .push(from_fn(|j| middle[j] * 0.15 + (a[j] + b[j]) * 0.425));
        }
    }

    fn trim(&mut self, area_min: V, area_max: V) {
        let area = sub(area_max, area_min);
        let span = sub(self.high, self.low);
        if area[0] > 12.0 && area[2] > 12.0 && (span[0] > area[0] * 1.8 || span[2] > area[2] * 1.8)
        {
            for i in [0, 2] {
                let low = self.low[i].max(area_min[i] - 2.0);
                let high = self.high[i].min(area_max[i] + 2.0);
                if high - low > 12.0 {
                    self.low[i] = low;
                    self.high[i] = high;
                }
            }
        }
    }

    fn perimeter(&self, out: &mut Perimeter) {
        out.center = from_fn(|i| (self.low[i] + self.high[i]) * 0.5);
        out.half_extent = sub(self.high, self.low).map(|x| x * 0.5);
        let mut errors = [f32::MAX; SLICES];
        let mut selected = [[0.0; 3]; SLICES];
        for &point in &self.samples {
            let x = (point[0] - out.center[0]) / out.half_extent[0].max(1.0);
            let z = (point[2] - out.center[2]) / out.half_extent[2].max(1.0);
            let radial = x.abs().max(z.abs());
            if radial > 1.0 {
                continue;
            }
            let angle = precision::atan2f(z, x);
            let sector = precision::roundf(angle * (SLICES as f32 / std::f32::consts::TAU)) as i32;
            let slice = sector.rem_euclid(SLICES as i32) as usize;
            let error = (radial - 0.86).abs();
            if error < errors[slice] {
                errors[slice] = error;
                selected[slice] = point;
            }
        }
        for i in 0..SLICES {
            if errors[i] != f32::MAX {
                out.points[out.count as usize] = selected[i];
                out.count += 1;
            }
        }
    }
}

#[repr(C)]
pub struct Perimeter {
    center: V,
    half_extent: V,
    points: [V; SLICES],
    count: i32,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_nav_perimeter(
    query: Option<&detour::Graph>,
    origin: &V,
    low: &V,
    high: &V,
    out: &mut Perimeter,
) {
    nav_perimeter(query, origin, low, high, out)
}

fn nav_perimeter(query: Option<&impl Routes>, origin: &V, low: &V, high: &V, out: &mut Perimeter) {
    out.center = *origin;
    out.half_extent = [0.0; 3];
    out.count = 0;
    let Some(q) = query else { return };
    let (_, first) = q.nearest(origin, &[5.0, 16.0, 5.0]);
    if first == 0 {
        return;
    }
    // Traversal order breaks ties between equally good samples in a sector.
    let mut queue = vec![first];
    let mut seen = HashSet::from([first]);
    let mut surface = Surface::new();
    let mut cursor = 0;
    while cursor < queue.len() {
        let id = queue[cursor];
        cursor += 1;
        q.visit(
            id,
            |neighbor| {
                if neighbor != 0 && seen.insert(neighbor) {
                    queue.push(neighbor);
                }
            },
            &mut surface,
        );
    }
    if !surface.samples.is_empty() {
        surface.trim(*low, *high);
        surface.perimeter(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO: V = [0.0; 3];
    const END: V = [2.0, 1.0, 4.0];

    // Minimal Detour fixture: an x = 1 wall, a floor at y = 3, and two
    // adjacent flags. Starting just beyond the wall visits no polygons.
    struct Fixture;
    impl Routes for Fixture {
        fn nearest(&self, pos: &V, extents: &V) -> (Status, Poly) {
            if pos[1].abs() > extents[1] {
                return (0, 0);
            }
            (SUCCESS, if pos[0] < 1. { 1 } else { 2 })
        }
        fn path(
            &self,
            from: Poly,
            to: Poly,
            _: &V,
            end: &V,
            polys: &mut Corridor,
            count: &mut i32,
        ) -> Status {
            polys[..2].copy_from_slice(&[from, to]);
            *count = if end[2] < 0.0 { 1 } else { 2 };
            SUCCESS
        }
        fn straight(&self, a: &V, b: &V, _: &Corridor, _: i32, out: &mut Path) -> Status {
            out.points[..2].copy_from_slice(&[*a, *b]);
            out.flags[..2].copy_from_slice(&[1, 2]);
            out.count = 2;
            SUCCESS
        }
        fn cast(
            &self,
            first: Poly,
            a: &V,
            _: &V,
            t: &mut f32,
            normal: &mut V,
            polys: &mut Corridor,
            count: &mut i32,
        ) -> Status {
            polys[0] = first;
            *count = 1;
            if a[0] < 1.0 {
                *t = 0.5;
                *normal = [1.0, 0.0, 0.0];
            } else if a[0] > 1.0 {
                *t = 0.0;
                *count = 0;
            } else {
                *t = f32::MAX;
            }
            SUCCESS
        }
        fn height(&self, _: Poly, _: &V, out: &mut f32) -> Status {
            *out = 3.0;
            SUCCESS
        }
        fn closest(&self, _: Poly, p: &V, out: &mut V) -> Status {
            *out = [p[0], 3.0, p[2]];
            SUCCESS
        }
        fn visit(&self, _: Poly, mut edge: impl FnMut(Poly), surface: &mut Surface) {
            edge(1); // Cycle back to the start.
            surface.add_polygon(&[ZERO, [0.0, 0.0, 20.0], [20.0, 0.0, 20.0], [20.0, 0.0, 0.0]]);
        }
    }

    #[test]
    fn unloaded_and_partial_paths_keep_their_waypoints() {
        let mut path = Path {
            points: [ZERO; LIMIT],
            flags: [0; LIMIT],
            count: 0,
            flag_count: 0,
        };
        assert_eq!(nav_path(None::<&Fixture>, &ZERO, &END, &mut path), 1);
        assert_eq!((path.points[0], path.count, path.flag_count), (END, 1, 0));
        let q = Fixture;
        assert_eq!(nav_path(Some(&q), &ZERO, &END, &mut path), 1);
        let partial = [2.0, 1.0, -4.0];
        assert_eq!(nav_path(Some(&q), &ZERO, &partial, &mut path), 0);
        assert_eq!(path.count, 2);
        assert_eq!(&path.flags[..2], &[1, 2]);
        assert!(!complete(SUCCESS | PARTIAL, 1, 1));
    }

    #[test]
    fn slide_projects_remainder_and_only_snaps_final_height() {
        let q = Fixture;
        assert_eq!(cast(&q, ZERO, END, 0), [1.0, 3.0, 2.0]);
        assert_eq!(cast(&q, ZERO, END, 1), [1.0, 3.0, 4.0]);
        let outside = [1.0000001, 1.5, 2.0];
        assert_eq!(cast(&q, outside, END, 2), outside);
    }

    #[test]
    fn nearest_point_retries_with_taller_search_volume() {
        let mut point = ZERO;
        assert_eq!(nav_point(Some(&Fixture), &[0.0, 12.0, 2.0], &mut point), 1);
        assert_eq!(point, [0.0, 3.0, 2.0]);
        assert_eq!(nav_point(Some(&Fixture), &[0.0, 18.0, 2.0], &mut point), 0);
        assert_eq!(point, ZERO);
    }

    #[test]
    fn perimeter_samples_edges_once_in_sector_order() {
        let mut out = Perimeter {
            center: ZERO,
            half_extent: ZERO,
            points: [ZERO; SLICES],
            count: 0,
        };
        nav_perimeter(Some(&Fixture), &ZERO, &ZERO, &ZERO, &mut out);
        assert_eq!(out.center, [10.0, 0.0, 10.0]);
        assert_eq!(out.half_extent, [10.0, 0.0, 10.0]);
        assert_eq!(out.count, 4);
        assert_eq!(out.points[0], [18.5, 0.0, 10.0]);
        assert_eq!(out.points[1], [10.0, 0.0, 18.5]);
    }
}
