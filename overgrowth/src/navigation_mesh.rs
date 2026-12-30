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
//! Altered Rust port of Detour 1.x tile lookup, reference validation and
//! polygon enumeration. The order is observable. In particular a point at
//! a seam can have distance zero to two floors and the first one wins.
//!
//! # Safety
//! A live query borrows a loaded, validated dtNavMesh. The owner must keep
//! the tile array, hash chains and tile data immutable for the entire call.
//! References to its contents cannot outlive the call. A stale reference
//! never selects a replacement tile, even if its array index was recycled.
use super::{Cell, Graph, Link, Poly, V};
use std::mem::offset_of;

#[path = "navigation_builder.rs"]
mod builder;
#[path = "navigation_links.rs"]
mod connections;
#[path = "navigation_tiles.rs"]
pub(crate) mod storage;

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(lich_client, derive(bytemuck::Pod, bytemuck::Zeroable))]
struct Parameters {
    origin: V,
    width: f32,
    depth: f32,
    capacity: i32,
    polygons: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Connection {
    endpoints: [V; 2],
    radius: f32,
    index: u16,
    flags: u8,
    side: u8,
    user: u32,
}

#[repr(C)]
pub(crate) struct Mesh {
    parameters: Parameters,
    origin: V,
    width: f32,
    depth: f32,
    capacity: i32,
    buckets: i32,
    mask: i32,
    positions: *const *const Tile,
    free: *const Tile,
    tiles: *const Tile,
    salt_bits: u32,
    tile_bits: u32,
    poly_bits: u32,
}

#[repr(C)]
struct Tile {
    salt: u32,
    link_head: u32,
    header: *const Header,
    polys: *const Polygon,
    points: *const V,
    links: *const Link,
    detail: *const Detail,
    extra: *const V,
    faces: *const [u8; 4],
    tree: *const Node,
    connections: *const Connection,
    data: *const u8,
    bytes: i32,
    flags: i32,
    next: *const Tile,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Header {
    magic: i32,
    version: i32,
    x: i32,
    z: i32,
    layer: i32,
    user: u32,
    polys: i32,
    points: i32,
    links: i32,
    detail: i32,
    extra: i32,
    faces: i32,
    nodes: i32,
    connections: i32,
    first_off_mesh: i32,
    height: f32,
    radius: f32,
    climb: f32,
    low: V,
    high: V,
    quantization: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Polygon {
    first: u32,
    vertices: [u16; 6],
    adjacent: [u16; 6],
    flags: u16,
    count: u8,
    kind_area: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Detail {
    point: u32,
    face: u32,
    count: u8,
    triangles: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Node {
    low: [u16; 3],
    high: [u16; 3],
    index: i32,
}

const _: () = {
    assert!(size_of::<Parameters>() == 28 && size_of::<Connection>() == 36);
    assert!(size_of::<Mesh>() == 104);
    assert!(offset_of!(Mesh, positions) == 64 && offset_of!(Mesh, tiles) == 80);
    assert!(size_of::<Tile>() == 104 && offset_of!(Tile, next) == 96);
    assert!(size_of::<Header>() == 100 && offset_of!(Header, climb) == 68);
    assert!(size_of::<Polygon>() == 32 && offset_of!(Polygon, kind_area) == 31);
    assert!(size_of::<Detail>() == 12 && size_of::<Node>() == 16);
};

fn mask(bits: u32) -> u32 {
    (1u32 << bits) - 1
}
fn hash(x: i32, z: i32, mask: u32) -> usize {
    let a = (x as u32).wrapping_mul(0x8da6_b343);
    let b = (z as u32).wrapping_mul(0xd816_3841);
    (a.wrapping_add(b) & mask) as usize
}

impl Mesh {
    fn valid(&self) -> bool {
        self.capacity > 0
            && !self.tiles.is_null()
            && self.buckets > 0
            && !self.positions.is_null()
            && self.mask == self.buckets - 1
            && self.salt_bits > 0
            && self.salt_bits < 32
            && u64::from(self.salt_bits) + u64::from(self.tile_bits) + u64::from(self.poly_bits)
                <= 32
            && self.width > 0.
            && self.depth > 0.
    }
    fn resolve(&self, id: Poly) -> Option<(&Tile, &Header, u32)> {
        if id == 0 || !self.valid() {
            return None;
        }
        let index = (id >> self.poly_bits) & mask(self.tile_bits);
        if index >= self.capacity as u32 {
            return None;
        }
        // This mesh is immutable and all slots are present up to capacity.
        let tile = unsafe { &*self.tiles.add(index as usize) };
        if tile.salt != ((id >> (self.poly_bits + self.tile_bits)) & mask(self.salt_bits)) {
            return None;
        }
        let header = unsafe { tile.header.as_ref()? };
        let local = id & mask(self.poly_bits);
        (header.polys > 0 && local < header.polys as u32).then_some((tile, header, local))
    }

    fn location(&self, p: V) -> Option<(i32, i32)> {
        let x = ((p[0] - self.origin[0]) / self.width).floor();
        let z = ((p[2] - self.origin[2]) / self.depth).floor();
        (x.is_finite() && z.is_finite()).then_some((x as i32, z as i32))
    }

    fn at(&self, x: i32, z: i32, visit: impl FnMut(&Tile, &Header, Poly)) {
        self.walk_bucket(x, z, 32, visit);
    }

    fn walk_bucket(&self, x: i32, z: i32, limit: i32, mut visit: impl FnMut(&Tile, &Header, Poly)) {
        let bucket = hash(x, z, self.mask as u32);
        let mut next = unsafe { self.positions.add(bucket).read() };
        let mut count = 0;
        for _ in 0..self.capacity {
            if next.is_null() {
                break;
            }
            let offset = (next as usize).wrapping_sub(self.tiles as usize);
            let index = offset / size_of::<Tile>();
            if !offset.is_multiple_of(size_of::<Tile>()) || index >= self.capacity as usize {
                break;
            }
            let tile = unsafe { &*self.tiles.add(index) };
            next = tile.next;
            let Some(header) = (unsafe { tile.header.as_ref() }) else {
                continue;
            };
            if header.x != x || header.z != z {
                continue;
            }
            let base = (tile.salt << (self.tile_bits + self.poly_bits))
                | ((index as u32) << self.poly_bits);
            visit(tile, header, base);
            count += 1;
            if count == limit {
                break;
            }
        }
    }

    fn bounds(&self, lo: V, hi: V, mut visit: impl FnMut(&Tile, &Header, Poly)) -> bool {
        if !self.valid() {
            return false;
        }
        let (Some((x0, z0)), Some((x1, z1))) = (self.location(lo), self.location(hi)) else {
            return false;
        };
        if x0 > x1 || z0 > z1 {
            return true;
        }
        // Very small tiles or a script-supplied enormous search radius could
        // otherwise walk billions of empty coordinates. Preserve z,x order
        // and the per-coordinate chain order on the sparse path too.
        let area = (u64::from(x0.abs_diff(x1)) + 1).saturating_mul(u64::from(z0.abs_diff(z1)) + 1);
        if area > 65536 {
            let mut live = std::collections::BTreeSet::new();
            for i in 0..self.capacity as usize {
                let Some(h) = (unsafe { (*self.tiles.add(i)).header.as_ref() }) else {
                    continue;
                };
                if (x0..=x1).contains(&h.x) && (z0..=z1).contains(&h.z) {
                    live.insert((h.z, h.x));
                }
            }
            for (z, x) in live {
                self.at(x, z, &mut visit);
            }
        } else {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    self.at(x, z, &mut visit);
                }
            }
        }
        true
    }
}

impl Tile {
    fn polygon(&self, header: &Header, index: u32) -> Option<&Polygon> {
        if self.polys.is_null() || header.polys <= 0 || index >= header.polys as u32 {
            return None;
        }
        Some(unsafe { &*self.polys.add(index as usize) })
    }

    fn points(&self, header: &Header, poly: &Polygon) -> Option<[V; 6]> {
        if self.points.is_null() || !(2..=6).contains(&poly.count) {
            return None;
        }
        let mut points = [[0.; 3]; 6];
        for (dst, &index) in points
            .iter_mut()
            .zip(&poly.vertices)
            .take(poly.count as usize)
        {
            if i32::from(index) >= header.points {
                return None;
            }
            *dst = unsafe { self.points.add(index as usize).read() };
        }
        Some(points)
    }

    fn cell(&self, h: &Header, index: u32, costs: &[f32; 64]) -> Option<Cell> {
        let poly = self.polygon(h, index)?;
        let kind = poly.kind_area >> 6;
        let mut cell = Cell {
            points: self.points(h, poly)?,
            links: self.links,
            first: poly.first,
            capacity: u32::try_from(h.links).ok()?,
            flags: poly.flags,
            count: poly.count,
            kind,
            cost: costs[usize::from(poly.kind_area & 63)],
            ..Cell::default()
        };
        if kind == 0 && !self.detail.is_null() && !self.faces.is_null() {
            if index >= u32::try_from(h.detail).ok()? {
                return None;
            }
            let info = unsafe { &*self.detail.add(index as usize) };
            cell.vertices = u32::from(info.count);
            cell.faces = u32::from(info.triangles);
            if info.point.checked_add(cell.vertices)? > u32::try_from(h.extra).ok()?
                || info.face.checked_add(cell.faces)? > u32::try_from(h.faces).ok()?
            {
                return None;
            }
            cell.triangles = unsafe { self.faces.add(info.face as usize) };
            if cell.vertices > 0 {
                if self.extra.is_null() {
                    return None;
                }
                cell.detail = unsafe { self.extra.add(info.point as usize) };
            }
        }
        Some(cell)
    }
}

fn overlaps<T: PartialOrd>(lo: [T; 3], hi: [T; 3], other_lo: [T; 3], other_hi: [T; 3]) -> bool {
    (0..3).all(|axis| lo[axis] <= other_hi[axis] && hi[axis] >= other_lo[axis])
}

impl Header {
    fn quantize(&self, lo: V, hi: V) -> ([u16; 3], [u16; 3]) {
        let at = |v: f32, i: usize| {
            let relative = v.max(self.low[i]).min(self.high[i]) - self.low[i];
            self.quantization * relative
        };
        // Round the lower edge down to even, the upper edge up to odd.
        (
            std::array::from_fn(|i| (at(lo[i], i) as u32 as u16) & 0xfffe),
            std::array::from_fn(|i| ((at(hi[i], i) + 1.) as u32 as u16) | 1),
        )
    }
}

impl Graph {
    pub(super) fn cell(&self, id: Poly) -> Option<Cell> {
        let mesh = unsafe { self.mesh.as_ref()? };
        let (tile, h, index) = mesh.resolve(id)?;
        tile.cell(h, index, &self.costs)
    }

    fn passes(&self, poly: &Polygon) -> bool {
        self.include & poly.flags != 0 && self.exclude & poly.flags == 0
    }

    fn candidates(&self, tile: &Tile, h: &Header, lo: V, hi: V, emit: impl FnMut(u32)) {
        tile.enumerate(h, lo, hi, |p| self.passes(p), emit)
    }
}

impl Tile {
    fn enumerate(
        &self,
        h: &Header,
        lo: V,
        hi: V,
        accept: impl Fn(&Polygon) -> bool,
        mut emit: impl FnMut(u32),
    ) {
        if !self.tree.is_null() {
            let (min, max) = h.quantize(lo, hi);
            let mut i = 0usize;
            while i < h.nodes.max(0) as usize {
                let node = unsafe { &*self.tree.add(i) };
                let overlap = overlaps(min, max, node.low, node.high);
                if node.index >= 0 && overlap {
                    let index = node.index as u32;
                    if self.polygon(h, index).is_some_and(&accept) {
                        emit(index);
                    }
                }
                i += if node.index < 0 && !overlap {
                    node.index.unsigned_abs() as usize
                } else {
                    1
                };
            }
        } else {
            for index in 0..h.polys.max(0) as u32 {
                let Some(poly) = self.polygon(h, index) else {
                    continue;
                };
                if poly.kind_area >> 6 == 1 || !accept(poly) {
                    continue;
                }
                let Some(points) = self.points(h, poly) else {
                    continue;
                };
                let (mut low, mut high) = (points[0], points[0]);
                for point in &points[1..poly.count as usize] {
                    for axis in 0..3 {
                        low[axis] = low[axis].min(point[axis]);
                        high[axis] = high[axis].max(point[axis]);
                    }
                }
                if overlaps(lo, hi, low, high) {
                    emit(index);
                }
            }
        }
    }
}

impl Graph {
    pub(super) fn nearest_id(&self, center: V, extent: V) -> Option<Poly> {
        let mesh = unsafe { self.mesh.as_ref()? };
        let lo = std::array::from_fn(|i| center[i] - extent[i]);
        let hi = std::array::from_fn(|i| center[i] + extent[i]);
        let mut best = f32::MAX;
        let mut result = 0;
        let ok = mesh.bounds(lo, hi, |tile, h, base| {
            self.candidates(tile, h, lo, hi, |index| {
                let Some(cell) = tile.cell(h, index, &self.costs) else {
                    return;
                };
                let (point, over) = cell.closest(center);
                let distance = if over {
                    let y = (center[1] - point[1]).abs() - h.climb;
                    if y > 0. { y * y } else { 0. }
                } else {
                    super::distance2(center, point)
                };
                if distance < best {
                    best = distance;
                    result = base | index;
                }
            });
        });
        ok.then_some(result)
    }
}
