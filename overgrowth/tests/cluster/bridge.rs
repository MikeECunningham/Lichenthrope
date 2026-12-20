//! Comparison harness for the original C++ implementations. The game itself
//! calls the Rust functions directly and does not export these symbols.
// SPDX-License-Identifier: Apache-2.0
#[path = "../../game/src/main/scenegraph/lighting/bounds.rs"]
mod bounds;
#[allow(dead_code)]
#[path = "../../game/src/graphics/transform.rs"]
mod transform;
use bounds::{Bounds, Grid, Status, Volume};
use transform::{M, V};
#[unsafe(no_mangle)]
extern "C" fn lich_cluster_invertible(m: &M) -> bool {
    bounds::invertible(m)
}
#[unsafe(no_mangle)]
extern "C" fn lich_cluster_view(
    lo: &V,
    hi: &V,
    projection: &M,
    near: f32,
    out: &mut Bounds,
) -> Status {
    bounds::view(lo, hi, projection, near, out)
}
#[unsafe(no_mangle)]
extern "C" fn lich_cluster_project(
    b: &Volume,
    world: &M,
    view: &M,
    projection: &M,
    near: f32,
    out: &mut Bounds,
) -> Status {
    bounds::project(b, world, view, projection, near, out)
}
#[unsafe(no_mangle)]
extern "C" fn lich_cluster_grid(
    b: &mut Bounds,
    lo: &V,
    hi: &V,
    x: u32,
    y: u32,
    z: u32,
    near: f32,
    mult: f32,
    out: &mut Grid,
) -> Status {
    bounds::grid(b, lo, hi, x, y, z, near, mult, out)
}
