// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Bindings live on the recording thread's stack for the duration of the
//! push. Image loans restore the previous texture state on *all* exits.
use super::{device::Commands, scene::DrawScene, vk, vk_gl};
use std::slice;
use vk::{DescriptorType as Kind, ImageLayout as Layout, PipelineBindPoint as Point};
pub(super) type Image = vk_gl::ImageInfo;

pub(super) struct Images<const N: usize> {
    names: [u32; N],
    pub info: [Image; N],
    count: usize,
}
impl<const N: usize> Images<N> {
    pub fn begin(names: [u32; N], layout: Layout, count: usize) -> Option<Self> {
        let mut images = Self {
            names,
            info: [Image::default(); N],
            count: 0,
        };
        for &id in names.get(..count)? {
            if id == 0 {
                return None;
            }
            images.info[images.count] = vk_gl::external(id, layout, false)?;
            images.count += 1;
        }
        Some(images)
    }
    pub fn views(&self) -> [vk::ImageView; N] {
        self.info.map(|i| i.view)
    }
}
impl<const N: usize> Drop for Images<N> {
    fn drop(&mut self) {
        for &id in &self.names[..self.count] {
            vk_gl::vkgl_end_external(id, false)
        }
    }
}

pub(super) enum Binding {
    Image(vk::DescriptorImageInfo, Kind),
    Buffer(vk::DescriptorBufferInfo),
}
impl Binding {
    pub fn sampled(image: &Image, sampler: vk::Sampler) -> Self {
        Self::Image(
            vk::DescriptorImageInfo {
                sampler,
                image_view: image.view,
                image_layout: image.layout,
            },
            Kind::COMBINED_IMAGE_SAMPLER,
        )
    }
    pub fn storage(view: vk::ImageView) -> Self {
        Self::Image(
            vk::DescriptorImageInfo {
                sampler: vk::Sampler::null(),
                image_view: view,
                image_layout: Layout::GENERAL,
            },
            Kind::STORAGE_IMAGE,
        )
    }
    pub fn buffer(buffer: vk::Buffer) -> Self {
        Self::Buffer(vk::DescriptorBufferInfo {
            buffer,
            offset: 0,
            range: vk::WHOLE_SIZE,
        })
    }
}

impl Commands<'_> {
    pub fn bindings(
        &self,
        layout: vk::PipelineLayout,
        scene: Option<&DrawScene>,
        bindings: &[Binding],
    ) {
        let mut writes = [vk::WriteDescriptorSet::default(); 11];
        let mut offset = 0;
        let mut top = vk::WriteDescriptorSetAccelerationStructureKHR::default();
        if let Some(s) = scene {
            top = top.acceleration_structures(slice::from_ref(&s.tlas));
            writes[0] = vk::WriteDescriptorSet::default()
                .descriptor_count(1)
                .descriptor_type(Kind::ACCELERATION_STRUCTURE_KHR)
                .push_next(&mut top);
            offset = 1;
        }
        for (index, resource) in bindings.iter().enumerate() {
            let i = index + offset;
            let write = vk::WriteDescriptorSet::default().dst_binding(i as u32);
            writes[i] = match resource {
                Binding::Image(image, kind) => write
                    .descriptor_type(*kind)
                    .image_info(slice::from_ref(image)),
                Binding::Buffer(buffer) => write
                    .descriptor_type(Kind::STORAGE_BUFFER)
                    .buffer_info(slice::from_ref(buffer)),
            };
        }
        unsafe {
            self.push.cmd_push_descriptor_set(
                self.cmd,
                Point::COMPUTE,
                layout,
                0,
                &writes[..bindings.len() + offset],
            );
            if let Some(s) = scene {
                self.device.cmd_bind_descriptor_sets(
                    self.cmd,
                    Point::COMPUTE,
                    layout,
                    1,
                    &[s.textures],
                    &[],
                );
            }
        }
    }

    pub fn filter<T: bytemuck::NoUninit, const N: usize>(
        &self,
        layout: vk::PipelineLayout,
        pipeline: vk::Pipeline,
        images: [vk::ImageView; N],
        params: &T,
        groups: [u32; 2],
    ) {
        self.bind(pipeline);
        self.bindings(layout, None, &images.map(Binding::storage));
        self.dispatch(layout, params, groups);
    }
}
