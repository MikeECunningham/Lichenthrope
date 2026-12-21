// SPDX-License-Identifier: Apache-2.0
//! A movie holds one engine texture reference, never a cached GL/Vulkan name.
use super::*;
use crate::graphics::drivers::api::{RGBA, RGBA8, UNSIGNED_BYTE};
use std::{marker::PhantomData, rc::Rc};

pub(crate) struct VideoTexture {
    id: u32,
    extent: [i32; 2],
    _owner_thread: PhantomData<Rc<()>>,
}

impl VideoTexture {
    /// The render thread owns both the texture service and this stream.
    pub(crate) unsafe fn allocate([w, h]: [u32; 2]) -> Option<Self> {
        let width = i32::try_from(w).ok()?;
        let height = i32::try_from(h).ok()?;
        if width == 0 || height == 0 {
            return None;
        }
        // SAFETY: this is a single uncompressed, non-mipmapped image. The
        // native allocation returns a live, counted texture reference.
        let id = unsafe {
            let service = lifetime::instance();
            ffi::mutex_lock(service.add(TEXTURES_TEXTURE_MUTEX));
            let id = textures_make_texture_internal_2(
                service,
                width,
                height,
                RGBA8 as i32,
                RGBA as i32,
                false,
                crate::NULL,
            );
            ffi::mutex_unlock(service.add(TEXTURES_TEXTURE_MUTEX));
            id
        };
        (id < u32::MAX - 1).then(|| Self {
            id,
            extent: [width, height],
            _owner_thread: PhantomData,
        })
    }

    pub(crate) fn present(&mut self, pixels: Option<&[u8]>) -> bool {
        let [w, h] = self.extent;
        // SAFETY: the reference is pinned by this object and its slot cannot
        // be recycled until drop. Look up the current handle under the same
        // registry lock used for texture relocation.
        unsafe {
            let service = lifetime::instance();
            if let Some(bytes) = pixels {
                if w as usize * h as usize * 4 != bytes.len() {
                    return false;
                }
                ffi::mutex_lock(service.add(TEXTURES_TEXTURE_MUTEX));
                let record =
                    view::elements::<184>(service.add(TEXTURES_TEXTURES)).get(self.id.into());
                let handle = record.add(TEXTURE_GL_TEXTURE_ID).cast::<u32>().read();
                ffi::mutex_unlock(service.add(TEXTURES_TEXTURE_MUTEX));
                if handle == 0 || handle >= u32::MAX - 1 {
                    return false;
                }
                resources::texture_sub_image2_d(
                    handle,
                    0,
                    0,
                    0,
                    w,
                    h,
                    RGBA,
                    UNSIGNED_BYTE,
                    bytes.as_ptr().cast_mut(),
                );
            }
            textures_bind_texture_3(service, (&raw mut self.id).cast(), 0);
        }
        true
    }
}

impl Drop for VideoTexture {
    fn drop(&mut self) {
        // SAFETY: release exactly the one count from allocation, on the owner.
        unsafe { textures_decrement_ref_count(lifetime::instance(), self.id) }
    }
}
