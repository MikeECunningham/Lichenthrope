//! The device, feature and parameter block have distinct lifetimes. On a
//! resize the old feature is released only after the last submission using
//! it retires. A failure is local to the affected feature.
// SPDX-License-Identifier: Apache-2.0
use super::{Frame, RayGuides, api::*, discovery::Environment};
use crate::graphics::{
    drivers,
    vulkan::{
        upscale::{Access, Inputs, Texture},
        vk_backend as backend, vk_mem_alloc as memory,
    },
};
use ash::vk::{self, Handle};
use std::{cell::RefCell, ffi::CStr, ptr, rc::Rc};

type Result<T> = std::result::Result<T, String>;

struct Runtime {
    device: vk::Device,
    _environment: Environment,
}

impl Runtime {
    unsafe fn start() -> Result<(Rc<Self>, bool)> {
        let loader = drivers::entry().ok_or("Vulkan loader unavailable")?;
        let env = unsafe { Environment::local() };
        let pool = backend::vk_backend_allocator();
        let instance = unsafe { memory::instance(pool) };
        let physical = backend::physical_device();
        let device = unsafe { memory::device(pool) }.handle();
        check(
            unsafe {
                NVSDK_NGX_VULKAN_Init_with_ProjectID(
                    PROJECT.as_ptr(),
                    CUSTOM,
                    ENGINE.as_ptr(),
                    env.data.as_ptr(),
                    instance.handle(),
                    physical,
                    device,
                    loader.static_fn().get_instance_proc_addr,
                    instance.fp_v1_0().get_device_proc_addr,
                    &*env.common,
                    key::API_VERSION,
                )
            },
            "initialization",
        )?;
        let runtime = Rc::new(Self {
            device,
            _environment: env,
        });
        let mut params = ptr::null_mut();
        check(
            unsafe { NVSDK_NGX_VULKAN_GetCapabilityParameters(&mut params) },
            "capabilities",
        )?;
        let caps = Parameters::new(params)?;
        if caps.get(key::SuperSampling_Available) == 0 {
            return Err(format!(
                "driver reports no DLSS support (init {:#x}, newer driver required: {})",
                caps.get(key::SuperSampling_FeatureInitResult),
                caps.get(key::SuperSampling_NeedsUpdatedDriver) != 0
            ));
        }
        let rays = caps.get(key::SuperSamplingDenoising_Available) != 0;
        eprintln!("NVIDIA RTX™ DLSS available, ray reconstruction {rays}");
        Ok((runtime, rays))
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe {
            NVSDK_NGX_VULKAN_Shutdown1(self.device);
        }
    }
}

struct Parameters(Raw);
impl Parameters {
    fn new(raw: Raw) -> Result<Self> {
        if raw.is_null() {
            Err("no NGX parameters".into())
        } else {
            Ok(Self(raw))
        }
    }
    fn get(&self, k: &CStr) -> i32 {
        let mut n = 0;
        unsafe {
            NVSDK_NGX_Parameter_GetI(self.0, k.as_ptr(), &mut n);
        }
        n
    }
    fn set(&mut self, k: &CStr, val: i32) {
        unsafe { NVSDK_NGX_Parameter_SetI(self.0, k.as_ptr(), val) }
    }
    fn uint(&mut self, k: &CStr, val: u32) {
        unsafe { NVSDK_NGX_Parameter_SetUI(self.0, k.as_ptr(), val) }
    }
    fn float(&mut self, k: &CStr, val: f32) {
        unsafe { NVSDK_NGX_Parameter_SetF(self.0, k.as_ptr(), val) }
    }
    fn borrow<T>(&mut self, k: &CStr, p: &T) {
        unsafe {
            NVSDK_NGX_Parameter_SetVoidPointer(
                self.0,
                k.as_ptr(),
                ptr::from_ref(p).cast_mut().cast(),
            )
        }
    }
}
impl Drop for Parameters {
    fn drop(&mut self) {
        unsafe {
            NVSDK_NGX_VULKAN_DestroyParameters(self.0);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Mode {
    size: [u32; 2],
    display: [u32; 2],
    quality: i32,
    preset: u32,
    rays: bool,
}
impl Mode {
    fn of(f: &Frame, quality: i32, preset: i32, guides: Option<&RayGuides>) -> Self {
        Self {
            size: f.render,
            display: f.display,
            quality,
            preset: guides.map_or(preset, |g| g.preset).max(0) as u32,
            rays: guides.is_some(),
        }
    }
}

struct Feature {
    mode: Mode,
    handle: Raw,
    params: Parameters,
    _runtime: Rc<Runtime>,
}
impl Drop for Feature {
    fn drop(&mut self) {
        unsafe {
            NVSDK_NGX_VULKAN_ReleaseFeature(self.handle);
        }
    }
}

impl Feature {
    fn create(runtime: Rc<Runtime>, mode: Mode, cmd: vk::CommandBuffer) -> Result<Self> {
        let mut raw = ptr::null_mut();
        check(
            unsafe { NVSDK_NGX_VULKAN_AllocateParameters(&mut raw) },
            "parameters",
        )?;
        let mut p = Parameters::new(raw)?;
        p.uint(key::CreationNodeMask, 1);
        p.uint(key::VisibilityNodeMask, 1);
        p.uint(key::Width, mode.size[0]);
        p.uint(key::Height, mode.size[1]);
        p.uint(key::OutWidth, mode.display[0]);
        p.uint(key::OutHeight, mode.display[1]);
        p.set(key::PerfQualityValue, mode.quality);
        p.set(
            key::DLSS_Feature_Create_Flags,
            (HDR | LOW_RES_MOTION | REVERSED_Z | AUTO_EXPOSURE) as i32,
        );
        p.set(key::DLSS_Enable_Output_Subrects, 0);
        let (id, presets) = if mode.rays {
            p.set(key::DLSS_Denoise_Mode, 1);
            p.uint(key::DLSS_Roughness_Mode, 1);
            p.uint(key::Use_HW_Depth, 1);
            (RECONSTRUCT, key::RayReconstruction_PRESETS)
        } else {
            (UPSCALE, key::DLSS_PRESETS)
        };
        for k in presets {
            p.uint(k, mode.preset)
        }
        let mut handle = ptr::null_mut();
        check(
            unsafe { NVSDK_NGX_VULKAN_CreateFeature1(runtime.device, cmd, id, p.0, &mut handle) },
            "feature creation",
        )?;
        if handle.is_null() {
            return Err("no feature handle".into());
        }
        Ok(Self {
            mode,
            handle,
            params: p,
            _runtime: runtime,
        })
    }

    fn draw(
        &mut self,
        cmd: vk::CommandBuffer,
        f: &Frame,
        inputs: &Inputs,
        guides: Option<(&RayGuides, &[Texture; 3])>,
        reset: bool,
    ) -> Result<()> {
        let wrap = |t: &Texture, depth: bool, writable: bool| Image {
            view: t.view,
            image: t.image,
            range: vk::ImageSubresourceRange::default()
                .aspect_mask(if depth {
                    vk::ImageAspectFlags::DEPTH
                } else {
                    vk::ImageAspectFlags::COLOR
                })
                .level_count(1)
                .layer_count(1),
            format: t.format,
            width: t.size[0],
            height: t.size[1],
            kind: 0,
            writable,
        };
        let color = wrap(&inputs.color, false, false);
        let motion = wrap(&inputs.motion, false, false);
        let depth = wrap(&inputs.depth, true, false);
        let output = wrap(&inputs.output, false, true);
        let p = &mut self.params;
        p.borrow(key::Color, &color);
        p.borrow(key::Output, &output);
        p.borrow(key::MotionVectors, &motion);
        p.borrow(key::Depth, &depth);
        p.uint(key::DLSS_Render_Subrect_Dimensions_Width, f.render[0]);
        p.uint(key::DLSS_Render_Subrect_Dimensions_Height, f.render[1]);
        p.float(key::Jitter_Offset_X, f.jitter[0]);
        p.float(key::Jitter_Offset_Y, f.jitter[1]);
        p.float(key::MV_Scale_X, f.motion_scale[0]);
        p.float(key::MV_Scale_Y, f.motion_scale[1]);
        p.float(key::DLSS_Pre_Exposure, 1.);
        p.float(key::DLSS_Exposure_Scale, 1.);
        p.float(key::Sharpness, 0.);
        p.set(key::DLSS_Indicator_Invert_X_Axis, 0);
        p.set(key::DLSS_Indicator_Invert_Y_Axis, 0);
        p.uint(key::TonemapperType, 0);
        p.float(key::FrameTimeDeltaInMsec, f.elapsed_ms);
        p.set(key::Reset, i32::from(reset || f.reset));
        let guide_textures;
        if let Some((rays, images)) = guides {
            guide_textures = images.each_ref().map(|t| wrap(t, false, false));
            p.borrow(key::DiffuseAlbedo, &guide_textures[0]);
            p.borrow(key::SpecularAlbedo, &guide_textures[1]);
            // The engine packs roughness in the alpha channel.
            p.borrow(key::GBuffer_Normals, &guide_textures[2]);
            p.borrow(key::GBuffer_Roughness, &guide_textures[2]);
            p.borrow(key::DLSS_WORLD_TO_VIEW_MATRIX, &rays.world_to_view);
            p.borrow(key::DLSS_VIEW_TO_CLIP_MATRIX, &rays.view_to_clip);
        }
        // All borrowed descriptors and matrices outlive this synchronous
        // recording call. The textures themselves are retained by the frame.
        check(
            unsafe { NVSDK_NGX_VULKAN_EvaluateFeature(cmd, self.handle, p.0, None) },
            "evaluation",
        )
    }
}

struct Active {
    runtime: Rc<Runtime>,
    rays: bool,
    feature: Option<Feature>,
}

impl Active {
    unsafe fn resolve(
        &mut self,
        f: &Frame,
        quality: i32,
        preset: i32,
        rays: Option<&RayGuides>,
    ) -> Result<()> {
        let mode = Mode::of(f, quality, preset, rays);
        let inputs = unsafe { Inputs::borrow(f, Access::General)? };
        let guides = if let Some(g) = rays {
            let borrow = |name| unsafe { Texture::borrow(name, f.render, Access::General) };
            Some([borrow(g.diffuse)?, borrow(g.specular)?, borrow(g.normal)?])
        } else {
            None
        };
        let cmd = backend::start_compute();
        if cmd.is_null() {
            return Err("no active command buffer".into());
        }
        let changed = self
            .feature
            .as_ref()
            .is_none_or(|active| active.mode != mode);
        if changed {
            let next = Feature::create(self.runtime.clone(), mode, cmd)?;
            if let Some(old) = self.feature.replace(next) {
                unsafe { backend::defer(move || drop(old)) }
            }
        }
        self.feature
            .as_mut()
            .unwrap()
            .draw(cmd, f, &inputs, rays.zip(guides.as_ref()), changed)?;
        if changed {
            eprintln!(
                "DLSS active, {:?} -> {:?}, quality {}, preset {}, ray reconstruction {}",
                mode.size, mode.display, quality, mode.preset, mode.rays
            );
        }
        Ok(())
    }
}

enum State {
    Idle,
    Unsupported,
    Ready(Active),
}
thread_local! {static STATE:RefCell<State>=const{RefCell::new(State::Idle)};}

pub(super) unsafe fn supported(rays: bool) -> bool {
    if !backend::vk_backend_ready() {
        return false;
    }
    STATE.with_borrow_mut(|state| {
        if matches!(state, State::Idle) {
            *state = if backend::vk_backend_vendor_id() != 0x10de {
                State::Unsupported
            } else {
                match unsafe { Runtime::start() } {
                    Ok((runtime, rays)) => State::Ready(Active {
                        runtime,
                        rays,
                        feature: None,
                    }),
                    Err(e) => {
                        eprintln!("DLSS unavailable: {e}");
                        State::Unsupported
                    }
                }
            }
        }
        matches!(state,State::Ready(session) if !rays || session.rays)
    })
}

pub(super) unsafe fn evaluate(
    f: &Frame,
    quality: i32,
    preset: i32,
    rays: Option<&RayGuides>,
) -> bool {
    if !unsafe { supported(rays.is_some()) } {
        return false;
    }
    STATE.with_borrow_mut(|state| {
        let State::Ready(active) = state else {
            return false;
        };
        match unsafe { active.resolve(f, quality, preset, rays) } {
            Ok(()) => true,
            Err(e) => {
                eprintln!(
                    "DLSS resolve failed (ray reconstruction {}): {e}",
                    rays.is_some()
                );
                if let Some(old) = active.feature.take() {
                    unsafe { backend::defer(move || drop(old)) }
                }
                if rays.is_some() {
                    active.rays = false
                } else {
                    *state = State::Unsupported
                }
                false
            }
        }
    })
}

pub(super) fn shutdown() {
    STATE.with_borrow_mut(|state| *state = State::Idle)
}
