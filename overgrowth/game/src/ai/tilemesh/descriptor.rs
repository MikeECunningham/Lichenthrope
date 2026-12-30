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
pub(crate) struct Source {
    pub(crate) vertices: *const [u16; 3],
    pub(crate) vertex_count: i32,
    pub(crate) cells: *const u16,
    pub(crate) flags: *const u16,
    pub(crate) areas: *const u8,
    pub(crate) polygons: i32,
    pub(crate) sides: i32,
    pub(crate) detail: *const [u32; 4],
    pub(crate) points: *const V,
    pub(crate) point_count: i32,
    pub(crate) triangles: *const [u8; 4],
    pub(crate) triangle_count: i32,
    pub(crate) jumps: *const [V; 2],
    pub(crate) radii: *const f32,
    pub(crate) jump_flags: *const u16,
    pub(crate) jump_areas: *const u8,
    pub(crate) directions: *const u8,
    pub(crate) identities: *const u32,
    pub(crate) jump_count: i32,
    pub(crate) user: u32,
    pub(crate) x: i32,
    pub(crate) z: i32,
    pub(crate) layer: i32,
    pub(crate) low: V,
    pub(crate) high: V,
    pub(crate) height: f32,
    pub(crate) radius: f32,
    pub(crate) climb: f32,
    pub(crate) width: f32,
    pub(crate) rise: f32,
    pub(crate) tree: bool,
}
const _: () = {
    assert!(size_of::<Source>() == 208 && offset_of!(Source, tree) == 200);
    assert!(offset_of!(Source, detail) == 48 && offset_of!(Source, jumps) == 88);
    assert!(offset_of!(Source, user) == 140 && offset_of!(Source, low) == 156);
};
