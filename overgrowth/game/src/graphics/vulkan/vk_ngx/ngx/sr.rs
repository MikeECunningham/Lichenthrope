// SPDX-License-Identifier: Apache-2.0
//! Super Resolution and DLAA share a feature descriptor and per-frame data.
//! The render backend owns the device, commands, resource barriers and fences.
use super::{Frame, Result, api::*, discovery::Environment};
use ash::vk;
use std::{ffi::CStr, ptr};

/// Use capability parameters only for the support probe. Each feature gets
/// its own block so references to images from a previous size cannot leak.
struct Parameters {
    raw: Raw,
}
impl Parameters {
    fn new(caps: bool) -> Result<Self> {
        let mut raw = ptr::null_mut();
        let result = unsafe {
            if caps {
                NVSDK_NGX_VULKAN_GetCapabilityParameters(&mut raw)
            } else {
                NVSDK_NGX_VULKAN_AllocateParameters(&mut raw)
            }
        };
        check(result, "NGX parameters")?;
        if raw.is_null() {
            return Err("NGX returned no parameters".into());
        }
        Ok(Self { raw })
    }
    fn get(&self, name: &CStr) -> i32 {
        let mut n = 0;
        unsafe {
            NVSDK_NGX_Parameter_GetI(self.raw, name.as_ptr(), &mut n);
        }
        n
    }
    fn int(&mut self, name: &CStr, n: i32) {
        unsafe {
            NVSDK_NGX_Parameter_SetI(self.raw, name.as_ptr(), n);
        }
    }
    fn uint(&mut self, name: &CStr, n: u32) {
        unsafe {
            NVSDK_NGX_Parameter_SetUI(self.raw, name.as_ptr(), n);
        }
    }
    fn float(&mut self, name: &CStr, n: f32) {
        unsafe {
            NVSDK_NGX_Parameter_SetF(self.raw, name.as_ptr(), n);
        }
    }
    fn resource(&mut self, name: &CStr, image: Raw) {
        unsafe {
            NVSDK_NGX_Parameter_SetVoidPointer(self.raw, name.as_ptr(), image);
        }
    }
}
impl Drop for Parameters {
    fn drop(&mut self) {
        unsafe {
            NVSDK_NGX_VULKAN_DestroyParameters(self.raw);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Mode {
    pub render: [u32; 2],
    pub display: [u32; 2],
    pub quality: i32,
    pub preset: u32,
    pub hdr: bool,
}
impl Mode {
    pub fn new(f: &Frame, hdr: bool) -> Self {
        Self {
            render: f.render,
            display: f.display,
            quality: f.quality,
            preset: f.preset,
            hdr,
        }
    }
}

struct Feature {
    mode: Mode,
    handle: Raw,
    params: Parameters,
}
impl Drop for Feature {
    fn drop(&mut self) {
        unsafe {
            NVSDK_NGX_VULKAN_ReleaseFeature(self.handle);
        }
    }
}

pub(super) struct Session {
    device: vk::Device,
    _env: Environment,
    feature: Option<Feature>,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.feature.take();
        unsafe {
            NVSDK_NGX_VULKAN_Shutdown1(self.device);
        }
    }
}

impl Session {
    /// The queue owner guarantees that no resources consumed by NGX are
    /// destroyed while commands using them remain in flight.
    pub(super) unsafe fn vulkan(
        env: Environment,
        entry: &ash::Entry,
        instance: &ash::Instance,
        physical: vk::PhysicalDevice,
        device: vk::Device,
    ) -> Result<Self> {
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
                    entry.static_fn().get_instance_proc_addr,
                    instance.fp_v1_0().get_device_proc_addr,
                    &*env.common,
                    key::API_VERSION,
                )
            },
            "Vulkan NGX startup",
        )?;
        let session = Self {
            device,
            _env: env,
            feature: None,
        };
        let caps = Parameters::new(true)?;
        if caps.get(key::SuperSampling_Available) == 0 {
            return Err(format!(
                "NGX reports Super Resolution unavailable (init {:#x}, update driver: {})",
                caps.get(key::SuperSampling_FeatureInitResult),
                caps.get(key::SuperSampling_NeedsUpdatedDriver) != 0
            ));
        }
        Ok(session)
    }
    /// Only call after the backend retires all earlier work.
    pub(super) fn release(&mut self) {
        self.feature.take();
    }

    fn create(&mut self, mode: Mode, cmd: vk::CommandBuffer) -> Result<()> {
        let mut p = Parameters::new(false)?;
        p.uint(key::CreationNodeMask, 1);
        p.uint(key::VisibilityNodeMask, 1);
        p.uint(key::Width, mode.render[0]);
        p.uint(key::Height, mode.render[1]);
        p.uint(key::OutWidth, mode.display[0]);
        p.uint(key::OutHeight, mode.display[1]);
        p.int(key::PerfQualityValue, mode.quality);
        let flags = LOW_RES_MOTION | REVERSED_Z | AUTO_EXPOSURE | if mode.hdr { HDR } else { 0 };
        p.int(key::DLSS_Feature_Create_Flags, flags as i32);
        p.int(key::DLSS_Enable_Output_Subrects, 0);
        for k in key::DLSS_PRESETS {
            p.uint(k, mode.preset);
        }
        let mut handle = ptr::null_mut();
        let result = unsafe {
            NVSDK_NGX_VULKAN_CreateFeature1(self.device, cmd, UPSCALE, p.raw, &mut handle)
        };
        check(result, "DLSS feature creation")?;
        if handle.is_null() {
            return Err("DLSS returned an empty feature".into());
        }
        self.feature = Some(Feature {
            mode,
            handle,
            params: p,
        });
        Ok(())
    }

    fn record(
        &mut self,
        cmd: vk::CommandBuffer,
        f: &Frame,
        mode: Mode,
        images: [Raw; 4],
    ) -> Result<()> {
        let fresh = self.feature.is_none();
        if fresh {
            self.create(mode, cmd)?;
        }
        let Some(feature) = &mut self.feature else {
            return Err("Missing DLSS feature".into());
        };
        if feature.mode != mode {
            return Err("Previous DLSS size still in flight".into());
        }
        let p = &mut feature.params;
        for (key, image) in [key::Color, key::Depth, key::MotionVectors, key::Output]
            .into_iter()
            .zip(images)
        {
            p.resource(key, image);
        }
        p.uint(key::DLSS_Render_Subrect_Dimensions_Width, f.render[0]);
        p.uint(key::DLSS_Render_Subrect_Dimensions_Height, f.render[1]);
        p.float(key::Jitter_Offset_X, f.jitter[0]);
        p.float(key::Jitter_Offset_Y, f.jitter[1]);
        p.float(key::MV_Scale_X, f.motion_scale[0]);
        p.float(key::MV_Scale_Y, f.motion_scale[1]);
        p.float(key::DLSS_Pre_Exposure, 1.);
        p.float(key::DLSS_Exposure_Scale, 1.);
        p.float(key::Sharpness, 0.);
        p.int(key::DLSS_Indicator_Invert_X_Axis, 0);
        p.int(key::DLSS_Indicator_Invert_Y_Axis, 0);
        p.uint(key::TonemapperType, 0);
        p.float(key::FrameTimeDeltaInMsec, f.elapsed_ms.clamp(0.01, 1000.));
        p.int(key::Reset, i32::from(fresh || f.reset != 0));
        let result = unsafe { NVSDK_NGX_VULKAN_EvaluateFeature(cmd, feature.handle, p.raw, None) };
        check(result, "DLSS evaluation")?;
        if fresh {
            eprintln!(
                "DLSS: {}x{} -> {}x{}, quality {}",
                f.render[0], f.render[1], f.display[0], f.display[1], f.quality
            );
        }
        Ok(())
    }

    pub(super) fn draw_vk(
        &mut self,
        cmd: vk::CommandBuffer,
        f: &Frame,
        mode: Mode,
        images: &[Image; 4],
    ) -> Result<()> {
        self.record(
            cmd,
            f,
            mode,
            images
                .each_ref()
                .map(|view| ptr::from_ref(view).cast_mut().cast()),
        )
    }
}
