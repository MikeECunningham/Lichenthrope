//! Recorded on the renderer thread. Each instance owns the Vulkan resources
//! it created. A resize moves the old views to the backend's retirement queue
//! until outstanding command buffers have cleared their fences.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

mod memory;
use super::super::vk_backend::*;
use super::super::vk_mem_alloc::{destroy_buffer, destroy_image};
use super::{
    Channels, Frame,
    sdk::{Sdk, api as nrd},
};
use crate::{NULL, Ptr};
use ash::{
    Device,
    vk::{self, Handle},
};
use std::{
    cell::RefCell,
    ffi::CStr,
    ptr, slice,
    sync::atomic::{AtomicU64, Ordering},
};

const PASSES: usize = 256;
const FRAMES: usize = 4;
static LIVE: AtomicU64 = AtomicU64::new(0);

use crate::graphics::vulkan::vk_mem_alloc;
type Result<T> = std::result::Result<T, &'static str>;
#[derive(Clone, Copy)]
struct Surface {
    format: vk::Format,
    bytes: u32,
    divisor: u32,
}
impl Surface {
    fn extent(self, [width, height]: [u32; 2]) -> vk::Extent3D {
        vk::Extent3D {
            width: width.div_ceil(self.divisor),
            height: height.div_ceil(self.divisor),
            depth: 1,
        }
    }
    fn bytes(self, size: [u32; 2]) -> u64 {
        let extent = self.extent(size);
        (u64::from(extent.width) * u64::from(extent.height)).saturating_mul(u64::from(self.bytes))
    }
}

fn surfaces(desc: &nrd::InstanceDesc) -> Result<Vec<Surface>> {
    use vk::Format as F;
    // Order is shared with the ray tracer, VkNrd::Image.
    let mut list: Vec<_> = [
        (F::R32_SFLOAT, 4),
        (F::A2B10G10R10_UNORM_PACK32, 4),
        (F::R16G16B16A16_SFLOAT, 8),
        (F::R16_SFLOAT, 2),
        (F::R16_SFLOAT, 2),
        (F::R8G8B8A8_UNORM, 4),
        (F::R16_SFLOAT, 2),
        (F::R8_UNORM, 1),
        (F::R8G8B8A8_UNORM, 4),
        (F::R8_UNORM, 1),
    ]
    .map(|(format, bytes)| Surface {
        format,
        bytes,
        divisor: 1,
    })
    .into();
    for (base, count) in [
        (desc.permanentPool, desc.permanentPoolSize),
        (desc.transientPool, desc.transientPoolSize),
    ] {
        for i in 0..count {
            let d = unsafe { *base.add(i as usize) };
            let (format, bytes) = match d.format {
                nrd::Format::R8_UNORM => (F::R8_UNORM, 1),
                nrd::Format::R8_SNORM => (F::R8_SNORM, 1),
                nrd::Format::R8_UINT => (F::R8_UINT, 1),
                nrd::Format::R8_SINT => (F::R8_SINT, 1),
                nrd::Format::RG8_UNORM => (F::R8G8_UNORM, 2),
                nrd::Format::RG8_SNORM => (F::R8G8_SNORM, 2),
                nrd::Format::RG8_UINT => (F::R8G8_UINT, 2),
                nrd::Format::RG8_SINT => (F::R8G8_SINT, 2),
                nrd::Format::RGBA8_UNORM => (F::R8G8B8A8_UNORM, 4),
                nrd::Format::RGBA8_SNORM => (F::R8G8B8A8_SNORM, 4),
                nrd::Format::RGBA8_UINT => (F::R8G8B8A8_UINT, 4),
                nrd::Format::RGBA8_SINT => (F::R8G8B8A8_SINT, 4),
                nrd::Format::RGBA8_SRGB => (F::R8G8B8A8_SRGB, 4),
                nrd::Format::R16_UNORM => (F::R16_UNORM, 2),
                nrd::Format::R16_SNORM => (F::R16_SNORM, 2),
                nrd::Format::R16_UINT => (F::R16_UINT, 2),
                nrd::Format::R16_SINT => (F::R16_SINT, 2),
                nrd::Format::R16_SFLOAT => (F::R16_SFLOAT, 2),
                nrd::Format::RG16_UNORM => (F::R16G16_UNORM, 4),
                nrd::Format::RG16_SNORM => (F::R16G16_SNORM, 4),
                nrd::Format::RG16_UINT => (F::R16G16_UINT, 4),
                nrd::Format::RG16_SINT => (F::R16G16_SINT, 4),
                nrd::Format::RG16_SFLOAT => (F::R16G16_SFLOAT, 4),
                nrd::Format::RGBA16_UNORM => (F::R16G16B16A16_UNORM, 8),
                nrd::Format::RGBA16_SNORM => (F::R16G16B16A16_SNORM, 8),
                nrd::Format::RGBA16_UINT => (F::R16G16B16A16_UINT, 8),
                nrd::Format::RGBA16_SINT => (F::R16G16B16A16_SINT, 8),
                nrd::Format::RGBA16_SFLOAT => (F::R16G16B16A16_SFLOAT, 8),
                nrd::Format::R32_UINT => (F::R32_UINT, 4),
                nrd::Format::R32_SINT => (F::R32_SINT, 4),
                nrd::Format::R32_SFLOAT => (F::R32_SFLOAT, 4),
                nrd::Format::RG32_UINT => (F::R32G32_UINT, 8),
                nrd::Format::RG32_SINT => (F::R32G32_SINT, 8),
                nrd::Format::RG32_SFLOAT => (F::R32G32_SFLOAT, 8),
                nrd::Format::RGB32_UINT => (F::R32G32B32_UINT, 12),
                nrd::Format::RGB32_SINT => (F::R32G32B32_SINT, 12),
                nrd::Format::RGB32_SFLOAT => (F::R32G32B32_SFLOAT, 12),
                nrd::Format::RGBA32_UINT => (F::R32G32B32A32_UINT, 16),
                nrd::Format::RGBA32_SINT => (F::R32G32B32A32_SINT, 16),
                nrd::Format::RGBA32_SFLOAT => (F::R32G32B32A32_SFLOAT, 16),
                nrd::Format::R10_G10_B10_A2_UNORM => (F::A2B10G10R10_UNORM_PACK32, 4),
                nrd::Format::R10_G10_B10_A2_UINT => (F::A2B10G10R10_UINT_PACK32, 4),
                nrd::Format::R11_G11_B10_UFLOAT => (F::B10G11R11_UFLOAT_PACK32, 4),
                nrd::Format::R9_G9_B9_E5_UFLOAT => (F::E5B9G9R9_UFLOAT_PACK32, 4),
                _ => return Err("unsupported pool texture format"),
            };
            list.push(Surface {
                format,
                bytes,
                divisor: u32::from(d.downsampleFactor).max(1),
            });
        }
    }
    Ok(list)
}

const CHANNELS: usize = 10;
fn resolve(
    frame: &Frame,
    images: &[Image],
    permanent: usize,
    id: u32,
    r: nrd::ResourceDesc,
) -> Option<vk::ImageView> {
    use nrd::ResourceType as R;
    let slot = match r.type_ {
        R::IN_VIEWZ => 0,
        R::IN_NORMAL_ROUGHNESS => 1,
        R::IN_MV => 2,
        R::IN_PENUMBRA => {
            if id == 1 {
                3
            } else {
                4
            }
        }
        R::IN_TRANSLUCENCY => 5,
        R::IN_DIFF_HITDIST => 6,
        R::OUT_SHADOW_TRANSLUCENCY => {
            if id == 1 {
                7
            } else {
                8
            }
        }
        R::OUT_DIFF_HITDIST => 9,
        R::IN_DIFF_SH0 => return Some(frame.sh[0]),
        R::IN_DIFF_SH1 => return Some(frame.sh[1]),
        R::OUT_DIFF_SH0 => return Some(frame.sh[2]),
        R::OUT_DIFF_SH1 => return Some(frame.sh[3]),
        R::PERMANENT_POOL if (r.indexInPool as usize) < permanent => {
            CHANNELS + r.indexInPool as usize
        }
        R::TRANSIENT_POOL => CHANNELS + permanent + r.indexInPool as usize,
        _ => return None,
    };
    images.get(slot).map(|v| v.view)
}

fn color() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1)
}
struct Image {
    image: vk::Image,
    view: vk::ImageView,
    allocation: Ptr,
    size: u64,
}
impl Image {
    unsafe fn allocate(dev: &Device, format: Surface, size: [u32; 2]) -> Result<Self> {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format.format)
            .extent(format.extent(size))
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::STORAGE | vk::ImageUsageFlags::SAMPLED);
        let mut image = Self {
            image: vk::Image::null(),
            view: vk::ImageView::null(),
            allocation: NULL,
            size: 0,
        };
        unsafe {
            if memory::image(
                &info,
                &mut image.image,
                &mut image.allocation,
                &mut image.size,
            ) != vk::Result::SUCCESS
            {
                image.image = vk::Image::null();
                return Err("image allocation failed");
            }
            LIVE.fetch_add(image.size, Ordering::Relaxed);
            let view = vk::ImageViewCreateInfo::default()
                .image(image.image)
                .format(format.format)
                .view_type(vk::ImageViewType::TYPE_2D)
                .subresource_range(color());
            image.view = dev
                .create_image_view(&view, None)
                .map_err(|_| "image view failed")?;
        }
        Ok(image)
    }
}
impl Drop for Image {
    fn drop(&mut self) {
        if self.image.is_null() {
            return;
        }
        unsafe {
            if !self.view.is_null() {
                vk_mem_alloc::device(vk_backend_allocator()).destroy_image_view(self.view, None);
            }
            destroy_image(
                vk_backend_allocator(),
                self.image.as_raw() as Ptr,
                self.allocation,
            );
        }
        LIVE.fetch_sub(self.size, Ordering::Relaxed);
    }
}
#[derive(Default)]
struct Pipeline {
    resources: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    bindings: Vec<(u32, vk::DescriptorType)>,
}
struct State {
    dev: Device,
    push: ash::khr::push_descriptor::Device,
    sdk: Sdk,
    samplers: Vec<vk::Sampler>,
    shared: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    constants: vk::Buffer,
    memory: Ptr,
    data: Ptr,
    stride: usize,
    set: vk::DescriptorSet,
    pipelines: Vec<Pipeline>,
    formats: Vec<Surface>,
    images: Vec<Image>,
    size: [u32; 2],
    frame: u32,
    initialized: u32,
    previous: u32,
}
impl Drop for State {
    fn drop(&mut self) {
        unsafe {
            self.images.clear();
            let dev = &self.dev;
            for p in &self.pipelines {
                dev.destroy_pipeline(p.pipeline, None);
                dev.destroy_pipeline_layout(p.layout, None);
                dev.destroy_descriptor_set_layout(p.resources, None);
            }
            dev.destroy_descriptor_pool(self.pool, None);
            dev.destroy_descriptor_set_layout(self.shared, None);
            for &s in &self.samplers {
                dev.destroy_sampler(s, None);
            }
            if !self.constants.is_null() {
                destroy_buffer(
                    vk_backend_allocator(),
                    self.constants.as_raw() as Ptr,
                    self.memory,
                );
            }
        }
    }
}
fn binding(index: u32, kind: vk::DescriptorType) -> vk::DescriptorSetLayoutBinding<'static> {
    vk::DescriptorSetLayoutBinding::default()
        .binding(index)
        .descriptor_type(kind)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::COMPUTE)
}

impl State {
    unsafe fn start() -> Result<Self> {
        unsafe {
            if !ready() {
                return Err("device unavailable");
            }
            let limits = with_device(|_, p, _| p.limits);
            if limits.max_push_constants_size < 224 {
                return Err("insufficient push constants");
            }
            let push = push_descriptors();
            let dev = vk_mem_alloc::device(vk_backend_allocator()).clone();
            let sdk = Sdk::load()?;
            let formats = surfaces(&sdk.desc)?;
            let align = limits.min_uniform_buffer_offset_alignment.max(1) as usize;
            let stride =
                (sdk.desc.constantBufferMaxDataSize.max(16) as usize).div_ceil(align) * align;
            if stride > u32::MAX as usize / (PASSES * FRAMES) {
                return Err("invalid constants size");
            }
            let mut state = State {
                dev,
                push,
                sdk,
                samplers: vec![],
                shared: vk::DescriptorSetLayout::null(),
                pool: vk::DescriptorPool::null(),
                constants: vk::Buffer::null(),
                memory: NULL,
                data: NULL,
                stride,
                set: vk::DescriptorSet::null(),
                pipelines: vec![],
                formats,
                images: vec![],
                size: [0; 2],
                frame: 0,
                initialized: 0,
                previous: 0,
            };
            state.create_shared()?;
            state.create_pipelines(vk_backend_max_push_descriptors())?;
            eprintln!(
                "NRD ready with {} Vulkan pipelines for SIGMA and REBLUR",
                state.pipelines.len()
            );
            Ok(state)
        }
    }
    unsafe fn create_shared(&mut self) -> Result<()> {
        unsafe {
            let d = self.sdk.desc;
            let offsets = self.sdk.offsets;
            let dev = &self.dev;
            for i in 0..d.samplersNum {
                let filter = if *d.samplers.add(i as usize) == nrd::Sampler::LINEAR_CLAMP {
                    vk::Filter::LINEAR
                } else {
                    vk::Filter::NEAREST
                };
                let clamp = vk::SamplerAddressMode::CLAMP_TO_EDGE;
                let info = vk::SamplerCreateInfo::default()
                    .mag_filter(filter)
                    .min_filter(filter)
                    .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                    .address_mode_u(clamp)
                    .address_mode_v(clamp)
                    .address_mode_w(clamp);
                self.samplers.push(
                    dev.create_sampler(&info, None)
                        .map_err(|_| "sampler creation failed")?,
                );
            }
            let mut shared: Vec<_> = self
                .samplers
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    binding(
                        offsets.samplerOffset + d.samplersBaseRegisterIndex + i as u32,
                        vk::DescriptorType::SAMPLER,
                    )
                    .immutable_samplers(slice::from_ref(s))
                })
                .collect();
            let cb = offsets.constantBufferOffset + d.constantBufferRegisterIndex;
            let dynamic = vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC;
            shared.push(binding(cb, dynamic));
            self.shared = dev
                .create_descriptor_set_layout(
                    &vk::DescriptorSetLayoutCreateInfo::default().bindings(&shared),
                    None,
                )
                .map_err(|_| "shared layout creation failed")?;
            let sizes = [
                vk::DescriptorPoolSize {
                    ty: dynamic,
                    descriptor_count: 1,
                },
                vk::DescriptorPoolSize {
                    ty: vk::DescriptorType::SAMPLER,
                    descriptor_count: d.samplersNum,
                },
            ];
            self.pool = dev
                .create_descriptor_pool(
                    &vk::DescriptorPoolCreateInfo::default()
                        .max_sets(1)
                        .pool_sizes(&sizes[..if d.samplersNum == 0 { 1 } else { 2 }]),
                    None,
                )
                .map_err(|_| "descriptor pool creation failed")?;
            let info = vk::BufferCreateInfo::default()
                .size((self.stride * PASSES * FRAMES) as u64)
                .usage(vk::BufferUsageFlags::UNIFORM_BUFFER);
            if memory::constants(&info, &mut self.constants, &mut self.memory, &mut self.data)
                != vk::Result::SUCCESS
                || self.data.is_null()
            {
                return Err("mapped constants allocation failed");
            }
            self.set = dev
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(self.pool)
                        .set_layouts(slice::from_ref(&self.shared)),
                )
                .map_err(|_| "shared descriptor set allocation failed")?[0];
            let info = [vk::DescriptorBufferInfo::default()
                .buffer(self.constants)
                .range(d.constantBufferMaxDataSize.max(16) as u64)];
            let write = vk::WriteDescriptorSet::default()
                .dst_set(self.set)
                .dst_binding(cb)
                .descriptor_type(dynamic)
                .buffer_info(&info);
            dev.update_descriptor_sets(&[write], &[]);
            Ok(())
        }
    }
    unsafe fn create_pipelines(&mut self, max_push: u32) -> Result<()> {
        unsafe {
            let d = self.sdk.desc;
            let dev = &self.dev;
            let off = self.sdk.offsets;
            let entry = CStr::from_ptr(d.shaderEntryPoint);
            for index in 0..d.pipelinesNum {
                // Register partial pipelines immediately so an error in a
                // later stage releases the layouts already made.
                let pd = *d.pipelines.add(index as usize);
                self.pipelines.push(Pipeline::default());
                let p = self.pipelines.last_mut().unwrap();
                let mut registers = [
                    off.textureOffset + d.resourcesBaseRegisterIndex,
                    off.storageTextureAndBufferOffset + d.resourcesBaseRegisterIndex,
                ];
                for i in 0..pd.resourceRangesNum {
                    let range = *pd.resourceRanges.add(i as usize);
                    let storage = range.descriptorType == nrd::DescriptorType::STORAGE_TEXTURE;
                    let kind = if storage {
                        vk::DescriptorType::STORAGE_IMAGE
                    } else {
                        vk::DescriptorType::SAMPLED_IMAGE
                    };
                    let next = &mut registers[usize::from(storage)];
                    for _ in 0..range.descriptorsNum {
                        if p.bindings.len() >= max_push as usize {
                            return Err("insufficient push descriptor capacity");
                        }
                        p.bindings.push((*next, kind));
                        *next += 1;
                    }
                }
                let entries: Vec<_> = p
                    .bindings
                    .iter()
                    .map(|&(index, kind)| binding(index, kind))
                    .collect();
                let li = vk::DescriptorSetLayoutCreateInfo::default()
                    .bindings(&entries)
                    .flags(vk::DescriptorSetLayoutCreateFlags::PUSH_DESCRIPTOR_KHR);
                p.resources = dev
                    .create_descriptor_set_layout(&li, None)
                    .map_err(|_| "resource layout creation failed")?;
                let mut sets = [self.shared; 2];
                sets[d.resourcesSpaceIndex as usize] = p.resources;
                p.layout = dev
                    .create_pipeline_layout(
                        &vk::PipelineLayoutCreateInfo::default().set_layouts(&sets),
                        None,
                    )
                    .map_err(|_| "pipeline layout creation failed")?;
                let spirv = pd.computeShaderSPIRV;
                if spirv.bytecode.is_null() || spirv.size == 0 || !spirv.size.is_multiple_of(4) {
                    return Err("missing NRD SPIR-V");
                }
                let bytes = slice::from_raw_parts(spirv.bytecode.cast::<u8>(), spirv.size as usize);
                let code = ash::util::read_spv(&mut std::io::Cursor::new(bytes))
                    .map_err(|_| "invalid SPIR-V")?;
                let module = dev
                    .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)
                    .map_err(|_| "shader module creation failed")?;
                let stage = vk::PipelineShaderStageCreateInfo::default()
                    .module(module)
                    .name(entry)
                    .stage(vk::ShaderStageFlags::COMPUTE);
                let pi = vk::ComputePipelineCreateInfo::default()
                    .stage(stage)
                    .layout(p.layout);
                let result = dev.create_compute_pipelines(vk::PipelineCache::null(), &[pi], None);
                dev.destroy_shader_module(module, None);
                match result {
                    Ok(list) => p.pipeline = list[0],
                    Err((partial, _)) => {
                        for pipe in partial {
                            dev.destroy_pipeline(pipe, None);
                        }
                        return Err("compute pipeline creation failed");
                    }
                }
            }
            Ok(())
        }
    }
    fn release(&mut self) {
        self.size = [0; 2];
        self.initialized = 0;
        self.previous = 0;
        if !self.images.is_empty() {
            unsafe {
                memory::retire(std::mem::take(&mut self.images));
            }
        }
    }
    unsafe fn prepare(&mut self, cmd: vk::CommandBuffer, size: [u32; 2]) -> Result<()> {
        if size.contains(&0) || size.iter().any(|&side| side > u16::MAX as u32) {
            return Err("invalid render size");
        }
        if size == self.size {
            return Ok(());
        }
        self.release();
        // Failed allocations in this new set are never submitted and can be
        // dropped immediately, without perturbing the frames already in flight.
        let images: Vec<_> = self
            .formats
            .iter()
            .map(|&format| unsafe { Image::allocate(&self.dev, format, size) })
            .collect::<Result<_>>()?;
        let barriers: Vec<_> = images
            .iter()
            .map(|image| {
                vk::ImageMemoryBarrier2::default()
                    .image(image.image)
                    .subresource_range(color())
                    .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                    .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                    .old_layout(vk::ImageLayout::UNDEFINED)
                    .new_layout(vk::ImageLayout::GENERAL)
                    .dst_stage_mask(vk::PipelineStageFlags2::COMPUTE_SHADER)
                    .dst_access_mask(vk::AccessFlags2::SHADER_READ | vk::AccessFlags2::SHADER_WRITE)
            })
            .collect();
        unsafe {
            self.dev.cmd_pipeline_barrier2(
                cmd,
                &vk::DependencyInfo::default().image_memory_barriers(&barriers),
            );
        }
        self.images = images;
        self.size = size;
        Ok(())
    }

    unsafe fn denoise(&mut self, cmd: vk::CommandBuffer, f: &Frame, ring: i32) -> Option<u32> {
        if ring < 0 || [f.width, f.height] != self.size {
            return None;
        }
        let desc = self.sdk.desc;
        let dispatches = self
            .sdk
            .dispatches(f, self.frame, self.initialized, self.previous)?;
        self.frame = self.frame.wrapping_add(1);
        self.previous = 0;
        if dispatches.len() > PASSES {
            return None;
        }
        let part = (ring as usize % FRAMES) * PASSES * self.stride;
        // Validate every dependency before recording even one pass. An
        // incomplete chain cannot supply valid input to a subsequent shader.
        let mut images = Vec::new();
        for (i, dd) in dispatches.iter().enumerate() {
            let pipeline = self.pipelines.get(dd.pipelineIndex as usize)?;
            if dd.resourcesNum as usize != pipeline.bindings.len()
                || dd.constantBufferDataSize > desc.constantBufferMaxDataSize
            {
                return None;
            }
            if dd.constantBufferDataSize != 0 {
                if dd.constantBufferData.is_null() {
                    return None;
                }
                unsafe {
                    ptr::copy_nonoverlapping(
                        dd.constantBufferData,
                        self.data.add(part + i * self.stride),
                        dd.constantBufferDataSize as usize,
                    );
                }
            }
            for (j, &(_, kind)) in pipeline.bindings.iter().enumerate() {
                let r = unsafe { *dd.resources.add(j) };
                if (r.descriptorType == nrd::DescriptorType::STORAGE_TEXTURE)
                    != (kind == vk::DescriptorType::STORAGE_IMAGE)
                {
                    return None;
                }
                let view = resolve(
                    f,
                    &self.images,
                    desc.permanentPoolSize as usize,
                    dd.identifier,
                    r,
                )?;
                if view.is_null() {
                    return None;
                }
                images.push(
                    vk::DescriptorImageInfo::default()
                        .image_view(view)
                        .image_layout(vk::ImageLayout::GENERAL),
                );
            }
        }
        unsafe {
            let dev = &self.dev;
            let point = vk::PipelineBindPoint::COMPUTE;
            let mut writes = Vec::new();
            let mut pos = 0;
            let compute = vk::PipelineStageFlags2::COMPUTE_SHADER;
            let mem = [vk::MemoryBarrier2::default()
                .src_stage_mask(compute)
                .src_access_mask(vk::AccessFlags2::SHADER_WRITE)
                .dst_stage_mask(compute)
                .dst_access_mask(vk::AccessFlags2::SHADER_READ | vk::AccessFlags2::SHADER_WRITE)];
            let dep = vk::DependencyInfo::default().memory_barriers(&mem);
            vk_backend_begin_label(c"NRD".as_ptr().cast_mut().cast());
            dev.cmd_pipeline_barrier2(cmd, &dep);
            for (i, dd) in dispatches.iter().enumerate() {
                let p = &self.pipelines[dd.pipelineIndex as usize];
                writes.clear();
                for &(binding, kind) in &p.bindings {
                    writes.push(
                        vk::WriteDescriptorSet::default()
                            .dst_binding(binding)
                            .descriptor_type(kind)
                            .image_info(slice::from_ref(&images[pos])),
                    );
                    pos += 1;
                }
                dev.cmd_bind_pipeline(cmd, point, p.pipeline);
                dev.cmd_bind_descriptor_sets(
                    cmd,
                    point,
                    p.layout,
                    desc.constantBufferAndSamplersSpaceIndex,
                    &[self.set],
                    &[(part + i * self.stride) as u32],
                );
                if !writes.is_empty() {
                    self.push.cmd_push_descriptor_set(
                        cmd,
                        point,
                        p.layout,
                        desc.resourcesSpaceIndex,
                        &writes,
                    );
                }
                dev.cmd_dispatch(cmd, dd.gridWidth.into(), dd.gridHeight.into(), 1);
                dev.cmd_pipeline_barrier2(cmd, &dep);
            }
            vk_backend_end_label();
        }
        self.initialized |= f.signals();
        self.previous = f.signals();
        Some(dispatches.len() as u32)
    }
}

enum Renderer {
    Idle,
    Unavailable,
    Ready(Box<State>),
}
thread_local! {static RENDERER:RefCell<Renderer>=const{RefCell::new(Renderer::Idle)};}
fn with<T: Default>(init: bool, callback: impl FnOnce(&mut State) -> T) -> T {
    RENDERER.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return T::default();
        };
        if init && matches!(*state, Renderer::Idle) {
            *state = match unsafe { State::start() } {
                Ok(state) => {
                    memory::register_shutdown();
                    Renderer::Ready(Box::new(state))
                }
                Err(reason) => {
                    eprintln!("NRD unavailable ({reason}), using built-in filter");
                    Renderer::Unavailable
                }
            };
        }
        if let Renderer::Ready(state) = &mut *state {
            callback(state)
        } else {
            T::default()
        }
    })
}
unsafe extern "C" fn shutdown() {
    RENDERER.with(|cell| {
        *cell.borrow_mut() = Renderer::Unavailable;
    });
}

pub(crate) fn vk_nrd_available() -> bool {
    with(true, |_| true)
}

pub(in crate::graphics::vulkan) fn prepare(
    cmd: vk::CommandBuffer,
    size: [u32; 2],
) -> Option<Channels> {
    with(true, |s| {
        unsafe { s.prepare(cmd, size) }.ok()?;
        let views = s.images.get(..CHANNELS)?;
        Some(Channels {
            inputs: std::array::from_fn(|i| views[i].view),
            outputs: std::array::from_fn(|i| views[7 + i].view),
        })
    })
}
pub(crate) fn vk_nrd_release_images() {
    with(false, State::release);
}
pub(crate) fn vk_nrd_live_image_bytes() -> u64 {
    LIVE.load(Ordering::Relaxed)
}
pub(crate) fn vk_nrd_estimated_image_bytes(w: u32, h: u32) -> u64 {
    with(false, |s| {
        s.formats
            .iter()
            .map(|f| f.bytes([w, h]))
            .fold(0, u64::saturating_add)
    })
}

pub(crate) fn frame_index() -> u32 {
    with(false, |s| s.frame)
}
pub(in crate::graphics::vulkan) fn denoise(cmd: vk::CommandBuffer, f: &Frame, ring: i32) -> u32 {
    with(false, |s| unsafe {
        s.denoise(cmd, f, ring).unwrap_or_default()
    })
}
