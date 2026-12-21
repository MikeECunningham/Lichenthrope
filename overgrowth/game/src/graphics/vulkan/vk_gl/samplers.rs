// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
pub(super) struct Sampler {
    min: u32,
    mag: u32,
    wrap: [u32; 3],
    mode: u32,
    compare: u32,
    min_lod: f32,
    max_lod: f32,
    bias: f32,
    anisotropy: f32,
    handle: vk::Sampler,
}
impl Default for Sampler {
    fn default() -> Self {
        Self {
            min: gl::NEAREST_MIPMAP_LINEAR,
            mag: gl::LINEAR,
            wrap: [gl::REPEAT; 3],
            mode: gl::NONE,
            compare: gl::LEQUAL,
            min_lod: -1000.,
            max_lod: 1000.,
            bias: 0.,
            anisotropy: 1.,
            handle: vk::Sampler::null(),
        }
    }
}
impl Drop for Sampler {
    fn drop(&mut self) {
        self.invalidate();
    }
}
impl Sampler {
    fn invalidate(&mut self) {
        let handle = std::mem::take(&mut self.handle);
        if handle != vk::Sampler::null() {
            unsafe { backend::retire(backend::Release::Sampler(handle)) };
        }
    }
    fn set(&mut self, key: u32, value: f32) {
        match key {
            gl::TEXTURE_MIN_FILTER => self.min = value as u32,
            gl::TEXTURE_MAG_FILTER => self.mag = value as u32,
            gl::TEXTURE_WRAP_S => self.wrap[0] = value as u32,
            gl::TEXTURE_WRAP_T => self.wrap[1] = value as u32,
            gl::TEXTURE_WRAP_R => self.wrap[2] = value as u32,
            gl::TEXTURE_COMPARE_MODE => self.mode = value as u32,
            gl::TEXTURE_COMPARE_FUNC => self.compare = value as u32,
            gl::TEXTURE_MIN_LOD => self.min_lod = value,
            gl::TEXTURE_MAX_LOD => self.max_lod = value,
            gl::TEXTURE_LOD_BIAS => self.bias = value,
            gl::TEXTURE_MAX_ANISOTROPY => self.anisotropy = value,
            _ => {
                warn("unrecognized sampler parameter");
                return;
            }
        }
        self.invalidate();
    }
    fn info(
        &self,
        limits: &vk::PhysicalDeviceLimits,
        anisotropy: bool,
        debug: i32,
    ) -> vk::SamplerCreateInfo<'static> {
        use vk::{
            CompareOp as Op, Filter as F, SamplerAddressMode as Addr, SamplerMipmapMode as Mip,
        };
        let mag = if self.mag == gl::NEAREST {
            F::NEAREST
        } else {
            F::LINEAR
        };
        let (min, mip, levels) = match self.min {
            gl::NEAREST => (F::NEAREST, Mip::NEAREST, false),
            gl::LINEAR => (F::LINEAR, Mip::NEAREST, false),
            gl::NEAREST_MIPMAP_NEAREST => (F::NEAREST, Mip::NEAREST, true),
            gl::LINEAR_MIPMAP_NEAREST => (F::LINEAR, Mip::NEAREST, true),
            gl::NEAREST_MIPMAP_LINEAR => (F::NEAREST, Mip::LINEAR, true),
            _ => (F::LINEAR, Mip::LINEAR, true),
        };
        let [u, v, w] = self.wrap.map(|a| match a {
            gl::CLAMP_TO_EDGE => Addr::CLAMP_TO_EDGE,
            gl::MIRRORED_REPEAT => Addr::MIRRORED_REPEAT,
            gl::CLAMP_TO_BORDER => Addr::CLAMP_TO_BORDER,
            _ => Addr::REPEAT,
        });
        let compare = match debug {
            1 => Op::ALWAYS,
            2 => Op::NEVER,
            _ => match self.compare {
                gl::NEVER => Op::NEVER,
                gl::LESS => Op::LESS,
                gl::EQUAL => Op::EQUAL,
                gl::LEQUAL => Op::LESS_OR_EQUAL,
                gl::GREATER => Op::GREATER,
                gl::NOTEQUAL => Op::NOT_EQUAL,
                gl::GEQUAL => Op::GREATER_OR_EQUAL,
                _ => Op::ALWAYS,
            },
        };
        let max = if !levels {
            0.25
        } else if self.max_lod >= 1000. {
            vk::LOD_CLAMP_NONE
        } else {
            self.max_lod.max(0.)
        };
        let bias = limits.max_sampler_lod_bias;
        vk::SamplerCreateInfo::default()
            .mag_filter(mag)
            .min_filter(min)
            .mipmap_mode(mip)
            .address_mode_u(u)
            .address_mode_v(v)
            .address_mode_w(w)
            .mip_lod_bias(self.bias.clamp(-bias, bias))
            .min_lod(self.min_lod.max(0.).min(max))
            .max_lod(max)
            .anisotropy_enable(anisotropy && levels && self.anisotropy > 1.)
            .max_anisotropy(self.anisotropy.min(limits.max_sampler_anisotropy).max(1.))
            .compare_enable(self.mode == gl::COMPARE_REF_TO_TEXTURE)
            .compare_op(compare)
            .border_color(vk::BorderColor::FLOAT_TRANSPARENT_BLACK)
    }
}

pub(crate) fn vkgl_create_sampler() -> u32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        let id = next_render_id();
        dx::dx_sampler(id);
        return id;
    }
    create(&SAMPLERS, Sampler::default())
}
pub(crate) fn vkgl_delete_sampler(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_sampler_delete(id);
    }
    delete(&SAMPLERS, id);
}
pub(crate) fn vkgl_sampler_parameteri(id: u32, key: u32, value: i32) {
    vkgl_sampler_parameterf(id, key, value as f32);
}
pub(crate) fn vkgl_sampler_parameterf(id: u32, key: u32, value: f32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_param(id, key, value);
    }
    SAMPLERS.with_borrow_mut(|table| {
        if let Some(s) = table.get_mut(&id) {
            s.set(key, value);
        }
    });
}

pub(in crate::graphics::vulkan) fn sampler(id: u32) -> vk::Sampler {
    SAMPLERS.with_borrow_mut(|table| {
        let Some(s) = table.get_mut(&id) else {
            return vk::Sampler::null();
        };
        if s.handle == vk::Sampler::null() {
            let debug = if s.mode == gl::COMPARE_REF_TO_TEXTURE {
                unsafe { crate::internal::config::lookup::integer("vk_debug_compare") }
            } else {
                0
            };
            s.handle = backend::with_device(|dev, p, f| {
                let info = s.info(&p.limits, f.sampler_anisotropy != 0, debug);
                unsafe { dev.create_sampler(&info, None) }.unwrap_or_default()
            });
        }
        s.handle
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampler_honors_mips_and_device_caps() {
        let mut s = Sampler::default();
        let limits = vk::PhysicalDeviceLimits::default()
            .max_sampler_anisotropy(4.)
            .max_sampler_lod_bias(2.);
        s.set(gl::TEXTURE_MAX_ANISOTROPY, 16.);
        s.set(gl::TEXTURE_LOD_BIAS, 3.);
        let info = s.info(&limits, true, 0);
        assert_eq!((info.max_anisotropy, info.mip_lod_bias), (4., 2.));
        assert_eq!(info.anisotropy_enable, 1);
        s.set(gl::TEXTURE_MIN_FILTER, gl::LINEAR as f32);
        s.set(gl::TEXTURE_MIN_LOD, 2.);
        let info = s.info(&limits, true, 0);
        assert_eq!(info.anisotropy_enable, 0);
        assert_eq!(info.max_lod, 0.25);
        assert!(info.min_lod <= info.max_lod);
    }
    #[test]
    fn gl_filter_defaults_translate_to_a_mipmapped_vulkan_sampler() {
        let sampler = Sampler::default();
        assert_eq!(sampler.anisotropy, 1.);
        assert_eq!(sampler.min_lod, -1000.);
        let limits = vk::PhysicalDeviceLimits {
            max_sampler_anisotropy: 8.,
            max_sampler_lod_bias: 4.,
            ..Default::default()
        };
        let info = sampler.info(&limits, true, 0);
        assert!(info.mag_filter == vk::Filter::LINEAR && info.min_filter == vk::Filter::NEAREST);
        assert!(info.mipmap_mode == vk::SamplerMipmapMode::LINEAR);
        assert_eq!(info.max_lod, vk::LOD_CLAMP_NONE);
        assert_eq!(info.compare_enable, vk::FALSE);
    }
}
