// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Terrain and environment detail instances shared by raster and RT.
//! Source/Graphics/detailobjectsurface.cpp and Asset/Asset/image_sampler.cpp.
use crate::mesh::{input, output};
use crate::movement::Vec3;
use crate::movement::affine::{point, product, translated};
use crate::movement::rotation::matrix_from_quaternion;
use crate::movement::rotation::relative_rotation;
use crate::quaternions::{lich_q_euler, lich_q_scale};
use std::ffi::c_void;
type UV = [f32; 2];
type Tile = [i32; 3];
type Matrix = [f32; 16];
type Bounds = [i32; 6];
type Face = [u32; 3];
const TILE: f32 = 10.;
#[repr(C)]
struct Span<T> {
    ptr: *const T,
    count: usize,
}
impl<T> Span<T> {
    fn get(&self) -> &[T] {
        // Native model vectors and patch inputs are immutable for the call.
        unsafe { input(self.ptr, self.count) }
    }
}

#[repr(C)]
pub struct Geometry {
    positions: Span<Vec3>,
    normals: Span<Vec3>,
    uv: Span<UV>,
    uv2: Span<UV>,
    faces: Span<Face>,
}
#[repr(C)]
pub struct Triangle {
    positions: [Vec3; 3],
    normals: [Vec3; 3],
    uv: [UV; 3],
    uv2: [UV; 3],
}
fn axis(m: &Matrix, Vec3(x, y, z): Vec3) -> Vec3 {
    let row = |i: usize| m[i] * x + m[i + 4] * y + m[i + 8] * z;
    Vec3(row(0), row(1), row(2))
}
fn squared(v: Vec3) -> f32 {
    v.dot(v)
}
fn tile(Vec3(x, y, z): Vec3) -> Tile {
    [x, y, z].map(|p| (p / TILE).ceil() as i32)
}
fn triangle<T: Copy>(data: &[T], [a, b, c]: Face) -> Option<[T; 3]> {
    Some([
        *data.get(a as usize)?,
        *data.get(b as usize)?,
        *data.get(c as usize)?,
    ])
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_detail_tile(pos: &Vec3, out: &mut Tile) {
    *out = tile(*pos);
}

/// # Safety
/// The caller reserves one area per source triangle.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_detail_areas(mesh: &Geometry, m: &Matrix, areas: *mut f32) {
    let faces = mesh.faces.get();
    let areas = unsafe { output(areas, faces.len()) };
    for (&face, a) in faces.iter().zip(areas) {
        let Some(v) = triangle(mesh.positions.get(), face) else {
            *a = 0.;
            continue;
        };
        let [x, y, z] = v.map(|p| point(m, p));
        *a = squared((z - x).cross(y - x)).sqrt() * 0.5;
    }
}

#[cfg(not(lich_client))]
#[unsafe(export_name = "lich_detail_patches")]
extern "C" fn fixture_patches(mesh:&Geometry,m:&Matrix,bounds:&mut Bounds,ctx:*mut c_void,append:extern "C" fn(*mut c_void,&Tile,i32,&Triangle)){
    lich_detail_patches(mesh,m,bounds,|tile,i,tri| append(ctx,tile,i,tri))
}
pub(crate) fn lich_detail_patches(
    mesh: &Geometry,
    m: &Matrix,
    bounds: &mut Bounds,
    mut append: impl FnMut(&Tile, i32, &Triangle),
) {
    *bounds = [i32::MAX, i32::MIN, i32::MAX, i32::MIN, i32::MAX, i32::MIN];
    for (i, &f) in mesh.faces.get().iter().enumerate() {
        let Some(points) = triangle(mesh.positions.get(), f) else {
            continue;
        };
        let Some(normals) = triangle(mesh.normals.get(), f) else {
            continue;
        };
        let uv = triangle(mesh.uv.get(), f).unwrap_or_default();
        let t = Triangle {
            positions: points.map(|v| point(m, v)),
            normals: normals.map(|v| axis(m, v).normalized()),
            uv,
            uv2: triangle(mesh.uv2.get(), f).unwrap_or(uv),
        };
        let [a, b, c] = t.positions.map(tile);
        let mut lo = a;
        let mut hi = a;
        for k in 0..3 {
            lo[k] = a[k].min(b[k]).min(c[k]);
            hi[k] = a[k].max(b[k]).max(c[k]);
            bounds[k * 2] = bounds[k * 2].min(lo[k]);
            bounds[k * 2 + 1] = bounds[k * 2 + 1].max(hi[k]);
        }
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    append(&[x, y, z], i as i32, &t);
                }
            }
        }
    }
}

// Exact std::minstd_rand stream. The local seed makes density field sampling
// independent of the camera path and of other patches' scheduling.
struct Random(u32);
impl Random {
    fn new(cell: Tile, Vec3(x, y, z): Vec3) -> Self {
        let mut hash = 2166136261u32;
        for part in cell
            .into_iter()
            .chain([x, y, z].map(|p| (p * 100.).floor() as i32))
        {
            hash = (hash ^ part as u32).wrapping_mul(16777619);
        }
        Self(hash % 2147483646 + 1)
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        if lo == hi {
            return lo;
        }
        self.0 = (u64::from(self.0) * 48271 % 2147483647) as u32;
        lo + (hi - lo) * (f64::from(self.0 - 1) / 2147483645.) as f32
    }
    fn unit(&mut self) -> f32 {
        self.range(0., 1.)
    }
    fn coordinates(&mut self) -> UV {
        // Freeze the Linux compiler's right-to-left vec2/vec3 arguments.
        let y = self.unit();
        let x = self.unit();
        let mut p = if x + y > 1. { [1. - y, 1. - x] } else { [x, y] };
        while p[0] + p[1] > 1. {
            p = [self.unit(), self.unit()];
        }
        p
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Settings {
    pub(crate) cell: Tile,
    pub(crate) origin: Vec3,
    pub(crate) center: Vec3,
    pub(crate) density: f32,
    pub(crate) jitter: f32,
    pub(crate) conform: f32,
    pub(crate) scale: [f32; 2],
    pub(crate) embed: [f32; 2],
    pub(crate) reduced: bool,
}
#[repr(C)]
pub struct Patch {
    indices: Span<i32>,
    area: Span<f32>,
    positions: Span<[Vec3; 3]>,
    normals: Span<[Vec3; 3]>,
    uv: Span<[UV; 3]>,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instance {
    uv: UV,
    embed: f32,
    height_scale: f32,
}

fn orient(normal: Vec3, angles: Vec3, conform: f32, scale: f32, pos: Vec3) -> Matrix {
    let mut m = matrix_from_quaternion(lich_q_euler(&angles, true, true));
    if conform > 0. {
        let x = normal.cross(Vec3(0., 0., 1.)).normalized();
        let z = x.cross(normal).normalized();
        let basis = [
            x.0, x.1, x.2, 0., normal.0, normal.1, normal.2, 0., z.0, z.1, z.2, 0., 0., 0., 0., 1.,
        ];
        let q = lich_q_scale(&relative_rotation(&basis), conform);
        m = product(&matrix_from_quaternion(q), &m);
    }
    let scaling = [
        scale, 0., 0., 0., 0., scale, 0., 0., 0., 0., scale, 0., 0., 0., 0., 1.,
    ];
    translated(product(&scaling, &m), pos)
}

fn center(m: &Matrix, Vec3(x, y, z): Vec3) -> Vec3 {
    // Mat4Vec4SimdMul adds the two pairs before combining them.
    let row = |i: usize| (m[i] * x + m[i + 4] * y) + (m[i + 8] * z + m[i + 12]);
    Vec3(row(0), row(1), row(2))
}
type Weight = extern "C" fn(*mut c_void, f32, f32) -> f32;
type Emit = extern "C" fn(*mut c_void, &Instance, &Matrix, &Vec3);
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_detail_instances(
    s: &Settings,
    p: &Patch,
    ctx: *mut c_void,
    weight: Weight,
    emit: Emit,
) {
    generate(
        s,
        Triangles {
            indices: p.indices.get(),
            area: p.area.get(),
            positions: p.positions.get(),
            normals: p.normals.get(),
            uv: p.uv.get(),
        },
        |x, y| weight(ctx, x, y),
        |item, matrix, at| emit(ctx, &item, &matrix, &at),
    );
}

// Read-only borrowed views can be shared by patch workers. The native
// handles, render queues and vector headers stay on the camera thread.
#[derive(Clone, Copy)]
pub(crate) struct Triangles<'a> {
    pub(crate) indices: &'a [i32],
    pub(crate) area: &'a [f32],
    pub(crate) positions: &'a [[Vec3; 3]],
    pub(crate) normals: &'a [[Vec3; 3]],
    pub(crate) uv: &'a [[UV; 3]],
}

fn generate(
    s: &Settings,
    p: Triangles<'_>,
    weight: impl Fn(f32, f32) -> f32,
    mut emit: impl FnMut(Instance, Matrix, Vec3),
) {
    let mut rng = Random::new(s.cell, s.origin);
    let mut index = 0;
    for (i, &tri) in p.indices.iter().enumerate() {
        let Some(&area) = p.area.get(tri as usize) else {
            continue;
        };
        let exact = area * s.density;
        let dots = (exact as i32).saturating_add(i32::from(rng.unit() < exact.fract()));
        if dots == 0 || (s.reduced && i % 2 == 0) {
            continue;
        }
        // Original consumes geometry only for accepted triangle counts.
        // Retain this cursor independently of the area index.
        let (Some(&positions), Some(&normals), Some(&[a, b, c])) = (
            p.positions.get(index),
            p.normals.get(index),
            p.uv.get(index),
        ) else {
            break;
        };
        index += 1;
        for _ in 0..dots {
            let [u, v] = rng.coordinates();
            let uv = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * u + (c[k] - a[k]) * v);
            if weight(uv[0], uv[1]) <= rng.unit() {
                continue;
            }
            let interpolate = |[a, b, c]: [Vec3; 3]| a + (b - a) * u + (c - a) * v;
            let pos = interpolate(positions);
            let rz = rng.range(-s.jitter, s.jitter);
            let ry = rng.range(0., 360.);
            let rx = rng.range(-s.jitter, s.jitter);
            let scale = rng.range(s.scale[0], s.scale[1]);
            let embed = rng.range(s.embed[0], s.embed[1]);
            if tile(pos) != s.cell {
                continue;
            }
            let m = orient(
                interpolate(normals),
                Vec3(rx, ry, rz),
                s.conform,
                scale,
                pos,
            );
            emit(
                Instance {
                    uv,
                    embed,
                    height_scale: scale,
                },
                m,
                center(&m, s.center),
            );
        }
    }
}

/// # Safety
/// Transforms refer to the completed output patch, after all appends.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub unsafe extern "C" fn lich_detail_sphere(
    m: *const Matrix,
    n: usize,
    position: &mut Vec3,
    radius: &mut f32,
) {
    if n == 0 {
        return;
    }
    let transforms = unsafe { input(m, n) };
    let translation = |m: &Matrix| Vec3(m[12], m[13], m[14]);
    *position = transforms
        .iter()
        .fold(Vec3::ZERO, |sum, m| sum + translation(m))
        / n as f32;
    *radius = transforms
        .iter()
        .map(|m| squared(*position - translation(m)))
        .fold(0., f32::max)
        .sqrt();
}

#[repr(C)]
pub struct View {
    cell: Tile,
    bounds: Bounds,
    radius: i32,
    distance: f32,
    cull: f32,
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_detail_view(
    camera: &Vec3,
    fov: f32,
    view_dist: f32,
    model_radius: f32,
    box_limits: &Bounds,
    view: &mut View,
) {
    let cell = tile(*camera);
    let distance = view_dist * (90. / fov).min(3.);
    let radius = (distance / TILE).ceil() as i32;
    let bounds = std::array::from_fn(|i| {
        if i % 2 == 0 {
            box_limits[i].max(cell[i / 2].saturating_sub(radius))
        } else {
            box_limits[i].min(cell[i / 2].saturating_add(radius))
        }
    });
    let cull = distance + model_radius;
    *view = View {
        cell,
        bounds,
        radius,
        distance,
        cull: cull * cull,
    };
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_detail_expire(v: &View, cell: &Tile, last: f32, now: f32) -> bool {
    (last < now - 0.2 || last > now)
        && (0..3).any(|k| {
            cell[k] < v.cell[k].saturating_sub(v.radius)
                || cell[k] > v.cell[k].saturating_add(v.radius)
        })
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_detail_range(
    view: &View,
    camera: &Vec3,
    position: &Vec3,
    radius: f32,
) -> i32 {
    let d = squared(*position - *camera);
    let far = view.distance + radius;
    let near = view.distance - radius;
    if d >= far * far {
        0
    } else if d > near * near {
        1
    } else {
        2
    }
}

/// # Safety
/// The asset holds the pixel array until the result has been copied.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_detail_sample(
    data: *const [u8; 4],
    n: usize,
    width: i32,
    height: i32,
    x: f32,
    y: f32,
    uv: bool,
    out: &mut [f32; 4],
) {
    *out = [0., 0., 0., 1.];
    if width <= 0 || height <= 0 || width as usize * height as usize > n {
        return;
    }
    let pixels = unsafe { input(data, n) };
    out[..3].copy_from_slice(&sample::<3>(pixels, width, height, x, y, uv));
}

#[inline]
fn sample<const CHANNELS: usize>(
    pixels: &[[u8; 4]],
    width: i32,
    height: i32,
    mut x: f32,
    mut y: f32,
    uv: bool,
) -> [f32; CHANNELS] {
    if uv {
        x = x.clamp(0.01, 0.99) * width as f32 + 0.5;
        y = y.clamp(0.01, 0.99) * height as f32 + 1.;
    }
    let get = |x: f32, y: f32| {
        pixels[(x as i32).clamp(0, width - 1) as usize * height as usize
            + (y as i32).clamp(0, height - 1) as usize]
    };
    let (tl, tr, bl, br) = (
        get(x, y),
        get(x + 1., y),
        get(x, y + 1.),
        get(x + 1., y + 1.),
    );
    let (u, v) = (x.fract(), y.fract());
    let mix = |a: u8, b: u8, t: f32| (a as f32 * (1. - t) + b as f32 * t) as u8;
    // Legacy image sampling is column-major and quantizes between axes.
    std::array::from_fn(|i| mix(mix(tl[i], bl[i], v), mix(tr[i], br[i], v), u) as f32 / 255.)
}

#[derive(Clone, Copy)]
pub(crate) struct Weights<'a> {
    pub pixels: &'a [[u8; 4]],
    pub width: i32,
    pub height: i32,
}

impl Weights<'_> {
    #[inline]
    fn red(self, x: f32, y: f32) -> f32 {
        if self.width <= 0
            || self.height <= 0
            || self.width as usize * self.height as usize > self.pixels.len()
        {
            return 0.;
        }
        sample::<1>(self.pixels, self.width, self.height, x, y, true)[0]
    }
}

#[derive(Default, Debug, PartialEq)]
pub(crate) struct Generated {
    pub instances: Vec<Instance>,
    pub transforms: Vec<Matrix>,
    pub origins: [Vec<f32>; 3],
}

pub(crate) struct Scatter<'a> {
    pub settings: Settings,
    pub triangles: Triangles<'a>,
    pub result: Generated,
}

pub(crate) fn scatter(patches: &mut [Scatter<'_>], weights: Weights<'_>) {
    // Each patch owns a complete RNG stream. Never split a triangle loop:
    // rejecting a dot changes the remaining draw count in that patch.
    for patch in patches {
        let out = &mut patch.result;
        generate(
            &patch.settings,
            patch.triangles,
            |x, y| weights.red(x, y),
            |item, matrix, Vec3(x, y, z)| {
                out.instances.push(item);
                out.transforms.push(matrix);
                out.origins[0].push(x);
                out.origins[1].push(y);
                out.origins[2].push(z);
            },
        );
    }
}

/// Float vertex layout consumed by BatchModel::StartDraw.
#[repr(C)]
pub struct BatchVertex {
    position: Vec3,
    normal: Vec3,
    tangent: Vec3,
    bitangent: Vec3,
    uv: UV,
    padding: [f32; 2],
}

/// # Safety
/// The tangent and bitangent arrays live for this call. The caller allocates a
/// separate output buffer containing one BatchVertex per model position.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_detail_batch(
    mesh: &Geometry,
    tangents: *const Vec3,
    n_tangent: usize,
    bitangents: *const Vec3,
    n_bitangent: usize,
    batch: *mut BatchVertex,
) -> f32 {
    let positions = mesh.positions.get();
    let Some(&Vec3(_, first, _)) = positions.first() else {
        return 0.;
    };
    let tangents = unsafe { input(tangents, n_tangent) };
    let bitangents = unsafe { input(bitangents, n_bitangent) };
    let vertices = unsafe { output(batch, positions.len()) };
    let mut lo = first;
    let mut hi = first;
    for &Vec3(_, y, _) in positions {
        lo = lo.min(y);
        hi = hi.max(y);
    }
    // Anchor the base of the detail model at ground level before embedding.
    for (i, (&Vec3(x, y, z), v)) in positions.iter().zip(vertices).enumerate() {
        *v = BatchVertex {
            position: Vec3(x, y - lo, z),
            normal: mesh.normals.get().get(i).copied().unwrap_or(Vec3::ZERO),
            tangent: tangents.get(i).copied().unwrap_or(Vec3::ZERO),
            bitangent: bitangents.get(i).copied().unwrap_or(Vec3::ZERO),
            uv: mesh.uv.get().get(i).copied().unwrap_or_default(),
            padding: [0.; 2],
        };
    }
    hi - lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_tiles_round_toward_positive_infinity() {
        assert_eq!(tile(Vec3(-10., -0.1, 0.)), [-1, 0, 0]);
        assert_eq!(tile(Vec3(0.1, 10., 10.001)), [1, 1, 2]);
        assert_eq!(size_of::<BatchVertex>(), 64);
        assert_eq!(size_of::<Triangle>(), 120);
        assert_eq!(size_of::<Settings>(), 68);
        assert_eq!(size_of::<View>(), 48);
    }

    #[test]
    fn scattered_tiles_are_order_independent_and_match_the_scalar_sampler() {
        let pixels = [[22, 33, 44, 55], [45, 99, 32, 255], [75; 4], [233; 4]];
        let weights = Weights {
            pixels: &pixels,
            width: 2,
            height: 2,
        };
        let settings = Settings {
            cell: [1, 1, 1],
            origin: Vec3::ZERO,
            center: Vec3(0., 0.2, 0.),
            density: 512.,
            jitter: 12.,
            conform: 0.3,
            scale: [0.2, 0.4],
            embed: [0.1, 0.25],
            reduced: false,
        };
        let positions = [[Vec3(1., 1., 1.), Vec3(18., 1., 1.), Vec3(9., 1., 9.)]];
        let triangles = Triangles {
            indices: &[0],
            area: &[1.],
            positions: &positions,
            normals: &[[Vec3(0., 1., 0.); 3]],
            uv: &[[[0., 0.], [1., 0.], [0., 1.]]],
        };
        let make = |x| Scatter {
            settings: Settings {
                cell: [x, 1, 1],
                ..settings
            },
            triangles,
            result: Generated::default(),
        };
        let mut together = [make(1), make(2)];
        scatter(&mut together, weights);
        for (i, tile) in together.iter().enumerate().rev() {
            let mut separate = make(1 + i as i32);
            scatter(std::slice::from_mut(&mut separate), weights);
            assert_eq!(tile.result, separate.result);
            assert!(!tile.result.instances.is_empty());
            let mut at = 0;
            generate(
                &tile.settings,
                triangles,
                |x, y| {
                    let mut out = [0.; 4];
                    unsafe { lich_detail_sample(pixels.as_ptr(), 4, 2, 2, x, y, true, &mut out) };
                    assert_eq!(out[0].to_bits(), weights.red(x, y).to_bits());
                    out[0]
                },
                |item, matrix, Vec3(x, y, z)| {
                    assert_eq!(tile.result.instances[at], item);
                    assert_eq!(
                        tile.result.transforms[at].map(f32::to_bits),
                        matrix.map(f32::to_bits)
                    );
                    assert_eq!(tile.result.origins.each_ref().map(|v| v[at]), [x, y, z]);
                    at += 1;
                },
            );
            assert_eq!(tile.result.instances.len(), at);
        }
    }

    fn view() -> View {
        let bounds = [-1, 2, -1, 1, -20, 20];
        let mut view = View {
            cell: [0; 3],
            bounds,
            radius: 0,
            distance: 0.,
            cull: 0.,
        };
        lich_detail_view(&Vec3::ZERO, 20., 10., 3., &bounds, &mut view);
        view
    }

    #[test]
    fn zoom_and_frustum_boundaries() {
        let v = view();
        assert_eq!(v.bounds, [-1, 2, -1, 1, -3, 3]);
        assert_eq!(v.cull, 33. * 33.);
        let range = |x| lich_detail_range(&v, &Vec3::ZERO, &Vec3(x, 0., 0.), 2.);
        assert_eq!(range(28.), 2);
        assert_eq!(range(29.), 1);
        assert_eq!(range(32.), 0);
    }

    #[test]
    fn only_expire_outside_tiles_and_handle_timer_rewinds() {
        let v = view();
        assert!(!lich_detail_expire(&v, &[0, 0, -3], 1., 10.));
        assert!(!lich_detail_expire(&v, &[0, 0, -4], 9.9, 10.));
        assert!(lich_detail_expire(&v, &[0, 0, -4], 9.7, 10.));
        assert!(lich_detail_expire(&v, &[4, 0, 0], 10., 0.));
    }

    #[test]
    fn sample_keeps_byte_rounding_between_axes_and_falls_back_on_truncated_image() {
        let pixels = [
            [0, 0, 0, 255],
            [1, 0, 0, 255],
            [1, 0, 0, 255],
            [2, 0, 0, 255],
        ];
        let mut color = [0.; 4];
        unsafe { lich_detail_sample(pixels.as_ptr(), 4, 2, 2, 0.5, 0.5, false, &mut color) };
        assert_eq!(color, [0., 0., 0., 1.]);
        unsafe { lich_detail_sample(pixels.as_ptr(), 3, 2, 2, 1., 1., false, &mut color) };
        assert_eq!(color, [0., 0., 0., 1.]);
    }
}
