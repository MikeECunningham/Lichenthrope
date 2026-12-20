//! The denoiser owns image allocations until all submissions using their
//! views have completed. Keep all allocation, mapping and retirement here.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{Image, vk_backend_allocator};
use crate::Ptr;
use crate::graphics::vulkan::vk_mem_alloc::{self, Access};
use ash::vk::{self, Handle};

pub(super) unsafe fn image(
    info: &vk::ImageCreateInfo<'_>,
    image: &mut vk::Image,
    memory: &mut Ptr,
    bytes: &mut u64,
) -> vk::Result {
    match unsafe { vk_mem_alloc::image(vk_backend_allocator(), info) } {
        Ok(res) => {
            *image = vk::Image::from_raw(res.handle as u64);
            *memory = res.memory;
            *bytes = res.bytes;
            vk::Result::SUCCESS
        }
        Err(e) => e,
    }
}
pub(super) unsafe fn constants(
    info: &vk::BufferCreateInfo<'_>,
    buffer: &mut vk::Buffer,
    memory: &mut Ptr,
    data: &mut Ptr,
) -> vk::Result {
    match unsafe { vk_mem_alloc::buffer(vk_backend_allocator(), info, Access::Upload) } {
        Ok(res) => {
            *buffer = vk::Buffer::from_raw(res.handle as u64);
            *memory = res.memory;
            *data = res.mapped;
            vk::Result::SUCCESS
        }
        Err(e) => e,
    }
}
pub(super) unsafe fn retire(images: Vec<Image>) {
    unsafe { crate::graphics::vulkan::vk_backend::defer(move || drop(images)) }
}

pub(super) fn register_shutdown() {
    crate::graphics::vulkan::vk_backend::hooks::register(
        crate::graphics::vulkan::vk_backend::hooks::Owner::Denoising,
        super::shutdown,
        None,
    );
}
