// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Source/Graphics/bloodsurface.cpp. A walker tracks a barycentric position
//! on the animated mesh. ModelSurfaceWalker resolves individual crossings.
//! This module owns update cadence, traversal, emission and texture geometry.
use crate::mesh::{input, output};
use crate::movement::Vec3;
use std::ffi::c_void;

type UV = [f32; 2];
type Face = [u32; 3];
type Vertex = extern "C" fn(*mut c_void, i32, &mut Vec3);
type Range = extern "C" fn(f32, f32) -> f32;
#[repr(C)]
pub struct Mesh {
    pub(crate) vertices: *const Vec3,
    pub(crate) count: usize,
    pub(crate) faces: *const Face,
    pub(crate) triangles: usize,
    pub(crate) texture: *const UV,
    pub(crate) coords: usize,
    pub(crate) getter: *mut c_void,
    pub(crate) vertex: Vertex,
}

impl Mesh {
    // The native adapter lends immutable model buffers until the synchronous
    // function returns. Only transformed positions go through a virtual getter.
    fn face(&self, index: i32) -> Option<Face> {
        unsafe { input(self.faces, self.triangles) }
            .get(index as usize)
            .copied()
    }
    fn positions(&self, index: i32, transformed: bool) -> Option<[Vec3; 3]> {
        let indices = self.face(index)?;
        if indices
            .iter()
            .any(|&i| i as usize >= self.count || i > i32::MAX as u32)
        {
            return None;
        }
        if !transformed {
            let v = unsafe { input(self.vertices, self.count) };
            return Some(indices.map(|i| v[i as usize]));
        }
        if self.getter.is_null() {
            return None;
        }
        Some(indices.map(|i| {
            let mut p = Vec3::ZERO;
            (self.vertex)(self.getter, i as i32, &mut p);
            p
        }))
    }
    fn uv(&self, index: i32) -> Option<[UV; 3]> {
        let [a, b, c] = self.face(index)?;
        let uv = unsafe { input(self.texture, self.coords) };
        Some([
            *uv.get(a as usize)?,
            *uv.get(b as usize)?,
            *uv.get(c as usize)?,
        ])
    }
}
fn weighted(triangle: [UV; 3], Vec3(x, y, z): Vec3) -> UV {
    std::array::from_fn(|i| triangle[0][i] * x + triangle[1][i] * y + triangle[2][i] * z)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_blood_uv(mesh: &Mesh, index: i32, weights: &Vec3, out: &mut UV) {
    *out = mesh
        .uv(index)
        .map(|uv| weighted(uv, *weights))
        .unwrap_or_default();
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_blood_nearest(
    mesh: &Mesh,
    origin: &Vec3,
    dir: &Vec3,
    transformed: bool,
) -> i32 {
    let mut best = 0.;
    let mut closest = -1;
    for i in 0..mesh.triangles as i32 {
        let Some([a, b, c]) = mesh.positions(i, transformed) else {
            continue;
        };
        let diff = (Vec3::ZERO + a + b + c) / 3. - *origin;
        // The directional search is a maximum cosine over bind positions.
        // Proximity instead measures squared distance in the deformed pose.
        let score = if transformed {
            -diff.dot(diff)
        } else {
            diff.normalized().dot(*dir)
        };
        if closest == -1 || score > best {
            closest = i;
            best = score;
        }
    }
    closest
}

#[repr(C)]
#[derive(Default)]
pub struct Walker {
    pub(crate) edge: i32,
    pub(crate) face: i32,
    pub(crate) previous: i32,
    pub(crate) position: Vec3,
    pub(crate) amount: f32,
    pub(crate) delay: f32,
    pub(crate) can_drip: bool,
    pub(crate) kind: i32,
}
#[repr(C)]
pub struct Crossing {
    pub(crate) fraction: f32,
    pub(crate) vertex: i32,
}
const _: () = {
    use std::mem::offset_of;
    assert!(
        size_of::<Walker>() == 40
            && offset_of!(Walker, position) == 12
            && offset_of!(Walker, amount) == 24
            && offset_of!(Walker, delay) == 28
            && offset_of!(Walker, can_drip) == 32
            && offset_of!(Walker, kind) == 36
    );
    assert!(size_of::<Crossing>() == 8 && offset_of!(Crossing, vertex) == 4);
};

type Move = extern "C" fn(*mut c_void, &mut Walker, &mut [Vec3; 3], &Vec3, f32) -> Crossing;

const DRIP_INTERVAL: i32 = 4;
#[unsafe(no_mangle)]
pub extern "C" fn lich_blood_due(delay: &mut i32) -> bool {
    let due = *delay <= 0;
    *delay = if due { DRIP_INTERVAL - 1 } else { *delay - 1 };
    due
}
const KEEP: i32 = 0;
const REMOVE: i32 = -1;
const LIMIT: i32 = -2;
const BLOOD: i32 = 1;
const WATER: i32 = 2;
#[unsafe(no_mangle)]
pub extern "C" fn lich_blood_advance(
    mesh: &Mesh,
    sw: &mut Walker,
    dt: f32,
    context: *mut c_void,
    advance: Move,
    drop_position: &mut Vec3,
) -> i32 {
    if sw.delay > 0. {
        sw.delay -= dt * DRIP_INTERVAL as f32;
        return KEEP;
    }
    if sw.amount < 0. || !(0..=2).contains(&sw.kind) {
        return REMOVE;
    }
    sw.amount -= dt;
    let direction = if sw.kind == 2 {
        Vec3::UP
    } else {
        Vec3(0., -1., 0.)
    };
    let mut moved = 0.;
    for iteration in 0..10 {
        let Some(mut points) = mesh.positions(sw.face, true) else {
            return REMOVE;
        };
        let step = advance(context, sw, &mut points, &direction, 0.005);
        moved += step.fraction;
        if step.vertex != -1 {
            if !sw.can_drip || sw.kind == 2 {
                return REMOVE;
            }
            // The final move may have crossed an edge. Read the new face.
            let Some([a, b, c]) = mesh.positions(sw.face, true) else {
                return REMOVE;
            };
            let Vec3(x, y, z) = sw.position;
            *drop_position = a * x + b * y + c * z;
            return if sw.kind == 0 { BLOOD } else { WATER };
        }
        if iteration < 9 && (moved >= 1. || moved.is_nan()) {
            return KEEP;
        }
    }
    LIMIT
}

// The drying pass remains active even when the old dry_steps counter is
// exhausted. Force updates bypass both framebuffer and cadence tests.
#[unsafe(no_mangle)]
pub extern "C" fn lich_blood_pass(
    ready: bool,
    force: bool,
    changed: bool,
    delay: &mut i32,
    steps: &mut i32,
) -> u32 {
    let paint = force || (ready && changed);
    let dry = force || (ready && *delay <= 0);
    if paint {
        *steps = 50;
    }
    if dry {
        *steps = steps.saturating_sub(1);
        *delay = 6;
    }
    *delay = delay.saturating_sub(1);
    u32::from(paint) | (u32::from(dry) << 1)
}

#[repr(C)]
pub struct Trace {
    face: i32,
    start: Vec3,
    end: Vec3,
}

fn line(a: UV, b: UV, texel: f32, draw: Range, out: &mut [f32; 40]) {
    for offset in out.as_chunks_mut::<4>().0 {
        // Freeze the GCC/Linux vec2 construction order across compilers.
        let y = draw(-texel, texel);
        let x = draw(-texel, texel);
        offset.copy_from_slice(&[a[0] + x, a[1] + y, b[0] + x, b[1] + y]);
    }
}

/// # Safety
/// The adapter reserves 40 floats per trace and per cut and owns all input
/// arrays until this function returns. Only complete lines are committed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_blood_lines(
    mesh: &Mesh,
    trace: *const Trace,
    count: usize,
    cuts: *const [UV; 2],
    cut_count: usize,
    texel: f32,
    draw: Range,
    points: *mut [f32; 40],
) -> usize {
    let traces = unsafe { input(trace, count) };
    let cuts = unsafe { input(cuts, cut_count) };
    let out = unsafe { output(points, count + cut_count) };
    let mut used = 0;
    for t in traces {
        if let Some(face) = mesh.uv(t.face) {
            line(
                weighted(face, t.start),
                weighted(face, t.end),
                texel,
                draw,
                &mut out[used],
            );
            used += 1;
        }
    }
    for &[start, end] in cuts {
        line(start, end, texel, draw, &mut out[used]);
        used += 1;
    }
    used * 40
}

/// # Safety
/// Each input triangle has 12 reserved output floats. The vertex callback
/// reads the deformed model and may not resize the lent buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_blood_decal(
    mesh: &Mesh,
    hits: *const i32,
    count: usize,
    position: &Vec3,
    dir: &Vec3,
    size: f32,
    draw: Range,
    vertices: *mut [f32; 12],
) -> usize {
    let hits = unsafe { input(hits, count) };
    let triangles: Vec<_> = hits
        .iter()
        .filter_map(|&i| Some((mesh.positions(i, true)?, mesh.uv(i)?)))
        .collect();
    let z = draw(-1., 1.);
    let y = draw(-1., 1.);
    let x = draw(-1., 1.);
    let horizontal = dir.cross(Vec3(x, y, z).normalized()).normalized();
    let vertical = horizontal.cross(*dir).normalized();
    let data = unsafe { output(vertices, triangles.len()) };
    for ((points, uv), out) in triangles.iter().zip(data) {
        for i in 0..3 {
            let delta = points[i] - *position;
            out[i * 4..i * 4 + 4].copy_from_slice(&[
                delta.dot(horizontal) / size + 0.5,
                delta.dot(vertical) / size + 0.5,
                uv[i][0],
                uv[i][1],
            ]);
        }
    }
    triangles.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    extern "C" fn vertex(_: *mut c_void, i: i32, p: &mut Vec3) {
        *p = Vec3(i as f32, 0., 0.);
    }
    static FACES: [Face; 2] = [[0, 1, 2], [3, 4, 5]];
    static POSITIONS: [Vec3; 6] = [Vec3::ZERO; 6];
    fn mesh() -> Mesh {
        Mesh {
            vertices: POSITIONS.as_ptr(),
            count: 6,
            faces: FACES.as_ptr(),
            triangles: 2,
            texture: std::ptr::null(),
            coords: 0,
            getter: std::ptr::dangling_mut::<u8>().cast(),
            vertex,
        }
    }
    extern "C" fn step(
        _: *mut c_void,
        s: &mut Walker,
        _: &mut [Vec3; 3],
        direction: &Vec3,
        _: f32,
    ) -> Crossing {
        s.position = Vec3(0.25, 0.25, 0.5);
        s.face = 1;
        s.previous = direction.1 as i32;
        Crossing {
            fraction: 1.,
            vertex: 0,
        }
    }
    #[test]
    fn droplets_use_final_face_fire_climbs_and_emits_nothing() {
        for (kind, result) in [(0, BLOOD), (1, WATER), (2, REMOVE)] {
            let mut s = Walker {
                kind,
                can_drip: true,
                ..Walker::default()
            };
            let mut point = Vec3::ZERO;
            assert_eq!(
                lich_blood_advance(
                    &mesh(),
                    &mut s,
                    0.125,
                    std::ptr::null_mut(),
                    step,
                    &mut point
                ),
                result
            );
            assert_eq!(s.previous, if kind == 2 { 1 } else { -1 });
            if kind != 2 {
                assert_eq!(point, Vec3(4.25, 0., 0.));
            }
        }
    }
    #[test]
    fn pending_delay_precedes_expiration_and_zero_amount_still_moves() {
        let mut s = Walker {
            delay: 0.25,
            amount: -0.125,
            ..Walker::default()
        };
        let run = |s: &mut Walker| {
            lich_blood_advance(
                &mesh(),
                s,
                0.125,
                std::ptr::null_mut(),
                step,
                &mut Vec3::default(),
            )
        };
        assert_eq!(run(&mut s), KEEP);
        assert_eq!(s.delay, -0.25);
        assert_eq!(run(&mut s), REMOVE);
        s.amount = 0.;
        assert_eq!(run(&mut s), REMOVE);
        assert_eq!(s.face, 1);
        assert_eq!(s.amount, -0.125);
    }
    #[test]
    fn cadence_and_force_updates_are_independent() {
        let mut timer = 0;
        let ticks: Vec<_> = (0..12).filter(|_| lich_blood_due(&mut timer)).collect();
        assert_eq!(ticks, [0, 4, 8]);
        let (mut delay, mut dry) = (0, 0);
        let passes: Vec<_> = (0..8)
            .map(|i| lich_blood_pass(true, false, i == 1, &mut delay, &mut dry))
            .collect();
        assert_eq!(passes, [2, 1, 0, 0, 0, 0, 2, 0]);
        assert_eq!(lich_blood_pass(false, true, false, &mut delay, &mut dry), 3);
        assert_eq!((delay, dry), (5, 49));
    }
    #[test]
    fn malformed_face_and_missing_uv_do_not_index_native_buffers() {
        let mut s = Walker {
            face: -1,
            ..Walker::default()
        };
        assert_eq!(
            lich_blood_advance(
                &mesh(),
                &mut s,
                0.1,
                std::ptr::null_mut(),
                step,
                &mut Vec3::default()
            ),
            REMOVE
        );
        let mut uv = [1., 1.];
        lich_blood_uv(&mesh(), 0, &Vec3::UP, &mut uv);
        assert_eq!(uv, [0., 0.]);
    }
}
