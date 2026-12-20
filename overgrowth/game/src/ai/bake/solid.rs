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
//! Altered Rust port of Recast rasterization, obstacle filters and links
//! between open spans. Use sorted column storage rather than an intrusive
//! list, while preserving the source order of interval merges.
use super::*;

const MAX: i32 = 8191;
const SKY: i32 = 65535;

#[derive(Clone, Copy)]
pub(crate) struct Span {
    pub low: i32,
    pub high: i32,
    pub area: u8,
}

pub(crate) struct Solid {
    pub grid: Grid,
    pub columns: Vec<Vec<Span>>,
}

// A triangle clipped to a rectangle has at most seven corners. Recast
// splits the remaining polygon repeatedly, reusing the computed intersection
// as the boundary input for the next row or column.
#[derive(Default)]
struct Fragment {
    vertices: [V; 12],
    count: usize,
}
impl Fragment {
    fn push(&mut self, v: V) {
        self.vertices[self.count] = v;
        self.count += 1;
    }
    fn extent(&self, axis: usize) -> (f32, f32) {
        let mut lo = self.vertices[0][axis];
        let mut hi = lo;
        for p in &self.vertices[1..self.count] {
            lo = lo.min(p[axis]);
            hi = hi.max(p[axis]);
        }
        (lo, hi)
    }
    fn split(&mut self, x: f32, axis: usize) -> Self {
        let mut left = Self::default();
        let mut right = Self::default();
        if self.count == 0 {
            return left;
        }
        let mut a = self.vertices[self.count - 1];
        let mut da = x - a[axis];
        for &b in &self.vertices[..self.count] {
            let db = x - b[axis];
            if (da >= 0.) != (db >= 0.) {
                let t = da / (da - db);
                let v = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
                left.push(v);
                right.push(v);
                if db > 0. {
                    left.push(b)
                } else if db < 0. {
                    right.push(b)
                }
            } else {
                if db >= 0. {
                    left.push(b)
                }
                if db <= 0. {
                    right.push(b)
                }
            }
            a = b;
            da = db;
        }
        *self = right;
        left
    }
}

fn add(spans: &mut Vec<Span>, mut s: Span, merge: i32) {
    let at = spans.partition_point(|p| p.high < s.low);
    let mut last = at;
    while let Some(old) = spans.get(last) {
        if old.low > s.high {
            break;
        }
        s.low = s.low.min(old.low);
        s.high = s.high.max(old.high);
        if s.high - old.high <= merge {
            s.area = s.area.max(old.area)
        }
        last += 1;
    }
    if at == last {
        spans.insert(at, s);
    } else {
        spans[at] = s;
        spans.drain(at + 1..last);
    }
}

impl Solid {
    pub fn new(grid: Grid) -> Option<Self> {
        if grid.width == 0
            || grid.depth == 0
            || !grid.size.is_finite()
            || !grid.rise.is_finite()
            || grid.size <= 0.
            || grid.rise <= 0.
        {
            return None;
        }
        let count = grid.width.checked_mul(grid.depth)?;
        let mut columns = Vec::new();
        columns.try_reserve_exact(count).ok()?;
        columns.resize_with(count, Vec::new);
        Some(Self { grid, columns })
    }
    pub fn rasterize(&mut self, points: [V; 3], area: u8, merge: i32) {
        let g = self.grid;
        if (0..3).any(|k| {
            points.iter().all(|p| p[k] < g.low[k]) || points.iter().all(|p| p[k] > g.high[k])
        }) {
            return;
        }
        let inv = 1. / g.size;
        let height = g.high[1] - g.low[1];
        let scale = 1. / g.rise;
        let start = |v: f32, i: usize, n: usize| (((v - g.low[i]) * inv) as usize).min(n - 1);
        let mut triangle = Fragment::default();
        for p in points {
            triangle.push(p)
        }
        let (z0, z1) = triangle.extent(2);
        for z in start(z0, 2, g.depth)..=start(z1, 2, g.depth) {
            let mut row = triangle.split(g.low[2] + z as f32 * g.size + g.size, 2);
            if row.count < 3 {
                continue;
            }
            let (x0, x1) = row.extent(0);
            for x in start(x0, 0, g.width)..=start(x1, 0, g.width) {
                let cell = row.split(g.low[0] + x as f32 * g.size + g.size, 0);
                if cell.count < 3 {
                    continue;
                }
                let (mut lo, mut hi) = cell.extent(1);
                lo -= g.low[1];
                hi -= g.low[1];
                if hi < 0. || lo > height {
                    continue;
                }
                let low = ((lo.max(0.) * scale).floor() as i32).clamp(0, MAX);
                let top = (hi.min(height) * scale).ceil() as i32;
                // Match rcClamp's branch order and the original 13-bit field.
                let high = if top <= low { low + 1 } else { top.min(MAX) } & MAX;
                add(
                    &mut self.columns[x + z * g.width],
                    Span {
                        low,
                        high,
                        area: area & 63,
                    },
                    merge,
                );
            }
        }
    }
}

fn ceiling(column: &[Span], i: usize) -> i32 {
    column.get(i + 1).map_or(SKY, |span| span.low)
}
impl Solid {
    pub fn obstacles(&mut self, climb: i32) {
        for column in &mut self.columns {
            let mut previous = None;
            for s in column {
                // Only a genuinely walkable span promotes the next one.
                // A promoted obstacle cannot start a chain of promotions.
                let initial = s.area;
                if initial == 0
                    && let Some((height, area)) = previous
                    && s.high - height <= climb
                {
                    s.area = area;
                }
                previous = (initial != 0).then_some((s.high, initial));
            }
        }
    }

    fn ledge(&self, index: usize, i: usize, height: i32, climb: i32) -> bool {
        let here = &self.columns[index];
        let bottom = here[i].high;
        let top = ceiling(here, i);
        let (mut min, mut max) = (bottom, bottom);
        for neighbor in self.grid.neighbors(index) {
            let Some(neighbor) = neighbor else {
                if bottom > 0 {
                    return true;
                }
                continue;
            };
            let column = &self.columns[neighbor];
            // The empty space under the lowest obstacle is a potential
            // drop too, even when the highest floor is at the same level.
            let first = column.first().map_or(SKY, |s| s.low);
            if top.min(first) - bottom.max(-climb) > height && bottom > 0 {
                return true;
            }
            for (j, s) in column.iter().enumerate() {
                if top.min(ceiling(column, j)) - bottom.max(s.high) <= height {
                    continue;
                }
                if s.high - bottom < -climb {
                    return true;
                }
                if s.high - bottom <= climb {
                    min = min.min(s.high);
                    max = max.max(s.high);
                }
            }
        }
        max - min > climb
    }
    pub fn ledges(&mut self, height: i32, climb: i32) {
        for i in 0..self.columns.len() {
            for j in 0..self.columns[i].len() {
                if self.columns[i][j].area != 0 && self.ledge(i, j, height, climb) {
                    self.columns[i][j].area = 0;
                }
            }
        }
    }

    pub fn headroom(&mut self, height: i32) {
        for column in &mut self.columns {
            for i in 0..column.len() {
                if ceiling(column, i) - column[i].high <= height {
                    column[i].area = 0
                }
            }
        }
    }

    pub fn compact(&self, height: i32, climb: i32) -> Compact {
        let mut grid = self.grid;
        grid.high[1] += height as f32 * grid.rise;
        let mut columns = Vec::with_capacity(self.columns.len());
        let mut floors = Vec::new();
        for source in &self.columns {
            let first = floors.len();
            for (i, s) in source.iter().enumerate() {
                if s.area == 0 {
                    continue;
                }
                let gap = ceiling(source, i) - s.high;
                floors.push(Floor {
                    y: s.high as u16,
                    clearance: gap.clamp(0, 255) as u8,
                    area: s.area,
                    region: 0,
                    links: [NONE; 4],
                });
            }
            let count = floors.len() - first;
            columns.push(Column {
                first: if source.is_empty() { 0 } else { first },
                count,
            });
        }
        for (index, col) in columns.iter().enumerate() {
            if col.count == 0 {
                continue;
            }
            let neighbors = grid.neighbors(index);
            for i in col.range() {
                let bottom = i32::from(floors[i].y);
                let top = bottom + i32::from(floors[i].clearance);
                for (d, &next) in neighbors.iter().enumerate() {
                    let Some(next) = next else {
                        continue;
                    };
                    for (layer, j) in columns[next].range().take(NONE as usize).enumerate() {
                        let y = i32::from(floors[j].y);
                        let upper = y + i32::from(floors[j].clearance);
                        if top.min(upper) - bottom.max(y) >= height && (y - bottom).abs() <= climb {
                            floors[i].links[d] = layer as u8;
                            break;
                        }
                    }
                }
            }
        }
        Compact {
            grid,
            height,
            climb,
            columns,
            floors,
            distance: Vec::new(),
            max_distance: 0,
            max_regions: 0,
            border: 0,
        }
    }
}
