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
//! Altered Rust port of Detour link construction. The link lists are
//! prepended, so iteration direction matters when route costs tie.
use super::*;
const END: u32 = u32::MAX;
const PORTAL: u16 = 0x8000;
const INTERNAL: u8 = 0xff;
fn opposite(side: u8) -> u8 {
    (side + 4) & 7
}

impl Mesh {
    fn tile(&self, index: usize) -> &Tile {
        debug_assert!(index < self.capacity as usize);
        unsafe { &*self.tiles.add(index) }
    }

    fn write_tile(&mut self, index: usize) -> &mut Tile {
        debug_assert!(index < self.capacity as usize);
        unsafe { &mut *self.tiles.add(index).cast_mut() }
    }

    pub(super) fn connect(&mut self, slot: usize) {
        let h = *self.tile(slot).params();
        let base = self.base(slot);
        self.write_tile(slot).internal(base);
        self.jumps(slot, slot, None, 0);
        self.jumps(slot, slot, None, 1);
        for (other, side) in self.adjacent(h.x, h.z) {
            if slot == other {
                continue;
            }
            let reverse = side.map(opposite);
            self.portals(slot, other, side);
            self.portals(other, slot, reverse);
            self.jumps(slot, other, side, 1);
            self.jumps(other, slot, reverse, 1);
        }
    }

    pub(super) fn disconnect(&mut self, slot: usize, removed: usize) {
        let shift = self.poly_bits;
        let bits = mask(self.tile_bits);
        let tile = self.write_tile(slot);
        let h = *tile.params();
        for i in 0..h.polys as usize {
            // `cursor` points either at the head of this polygon's chain
            // or at the previous retained link's next field.
            unsafe {
                let mut cursor = &raw mut (*tile.polys.add(i).cast_mut()).first;
                for _ in 0..h.links {
                    let j = cursor.read();
                    if j >= h.links as u32 {
                        break;
                    }
                    let link = tile.links.add(j as usize).cast_mut();
                    if (((*link).id >> shift) & bits) as usize == removed {
                        cursor.write((*link).next);
                        (*link).next = tile.link_head;
                        tile.link_head = j;
                    } else {
                        cursor = &raw mut (*link).next;
                    }
                }
            }
        }
    }
    fn jumps(&mut self, landing: usize, owner: usize, side: Option<u8>, end: usize) {
        let h = *self.tile(owner).params();
        for i in 0..h.connections as usize {
            let con = unsafe { self.tile(owner).connections.add(i).read() };
            let from = usize::from(con.index);
            let poly = self.tile(owner).poly(from);
            let reverse = side.map(opposite).unwrap_or(INTERNAL);
            if end == 1 && (con.side != reverse || poly.first == END) {
                continue;
            }
            let p = con.endpoints[end];
            let Some((floor, point)) = self.tile(landing).anchor(p, con.radius, h.climb) else {
                continue;
            };
            let target = self.base(landing) | floor;
            let source = self.base(owner) | from as u32;
            let t = self.write_tile(owner);
            unsafe {
                t.points
                    .add(usize::from(poly.vertices[end]))
                    .cast_mut()
                    .write(point)
            }
            t.push(from, target, end as u8, reverse, [0, 0]);
            if end == 0 || con.flags & 1 != 0 {
                self.write_tile(landing).push(
                    floor as usize,
                    source,
                    INTERNAL,
                    side.unwrap_or(INTERNAL),
                    [0, 0],
                );
            }
        }
    }

    fn portals(&mut self, from: usize, to: usize, side: Option<u8>) {
        let count = self.tile(from).params().polys;
        let base = self.base(to);
        for i in 0..count as usize {
            let poly = self.tile(from).poly(i);
            for edge in 0..poly.count as usize {
                let mark = poly.adjacent[edge];
                let dir = mark as u8;
                if mark & PORTAL == 0
                    || !matches!(dir, 0 | 2 | 4 | 6)
                    || side.is_some_and(|d| d != dir)
                {
                    continue;
                }
                let (a, b) = self.tile(from).edge(&poly, edge);
                let axis = if dir == 0 || dir == 4 { 2 } else { 0 };
                let matches = self.tile(to).matching(a, b, axis, opposite(dir));
                for (id, bounds) in matches.into_iter().flatten() {
                    let mut interval = bounds.map(|x| {
                        let t = (x - a[axis]) / (b[axis] - a[axis]);
                        (t.clamp(0., 1.) * 255.) as u8
                    });
                    if interval[0] > interval[1] {
                        interval.swap(0, 1);
                    }
                    self.write_tile(from)
                        .push(i, base | id, edge as u8, dir, interval);
                }
            }
        }
    }
}

impl Tile {
    // Only occupied slots enter link construction. All vertex and polygon
    // indices were checked before insertion into the mesh.
    fn params(&self) -> &Header {
        unsafe { &*self.header }
    }
    fn poly(&self, i: usize) -> Polygon {
        debug_assert!(i < self.params().polys as usize);
        unsafe { self.polys.add(i).read() }
    }
    fn push(&mut self, i: usize, id: Poly, edge: u8, side: u8, [low, high]: [u8; 2]) {
        let index = self.link_head;
        if index >= self.params().links as u32 {
            return;
        }
        unsafe {
            let link = self.links.add(index as usize).cast_mut();
            let p = self.polys.add(i).cast_mut();
            self.link_head = (*link).next;
            link.write(Link {
                id,
                next: (*p).first,
                edge,
                side,
                low,
                high,
            });
            (*p).first = index;
        }
    }
    fn internal(&mut self, base: Poly) {
        for i in 0..self.params().polys as usize {
            let poly = self.poly(i);
            unsafe { (*self.polys.add(i).cast_mut()).first = END }
            if poly.kind_area >> 6 == 1 {
                continue;
            }
            for edge in (0..poly.count as usize).rev() {
                let dest = poly.adjacent[edge];
                if dest != 0 && dest & PORTAL == 0 {
                    self.push(i, base | u32::from(dest - 1), edge as u8, INTERNAL, [0, 0]);
                }
            }
        }
    }
    fn anchor(&self, center: V, radius: f32, climb: f32) -> Option<(u32, V)> {
        let h = self.params();
        let extent = [radius, climb, radius];
        let lo = std::array::from_fn(|i| center[i] - extent[i]);
        let hi = std::array::from_fn(|i| center[i] + extent[i]);
        let mut best = f32::MAX;
        let mut candidate = None;
        let mut remaining = 128;
        self.enumerate(
            h,
            lo,
            hi,
            |_| true,
            |index| {
                if remaining == 0 {
                    return;
                }
                remaining -= 1;
                let Some(cell) = self.cell(h, index, &[1.; 64]) else {
                    return;
                };
                let (point, over) = cell.closest(center);
                let distance = if over {
                    let excess = (point[1] - center[1]).abs() - h.climb;
                    if excess > 0. { excess * excess } else { 0. }
                } else {
                    super::super::distance2(point, center)
                };
                if distance < best {
                    best = distance;
                    candidate = Some((index, point));
                }
            },
        );
        candidate.filter(|(_, p)| {
            let dx = p[0] - center[0];
            let dz = p[2] - center[2];
            dx * dx + dz * dz <= radius * radius
        })
    }
    fn edge(&self, p: &Polygon, j: usize) -> (V, V) {
        let at = |k: usize| unsafe { self.points.add(usize::from(p.vertices[k])).read() };
        (at(j), at((j + 1) % usize::from(p.count)))
    }

    // Neighbour tiles may have different resolutions. Clamp the shared
    // segment of each matching edge, in polygon order, to four neighbours.
    fn matching(&self, a: V, b: V, axis: usize, side: u8) -> [Option<(u32, [f32; 2])>; 4] {
        let slab = Slab::new(a, b, axis);
        let code = PORTAL | u16::from(side);
        let mut out = [None; 4];
        let mut used = 0;
        let h = self.params();
        for i in 0..h.polys as usize {
            let poly = self.poly(i);
            for j in 0..poly.count as usize {
                if poly.adjacent[j] != code {
                    continue;
                }
                let (c, d) = self.edge(&poly, j);
                if (a[2 - axis] - c[2 - axis]).abs() > 0.01 {
                    continue;
                }
                let other = Slab::new(c, d, axis);
                if let Some(range) = slab.overlap(other, h.climb) {
                    out[used] = Some((i as u32, range));
                    used += 1;
                    if used == 4 {
                        return out;
                    }
                    break;
                }
            }
        }
        out
    }
}

struct Slab {
    left: f32,
    right: f32,
    slope: f32,
    intercept: f32,
}
impl Slab {
    fn new(a: V, b: V, axis: usize) -> Self {
        let (a, b) = if a[axis] < b[axis] { (a, b) } else { (b, a) };
        let left = a[axis];
        let right = b[axis];
        let slope = (b[1] - a[1]) / (right - left);
        Self {
            left,
            right,
            slope,
            intercept: a[1] - slope * left,
        }
    }
    fn y(&self, x: f32) -> f32 {
        self.slope * x + self.intercept
    }
    fn overlap(&self, b: Self, climb: f32) -> Option<[f32; 2]> {
        // Reject sides which only touch at the tip. Height is checked
        // on inset endpoints but links cover the non-inset interval.
        let left = self.left.max(b.left);
        let right = self.right.min(b.right);
        let lo = left + 0.01;
        let hi = right - 0.01;
        if lo > hi {
            return None;
        }
        let dy0 = b.y(lo) - self.y(lo);
        let dy1 = b.y(hi) - self.y(hi);
        let tolerance = (climb * 2.) * (climb * 2.);
        (dy0 * dy1 < 0. || dy0 * dy0 <= tolerance || dy1 * dy1 <= tolerance)
            .then_some([left, right])
    }
}
