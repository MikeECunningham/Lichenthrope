/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2009 Erwin Coumans  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89 btHeightfieldTerrainShape.cpp for scalar
//! btScalar=float builds. Heights are read through the shape’s virtual
//! sampler so subclasses can override the borrowed height data.

use super::collision::{dot, sub};
use super::dynamics::{Transform, V, Vector, add, apply, rows, scale};
use super::scalar;
use std::{array::from_fn, ffi::c_void};

#[repr(C)]
struct Field {
    terrain: *const c_void,
    sample: extern "C" fn(*const c_void, i32, i32) -> f32,
    lo: Vector,
    hi: Vector,
    origin: Vector,
    scaling: Vector,
    width: i32,
    length: i32,
    up: i32,
    flip: i32,
    diamond: i32,
    zigzag: i32,
    winding: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Range {
    min: f32,
    max: f32,
}

type Triangle = [Vector; 3];
type Emit = extern "C" fn(*mut c_void, *mut Vector, i32, i32);
const _: () = {
    assert!(std::mem::offset_of!(Field, lo) == 2 * size_of::<usize>());
    assert!(std::mem::offset_of!(Field, width) == 2 * size_of::<usize>() + 64);
    assert!(size_of::<Range>() == 8);
};

fn axes(up: i32) -> (usize, usize, usize) {
    match up {
        0 => (1, 0, 2),
        2 => (0, 2, 1),
        _ => (0, 1, 2),
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_bounds(
    width: f32,
    length: f32,
    min: f32,
    max: f32,
    up: i32,
    lo: *mut Vector,
    hi: *mut Vector,
    origin: *mut Vector,
) {
    let (x, y, z) = axes(up);
    let mut lower = [0.0; 3];
    let mut upper = [0.0; 3];
    lower[y] = min;
    upper[x] = width;
    upper[y] = max;
    upper[z] = length;
    // Construction passes uninitialized btVector3 storage.
    unsafe {
        lo.write(Vector::new(lower));
        hi.write(Vector::new(upper));
        origin.write(Vector::new(scale(add(lower, upper), 0.5)));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_aabb(
    field: &Field,
    transform: &Transform,
    margin: f32,
    lo: *mut Vector,
    hi: *mut Vector,
) {
    let span = sub(field.hi.xyz, field.lo.xyz);
    let half = from_fn(|i| span[i] * field.scaling.xyz[i] * 0.5);
    let basis = rows(&transform.basis).map(|row| row.map(f32::abs));
    let extent = add(apply(basis, half), [margin; 3]);
    let center = transform.origin.xyz;
    unsafe {
        lo.write(Vector::new(sub(center, extent)));
        hi.write(Vector::new(add(center, extent)));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_raw(
    data: *const u8,
    kind: i32,
    factor: f32,
    width: i32,
    x: i32,
    y: i32,
) -> f32 {
    let index = y as usize * width as usize + x as usize;
    // The shape borrows a row-major height array for its entire lifetime.
    unsafe {
        match kind {
            0 => data.cast::<f32>().add(index).read_unaligned(),
            3 => data.cast::<i16>().add(index).read_unaligned() as f32 * factor,
            5 => *data.add(index) as f32 * factor,
            _ => 0.0,
        }
    }
}

impl Field {
    fn height(&self, x: i32, z: i32) -> f32 {
        (self.sample)(self.terrain, x, z)
    }

    fn vertex(&self, i: i32, j: i32) -> Vector {
        let (x, y, z) = axes(self.up);
        let mut v = [0.0; 3];
        v[x] = -((self.width - 1) as f32) / 2.0 + i as f32;
        v[y] = self.height(i, j) - self.origin.xyz[y];
        v[z] = -((self.length - 1) as f32) / 2.0 + j as f32;
        Vector::new(from_fn(|a| v[a] * self.scaling.xyz[a]))
    }

    fn quantize(&self, p: V) -> [i32; 3] {
        from_fn(|i| {
            let mut v = p[i];
            if v < self.lo.xyz[i] {
                v = self.lo.xyz[i];
            }
            if v > self.hi.xyz[i] {
                v = self.hi.xyz[i];
            }
            // The original unsuffixed literal promotes both operands to double.
            (f64::from(v) + if v < 0.0 { -0.5 } else { 0.5 }) as i32
        })
    }

    fn triangles(&self, lo: V, hi: V, mut emit: impl FnMut(&mut Triangle, i32, i32)) {
        let (x, _, z) = axes(self.up);
        let local = |point: V| {
            let scaled = from_fn(|i| point[i] * (1.0 / self.scaling.xyz[i]));
            self.quantize(add(scaled, self.origin.xyz))
        };
        let min = local(lo);
        let max = local(hi);
        let cells = |axis: usize, size: i32| (min[axis] - 1).max(0)..(max[axis] + 1).min(size - 1);
        let (first, last) = if self.winding != 0 { (2, 0) } else { (0, 2) };
        for j in cells(z, self.length) {
            for i in cells(x, self.width) {
                let flip = self.flip != 0
                    || (self.diamond != 0 && (j ^ i) & 1 == 0)
                    || (self.zigzag != 0 && j & 1 == 0);
                let mut v = [
                    self.vertex(i, j),
                    self.vertex(i, j + 1),
                    self.vertex(i + 1, j + i32::from(flip)),
                ];
                if first == 2 {
                    v.swap(0, 2);
                }
                emit(&mut v, 2 * i, j);
                // Bullet reuses one vertex after processTriangle. In particular
                // a custom sample function sees five fetches per quad.
                if flip {
                    v[1] = self.vertex(i + 1, j + 1);
                    v[last] = self.vertex(i + 1, j);
                } else {
                    v[first] = self.vertex(i + 1, j);
                    v[last] = self.vertex(i + 1, j + 1);
                }
                emit(&mut v, 2 * i + 1, j);
            }
        }
    }

    fn ray_cell(&self, x: i32, z: i32, emit: &mut impl FnMut(&mut Triangle, i32, i32)) {
        if x < 0 || z < 0 || x >= self.width - 1 || z >= self.length - 1 {
            return;
        }
        // Ray traversal has its own parity, winding and triangle IDs in 2.89.
        let mut triangle = |coords: [(i32, i32); 3]| {
            let mut v = coords.map(|(i, j)| self.vertex(i, j));
            emit(&mut v, x, z);
        };
        let a = (x, z);
        let b = (x + 1, z);
        let c = (x + 1, z + 1);
        let d = (x, z + 1);
        if self.flip != 0 || (self.diamond != 0 && (z ^ x) & 1 != 0) {
            triangle([a, b, c]);
            triangle([a, c, d]);
        } else {
            triangle([a, d, b]);
            triangle([b, d, c]);
        }
    }

    fn build(&self, size: i32, mut store: impl FnMut(usize, Range)) {
        let width = lich_hf_chunks(self.width, size);
        for row in 0..lich_hf_chunks(self.length, size) {
            let z0 = row * size;
            for col in 0..width {
                let x0 = col * size;
                let mut min = self.height(x0, z0);
                let mut max = min;
                // Include the boundary row and column shared with each neighbor.
                for z in z0..=z0.saturating_add(size).min(self.length - 1) {
                    for x in x0..=x0.saturating_add(size).min(self.width - 1) {
                        let h = self.height(x, z);
                        if h < min {
                            min = h;
                        } else if h > max {
                            max = h;
                        }
                    }
                }
                store((col + row * width) as usize, Range { min, max });
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_vertex(field: &Field, x: i32, y: i32, out: *mut Vector) {
    unsafe { out.write(field.vertex(x, y)) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_quantize(field: &Field, p: &Vector, out: *mut [i32; 3]) {
    unsafe { out.write(field.quantize(p.xyz)) }
}

#[unsafe(no_mangle)]
extern "C" fn lich_hf_triangles(
    field: &Field,
    lo: &Vector,
    hi: &Vector,
    cb: *mut c_void,
    emit: Emit,
) {
    field.triangles(lo.xyz, hi.xyz, |v, i, j| emit(cb, v.as_mut_ptr(), i, j));
}

#[unsafe(no_mangle)]
extern "C" fn lich_hf_chunks(length: i32, size: i32) -> i32 {
    length / size + i32::from(length % size > 0)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_build(field: &Field, size: i32, grid: *mut Range) {
    // The adapter has resized the array, whose entries may be uninitialized.
    field.build(size, |offset, range| unsafe {
        grid.add(offset).write(range)
    });
}

// Each axis advances to its next grid line independently. Starting exactly on
// a line places negative-going rays in the cell immediately before the line.
struct Axis {
    cell: i32,
    step: i32,
    next: f32,
    delta: f32,
}

impl Axis {
    fn new(start: f32, direction: f32) -> Self {
        let mut cell = start.floor() as i32;
        if direction == 0.0 {
            return Self {
                cell,
                step: 0,
                next: 9_999_999.0,
                delta: 9_999_999.0,
            };
        }
        let step = if direction > 0.0 { 1 } else { -1 };
        let delta = 1.0 / direction.abs();
        let mut next = if step == 1 {
            (scalar::ceil(start) - start) * delta
        } else {
            (start - start.floor()) * delta
        };
        if next == 0.0 {
            next += delta;
            if step == -1 {
                cell = cell.saturating_sub(1);
            }
        }
        Self {
            cell,
            step,
            next,
            delta,
        }
    }
}

struct Crossing {
    x: i32,
    z: i32,
    enter: f32,
    exit: f32,
    flat: f32,
    distance: f32,
}

fn grid_ray(begin: V, end: V, z_axis: usize, mut visit: impl FnMut(Crossing)) {
    let diff = sub(begin, end);
    let distance = scalar::sqrt(dot(diff, diff));
    if !distance.is_finite() || f64::from(distance) < 0.0001 {
        return;
    }
    let dx = end[0] - begin[0];
    let dz = end[z_axis] - begin[z_axis];
    let flat = scalar::sqrt(dx * dx + dz * dz);
    let direction = |d| {
        if f64::from(flat) < 0.0001 {
            0.0
        } else {
            d / flat
        }
    };
    let mut x = Axis::new(begin[0], direction(dx));
    let mut z = Axis::new(begin[z_axis], direction(dz));
    let mut enter = 0.0;
    loop {
        // Cross Z first at a corner. At an exact endpoint Bullet also visits
        // the following cell, possibly with zero travel inside it.
        let next_x = x.next < z.next;
        let exit = if next_x { x.next } else { z.next };
        visit(Crossing {
            x: x.cell,
            z: z.cell,
            enter,
            exit: if exit > flat { flat } else { exit },
            flat,
            distance,
        });
        if exit > flat {
            break;
        }
        let axis = if next_x { &mut x } else { &mut z };
        axis.next += axis.delta;
        // Avoid an endless walk if the increment is smaller than one float
        // unit at an extreme distance, or if a malformed ray produced NaN.
        if axis.next == exit || exit.is_nan() {
            break;
        }
        axis.cell = axis.cell.saturating_add(axis.step);
        enter = exit;
    }
}

impl Field {
    fn raycast(
        &self,
        source: V,
        target: V,
        grid: &[Range],
        size: i32,
        mut emit: impl FnMut(&mut Triangle, i32, i32),
    ) {
        let local = |v: V| add(from_fn(|i| v[i] / self.scaling.xyz[i]), self.origin.xyz);
        let begin = local(source);
        let end = local(target);
        // The original ray path uses the XZ plane for both X-up and Y-up.
        let (_, up, z) = axes(if self.up == 2 { 2 } else { 1 });
        let cell = |v: V| (v[0].floor() as i32, v[z].floor() as i32);
        let (i, j) = cell(begin);
        if (i, j) == cell(end) {
            self.ray_cell(i, j, &mut emit);
            return;
        }

        let mut visit = |c: Crossing| self.ray_cell(c.x, c.z, &mut emit);
        if grid.is_empty() {
            grid_ray(begin, end, z, visit);
            return;
        }

        let diff = sub(end, begin);
        let flat2 = diff[0] * diff[0] + diff[z] * diff[z];
        if flat2 < size.wrapping_mul(size) as f32 {
            // The short-ray pass falls through to the chunk walk in 2.89.
            // Its repeated callbacks are observable by the caller.
            grid_ray(begin, end, z, &mut visit);
        }
        let width = lich_hf_chunks(self.width, size);
        let length = lich_hf_chunks(self.length, size);
        let direction = scale(diff, 1.0 / scalar::sqrt(dot(diff, diff)));
        let inv = 1.0 / size as f32;
        grid_ray(scale(begin, inv), scale(end, inv), z, |c| {
            if c.x < 0 || c.z < 0 || c.x >= width || c.z >= length {
                return;
            }
            let range = grid[(c.x + c.z * width) as usize];
            if f64::from(c.flat) > 0.0001 {
                let flat_to_3d = size as f32 * c.distance / c.flat;
                let enter = add(begin, scale(direction, c.enter * flat_to_3d));
                let exit = add(begin, scale(direction, c.exit * flat_to_3d));
                // Bullet tests Y on entry even for a Z-up field.
                if (enter[1] > range.max && exit[up] > range.max)
                    || (enter[1] < range.min && exit[up] < range.min)
                {
                    return;
                }
                grid_ray(enter, exit, z, &mut visit);
            } else {
                grid_ray(begin, end, z, &mut visit);
            }
        });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_hf_raycast(
    field: &Field,
    source: &Vector,
    target: &Vector,
    cb: *mut c_void,
    emit: Emit,
    grid: *const Range,
    size: i32,
) {
    let ranges = if grid.is_null() {
        &[]
    } else {
        let width = lich_hf_chunks(field.width, size);
        let length = lich_hf_chunks(field.length, size);
        // The grid belongs to the shape and is immutable throughout the query.
        unsafe { std::slice::from_raw_parts(grid, width as usize * length as usize) }
    };
    field.raycast(source.xyz, target.xyz, ranges, size, |v, i, j| {
        emit(cb, v.as_mut_ptr(), i, j)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn sample(_: *const c_void, i: i32, j: i32) -> f32 {
        (i + j * 4) as f32
    }

    fn field() -> Field {
        Field {
            terrain: std::ptr::null(),
            sample,
            lo: Vector::new([0., -4., 0.]),
            hi: Vector::new([3., 5., 2.]),
            origin: Vector::new([1.5, 0.5, 1.]),
            scaling: Vector::new([1.; 3]),
            width: 4,
            length: 3,
            up: 1,
            flip: 0,
            diamond: 0,
            zigzag: 0,
            winding: 0,
        }
    }

    #[test]
    fn only_integer_samples_use_height_scale() {
        let bytes = [7_u8, 8, 9, 253];
        let signed = [7_i16, 8, 9, -123];
        let floats = [7_f32, 8., 9., -0.25];
        unsafe {
            assert_eq!(lich_hf_raw(bytes.as_ptr(), 5, 0.5, 2, 1, 1), 126.5);
            assert_eq!(lich_hf_raw(signed.as_ptr().cast(), 3, 0.5, 2, 1, 1), -61.5);
            assert_eq!(lich_hf_raw(floats.as_ptr().cast(), 0, 0.5, 2, 1, 1), -0.25);
        }
    }

    #[test]
    fn clamped_quantization_rounds_in_double_and_away_from_zero() {
        let f = field();
        assert_eq!(f.quantize([0.5_f32.next_down(), -0.5, 3.5]), [0, -1, 2]);
        assert_eq!(f.quantize([-1., -8., 1.5]), [0, -4, 2]);
    }

    #[test]
    fn box_and_ray_use_different_diamond_parity_winding_and_ids() {
        let mut f = field();
        f.diamond = 1;
        f.winding = 1;
        let heights = |v: &Triangle| v.map(|p| (p.xyz[1] + 0.5) as i32);
        let mut box_ids = vec![];
        f.triangles([-1.5, 0., -1.], [-1.5, 0., -1.], |v, i, j| {
            box_ids.push((i, j, heights(v)))
        });
        assert_eq!(box_ids, [(0, 0, [5, 4, 0]), (1, 0, [1, 5, 0])]);

        let mut ray_ids = vec![];
        f.raycast([-1.5, 0., -1.], [-1.5, 0., -1.], &[], 0, |v, i, j| {
            ray_ids.push((i, j, heights(v)))
        });
        assert_eq!(ray_ids, [(0, 0, [0, 4, 1]), (0, 0, [1, 4, 5])]);
    }

    #[test]
    fn traversal_crosses_z_first_and_includes_exact_endpoints() {
        let mut hits = vec![];
        grid_ray([2., 0., 2.], [1., 0., 1.], 2, |c| hits.push((c.x, c.z)));
        assert_eq!(hits, [(1, 1), (1, 0), (0, 0)]);
        hits.clear();
        grid_ray([0., 0., 0.], [0., 0., 2.], 2, |c| hits.push((c.x, c.z)));
        assert_eq!(hits, [(0, 0), (0, 1), (0, 2)]);
    }

    #[test]
    fn adjacent_chunks_share_border_samples_and_short_rays_make_both_passes() {
        let f = field();
        let mut ranges = vec![];
        f.build(2, |index, r| {
            assert_eq!(index, ranges.len());
            ranges.push(r);
        });
        assert_eq!(
            ranges,
            [
                Range { min: 0., max: 10. },
                Range { min: 2., max: 11. },
                Range { min: 8., max: 10. },
                Range { min: 10., max: 11. },
            ]
        );
        let mut hits = vec![];
        f.raycast(
            [-1.25, 0., -0.75],
            [-0.25, 0., -0.75],
            &ranges,
            2,
            |_, x, _| hits.push(x),
        );
        assert_eq!(hits, [0, 0, 1, 1, 0, 0, 1, 1]);
        hits.clear();
        f.raycast(
            [-1.25, 12., -0.75],
            [1.25, 12., -0.75],
            &ranges,
            2,
            |_, x, _| hits.push(x),
        );
        assert!(hits.is_empty());
    }
}
#[path = "terrain_api.rs"]
pub(super) mod api;
