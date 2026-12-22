// SPDX-License-Identifier: Apache-2.0
//! Texture, buffer, sampler and fence operations used by both backends.
//! Dispatch statically typed calls. Names are owned by the active backend.
//!
//! # Safety
//! Call only on the rendering thread with the matching current context.
//! Data pointers refer to the byte ranges specified by each GL operation.
//! A mapped pointer is borrowed until the buffer is unmapped or replaced.
pub(crate) mod buffers;
use super::{
    driver_debug::{self, Binding},
    drivers::gl,
    vulkan::vk_gl,
};
use crate::{Ptr, globals::explicit_renderer};

/// Static mesh destructors can run after the window and device have
/// been destroyed. At that point the driver has already released the
/// resources, and even querying the graphics singleton is too late.
pub(super) fn live() -> bool {
    if explicit_renderer() {
        crate::globals::direct3d() || super::vulkan::vk_backend::ready()
    } else {
        super::drivers::gl_current()
    }
}

#[inline]
pub(crate) unsafe fn client_wait_sync(sync: Ptr, flags: u32, timeout: u64) -> u32 {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_client_wait_sync(sync, flags, timeout)
        } else {
            gl(|gl| gl.ClientWaitSync(sync.cast(), flags, timeout))
        }
    }
}
#[inline]
pub(crate) unsafe fn compressed_texture_sub_image2_d(
    texture: u32,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: i32,
    height: i32,
    format: u32,
    image_size: i32,
    data: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_compressed_texture_sub_image2_d(
                texture, level, xoffset, yoffset, width, height, format, image_size, data,
            )
        } else {
            gl(|gl| {
                gl.CompressedTextureSubImage2D(
                    texture,
                    level,
                    xoffset,
                    yoffset,
                    width,
                    height,
                    format,
                    image_size,
                    data.cast(),
                )
            })
        }
    }
}
#[inline]
pub(crate) unsafe fn compressed_texture_sub_image3_d(
    texture: u32,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    zoffset: i32,
    width: i32,
    height: i32,
    depth: i32,
    format: u32,
    image_size: i32,
    data: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_compressed_texture_sub_image3_d(
                texture, level, xoffset, yoffset, zoffset, width, height, depth, format,
                image_size, data,
            )
        } else {
            gl(|gl| {
                gl.CompressedTextureSubImage3D(
                    texture,
                    level,
                    xoffset,
                    yoffset,
                    zoffset,
                    width,
                    height,
                    depth,
                    format,
                    image_size,
                    data.cast(),
                )
            })
        }
    }
}
#[inline]
pub(super) fn create_buffer() -> u32 {
    if explicit_renderer() {
        return vk_gl::vkgl_create_buffer();
    }
    let mut id = 0;
    // SAFETY: one initialized word, filled before the call returns.
    unsafe { gl(|gl| gl.CreateBuffers(1, &mut id)) };
    buffers::track(id, true);
    id
}

#[inline]
pub(super) fn create_sampler() -> u32 {
    if explicit_renderer() {
        return vk_gl::vkgl_create_sampler();
    }
    let mut id = 0;
    // SAFETY: one initialized word, filled before the call returns.
    unsafe { gl(|gl| gl.CreateSamplers(1, &mut id)) };
    id
}

#[inline]
pub(super) fn create_texture(target: u32) -> u32 {
    if explicit_renderer() {
        return vk_gl::vkgl_create_texture(target);
    }
    let mut id = 0;
    // SAFETY: one initialized word, filled before the call returns.
    unsafe { gl(|gl| gl.CreateTextures(target, 1, &mut id)) };
    id
}

// TextureView needs an unused name, not an allocated texture.
#[inline]
pub(super) fn texture_view_name() -> u32 {
    if explicit_renderer() {
        return vk_gl::vkgl_create_texture(0);
    }
    let mut id = 0;
    // SAFETY: one initialized word, filled before the call returns.
    unsafe { gl(|gl| gl.GenTextures(1, &mut id)) };
    id
}

/// # Safety
/// The caller must retire the last owner and all CPU mappings first.
#[inline]
pub(super) unsafe fn delete_buffer(id: u32) {
    if !live() || id == 0 {
        return;
    }
    if explicit_renderer() {
        vk_gl::vkgl_delete_buffer(id);
    } else if buffers::with(|names| names.contains(id)) {
        buffers::track(id, false);
        // SAFETY: the driver defers release while GPU work is outstanding.
        unsafe { gl(|gl| gl.DeleteBuffers(1, &id)) };
    }
}

#[inline]
pub(super) fn delete_sampler(id: u32) {
    if !live() || id == 0 {
        return;
    }
    if explicit_renderer() {
        vk_gl::vkgl_delete_sampler(id);
    } else {
        // SAFETY: the driver reads one local name, ignored if unallocated.
        unsafe { gl(|gl| gl.DeleteSamplers(1, &id)) };
    }
}

#[inline]
pub(super) fn delete_texture(id: u32) {
    if !live() || id == 0 {
        return;
    }
    if explicit_renderer() {
        vk_gl::vkgl_delete_texture(id);
    } else {
        // SAFETY: the driver reads one local name, ignored if unallocated.
        unsafe { gl(|gl| gl.DeleteTextures(1, &id)) };
    }
}
#[inline]
pub(crate) unsafe fn delete_sync(sync: Ptr) {
    if !live() {
        return;
    }
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_delete_sync(sync)
        } else {
            gl(|gl| gl.DeleteSync(sync.cast()))
        }
    }
}
#[inline]
pub(crate) unsafe fn fence_sync(condition: u32, flags: u32) -> Ptr {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_fence_sync(condition, flags)
        } else {
            gl(|gl| gl.FenceSync(condition, flags)).cast_mut().cast()
        }
    }
}
#[inline]
pub(crate) fn generate_texture_mipmap(texture: u32) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_generate_texture_mipmap(texture)
        } else {
            gl(|gl| gl.GenerateTextureMipmap(texture))
        }
    }
}
#[inline]
pub(crate) unsafe fn get_compressed_texture_image(
    texture: u32,
    level: i32,
    buf_size: i32,
    pixels: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_get_compressed_texture_image(texture, level, buf_size, pixels)
        } else {
            gl(|gl| gl.GetCompressedTextureImage(texture, level, buf_size, pixels.cast()))
        }
    }
}
#[inline]
pub(crate) unsafe fn get_floatv(pname: u32, data: Ptr) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_get_floatv(pname, data)
        } else {
            gl(|gl| gl.GetFloatv(pname, data.cast()))
        }
    }
}
#[inline]
pub(crate) unsafe fn get_integerv(pname: u32, data: Ptr) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_get_integerv(pname, data)
        } else {
            gl(|gl| gl.GetIntegerv(pname, data.cast()))
        }
    }
}
#[inline]
pub(crate) unsafe fn get_texture_image(
    texture: u32,
    level: i32,
    format: u32,
    type_value: u32,
    buf_size: i32,
    pixels: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_get_texture_image(texture, level, format, type_value, buf_size, pixels)
        } else {
            gl(
                |gl| {
                    gl.GetTextureImage(texture, level, format, type_value, buf_size, pixels.cast())
                },
            )
        }
    }
}
#[inline]
pub(crate) unsafe fn get_texture_level_parameteriv(
    texture: u32,
    level: i32,
    pname: u32,
    params: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_get_texture_level_parameteriv(texture, level, pname, params)
        } else {
            gl(|gl| gl.GetTextureLevelParameteriv(texture, level, pname, params.cast()))
        }
    }
}
#[inline]
pub(crate) unsafe fn get_texture_sub_image(
    texture: u32,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    zoffset: i32,
    width: i32,
    height: i32,
    depth: i32,
    format: u32,
    type_value: u32,
    buf_size: i32,
    pixels: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_get_texture_sub_image(
                texture, level, xoffset, yoffset, zoffset, width, height, depth, format,
                type_value, buf_size, pixels,
            )
        } else {
            gl(|gl| {
                gl.GetTextureSubImage(
                    texture,
                    level,
                    xoffset,
                    yoffset,
                    zoffset,
                    width,
                    height,
                    depth,
                    format,
                    type_value,
                    buf_size,
                    pixels.cast(),
                )
            })
        }
    }
}
#[inline]
pub(crate) fn is_texture(texture: u32) -> u8 {
    if !live() {
        return 0;
    }
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_is_texture(texture)
        } else {
            gl(|gl| gl.IsTexture(texture))
        }
    }
}
// Never forward a stale asset slot or uninitialized name to a DSA
// entry point. The GL callback may run synchronously, so release the
// name table before either logging or entering the driver.
#[track_caller]
#[inline]
fn transfer<T: Default>(buffer: u32, operation: &'static str, f: impl FnOnce() -> T) -> T {
    let site = std::panic::Location::caller();
    if !buffers::with(|names| names.contains(buffer)) {
        driver_debug::rejected(Binding::Transfer(operation), buffer, site);
        return T::default();
    }
    driver_debug::binding(Binding::Transfer(operation), buffer, site, f)
}

#[track_caller]
#[inline]
pub(crate) unsafe fn map_named_buffer_range(
    buffer: u32,
    offset: i64,
    length: i64,
    access: u32,
) -> Ptr {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_map_named_buffer_range(buffer, offset, length, access)
        } else {
            transfer(buffer, "MapNamedBufferRange", || {
                gl(|gl| {
                    gl.MapNamedBufferRange(buffer, (offset) as isize, (length) as isize, access)
                })
                .cast()
            })
        }
    }
}
#[track_caller]
#[inline]
pub(crate) unsafe fn named_buffer_data(buffer: u32, size: i64, data: Ptr, usage: u32) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_named_buffer_data(buffer, size, data, usage)
        } else {
            transfer(buffer, "NamedBufferData", || {
                gl(|gl| gl.NamedBufferData(buffer, (size) as isize, data.cast(), usage))
            })
        }
    }
}
#[track_caller]
#[inline]
pub(crate) unsafe fn named_buffer_storage(buffer: u32, size: i64, data: Ptr, flags: u32) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_named_buffer_storage(buffer, size, data, flags)
        } else {
            transfer(buffer, "NamedBufferStorage", || {
                gl(|gl| gl.NamedBufferStorage(buffer, (size) as isize, data.cast(), flags))
            })
        }
    }
}
#[track_caller]
#[inline]
pub(crate) unsafe fn named_buffer_sub_data(buffer: u32, offset: i64, size: i64, data: Ptr) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_named_buffer_sub_data(buffer, offset, size, data)
        } else {
            transfer(buffer, "NamedBufferSubData", || {
                gl(|gl| {
                    gl.NamedBufferSubData(buffer, (offset) as isize, (size) as isize, data.cast())
                })
            })
        }
    }
}
#[inline]
pub(crate) fn sampler_parameterf(sampler: u32, pname: u32, param: f32) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_sampler_parameterf(sampler, pname, param)
        } else {
            gl(|gl| gl.SamplerParameterf(sampler, pname, param))
        }
    }
}
#[inline]
pub(crate) fn sampler_parameteri(sampler: u32, pname: u32, param: i32) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_sampler_parameteri(sampler, pname, param)
        } else {
            gl(|gl| gl.SamplerParameteri(sampler, pname, param))
        }
    }
}
#[track_caller]
#[inline]
pub(crate) fn texture_buffer(texture: u32, internalformat: u32, buffer: u32) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_buffer(texture, internalformat, buffer)
        } else {
            transfer(buffer, "TextureBuffer", || {
                gl(|gl| gl.TextureBuffer(texture, internalformat, buffer))
            })
        }
    }
}
#[inline]
pub(crate) fn texture_storage2_d(
    texture: u32,
    levels: i32,
    internalformat: u32,
    width: i32,
    height: i32,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_storage2_d(texture, levels, internalformat, width, height)
        } else {
            gl(|gl| gl.TextureStorage2D(texture, levels, internalformat, width, height))
        }
    }
}

/// Scene, bloom and motion targets only write certain mip levels. The
/// explicit backend initializes these on first use. Core GL storage is
/// undefined until a write, even when filtered from an adjacent level.
pub(super) fn initialize_screen_texture(texture: u32, levels: i32, depth: bool) {
    if !explicit_renderer() {
        const DEPTH_COMPONENT: u32 = 0x1902;
        const RGBA: u32 = 0x1908;
        const FLOAT: u32 = 0x1406;
        let format = if depth { DEPTH_COMPONENT } else { RGBA };
        gl(|gl| {
            for level in 0..levels {
                // SAFETY: the caller just allocated this full chain. Null
                // asks the driver to zero the image, with no CPU transfer.
                unsafe { gl.ClearTexImage(texture, level, format, FLOAT, std::ptr::null()) };
            }
        });
    }
}

#[inline]
pub(crate) fn texture_storage2_d_multisample(
    texture: u32,
    samples: i32,
    internalformat: u32,
    width: i32,
    height: i32,
    fixedsamplelocations: u8,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_storage2_d_multisample(
                texture,
                samples,
                internalformat,
                width,
                height,
                fixedsamplelocations,
            )
        } else {
            gl(|gl| {
                gl.TextureStorage2DMultisample(
                    texture,
                    samples,
                    internalformat,
                    width,
                    height,
                    fixedsamplelocations,
                )
            })
        }
    }
}
#[inline]
pub(crate) fn texture_storage3_d(
    texture: u32,
    levels: i32,
    internalformat: u32,
    width: i32,
    height: i32,
    depth: i32,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_storage3_d(texture, levels, internalformat, width, height, depth)
        } else {
            gl(|gl| gl.TextureStorage3D(texture, levels, internalformat, width, height, depth))
        }
    }
}
#[inline]
pub(crate) unsafe fn texture_sub_image2_d(
    texture: u32,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    width: i32,
    height: i32,
    format: u32,
    type_value: u32,
    pixels: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_sub_image2_d(
                texture, level, xoffset, yoffset, width, height, format, type_value, pixels,
            )
        } else {
            gl(|gl| {
                gl.TextureSubImage2D(
                    texture,
                    level,
                    xoffset,
                    yoffset,
                    width,
                    height,
                    format,
                    type_value,
                    pixels.cast(),
                )
            })
        }
    }
}
#[inline]
pub(crate) unsafe fn texture_sub_image3_d(
    texture: u32,
    level: i32,
    xoffset: i32,
    yoffset: i32,
    zoffset: i32,
    width: i32,
    height: i32,
    depth: i32,
    format: u32,
    type_value: u32,
    pixels: Ptr,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_sub_image3_d(
                texture, level, xoffset, yoffset, zoffset, width, height, depth, format,
                type_value, pixels,
            )
        } else {
            gl(|gl| {
                gl.TextureSubImage3D(
                    texture,
                    level,
                    xoffset,
                    yoffset,
                    zoffset,
                    width,
                    height,
                    depth,
                    format,
                    type_value,
                    pixels.cast(),
                )
            })
        }
    }
}
#[inline]
pub(crate) fn texture_view(
    texture: u32,
    target: u32,
    origtexture: u32,
    internalformat: u32,
    minlevel: u32,
    numlevels: u32,
    minlayer: u32,
    numlayers: u32,
) {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_texture_view(
                texture,
                target,
                origtexture,
                internalformat,
                minlevel,
                numlevels,
                minlayer,
                numlayers,
            )
        } else {
            gl(|gl| {
                gl.TextureView(
                    texture,
                    target,
                    origtexture,
                    internalformat,
                    minlevel,
                    numlevels,
                    minlayer,
                    numlayers,
                )
            })
        }
    }
}
#[track_caller]
#[inline]
pub(crate) fn unmap_named_buffer(buffer: u32) -> u8 {
    unsafe {
        if explicit_renderer() {
            vk_gl::vkgl_unmap_named_buffer(buffer)
        } else {
            transfer(buffer, "UnmapNamedBuffer", || {
                gl(|gl| gl.UnmapNamedBuffer(buffer))
            })
        }
    }
}
