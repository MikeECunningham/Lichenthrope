//! Rust version of Overdone's Graphics/decal_cluster_bounds.h (Apache-2.0).
//! Project light or decal volumes into the tiled renderer. Homogeneous
//! division, integer casts and logarithmic slices all require finite inputs.
//! The order of the early exits is significant for the debug counters.
#![forbid(unsafe_code)]
use super::transform::{M, V, multiply, point};
use std::array::from_fn;
pub(super) const W_MIN: f32 = 1e-6;
const AXIS_MIN: f32 = 1e-8;

#[repr(i32)]
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Status {
    Visible,
    Culled,
    Degenerate,
    InvalidWorld,
    InvalidView,
    InvalidProjection,
    InvalidGrid,
}
use Status::*;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Volume {
    center: V,
    dims: V,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Bounds {
    min: V,
    max: V,
}

pub(super) type Grid = [u32; 6];

fn finite<const N: usize>(v: &[f32; N]) -> bool {
    v.iter().all(|c| c.is_finite())
}

pub(super) fn invertible(m: &M) -> bool {
    if !finite(m) {
        return false;
    }
    let mut rows: [[f64; 4]; 4] = from_fn(|r| from_fn(|c| m[c * 4 + r] as f64));
    for c in 0..4 {
        let mut pivot = c;
        for r in c + 1..4 {
            if rows[r][c].abs() > rows[pivot][c].abs() {
                pivot = r;
            }
        }
        if rows[pivot][c] == 0.0 {
            return false;
        }
        rows.swap(c, pivot);
        let first = rows[c];
        for row in &mut rows[c + 1..] {
            let scale = row[c] / first[c];
            for j in c + 1..4 {
                row[j] -= scale * first[j];
            }
        }
    }
    true
}

fn has_volume(m: &M) -> bool {
    let mut lengths = [0.0; 3];
    let column = |c: usize| [m[c * 4] as f64, m[c * 4 + 1] as f64, m[c * 4 + 2] as f64];
    for (index, length) in lengths.iter_mut().enumerate() {
        for x in column(index) {
            *length += x * x;
        }
        if *length <= (AXIS_MIN as f64) * AXIS_MIN as f64 {
            return false;
        }
    }
    let [a, d, g] = column(0);
    let [b, e, h] = column(1);
    let [c, f, i] = column(2);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    det.abs() > 1e-8 * (lengths[0] * lengths[1] * lengths[2]).sqrt()
}

impl Volume {
    fn corner(&self, i: usize) -> V {
        from_fn(|j| self.center[j] + self.dims[j] * if i & (1 << j) != 0 { 0.5 } else { -0.5 })
    }

    fn project(&self, matrix: &M, i: usize, error: Status) -> Result<[f32; 4], Status> {
        let p = self.corner(i);
        if !finite(&p) {
            return Err(error);
        }
        let mut out = [0.0; 4];
        point(&mut out, matrix, &[p[0], p[1], p[2], 1.0]);
        Ok(out)
    }
}

impl Bounds {
    fn empty() -> Self {
        Self {
            min: [f32::MAX; 3],
            max: [-f32::MAX; 3],
        }
    }

    // Explicit comparisons retain the first signed zero on ties.
    fn include(&mut self, axis: usize, v: f32) {
        if v < self.min[axis] {
            self.min[axis] = v;
        }
        if v > self.max[axis] {
            self.max[axis] = v;
        }
    }

    fn valid(&self) -> bool {
        finite(&self.min) && finite(&self.max) && (0..3).all(|i| self.min[i] <= self.max[i])
    }
}

pub(super) fn view(min: &V, max: &V, projection: &M, near: f32, out: &mut Bounds) -> Status {
    if !finite(min) || !finite(max) {
        return InvalidView;
    }
    if !finite(projection) || !near.is_finite() || near <= W_MIN {
        return InvalidProjection;
    }
    if (0..3).any(|i| min[i] > max[i]) {
        return InvalidView;
    }
    if min[2] > -near {
        return Culled;
    }
    let mut max = *max;
    max[2] = max[2].min(-near);
    let clipped = Volume {
        center: from_fn(|i| (min[i] + max[i]) * 0.5),
        dims: from_fn(|i| max[i] - min[i]),
    };
    if !finite(&clipped.center) || !finite(&clipped.dims) {
        return InvalidView;
    }
    let mut screen = Bounds::empty();
    for i in 0..8 {
        let Ok(point) = clipped.project(projection, i, InvalidView) else {
            return InvalidView;
        };
        if !finite(&point) || point[3] <= W_MIN {
            return InvalidProjection;
        }
        for (axis, coord) in point[..2].iter().enumerate() {
            let value = coord / point[3];
            if !value.is_finite() {
                return InvalidProjection;
            }
            screen.include(axis, value);
        }
    }
    screen.min[2] = min[2];
    screen.max[2] = max[2];
    *out = screen;
    Visible
}

pub(super) fn project(
    volume: &Volume,
    world: &M,
    view: &M,
    projection: &M,
    near: f32,
    out: &mut Bounds,
) -> Status {
    if !finite(world) || !finite(&volume.center) || !finite(&volume.dims) {
        return InvalidWorld;
    }
    for d in volume.dims {
        if d < 0.0 {
            return InvalidWorld;
        }
        if d == 0.0 {
            return Degenerate;
        }
    }
    if !has_volume(world) {
        return Degenerate;
    }
    if !finite(view) {
        return InvalidView;
    }
    let transform = multiply(view, world);
    if !finite(&transform) {
        return InvalidView;
    }
    let mut bounds = Bounds::empty();
    for i in 0..8 {
        let Ok(point) = volume.project(&transform, i, InvalidWorld) else {
            return InvalidWorld;
        };
        if !finite(&point) {
            return InvalidView;
        }
        for (axis, coord) in point[..3].iter().enumerate() {
            bounds.include(axis, *coord);
        }
    }
    self::view(&bounds.min, &bounds.max, projection, near, out)
}

// f32 min and max can fold the sign of zero differently across CPUs.
// These implement the C++ first-argument tie rule on finite inputs.
fn clip(value: f32, lo: f32, hi: f32) -> f32 {
    let v = if value < hi { value } else { hi };
    if lo < v { v } else { lo }
}

pub(super) fn grid(
    bounds: &mut Bounds,
    lo: &V,
    hi: &V,
    width: u32,
    height: u32,
    depth: u32,
    near: f32,
    multiplier: f32,
    out: &mut Grid,
) -> Status {
    if !bounds.valid()
        || !finite(lo)
        || !finite(hi)
        || width == 0
        || height == 0
        || depth == 0
        || !near.is_finite()
        || near <= W_MIN
        || !multiplier.is_finite()
        || multiplier <= 0.0
        || (0..3).any(|i| lo[i] > hi[i])
        || lo[0] < 0.0
        || lo[1] < 0.0
        || hi[0] > width as f32
        || hi[1] > height as f32
    {
        return InvalidGrid;
    }
    for i in 0..3 {
        if bounds.min[i] > hi[i] || bounds.max[i] < lo[i] {
            return Culled;
        }
        bounds.min[i] = clip(bounds.min[i], lo[i], hi[i]);
        bounds.max[i] = clip(bounds.max[i], lo[i], hi[i]);
        if bounds.min[i] >= bounds.max[i] {
            return Culled;
        }
    }
    let start = -bounds.max[2] - near + 1.0;
    let end = -bounds.min[2] - near + 1.0;
    if start <= 0.0 || end <= 0.0 {
        return InvalidGrid;
    }
    // std::log(float) and the product round before promotion to double.
    let z_start = (start.ln() * multiplier) as f64;
    let z_end = (end.ln() * multiplier).ceil() as f64;
    if !(0.0..=depth as f64).contains(&z_start) || !(0.0..=depth as f64 + 1.0).contains(&z_end) {
        return InvalidGrid;
    }
    let x_end = (bounds.max[0] as f64).ceil();
    let y_end = (bounds.max[1] as f64).ceil();
    if bounds.min[0] as f64 > width as f64
        || bounds.min[1] as f64 > height as f64
        || x_end > width as f64
        || y_end > height as f64
    {
        return InvalidGrid;
    }
    let grid = [
        bounds.min[0] as u32,
        x_end as u32,
        bounds.min[1] as u32,
        y_end as u32,
        z_start as u32,
        z_end.min((depth - 1) as f64) as u32,
    ];
    *out = grid;
    if grid[0] >= grid[1] || grid[2] >= grid[3] || grid[4] >= grid[5] {
        return Culled;
    }
    Visible
}
