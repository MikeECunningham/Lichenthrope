// Original engine logic by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Temporal render history from Source/Graphics/temporal.cpp.
//! One state per Bevy view. The renderer owns the textures,
//! driver calls and monotonic clock. Only an actual resolve advances history.
//! Render time is presentation data and never enters the gameplay timeline.

#![forbid(unsafe_code)]

use crate::movement::Vec3;
use crate::movement::affine::inverse_view;
use crate::movement::affine::product;

type Matrix = [f32; 16];
const TAA: i32 = 1;
pub(super) const DLSS: i32 = 2;
pub(super) const FSR: i32 = 3;
const BASE_PHASES: i32 = 8;

#[derive(Default)]
pub(super) struct History {
    pub(super) frame: u64,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) out_width: i32,
    pub(super) out_height: i32,
    pub(super) phases: i32,
    pub(super) current: i32,
    pub(super) resolver: i32,
    pub(super) in_scene: bool,
    pub(super) pending: bool,
    pub(super) have_prev: bool,
    pub(super) history_valid: bool,
    pub(super) opaque_drawn: bool,
    pub(super) jitter: [f32; 2],
    pub(super) view_proj: Matrix,
    pub(super) prev_view_proj: Matrix,
    pub(super) view: Matrix,
    pub(super) proj: Matrix,
    pub(super) prev_cam_pos: Vec3,
    pub(super) prev_cam_dir: Vec3,
    pub(super) camera_near: f32,
    pub(super) fov_vertical: f32,
    pub(super) frame_ms: f32,
}

pub(super) fn resolver(mode: i32) -> i32 {
    match mode {
        0 => 0,
        2..=6 => DLSS,
        7..=11 => FSR,
        _ => TAA,
    }
}

pub(super) fn scale(mode: i32, custom: f32) -> f32 {
    let ratio = match mode {
        3 | 8 => 1. / 1.5,
        4 => 1. / 1.7241,
        9 => 1. / 1.7,
        5 | 10 => 0.5,
        6 | 11 => 1. / 3.,
        _ => return 1.,
    };
    if custom > 0. {
        custom.clamp(0.33, 1.)
    } else {
        ratio
    }
}

fn quality(mode: i32) -> i32 {
    // NVSDK_NGX_PerfQuality_Value
    match mode {
        3 => 2,
        4 => 1,
        5 => 0,
        6 => 3,
        _ => 5,
    }
}

fn halton(mut index: i32, base: i32) -> f32 {
    let (mut factor, mut result) = (1., 0.);
    while index > 0 {
        factor /= base as f32;
        result += factor * (index % base) as f32;
        index /= base;
    }
    result
}

pub(super) fn reset(s: &mut History) {
    s.have_prev = false;
    s.history_valid = false;
}

#[derive(Default)]
pub(super) struct Setup {
    pub(super) clip_jitter: [f32; 2],
    pub(super) lod_bias: f32,
    pub(super) resize: bool,
    pub(super) release_output: bool,
}

/// The renderer supplies the target dimensions before it binds the camera.
/// Render-size changes drop the motion history. Output-only changes invalidate
/// just the upscaled texture. Temporal jitter continues across either one.
pub(super) fn prepare(
    s: &mut History,
    enabled: bool,
    motion_valid: bool,
    dims: &[i32; 4],
    bias: f32,
    hold_view: bool,
    setup: &mut Setup,
) -> bool {
    s.in_scene = false;
    s.pending = false;
    let [width, height, out_width, out_height] = *dims;
    if !enabled || width <= 0 || height <= 0 {
        reset(s);
        return false;
    }
    setup.resize = !motion_valid || s.width != width || s.height != height;
    setup.release_output = s.out_width != out_width || s.out_height != out_height;
    if setup.resize {
        reset(s);
    }
    [s.width, s.height, s.out_width, s.out_height] = *dims;

    let (w, h, ow) = (width as f32, height as f32, out_width as f32);
    let ratio = ow / w;
    s.phases = BASE_PHASES.max((BASE_PHASES as f32 * ratio * ratio - 0.01).ceil() as i32);
    let phase = (s.frame % s.phases as u64) as i32 + 1;
    // The projection and the resolver use the same pixel centre while
    // a menu has paused the world. Live multiplayer menus keep sampling.
    s.jitter = if hold_view {
        [0.; 2]
    } else {
        [halton(phase, 2) - 0.5, halton(phase, 3) - 0.5]
    };
    setup.clip_jitter = [s.jitter[0] * 2. / w, s.jitter[1] * 2. / h];
    setup.lod_bias = if width < out_width {
        let scale = w / ow;
        bias * scale.log2()
    } else {
        0.
    };
    true
}

pub(super) fn begin(
    s: &mut History,
    view: &Matrix,
    projection: &Matrix,
    near: f32,
    elapsed_ms: f32,
) {
    s.view_proj = product(projection, view);
    s.view = *view;
    s.proj = *projection;
    s.camera_near = near;
    let tangent = 1. / projection[5].max(1e-6);
    s.fov_vertical = 2. * tangent.atan();
    s.frame_ms = elapsed_ms.clamp(0.1, 200.);
    s.opaque_drawn = false;

    let inv = inverse_view(*view);
    let position = Vec3(inv[12], inv[13], inv[14]);
    let facing = Vec3(-inv[8], -inv[9], -inv[10]).normalized();
    let delta = position - s.prev_cam_pos;
    if !s.have_prev || delta.dot(delta).sqrt() > 2.5 || facing.dot(s.prev_cam_dir) < 0.5 {
        s.prev_view_proj = s.view_proj;
        reset(s);
    }
    s.prev_cam_pos = position;
    s.prev_cam_dir = facing;
    s.in_scene = true;
    s.pending = true;
}

pub(super) fn end(s: &mut History) -> bool {
    std::mem::take(&mut s.in_scene)
}

/// Compute static motion in double precision. Factor the same two-by-two
/// minors as the original GLM 0.9.4 inverse, retaining individual divisions.
/// The engine's ordinary single-precision camera inverse rounds differently.
fn reprojection(view_proj: &Matrix, prev: &Matrix) -> Matrix {
    let clip = view_proj.map(f64::from);
    let (columns, _) = clip.as_chunks::<4>();
    let mut adj = [0.; 16];
    for (row, [p, q, r]) in [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]]
        .into_iter()
        .enumerate()
    {
        let [a, b, c, d] = columns[p];
        let [e, f, g, h] = columns[q];
        let [i, j, k, l] = columns[r];
        let xy = e * j - i * f;
        let xz = e * k - i * g;
        let xw = e * l - i * h;
        let yz = f * k - j * g;
        let yw = f * l - j * h;
        let zw = g * l - k * h;
        let sign = if row % 2 == 0 { 1. } else { -1. };
        adj[row] = sign * (b * zw - c * yw + d * yz);
        adj[row + 4] = -sign * (a * zw - c * xw + d * xz);
        adj[row + 8] = sign * (a * yw - b * xw + d * xy);
        adj[row + 12] = -sign * (a * yz - b * xz + c * xy);
    }
    let [x, y, z, w] = columns[0];
    let det = x * adj[0] + y * adj[4] + z * adj[8] + w * adj[12];
    let inv = adj.map(|v| v / det);
    let a = prev.map(f64::from);
    std::array::from_fn(|idx| {
        let row = idx % 4;
        let col = idx - row;
        (a[row] * inv[col]
            + a[row + 4] * inv[col + 1]
            + a[row + 8] * inv[col + 2]
            + a[row + 12] * inv[col + 3]) as f32
    })
}

#[derive(Default)]
pub(super) struct Resolve {
    pub(super) reprojection: Matrix,
    pub(super) write: i32,
    pub(super) read: i32,
    pub(super) requested: i32,
    pub(super) quality: i32,
    pub(super) taa_history: f32,
    pub(super) reset: bool,
}

/// A pending frame is consumed once even if the engine calls Resolve twice.
/// Keep fallback TAA history separate from the requested upscaler's history.
pub(super) fn take(s: &mut History, mode: i32, available: bool, out: &mut Resolve) -> bool {
    if !std::mem::take(&mut s.pending) {
        return false;
    }
    let requested = if available { resolver(mode) } else { TAA };
    *out = Resolve {
        reprojection: reprojection(&s.view_proj, &s.prev_view_proj),
        write: s.current,
        read: s.current ^ 1,
        requested,
        quality: quality(mode),
        taa_history: if s.history_valid && s.resolver == TAA {
            1.
        } else {
            0.
        },
        reset: !s.history_valid || s.resolver != requested,
    };
    true
}

pub(super) fn vectors(
    s: &History,
    jitter_setting: f32,
    motion_setting: f32,
) -> ([f32; 2], [f32; 2]) {
    let jitter = if jitter_setting < 0. { -1. } else { 1. };
    let motion = if motion_setting > 0. { 1. } else { -1. };
    (
        s.jitter.map(|j| j * jitter),
        [motion * s.width as f32, motion * s.height as f32],
    )
}

pub(super) fn ray_view(s: &History, world_view: &mut Matrix, view_clip: &mut Matrix) {
    *world_view = s.view;
    *view_clip = std::array::from_fn(|i| if i % 4 == 1 { -s.proj[i] } else { s.proj[i] });
}

#[derive(Default)]
pub(super) struct Post {
    pub(super) source_width: i32,
    pub(super) source_height: i32,
    pub(super) resolver: i32,
    pub(super) sharpness: f32,
    pub(super) resize: bool,
}

pub(super) fn post(
    s: &History,
    dlss: bool,
    fsr: bool,
    sharpness: f32,
    width: i32,
    height: i32,
    out: &mut Post,
) {
    let (source_width, source_height) = if dlss || fsr {
        (s.out_width, s.out_height)
    } else {
        (s.width, s.height)
    };
    *out = Post {
        source_width,
        source_height,
        resolver: if fsr {
            FSR
        } else if dlss {
            DLSS
        } else {
            TAA
        },
        // FSR already sharpened in its own compute pass.
        sharpness: if fsr { 0. } else { sharpness.clamp(0., 1.) },
        resize: source_width != width || source_height != height,
    };
}

pub(super) fn commit(s: &mut History, post: &Post) {
    s.current ^= 1;
    s.resolver = post.resolver;
    s.history_valid = true;
    s.prev_view_proj = s.view_proj;
    s.have_prev = true;
    s.frame = s.frame.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: Matrix = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    const DIMS: [i32; 4] = [640, 360, 1280, 720];

    fn prepare(s: &mut History, dims: &[i32; 4]) -> Setup {
        let mut setup = Setup::default();
        assert!(super::prepare(s, true, true, dims, 1., false, &mut setup));
        setup
    }

    fn draw(s: &mut History, mode: i32, view: &Matrix, succeeded: bool) -> (Resolve, Post) {
        prepare(s, &DIMS);
        begin(s, view, &IDENTITY, 0.1, 16.);
        assert!(s.in_scene);
        assert!(end(s));
        let mut plan = Resolve::default();
        assert!(take(s, mode, true, &mut plan));
        assert!(!take(s, mode, true, &mut plan));
        let mut post = Post::default();
        super::post(
            s,
            succeeded && plan.requested == DLSS,
            succeeded && plan.requested == FSR,
            1.2,
            DIMS[2],
            DIMS[3],
            &mut post,
        );
        commit(s, &post);
        (plan, post)
    }

    #[test]
    fn pause_menu_centres_camera_and_resolver_until_play_resumes() {
        let mut s = History::default();
        draw(&mut s, TAA, &IDENTITY, true);
        for frame in 1..=12 {
            s.frame = frame;
            let mut setup = Setup::default();
            assert!(super::prepare(
                &mut s, true, true, &DIMS, 1., true, &mut setup
            ));
            assert_eq!(setup.clip_jitter, [0.; 2]);
            assert_eq!(s.jitter, [0.; 2]);
            assert!(s.history_valid);
        }
        assert_ne!(prepare(&mut s, &DIMS).clip_jitter, [0.; 2]);
        assert_ne!(s.jitter, [0.; 2]);
    }

    #[test]
    fn jitter_and_motion_use_the_render_resolution() {
        let mut h = History::default();
        prepare(&mut h, &DIMS);
        assert_eq!(h.phases, 32);
        let (jitter, motion) = vectors(&h, 1., -1.);
        assert_eq!(jitter, h.jitter);
        assert_eq!(motion, [-640., -360.]);
        assert_eq!(vectors(&h, -1., 1.), (h.jitter.map(|v| -v), [640., 360.]));
    }

    #[test]
    fn native_modes_ignore_scale_override_and_balanced_ratios_differ() {
        assert_eq!(scale(1, 0.5), 1.);
        assert_eq!(scale(2, 0.5), 1.);
        assert_eq!(scale(7, 0.5), 1.);
        assert_eq!(scale(4, 0.), 1. / 1.7241);
        assert_eq!(scale(9, 0.), 1. / 1.7);
        assert_eq!(scale(4, 0.05), 0.33);
        assert_eq!(scale(9, 1.2), 1.);
        assert_eq!([2, 3, 4, 5, 6].map(quality), [5, 2, 1, 0, 3]);
    }

    #[test]
    fn history_follows_actual_resolver_after_failed_upscale() {
        let mut s = History::default();
        let (first, post) = draw(&mut s, 3, &IDENTITY, true);
        assert!(first.reset);
        assert_eq!((first.write, first.read), (0, 1));
        assert!(!post.resize);
        assert_eq!(post.sharpness, 1.);
        let (failed, post) = draw(&mut s, 3, &IDENTITY, false);
        assert!(!failed.reset);
        assert_eq!(failed.taa_history, 0.);
        assert_eq!((failed.write, failed.read), (1, 0));
        assert!(post.resize);
        assert_eq!(post.resolver, TAA);
        let (retry, _) = draw(&mut s, 3, &IDENTITY, false);
        assert!(retry.reset);
        assert_eq!(retry.taa_history, 1.);
        let (switched, post) = draw(&mut s, 8, &IDENTITY, true);
        assert!(switched.reset);
        assert_eq!(post.resolver, FSR);
        assert_eq!(post.sharpness, 0.);
        assert_eq!(s.frame, 4);
    }

    #[test]
    fn output_only_resize_retains_history_and_render_resize_resets_it() {
        let mut s = History::default();
        draw(&mut s, 1, &IDENTITY, true);
        assert_eq!(s.phases, 32);
        let setup = prepare(&mut s, &[640, 360, 1920, 1080]);
        assert_eq!(s.phases, 72);
        assert!(!setup.resize && setup.release_output && s.history_valid);
        let setup = prepare(&mut s, &[960, 540, 1920, 1080]);
        assert_eq!(s.phases, 32);
        assert!(setup.resize && !setup.release_output && !s.history_valid);
        assert_eq!(setup.lod_bias, -1.);
        assert_eq!(s.frame, 1);
        assert_eq!(s.jitter, [-0.25, 2. / 3. - 0.5]);
    }

    #[test]
    fn cut_distance_threshold_and_large_turn_remove_previous_projection() {
        let mut s = History::default();
        draw(&mut s, 1, &IDENTITY, true);
        let mut view = IDENTITY;
        view[12] = 2.5;
        let (at_edge, _) = draw(&mut s, 1, &view, true);
        assert_eq!(at_edge.taa_history, 1.);
        assert_eq!(at_edge.reprojection[12], -2.5);
        view[12] = 5.01;
        let (across, _) = draw(&mut s, 1, &view, true);
        assert_eq!(across.taa_history, 0.);
        assert_eq!(across.reprojection, IDENTITY);
        view[5] = -1.;
        view[10] = -1.;
        let (turned, _) = draw(&mut s, 1, &view, true);
        assert_eq!(turned.taa_history, 0.);
        assert_eq!(turned.reprojection, IDENTITY);
    }

    #[test]
    fn cancelled_frame_never_commits_and_clock_deltas_are_bounded() {
        let mut s = History::default();
        prepare(&mut s, &DIMS);
        begin(&mut s, &IDENTITY, &IDENTITY, 0.1, 900.);
        assert_eq!(s.frame_ms, 200.);
        assert!(!super::prepare(
            &mut s,
            false,
            true,
            &DIMS,
            1.,
            false,
            &mut Setup::default()
        ));
        assert!(!take(&mut s, 1, true, &mut Resolve::default()));
        assert!(!s.history_valid && !s.in_scene && !s.pending);
        assert_eq!(s.frame, 0);
        prepare(&mut s, &DIMS);
        begin(&mut s, &IDENTITY, &IDENTITY, 0.1, 0.);
        assert_eq!(s.frame_ms, 0.1);
    }

    #[test]
    fn ray_guides_flip_only_projection_y() {
        let projection = std::array::from_fn(|i| i as f32 + 1.);
        let mut s = History::default();
        begin(&mut s, &IDENTITY, &projection, 0.1, 16.);
        let (mut world_view, mut view_clip) = ([0.; 16], [0.; 16]);
        ray_view(&s, &mut world_view, &mut view_clip);
        assert_eq!(world_view, IDENTITY);
        assert_eq!(
            view_clip,
            [
                1., -2., 3., 4., 5., -6., 7., 8., 9., -10., 11., 12., 13., -14., 15., 16.
            ]
        );
        assert_eq!(s.proj, projection);
    }
}
