//! Device-thread texture reference, explicitly cleared before the manager is destroyed.
// SPDX-License-Identifier: Apache-2.0
use super::{
    drivers::api as gl, textureref::texture_ref_clear, textures,
    vulkan::vk_gl::vkgl_next_texture_writable,
};
use crate::{Ptr, c_text, services::textures_instance};
use std::ffi::CStr;
type Size = [i32; 2];
pub(super) struct Texture(u32);
impl Default for Texture {
    fn default() -> Self {
        Self(u32::MAX)
    }
}
impl Texture {
    pub(super) fn valid(&self) -> bool {
        self.0 != u32::MAX
    }
    pub(super) fn handle(&self) -> Ptr {
        std::ptr::from_ref(&self.0).cast_mut().cast()
    }
    pub(super) unsafe fn make(&mut self, size: Size, format: u32, name: &'static CStr) {
        if !self.valid() {
            if crate::globals::use_vulkan() || crate::globals::direct3d() {
                vkgl_next_texture_writable();
            }
            unsafe { self.raster(size, format, name) }
        }
    }
    pub(super) unsafe fn raster(&mut self, [w, h]: Size, format: u32, name: &'static CStr) {
        if self.valid() {
            return;
        }
        let channels = if format == gl::RG16F {
            gl::RG
        } else if format == gl::R16F {
            gl::RED
        } else {
            gl::RGBA
        };
        let dst = (&raw mut self.0).cast();
        unsafe {
            let mgr = textures_instance();
            textures::textures_make_rectangular_texture(
                dst,
                mgr,
                w,
                h,
                format as i32,
                channels as i32,
            );
            textures::textures_set_texture_name(mgr, dst, c_text(name));
        }
    }
    pub(super) unsafe fn id(&self) -> u32 {
        debug_assert!(self.valid());
        unsafe { textures::textures_return_texture(textures_instance(), self.handle()) }
    }
    pub(super) unsafe fn bind(&self, unit: i32) {
        unsafe {
            let mgr = textures_instance();
            textures::textures_bind_texture_2(mgr, self.handle(), unit);
            textures::textures_pin_unit(mgr, unit, true);
        }
    }
    pub(super) unsafe fn retain(&mut self, src: Ptr) {
        unsafe {
            super::textureref::texture_ref_assign((&raw mut self.0).cast(), src);
        }
    }
    pub(super) unsafe fn clear(&mut self) {
        if self.valid() {
            unsafe {
                texture_ref_clear((&raw mut self.0).cast());
            }
        }
    }
}
