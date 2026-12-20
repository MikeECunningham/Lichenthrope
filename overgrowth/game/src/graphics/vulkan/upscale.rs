//! Temporal inputs shared by upscalers. Borrowing a texture transitions just
//! the mip used by the compute pass and releases it even on early return.
// SPDX-License-Identifier: Apache-2.0
use super::vk_gl;
use ash::vk;
use std::ops::Deref;

#[derive(Clone, Copy, Default)]
pub(crate) struct Frame {
    pub color: u32,
    pub depth: u32,
    pub motion: u32,
    pub output: u32,
    pub render: [u32; 2],
    pub display: [u32; 2],
    pub jitter: [f32; 2],
    pub motion_scale: [f32; 2],
    pub reset: bool,
    pub elapsed_ms: f32,
    pub near: f32,
    pub fov_y: f32,
}

pub(crate) struct RayGuides {
    pub diffuse: u32,
    pub specular: u32,
    pub normal: u32,
    pub world_to_view: [f32; 16],
    pub view_to_clip: [f32; 16],
    pub preset: i32,
}

pub(crate) use vk_gl::ImageInfo;

#[derive(Copy, Clone, Eq, PartialEq)]
pub(super) enum Access {
    Read,
    Output,
    #[cfg(lich_dlss)]
    General,
}

pub(crate) struct Texture {
    name: u32,
    info: ImageInfo,
    // Texture borrows are bound to the rendering thread.
    _owner: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Texture {
    /// Must be called during a frame on the graphics thread, with a live device.
    pub(super) unsafe fn borrow(name: u32, size: [u32; 2], access: Access) -> Result<Self, String> {
        let layout = if access != Access::Read {
            vk::ImageLayout::GENERAL
        } else {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        };
        let info = vk_gl::external(name, layout, false)
            .ok_or_else(|| format!("could not borrow temporal texture {name}"))?;
        let binding = Self {
            name,
            info,
            _owner: std::marker::PhantomData,
        };
        if binding.size != size
            || binding.samples > 1
            || (access == Access::Output && binding.format != vk::Format::R16G16B16A16_SFLOAT)
        {
            return Err(format!(
                "unexpected temporal texture {name} ({:?}, samples {}, format {}, expected {size:?})",
                binding.size,
                binding.samples,
                binding.format.as_raw()
            ));
        }
        Ok(binding)
    }
}

impl Deref for Texture {
    type Target = ImageInfo;
    fn deref(&self) -> &ImageInfo {
        &self.info
    }
}
impl Drop for Texture {
    fn drop(&mut self) {
        vk_gl::vkgl_end_external(self.name, false)
    }
}

pub(super) struct Inputs {
    pub color: Texture,
    pub depth: Texture,
    pub motion: Texture,
    pub output: Texture,
}

impl Inputs {
    pub(super) unsafe fn borrow(frame: &Frame, read: Access) -> Result<Self, String> {
        unsafe {
            Ok(Self {
                color: Texture::borrow(frame.color, frame.render, read)?,
                depth: Texture::borrow(frame.depth, frame.render, read)?,
                motion: Texture::borrow(frame.motion, frame.render, read)?,
                output: Texture::borrow(frame.output, frame.display, Access::Output)?,
            })
        }
    }
}
