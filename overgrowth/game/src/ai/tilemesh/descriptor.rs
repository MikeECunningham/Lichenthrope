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
//! Altered Rust form of Detour's tile descriptor, shared by the game bake
//! and the navigation storage layer. The builder consumes these views
//! synchronously and never serializes the addresses.
use std::mem::offset_of;
type V = [f32; 3];

#[repr(C)]
pub(super) struct Source {
    pub(super) vertices: *const [u16; 3],
    pub(super) vertex_count: i32,
    pub(super) cells: *const u16,
    pub(super) flags: *const u16,
    pub(super) areas: *const u8,
    pub(super) polygons: i32,
    pub(super) sides: i32,
    pub(super) detail: *const [u32; 4],
    pub(super) points: *const V,
    pub(super) point_count: i32,
    pub(super) triangles: *const [u8; 4],
    pub(super) triangle_count: i32,
    pub(super) jumps: *const [V; 2],
    pub(super) radii: *const f32,
    pub(super) jump_flags: *const u16,
    pub(super) jump_areas: *const u8,
    pub(super) directions: *const u8,
    pub(super) identities: *const u32,
    pub(super) jump_count: i32,
    pub(super) user: u32,
    pub(super) x: i32,
    pub(super) z: i32,
    pub(super) layer: i32,
    pub(super) low: V,
    pub(super) high: V,
    pub(super) height: f32,
    pub(super) radius: f32,
    pub(super) climb: f32,
    pub(super) width: f32,
    pub(super) rise: f32,
    pub(super) tree: bool,
}
const _: () = {
    assert!(size_of::<Source>() == 208 && offset_of!(Source, tree) == 200);
    assert!(offset_of!(Source, detail) == 48 && offset_of!(Source, jumps) == 88);
    assert!(offset_of!(Source, user) == 140 && offset_of!(Source, low) == 156);
};
