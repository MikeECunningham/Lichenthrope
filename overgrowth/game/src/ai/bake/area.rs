//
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
//! Altered Rust port of Recast erosion, convex volumes and distance fields.
//! Erosion considers empty ground the boundary. Watershed partitioning also
//! treats a change of terrain class as a boundary.
use super::*;

fn contains(poly: &[V], x: f32, z: f32) -> bool {
    let Some(mut prev) = poly.last() else {
        return false;
    };
    let mut inside = false;
    for next in poly {
        if (next[2] > z) != (prev[2] > z)
            && x < (prev[0] - next[0]) * (z - next[2]) / (prev[2] - next[2]) + next[0]
        {
            inside = !inside;
        }
        prev = next;
    }
    inside
}

impl Compact {
    pub fn mark(&mut self, poly: &[V], bottom: f32, top: f32, area: u8) {
        if poly.len() < 3 {
            return;
        }
        let g = self.grid;
        let interval = |axis: usize, end: usize| {
            let lo = poly.iter().map(|p| p[axis]).fold(f32::MAX, f32::min);
            let hi = poly.iter().map(|p| p[axis]).fold(f32::MIN, f32::max);
            let cell = |v: f32| ((v - g.low[axis]) / g.size) as i32;
            cell(lo).max(0)..=cell(hi).min(end as i32 - 1)
        };
        let min = ((bottom - g.low[1]) / g.rise) as i32;
        let max = ((top - g.low[1]) / g.rise) as i32;
        let xs = interval(0, g.width);
        for z in interval(2, g.depth) {
            for x in xs.clone() {
                if !contains(
                    poly,
                    g.low[0] + (x as f32 + 0.5) * g.size,
                    g.low[2] + (z as f32 + 0.5) * g.size,
                ) {
                    continue;
                }
                for i in self.columns[x as usize + z as usize * g.width].range() {
                    let f = &mut self.floors[i];
                    if f.area != 0 && (min..=max).contains(&i32::from(f.y)) {
                        f.area = area
                    }
                }
            }
        }
    }
    pub fn erode(&mut self, radius: i32) {
        let threshold = u16::from(radius.wrapping_mul(2) as u8);
        let distance = self.clearance(false);
        for (f, d) in self.floors.iter_mut().zip(distance) {
            if d < threshold {
                f.area = 0
            }
        }
    }

    fn clearance(&self, regions: bool) -> Vec<u16> {
        let mut dist = vec![if regions { u16::MAX } else { 255 }; self.floors.len()];
        for (c, column) in self.columns.iter().enumerate() {
            for i in column.range() {
                let area = self.floors[i].area;
                let surrounded = (0..4).all(|d| {
                    self.adjacent(c, i, d).is_some_and(|(_, j)| {
                        let other = self.floors[j].area;
                        if regions { area == other } else { other != 0 }
                    })
                });
                if !surrounded || (!regions && area == 0) {
                    dist[i] = 0
                }
            }
        }
        // Two-pass chamfer transform. Columns reverse on the second
        // sweep but the stacked floors in a column do not.
        for reversed in [false, true] {
            let dirs = if reversed { [2, 1] } else { [0, 3] };
            for k in 0..self.columns.len() {
                let c = if reversed {
                    self.columns.len() - 1 - k
                } else {
                    k
                };
                for i in self.columns[c].range() {
                    for d in dirs {
                        let Some((next, j)) = self.adjacent(c, i, d) else {
                            continue;
                        };
                        dist[i] = dist[i].min(dist[j].saturating_add(2));
                        if let Some((_, other)) = self.adjacent(next, j, d + 3) {
                            dist[i] = dist[i].min(dist[other].saturating_add(3));
                        }
                    }
                }
            }
        }
        dist
    }
    pub fn distance_field(&mut self) {
        let source = self.clearance(true);
        self.max_distance = source.iter().copied().max().unwrap_or(0);
        let mut blurred = source.clone();
        for (c, column) in self.columns.iter().enumerate() {
            for i in column.range() {
                let center = source[i];
                if center <= 2 {
                    continue;
                }
                let mut total = u32::from(center);
                for d in 0..4 {
                    if let Some((next, j)) = self.adjacent(c, i, d) {
                        total += u32::from(source[j]);
                        let corner = self
                            .adjacent(next, j, d + 1)
                            .map_or(center, |(_, k)| source[k]);
                        total += u32::from(corner);
                    } else {
                        total += u32::from(center) * 2
                    }
                }
                blurred[i] = ((total + 5) / 9) as u16;
            }
        }
        self.distance = blurred;
    }
}
