//! Owned FSR textures. No frame-in-flight count is assumed when a resolution changes.
// SPDX-License-Identifier: Apache-2.0
use super::super::{
    upscale::{Inputs, Texture},
    vk_mem_alloc as memory,
};
use super::{
    Frame, Gpu,
    plan::{self, Resolution, Sequence, Slot},
};
use ash::vk::{self, Handle};
use std::rc::Rc;

type Result<T> = std::result::Result<T, String>;
fn range(level: u32, levels: u32) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(level)
        .level_count(levels)
        .layer_count(1)
}

struct Surface {
    gpu: Rc<Gpu>,
    resource: memory::Bound,
    handle: vk::Image,
    slot: Slot,
    views: Vec<vk::ImageView>,
    levels: u32,
}
impl Surface {
    fn new(
        gpu: Rc<Gpu>,
        slot: Slot,
        format: vk::Format,
        [width, height]: [u32; 2],
    ) -> Result<Self> {
        let levels = if slot == Slot::Pyramid {
            plan::MIPS.len() as u32
        } else {
            1
        };
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D {
                width,
                height,
                depth: 1,
            })
            .mip_levels(levels)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(
                vk::ImageUsageFlags::STORAGE
                    | vk::ImageUsageFlags::SAMPLED
                    | vk::ImageUsageFlags::TRANSFER_DST,
            );
        // The device and allocator are owned by the graphics thread until all
        // active and deferred surfaces have been released.
        let resource = unsafe { memory::image(gpu.pool, &info) }
            .map_err(|e| format!("allocating {slot:?}: {e}"))?;
        let handle = vk::Image::from_raw(resource.handle as u64);
        let mut surface = Self {
            gpu,
            resource,
            slot,
            handle,
            views: Vec::new(),
            levels,
        };
        let mut view = |start, count| {
            let create = vk::ImageViewCreateInfo::default()
                .image(handle)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(range(start, count));
            let v = unsafe { surface.gpu.device.create_image_view(&create, None) }
                .map_err(|e| format!("view for {slot:?}: {e}"))?;
            surface.views.push(v);
            Ok::<(), String>(())
        };
        view(0, levels)?;
        if levels > 1 {
            for level in 0..levels {
                view(level, 1)?;
            }
        }
        Ok(surface)
    }
    fn initialize(&self, cmd: vk::CommandBuffer, fresh: bool, reset: bool) {
        if !fresh
            && !reset
            && !matches!(
                self.slot,
                Slot::Pyramid | Slot::PreviousNearest | Slot::Counter
            )
        {
            return;
        }
        let range = range(0, self.levels);
        let dev = &self.gpu.device;
        // Images stay in GENERAL for the entire lifetime of the working set.
        if fresh {
            let transition = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::GENERAL)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .image(self.handle)
                .subresource_range(range);
            unsafe {
                dev.cmd_pipeline_barrier(
                    cmd,
                    vk::PipelineStageFlags::TOP_OF_PIPE,
                    vk::PipelineStageFlags::TRANSFER,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[],
                    &[transition],
                );
            }
        }
        let value = if self.slot == Slot::Exposure {
            [-1., 1., 0., 0.]
        } else {
            [0.; 4]
        };
        unsafe {
            dev.cmd_clear_color_image(
                cmd,
                self.handle,
                vk::ImageLayout::GENERAL,
                &vk::ClearColorValue { float32: value },
                &[range],
            )
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            for v in self.views.drain(..) {
                self.gpu.device.destroy_image_view(v, None)
            }
            memory::destroy_image(self.gpu.pool, self.resource.handle, self.resource.memory)
        }
    }
}

fn view(v: vk::ImageView, layout: vk::ImageLayout) -> vk::DescriptorImageInfo {
    vk::DescriptorImageInfo::default()
        .image_view(v)
        .image_layout(layout)
}

pub(super) struct Targets {
    pub resolution: Resolution,
    surfaces: Vec<Surface>,
    pub descriptors: [vk::DescriptorImageInfo; plan::COUNT],
    pub sequence: Sequence,
}
impl Targets {
    pub fn new(gpu: Rc<Gpu>, resolution: Resolution) -> Result<Self> {
        let mut descriptors = [vk::DescriptorImageInfo::default(); plan::COUNT];
        let mut surfaces = Vec::with_capacity(plan::SURFACES.len());
        for &(slot, format, size) in plan::SURFACES {
            let surface = Surface::new(gpu.clone(), slot, format, resolution.extent(size))?;
            descriptors[slot as usize] = view(surface.views[0], vk::ImageLayout::GENERAL);
            if slot == Slot::Pyramid {
                for (&mip, &handle) in plan::MIPS.iter().zip(&surface.views[1..]) {
                    descriptors[mip as usize] = view(handle, vk::ImageLayout::GENERAL);
                }
            }
            surfaces.push(surface);
        }
        let bytes: u64 = surfaces.iter().map(|s| s.resource.bytes).sum();
        eprintln!(
            "FSR 3.1.4 working set {:?} -> {:?}, {:.1} MiB",
            resolution.render,
            resolution.display,
            bytes as f64 / 1048576.
        );
        Ok(Self {
            resolution,
            surfaces,
            descriptors,
            sequence: Sequence::default(),
        })
    }
    pub fn begin(
        &mut self,
        cmd: vk::CommandBuffer,
        frame: &Frame,
        input: &Inputs,
        reactive: Option<&Texture>,
    ) {
        let fresh = self.sequence.next == 0;
        for s in &self.surfaces {
            s.initialize(cmd, fresh, frame.reset);
        }
        if frame.reset {
            self.sequence = Sequence::default()
        }
        for (slot, image) in [
            (Slot::Color, &input.color),
            (Slot::Depth, &input.depth),
            (Slot::Motion, &input.motion),
            (Slot::Output, &input.output),
        ] {
            self.descriptors[slot as usize] = view(image.view, image.layout);
        }
        self.descriptors[Slot::Reactive as usize] = reactive
            .map(|v| view(v.view, v.layout))
            .unwrap_or(self.descriptors[Slot::Zero as usize]);
    }
    pub fn commit(&mut self, f: &Frame) {
        for (a, b) in plan::PAIRS {
            self.descriptors.swap(a as usize, b as usize);
        }
        self.sequence.next = self.sequence.next.saturating_add(1);
        self.sequence.last_jitter = f.jitter;
    }
}
