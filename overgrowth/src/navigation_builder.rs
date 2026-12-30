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
//! Altered Rust port of Detour's tiled mesh builder. Translate the Recast
//! arrays to a packed DNAV v7 buffer, including the unsplit jump endpoints
//! and the escape offsets used by the polygon query. The byte layout is
//! part of the save, checkpoint and multiplayer content contracts.
use super::*;

#[cfg(lich_client)]
use crate::ai::tilemesh::descriptor;
#[cfg(not(lich_client))]
#[path = "../game/src/ai/tilemesh/descriptor.rs"]
mod descriptor;
use descriptor::Source;

struct Geometry<'a> {
    source: &'a Source,
    vertices: &'a [[u16; 3]],
    cells: &'a [u16],
    flags: &'a [u16],
    areas: &'a [u8],
    detail: &'a [[u32; 4]],
    points: &'a [V],
    triangles: &'a [[u8; 4]],
    jumps: &'a [[V; 2]],
    radii: &'a [f32],
    jump_flags: &'a [u16],
    jump_areas: &'a [u8],
    directions: &'a [u8],
    identities: &'a [u32],
}

// SAFETY: Recast arrays are immutable for the duration of construction.
// Each non-null one has the element count specified in the C descriptor.
unsafe fn read<'a, T>(ptr: *const T, count: i32) -> Option<&'a [T]> {
    if count == 0 {
        return Some(&[]);
    }
    if count < 0 || ptr.is_null() || !ptr.is_aligned() {
        return None;
    }
    Some(unsafe { std::slice::from_raw_parts(ptr, count as usize) })
}
impl Source {
    unsafe fn borrow(&self) -> Option<Geometry<'_>> {
        if !(3..=6).contains(&self.sides)
            || !(1..0xffff).contains(&self.vertex_count)
            || !(1..=0xffff).contains(&self.polygons)
            || self.width <= 0.
            || self.rise <= 0.
        {
            return None;
        }
        unsafe {
            Some(Geometry {
                source: self,
                vertices: read(self.vertices, self.vertex_count)?,
                cells: read(self.cells, self.polygons * self.sides * 2)?,
                flags: read(self.flags, self.polygons)?,
                areas: read(self.areas, self.polygons)?,
                detail: read(
                    self.detail,
                    if self.detail.is_null() {
                        0
                    } else {
                        self.polygons
                    },
                )?,
                points: read(self.points, self.point_count)?,
                triangles: read(self.triangles, self.triangle_count)?,
                jumps: read(self.jumps, self.jump_count)?,
                radii: read(self.radii, self.jump_count)?,
                jump_flags: read(self.jump_flags, self.jump_count)?,
                jump_areas: read(self.jump_areas, self.jump_count)?,
                directions: read(self.directions, self.jump_count)?,
                identities: read(
                    self.identities,
                    if self.identities.is_null() {
                        0
                    } else {
                        self.jump_count
                    },
                )?,
            })
        }
    }
    fn side(&self, p: V) -> u8 {
        let x = if p[0] >= self.high[0] {
            1
        } else if p[0] < self.low[0] {
            -1
        } else {
            0
        };
        let z = if p[2] >= self.high[2] {
            1
        } else if p[2] < self.low[2] {
            -1
        } else {
            0
        };
        match (x, z) {
            (1, 0) => 0,
            (1, 1) => 1,
            (0, 1) => 2,
            (-1, 1) => 3,
            (-1, 0) => 4,
            (-1, -1) => 5,
            (0, -1) => 6,
            (1, -1) => 7,
            _ => 0xff,
        }
    }
}

impl Node {
    fn single(i: usize) -> Self {
        Node {
            low: [u16::MAX; 3],
            high: [0; 3],
            index: i as i32,
        }
    }
    fn extend(&mut self, p: [u16; 3]) {
        for (axis, value) in p.into_iter().enumerate() {
            self.low[axis] = self.low[axis].min(value);
            self.high[axis] = self.high[axis].max(value);
        }
    }
    fn axis(&self) -> usize {
        let size = |i: usize| self.high[i].wrapping_sub(self.low[i]);
        let mut longest = 0;
        for i in 1..3 {
            if size(i) > size(longest) {
                longest = i
            }
        }
        longest
    }
}

/// The Linux reference preserves equal-key input order at every split.
/// Use an explicitly stable sort for that rule on every platform.
fn subdivide(items: &mut [Node], nodes: &mut Vec<Node>) {
    if items.len() == 1 {
        nodes.push(items[0]);
        return;
    }
    let parent = nodes.len();
    let mut bounds = items[0];
    for node in &items[1..] {
        bounds.extend(node.low);
        bounds.extend(node.high);
    }
    nodes.push(bounds);
    let axis = bounds.axis();
    items.sort_by_key(|node| node.low[axis]);
    let (left, right) = items.split_at_mut(items.len() / 2);
    subdivide(left, nodes);
    subdivide(right, nodes);
    nodes[parent].index = -((nodes.len() - parent) as i32);
}

#[derive(Default)]
struct Draft {
    vertices: Vec<V>,
    polygons: Vec<Polygon>,
    links: usize,
    // Explicit zero tail, avoiding uninitialized dtPolyDetail padding.
    detail: Vec<[u32; 3]>,
    extra: Vec<V>,
    faces: Vec<[u8; 4]>,
    nodes: Vec<Node>,
    connections: Vec<Connection>,
}

impl Geometry<'_> {
    fn prepare(&self) -> Option<Draft> {
        let p = self.source;
        let mut tile = Draft::default();
        tile.vertices.reserve(self.vertices.len());
        for &[x, y, z] in self.vertices {
            tile.vertices.push([
                p.low[0] + f32::from(x) * p.width,
                p.low[1] + f32::from(y) * p.rise,
                p.low[2] + f32::from(z) * p.width,
            ]);
        }
        let nvp = p.sides as usize;
        let mut leaves = Vec::new();
        let scale = 1.0 / p.width;
        for (i, packed) in self.cells.chunks_exact(nvp * 2).enumerate() {
            let count = packed[..nvp]
                .iter()
                .position(|&word| word == 0xffff)
                .unwrap_or(nvp);
            if count < 3 {
                return None;
            }
            let mut poly = Polygon {
                first: 0,
                vertices: [0; 6],
                adjacent: [0; 6],
                flags: self.flags[i],
                count: count as u8,
                kind_area: self.areas[i] & 63,
            };
            let mut node = Node::single(i);
            tile.links += count;
            for j in 0..count {
                let point = packed[j];
                poly.vertices[j] = point;
                let &coord = self.vertices.get(usize::from(point))?;
                if self.detail.is_empty() {
                    node.extend(coord)
                }
                let index = packed[j + nvp];
                poly.adjacent[j] = if index & 0x8000 == 0 {
                    index + 1
                } else {
                    let direction = index & 15;
                    if direction != 15 {
                        tile.links += 2
                    }
                    match direction {
                        0 => 0x8004,
                        1 => 0x8002,
                        2 => 0x8000,
                        3 => 0x8006,
                        _ => 0,
                    }
                };
            }
            tile.polygons.push(poly);
            if let Some(&[start, n, first, faces]) = self.detail.get(i) {
                let range = start as usize..(start as usize + n as usize);
                let vertices = self.points.get(range)?;
                let extra = vertices.get(count..)?;
                if extra.len() > 255
                    || faces > 255
                    || first as usize + faces as usize > self.triangles.len()
                    || tile.extra.len() + extra.len() > 0xffff
                {
                    return None;
                }
                tile.detail.push([
                    tile.extra.len() as u32,
                    first,
                    (extra.len() as u32) | (faces << 8),
                ]);
                tile.extra.extend_from_slice(extra);
                for v in vertices {
                    node.extend(std::array::from_fn(|k| ((v[k] - p.low[k]) * scale) as u16));
                }
            } else {
                let first = tile.faces.len() as u32;
                tile.detail.push([0, first, ((count - 2) as u32) << 8]);
                // Triangulate a fan and mark only its exterior edges.
                for j in 2..count {
                    let flags = 4 | u8::from(j == 2) | (u8::from(j + 1 == count) << 4);
                    tile.faces.push([0, (j - 1) as u8, j as u8, flags]);
                }
                node.low[1] = (f32::from(node.low[1]) * p.rise / p.width).floor() as u32 as u16;
                node.high[1] = (f32::from(node.high[1]) * p.rise / p.width).ceil() as u32 as u16;
            }
            if p.tree {
                leaves.push(node);
            }
        }
        if !self.detail.is_empty() {
            tile.faces.extend_from_slice(self.triangles);
        }
        if p.tree {
            tile.nodes.reserve(leaves.len() * 2);
            subdivide(&mut leaves, &mut tile.nodes);
            // DNAV stores 2n nodes, including one trailing zero record.
            tile.nodes.push(Node {
                low: [0; 3],
                high: [0; 3],
                index: 0,
            });
        }
        if !self.jumps.is_empty() {
            self.connect(&mut tile)?;
        }
        Some(tile)
    }

    fn connect(&self, tile: &mut Draft) -> Option<()> {
        let p = self.source;
        let heights = if self.points.is_empty() {
            &tile.vertices[..]
        } else {
            self.points
        };
        let bottom = heights.iter().map(|v| v[1]).fold(f32::MAX, f32::min) - p.climb;
        let top = heights.iter().map(|v| v[1]).fold(f32::MIN, f32::max) + p.climb;
        for (i, &[a, b]) in self.jumps.iter().enumerate() {
            let side = p.side(b);
            // Budget the incoming end even if the other tile owns it.
            if side == 0xff {
                tile.links += 2;
            }
            if p.side(a) != 0xff || a[1] < bottom || a[1] > top {
                continue;
            }
            tile.links += 2;
            let first = u16::try_from(tile.vertices.len()).ok()?;
            let index = u16::try_from(tile.polygons.len()).ok()?;
            tile.connections.push(Connection {
                endpoints: [a, b],
                radius: self.radii[i],
                index,
                side,
                flags: u8::from(self.directions[i] != 0),
                user: self.identities.get(i).copied().unwrap_or(0),
            });
            tile.polygons.push(Polygon {
                first: 0,
                vertices: [first, first.checked_add(1)?, 0, 0, 0, 0],
                adjacent: [0; 6],
                flags: self.jump_flags[i],
                count: 2,
                kind_area: 0x40 | (self.jump_areas[i] & 63),
            });
            tile.vertices.extend_from_slice(&[a, b]);
        }
        Some(())
    }
}

impl Draft {
    fn encode(&self, p: &Source) -> Option<(*mut u8, i32)> {
        let header = Header {
            magic: i32::from_be_bytes(*b"DNAV"),
            version: 7,
            x: p.x,
            z: p.z,
            layer: p.layer,
            user: p.user,
            polys: i32::try_from(self.polygons.len()).ok()?,
            points: i32::try_from(self.vertices.len()).ok()?,
            links: i32::try_from(self.links).ok()?,
            detail: p.polygons,
            extra: i32::try_from(self.extra.len()).ok()?,
            faces: i32::try_from(self.faces.len()).ok()?,
            nodes: i32::try_from(self.nodes.len()).ok()?,
            connections: i32::try_from(self.connections.len()).ok()?,
            first_off_mesh: p.polygons,
            height: p.height,
            radius: p.radius,
            climb: p.climb,
            low: p.low,
            high: p.high,
            quantization: 1.0 / p.width,
        };
        // These records have no padding. The compiler-checked tile layouts
        // specify both element sizes and offsets in the shared buffer.
        let parts = [
            (
                std::ptr::from_ref(&header).cast::<u8>(),
                size_of::<Header>(),
            ),
            (
                self.vertices.as_ptr().cast(),
                self.vertices.len() * size_of::<V>(),
            ),
            (
                self.polygons.as_ptr().cast(),
                self.polygons.len() * size_of::<Polygon>(),
            ),
            (std::ptr::null(), self.links * size_of::<Link>()),
            (
                self.detail.as_ptr().cast(),
                self.detail.len() * size_of::<Detail>(),
            ),
            (
                self.extra.as_ptr().cast(),
                self.extra.len() * size_of::<V>(),
            ),
            (self.faces.as_ptr().cast(), self.faces.len() * 4),
            (
                self.nodes.as_ptr().cast(),
                self.nodes.len() * size_of::<Node>(),
            ),
            (
                self.connections.as_ptr().cast(),
                self.connections.len() * size_of::<Connection>(),
            ),
        ];
        let bytes = i32::try_from(parts.iter().map(|p| p.1).sum::<usize>()).ok()?;
        let data = storage::array::<u8>(bytes);
        if data.is_null() {
            return None;
        }
        let mut offset = 0;
        for (src, len) in parts {
            if !src.is_null() && len > 0 {
                unsafe { std::ptr::copy_nonoverlapping(src, data.add(offset), len) }
            }
            offset += len;
        }
        Some((data, bytes))
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(super) unsafe extern "C" fn lich_tiles_build(
    source: &Source,
    output: &mut *mut u8,
    length: &mut i32,
) -> bool {
    let result = unsafe { source.borrow() }
        .and_then(|g| g.prepare())
        .and_then(|d| d.encode(source));
    let Some((data, bytes)) = result else {
        return false;
    };
    *output = data;
    *length = bytes;
    true
}
