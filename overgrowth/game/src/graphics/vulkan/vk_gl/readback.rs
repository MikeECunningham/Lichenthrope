//! Synchronous CPU access to a GL texture view. The renderer thread owns the
//! command stream. A staging allocation cannot be reused while the GPU writes
//! it, and noncoherent memory isn't visible until the allocation is invalidated.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use super::*;
use ash::vk::{self, Handle};

#[derive(Clone, Copy)]
struct Image {
    volume: bool,
    aspect: u32,
    dimensions: [u32; 3],
    levels: u32,
    layers: u32,
    samples: u32,
    base_level: u32,
    base_layer: u32,
    view_levels: u32,
    view_layers: u32,
}

impl Image {
    fn load(t: &images::Texture, s: &images::Storage) -> Self {
        Self {
            volume: s.volume,
            aspect: s.aspect.as_raw(),
            dimensions: s.dimensions,
            levels: s.levels,
            layers: s.layers,
            samples: s.samples,
            base_level: t.level,
            base_layer: t.layer,
            view_levels: t.levels,
            view_layers: t.layers,
        }
    }

    fn region(self, level: i32, offset: [i32; 3], extent: [i32; 3]) -> Option<vk::BufferImageCopy> {
        let level = u32::try_from(level).ok()?;
        let mip = self.base_level.checked_add(level)?;
        if level >= self.view_levels || mip >= self.levels || self.samples > 1 {
            return None;
        }
        let mut bounds = self
            .dimensions
            .map(|value| value.checked_shr(mip).unwrap_or(0).max(1));
        if !self.volume {
            bounds[2] = self.view_layers;
        }
        for ((origin, size), limit) in offset.into_iter().zip(extent).zip(bounds) {
            if origin < 0 || size <= 0 || (origin as u32).checked_add(size as u32)? > limit {
                return None;
            }
        }
        let [x, y, z] = offset;
        let [width, height, depth] = extent.map(|size| size as u32);
        // The third GL coordinate addresses array layers, except on a volume.
        let (base_array_layer, layer_count, z, depth) = if self.volume {
            (0, 1, z, depth)
        } else {
            (self.base_layer.checked_add(z as u32)?, depth, 0, 1)
        };
        if base_array_layer.checked_add(layer_count)? > self.layers {
            return None;
        }
        Some(vk::BufferImageCopy {
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::from_raw(self.aspect),
                mip_level: mip,
                base_array_layer,
                layer_count,
            },
            image_offset: vk::Offset3D { x, y, z },
            image_extent: vk::Extent3D {
                width,
                height,
                depth,
            },
            ..Default::default()
        })
    }
}

pub(super) fn region(
    t: &images::Texture,
    s: &images::Storage,
    level: i32,
    offset: [i32; 3],
    extent: [i32; 3],
) -> Option<vk::BufferImageCopy> {
    let region = Image::load(t, s).region(level, offset, extent)?;
    if s.format.compressed() {
        // Current compressed formats all have 4x4 blocks. Only the outside
        // edge of a mip can contain a partial block.
        let bounds = s.dimensions_at(region.image_subresource.mip_level);
        for axis in 0..2 {
            if offset[axis] % 4 != 0
                || (extent[axis] % 4 != 0 && (offset[axis] + extent[axis]) as u32 != bounds[axis])
            {
                return None;
            }
        }
    }
    Some(region)
}

struct Staging(mem::Bound);
impl Drop for Staging {
    fn drop(&mut self) {
        unsafe {
            mem::destroy_buffer(
                backend::vk_backend_allocator(),
                self.0.handle,
                self.0.memory,
            )
        }
    }
}

pub(super) fn copy(
    t: &images::Texture,
    s: &images::Storage,
    level: i32,
    offset: [i32; 3],
    extent: [i32; 3],
    fill: impl FnOnce(Ptr, u64),
) {
    use vk::{AccessFlags2 as Access, ImageLayout as Layout, PipelineStageFlags2 as Stage};
    let Some(region) = region(t, s, level, offset, extent) else {
        warn("readback outside a single-sampled texture");
        return;
    };
    let size = s.format.size(extent.map(|v| v as u32));
    let info = vk::BufferCreateInfo::default()
        .size(size.max(16))
        .usage(vk::BufferUsageFlags::TRANSFER_DST);
    let Ok(bound) = (unsafe {
        mem::buffer(
            backend::vk_backend_allocator(),
            &info,
            mem::Access::Readback,
        )
    }) else {
        warn("no memory for readback");
        return;
    };
    let buffer = Staging(bound);
    let sub = region.image_subresource;
    let range = s.range(sub.mip_level, 1, sub.base_array_layer, sub.layer_count);
    vk_draw::end_pass();
    s.transition(range, Layout::TRANSFER_SRC_OPTIMAL);
    backend::record_draw(|dev, _, cmd, _| unsafe {
        dev.cmd_copy_image_to_buffer(
            cmd,
            s.image,
            Layout::TRANSFER_SRC_OPTIMAL,
            vk::Buffer::from_raw(buffer.0.handle as u64),
            &[region],
        );
        let barriers = [vk::MemoryBarrier2::default()
            .src_stage_mask(Stage::ALL_TRANSFER)
            .src_access_mask(Access::TRANSFER_WRITE)
            .dst_stage_mask(Stage::HOST)
            .dst_access_mask(Access::HOST_READ)];
        dev.cmd_pipeline_barrier2(
            cmd,
            &vk::DependencyInfo::default().memory_barriers(&barriers),
        );
    });
    s.transition(range, s.rest);
    let serial = backend::vk_backend_recording_serial();
    if unsafe { backend::vk_backend_wait_serial(serial, u64::MAX) } {
        fill(buffer.0.mapped, size);
    } else {
        warn("readback transfer failed");
        let pending = std::mem::ManuallyDrop::new(buffer);
        unsafe { backend::retire(backend::Release::Buffer(pending.0.handle, pending.0.memory)) };
    }
}

// Only run on request with the validation layers enabled, before loading any map.
// Compare GPU output with independent byte patterns, including the unused guard
// bytes past a short caller buffer. No map asset or frame timing is involved.
pub(in crate::graphics::vulkan) unsafe fn validate_device() {
    const TEXTURE_2D: u32 = 0x0de1;
    const TEXTURE_2D_ARRAY: u32 = 0x8c1a;
    const TEXTURE_3D: u32 = 0x806f;
    const RGBA8: u32 = 0x8058;
    const RGBA: u32 = 0x1908;
    const BYTE: u32 = 0x1401;
    const DXT5: u32 = 0x83f3;
    unsafe {
        // A view must stay readable after deleting the source texture.
        let mut names = [0u32; 2];
        vkgl_create_textures(TEXTURE_2D_ARRAY, 2, names.as_mut_ptr().cast());
        let [base, view] = names;
        vkgl_texture_storage3_d(base, 2, RGBA8, 8, 8, 2);
        let mut pattern = [0x87u8; 64];
        pattern[15] = 29;
        vkgl_texture_sub_image3_d(base, 1, 0, 0, 1, 4, 4, 1, RGBA, BYTE, pattern.as_mut_ptr());
        vkgl_texture_view(view, TEXTURE_2D, base, RGBA8, 1, 1, 1, 1);
        vkgl_delete_textures(1, names.as_mut_ptr().cast());
        let mut actual = [0u8; 64];
        vkgl_get_texture_image(view, 0, RGBA, BYTE, 64, actual.as_mut_ptr());
        assert_eq!(pattern, actual, "subresource outlives original name");
        assert_eq!(vkgl_is_texture(base), 0);
        vkgl_delete_textures(1, names.as_mut_ptr().add(1).cast());
        for target in [TEXTURE_2D_ARRAY, TEXTURE_3D] {
            let mut texture = 0u32;
            let names = (&raw mut texture).cast();
            vkgl_create_textures(target, 1, names);
            vkgl_texture_storage3_d(texture, 2, RGBA8, 16, 8, 6);
            let mut rgba = [0u8; 8 * 4 * 3 * 4];
            for (i, value) in rgba.iter_mut().enumerate() {
                *value = (i.wrapping_mul(23) ^ (i / 17)) as u8;
            }
            vkgl_texture_sub_image3_d(texture, 1, 0, 0, 0, 8, 4, 3, RGBA, BYTE, rgba.as_mut_ptr());
            let mut result = [0xffu8; 4 * 2 * 2 * 4];
            vkgl_get_texture_sub_image(
                texture,
                1,
                2,
                1,
                1,
                4,
                2,
                2,
                RGBA,
                BYTE,
                result.len() as i32,
                result.as_mut_ptr(),
            );
            for (row, &index) in [5, 6, 9, 10].iter().enumerate() {
                let from = (index * 8 + 2) * 4;
                assert_eq!(
                    &result[row * 16..row * 16 + 16],
                    &rgba[from..from + 16],
                    "GPU region mismatch for {target:#x}"
                );
            }
            vkgl_delete_textures(1, names);
        }
        let mut texture = 0u32;
        let names = (&raw mut texture).cast();
        vkgl_create_textures(TEXTURE_2D, 1, names);
        vkgl_texture_storage2_d(texture, 1, DXT5, 12, 8);
        let mut blocks = std::array::from_fn::<_, 96, _>(|i| (i * 13) as u8);
        vkgl_compressed_texture_sub_image2_d(
            texture,
            0,
            0,
            0,
            12,
            8,
            DXT5,
            blocks.len() as i32,
            blocks.as_mut_ptr(),
        );
        for length in [96, 47] {
            let mut bytes = [0x7au8; 104];
            vkgl_get_compressed_texture_image(texture, 0, length as i32, bytes.as_mut_ptr());
            assert_eq!(&bytes[..length], &blocks[..length]);
            assert!(bytes[length..].iter().all(|&v| v == 0x7a));
        }
        vkgl_delete_textures(1, names);
    }
    eprintln!("Validated array, volume and BC3 texture readback");
}

#[cfg(test)]
mod tests {
    use super::*;
    const ARRAY: Image = Image {
        volume: false,
        aspect: 1,
        dimensions: [128, 64, 1],
        levels: 7,
        layers: 12,
        samples: 1,
        base_level: 1,
        base_layer: 3,
        view_levels: 3,
        view_layers: 6,
    };
    #[test]
    fn layer_coordinates_are_relative_to_the_view() {
        let r = ARRAY.region(1, [4, 0, 1], [28, 16, 5]).unwrap();
        let sub = r.image_subresource;
        assert_eq!(
            (sub.mip_level, sub.base_array_layer, sub.layer_count),
            (2, 4, 5)
        );
        assert_eq!((r.image_offset.z, r.image_extent.depth), (0, 1));
        assert!(ARRAY.region(1, [4, 0, 2], [28, 16, 5]).is_none());
    }
    #[test]
    fn depth_of_a_volume_shrinks_with_mip() {
        let image = Image {
            volume: true,
            dimensions: [32, 32, 16],
            layers: 1,
            base_layer: 0,
            view_layers: 1,
            ..ARRAY
        };
        let r = image.region(1, [1, 2, 1], [7, 6, 3]).unwrap();
        assert_eq!((r.image_offset.z, r.image_extent.depth), (1, 3));
        assert_eq!(
            (
                r.image_subresource.base_array_layer,
                r.image_subresource.layer_count
            ),
            (0, 1)
        );
        assert!(image.region(1, [1, 2, 2], [7, 6, 3]).is_none());
    }
    #[test]
    fn invalid_regions_never_reach_the_command_stream() {
        for (level, origin, extent) in [
            (-1, [0; 3], [1; 3]),
            (0, [-1, 0, 0], [1; 3]),
            (3, [0; 3], [1; 3]),
            (0, [0; 3], [1, 1, 0]),
            (0, [0; 3], [1, -4, 1]),
            (1, [0; 3], [33, 1, 1]),
            (1, [0; 3], [1, 17, 1]),
        ] {
            assert!(ARRAY.region(level, origin, extent).is_none());
        }
        for img in [
            Image {
                samples: 4,
                ..ARRAY
            },
            Image {
                base_layer: u32::MAX,
                ..ARRAY
            },
            Image {
                base_level: u32::MAX,
                ..ARRAY
            },
        ] {
            assert!(img.region(1, [0; 3], [1; 3]).is_none());
        }
    }
}
