//! FSR 3.1.4 binding and dispatch order for HDR, reversed infinite depth,
//! render-resolution motion vectors and auto-exposure. Based on AMD's
//! FidelityFX SDK (MIT, see overgrowth/FIDELITYFX-LICENSE.txt).
// SPDX-License-Identifier: Apache-2.0 AND MIT
#![forbid(unsafe_code)]

use super::Frame;
use ash::vk;
use bytemuck::{Pod, Zeroable};

/// The read and write sides of each pair exchange roles only after all passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Motion,
    Depth,
    Color,
    Output,
    Reactive,
    Zero,
    Speed,
    DilatedDepth,
    PreviousNearest,
    Farthest,
    HalfDepth,
    Luma,
    OldLuma,
    Counter,
    Exposure,
    Pyramid,
    Mip0,
    Mip1,
    Mip2,
    Mip3,
    Mip4,
    Mip5,
    Change,
    ReactiveMasks,
    Locks,
    Accum,
    OldAccum,
    LumaHistory,
    OldHistory,
    Instability,
    Upscaled,
    OldUpscaled,
    Unused,
}
use Slot::*;
pub(super) const COUNT: usize = Unused as usize;
pub(super) const MIPS: [Slot; 6] = [Mip0, Mip1, Mip2, Mip3, Mip4, Mip5];
pub(super) const PAIRS: [(Slot, Slot); 4] = [
    (Luma, OldLuma),
    (Accum, OldAccum),
    (LumaHistory, OldHistory),
    (Upscaled, OldUpscaled),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    Single,
    Render,
    Half,
    Display,
}
use Size::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Resolution {
    pub render: [u32; 2],
    pub display: [u32; 2],
}
impl Resolution {
    pub(super) fn for_frame(f: &Frame) -> Option<Self> {
        let [w, h] = f.render;
        // The single-pass downsampler binds six mip views starting at half size.
        if w.min(h) == 0 || w.max(h) < 64 || w > f.display[0] || h > f.display[1] {
            return None;
        }
        Some(Self {
            render: f.render,
            display: f.display,
        })
    }
    pub(super) fn extent(self, size: Size) -> [u32; 2] {
        match size {
            Single => [1, 1],
            Render => self.render,
            Half => self.render.map(|v| (v / 2).max(1)),
            Display => self.display,
        }
    }
    fn groups(self, size: Size, threads: u32) -> [u32; 2] {
        self.extent(size).map(|x| x.div_ceil(threads))
    }
}

type F = vk::Format;
pub(super) const SURFACES: &[(Slot, F, Size)] = &[
    (Zero, F::R8_UNORM, Single),
    (Speed, F::R16G16_SFLOAT, Render),
    (DilatedDepth, F::R32_SFLOAT, Render),
    (PreviousNearest, F::R32_UINT, Render),
    (Farthest, F::R16_SFLOAT, Render),
    (HalfDepth, F::R16_SFLOAT, Half),
    (Counter, F::R32_UINT, Single),
    (Exposure, F::R32G32B32A32_SFLOAT, Single),
    (Pyramid, F::R16G16_SFLOAT, Half),
    (Change, F::R8_UNORM, Half),
    (ReactiveMasks, F::R8G8B8A8_UNORM, Render),
    (Locks, F::R8_UNORM, Display),
    (Instability, F::R16_SFLOAT, Render),
    (Luma, F::R16_SFLOAT, Render),
    (OldLuma, F::R16_SFLOAT, Render),
    (Accum, F::R8_UNORM, Render),
    (OldAccum, F::R8_UNORM, Render),
    (LumaHistory, F::R16G16B16A16_SFLOAT, Render),
    (OldHistory, F::R16G16B16A16_SFLOAT, Render),
    (Upscaled, F::R16G16B16A16_SFLOAT, Display),
    (OldUpscaled, F::R16G16B16A16_SFLOAT, Display),
];

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(super) enum Extra {
    Downsample,
    Sharpen,
}
pub(super) struct Pass {
    pub file: &'static str,
    pub read: &'static [Slot],
    pub write: &'static [Slot],
    pub size: Size,
    pub threads: u32,
    pub extra: Option<Extra>,
    pub sharpen: Option<bool>,
}
impl Pass {
    pub(super) fn groups(&self, res: Resolution) -> [u32; 2] {
        res.groups(self.size, self.threads)
    }
    pub(super) fn active(&self, sharpen: bool) -> bool {
        self.sharpen.is_none_or(|want| want == sharpen)
    }
}
const ACCUMULATE: Pass = Pass {
    file: "accumulate_pass.glsl",
    size: Display,
    threads: 8,
    extra: None,
    sharpen: Some(false),
    read: &[
        Exposure,
        ReactiveMasks,
        Speed,
        OldUpscaled,
        Unused,
        HalfDepth,
        Luma,
        Instability,
        Color,
    ],
    write: &[Upscaled, Output, Locks],
};

/// The indices are shader binding numbers. Keep the unused slot for AMD's
/// optional Lanczos table so subsequent bindings stay the same.
pub(super) const PASSES: &[Pass] = &[
    Pass {
        file: "prepare_inputs_pass.glsl",
        size: Render,
        threads: 8,
        extra: None,
        sharpen: None,
        read: &[Motion, Depth, Color],
        write: &[Speed, DilatedDepth, PreviousNearest, Farthest, Luma],
    },
    Pass {
        file: "luma_pyramid_pass.glsl",
        size: Render,
        threads: 64,
        extra: Some(Extra::Downsample),
        sharpen: None,
        read: &[Luma, Farthest],
        write: &[
            Counter, Exposure, Mip0, Mip1, Mip2, Mip3, Mip4, Mip5, HalfDepth,
        ],
    },
    Pass {
        file: "shading_change_pyramid_pass.glsl",
        size: Render,
        threads: 64,
        extra: Some(Extra::Downsample),
        sharpen: None,
        read: &[Luma, OldLuma, Speed, Exposure],
        write: &[Counter, Mip0, Mip1, Mip2, Mip3, Mip4, Mip5],
    },
    Pass {
        file: "shading_change_pass.glsl",
        size: Half,
        threads: 8,
        extra: None,
        sharpen: None,
        read: &[Pyramid],
        write: &[Change],
    },
    Pass {
        file: "prepare_reactivity_pass.glsl",
        size: Render,
        threads: 8,
        extra: None,
        sharpen: None,
        read: &[
            PreviousNearest,
            Speed,
            DilatedDepth,
            Reactive,
            Zero,
            OldAccum,
            Change,
            Luma,
            Exposure,
        ],
        write: &[ReactiveMasks, Locks, Accum],
    },
    Pass {
        file: "luma_instability_pass.glsl",
        size: Render,
        threads: 8,
        extra: None,
        sharpen: None,
        read: &[
            Exposure,
            ReactiveMasks,
            Speed,
            Exposure,
            OldHistory,
            HalfDepth,
            Luma,
        ],
        write: &[LumaHistory, Instability],
    },
    ACCUMULATE,
    Pass {
        sharpen: Some(true),
        ..ACCUMULATE
    },
    Pass {
        file: "rcas_pass.glsl",
        size: Display,
        threads: 16,
        extra: Some(Extra::Sharpen),
        sharpen: Some(true),
        read: &[Exposure, Upscaled],
        write: &[Output],
    },
];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Constants {
    render: [u32; 2],
    previous_render: [u32; 2],
    display: [u32; 2],
    previous_display: [u32; 2],
    max_render: [u32; 2],
    max_display: [u32; 2],
    depth_to_view: [f32; 4],
    jitter: [f32; 2],
    previous_jitter: [f32; 2],
    motion_scale: [f32; 2],
    downscale: [f32; 2],
    motion_cancel: [f32; 2],
    tan_half_fov: f32,
    phases: f32,
    seconds: f32,
    exposure_delta: f32,
    meters: f32,
    frame: f32,
    velocity: f32,
    reactivity: f32,
    shading_change: f32,
    accumulation: f32,
    min_disocclusion: f32,
}
const _: () = assert!(size_of::<Constants>() == 148);

#[derive(Default, Clone, Copy)]
pub(super) struct Sequence {
    pub last_jitter: [f32; 2],
    pub next: u32,
}

impl Sequence {
    pub(super) fn constants(self, f: &Frame) -> Constants {
        let [w, h] = f.render.map(|v| v as f32);
        let [ow, oh] = f.display.map(|v| v as f32);
        let vertical = (f.fov_y * 0.5).tan();
        let horizontal = vertical * w / h;
        let [mx, my] = f.motion_scale;
        Constants {
            render: f.render,
            previous_render: f.render,
            display: f.display,
            previous_display: f.display,
            max_render: f.render,
            max_display: f.display,
            depth_to_view: [-f32::EPSILON, f.near, horizontal, vertical],
            jitter: f.jitter,
            previous_jitter: if self.next == 0 {
                f.jitter
            } else {
                self.last_jitter
            },
            motion_scale: [mx / w, my / h],
            downscale: [w / ow, h / oh],
            motion_cancel: [0.; 2],
            tan_half_fov: horizontal,
            phases: (8. * (ow / w).powi(2)).floor().max(1.),
            seconds: (f.elapsed_ms * 0.001).clamp(0., 1.),
            exposure_delta: 1.,
            meters: 1.,
            frame: self.next as f32,
            velocity: 1.,
            reactivity: 1.,
            shading_change: 1.,
            accumulation: 1. / 3.,
            min_disocclusion: -1. / 3.,
        }
    }
}

impl Resolution {
    pub(super) fn pyramid(self) -> [u32; 6] {
        let [x, y] = self.groups(Render, 64);
        let [w, h] = self.render;
        [w.max(h).ilog2().min(12), x * y, 0, 0, w, h]
    }
}
pub(super) fn rcas(amount: f32) -> [u32; 4] {
    // Only the FP32 kernel is compiled.
    [(2. * amount - 2.).exp2().to_bits(), 0, 0, 0]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching_storage_and_dispatch() {
        let mut used = [false; COUNT];
        for s in [Motion, Depth, Color, Output, Reactive]
            .into_iter()
            .chain(MIPS)
            .chain(SURFACES.iter().map(|v| v.0))
        {
            assert!(!std::mem::replace(&mut used[s as usize], true), "{s:?}");
        }
        assert!(used.into_iter().all(|v| v));
        for sharpen in [false, true] {
            let mut order = Vec::new();
            for p in PASSES.iter().filter(|p| p.active(sharpen)) {
                let code = super::super::shader::compute(p.file, sharpen);
                let text = code.to_str().unwrap();
                assert!(text.starts_with("#version 450") && !text.contains("#include \""));
                order.push(p.file);
                assert!(p.read.len() + p.write.len() + 3 + p.extra.is_some() as usize <= 15);
            }
            assert_eq!(order.len(), 7 + usize::from(sharpen));
            assert_eq!(
                order.last().unwrap(),
                &if sharpen {
                    "rcas_pass.glsl"
                } else {
                    "accumulate_pass.glsl"
                }
            );
        }
    }
    #[test]
    fn camera_jitter_and_mixed_resolution() {
        let f = Frame {
            render: [1281, 720],
            display: [1920, 1080],
            jitter: [-0.375, 0.25],
            motion_scale: [-1281., -720.],
            near: 0.05,
            fov_y: std::f32::consts::FRAC_PI_2,
            elapsed_ms: 16.67,
            ..Default::default()
        };
        let res = Resolution::for_frame(&f).unwrap();
        let c = Sequence::default().constants(&f);
        assert_eq!(res.pyramid(), [10, 21 * 12, 0, 0, 1281, 720]);
        assert_eq!(c.previous_jitter, c.jitter);
        assert_eq!(c.motion_scale, [-1., -1.]);
        assert_eq!(c.depth_to_view[0..2], [-f32::EPSILON, f.near]);
        assert_eq!(c.frame, 0.);
        assert_eq!(PASSES[0].groups(res), [161, 90]);
        assert_eq!(PASSES[3].groups(res), [80, 45]);
        assert_eq!(c.downscale, [1281. / 1920., 720. / 1080.]);
        assert_eq!(rcas(1.)[0], 1.0f32.to_bits());
        assert_eq!(rcas(0.)[0], 0.25f32.to_bits());
    }
}
