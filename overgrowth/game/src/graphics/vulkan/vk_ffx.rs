//! FidelityFX Super Resolution. Vulkan resources are local to the graphics
//! thread, and never enter simulation checkpoints or replay checksums.
//! GPU shader license and attribution in overgrowth/FIDELITYFX-LICENSE.txt.
// SPDX-License-Identifier: Apache-2.0

mod pipeline;
mod plan;
mod resources;
mod shader;
use super::{
    upscale::{Access, Frame, Inputs, Texture},
    vk_backend as backend, vk_mem_alloc as memory,
};
use crate::Ptr;
use ash::{
    Device,
    vk::{self, Handle},
};
use pipeline::Pipeline;
use resources::Targets;
use std::{cell::RefCell, rc::Rc};

struct Gpu {
    pool: Ptr,
    device: Device,
    push: ash::khr::push_descriptor::Device,
    stride: u64,
}

impl Gpu {
    /// Caller owns the graphics context until shutdown. Reject all missing
    /// features before selecting a reduced render resolution.
    unsafe fn current() -> Result<Rc<Self>, String> {
        unsafe {
            let pool = backend::vk_backend_allocator();
            if pool.is_null() {
                return Err("Vulkan allocator unavailable".into());
            }
            let instance = memory::instance(pool);
            let physical = backend::physical_device();
            let features = instance.get_physical_device_features(physical);
            let mut subgroup = vk::PhysicalDeviceSubgroupProperties::default();
            let mut props = vk::PhysicalDeviceProperties2::default().push_next(&mut subgroup);
            instance.get_physical_device_properties2(physical, &mut props);
            let limits = props.properties.limits;
            if features.shader_storage_image_extended_formats == 0
                || !subgroup
                    .supported_stages
                    .contains(vk::ShaderStageFlags::COMPUTE)
                || !subgroup
                    .supported_operations
                    .contains(vk::SubgroupFeatureFlags::QUAD)
                || limits.max_compute_work_group_invocations < 256
                || limits.max_compute_work_group_size[0] < 256
                || limits.max_per_stage_descriptor_storage_images < 9
                || backend::vk_backend_max_push_descriptors() < 15
            {
                return Err("missing storage, subgroup or descriptor capabilities".into());
            }
            let push = super::vk_backend::push_descriptors();
            let align = limits.min_uniform_buffer_offset_alignment.max(16);
            let stride = (size_of::<plan::Constants>() as u64).next_multiple_of(align);
            Ok(Rc::new(Self {
                pool,
                device: memory::device(pool).clone(),
                push,
                stride,
            }))
        }
    }
}

struct Renderer {
    gpu: Rc<Gpu>,
    pipelines: Vec<Pipeline>,
    samplers: [vk::DescriptorImageInfo; 2],
    buffer: memory::Bound,
    uniforms: [vk::DescriptorBufferInfo; 3],
    targets: Option<Targets>,
    logged: bool,
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            for sampler in self.samplers {
                self.gpu.device.destroy_sampler(sampler.sampler, None)
            }
            memory::destroy_buffer(self.gpu.pool, self.buffer.handle, self.buffer.memory);
        }
    }
}

impl Renderer {
    fn new(gpu: Rc<Gpu>) -> Result<Self, String> {
        let size = gpu.stride * 3;
        let info = vk::BufferCreateInfo::default()
            .usage(vk::BufferUsageFlags::UNIFORM_BUFFER | vk::BufferUsageFlags::TRANSFER_DST)
            .size(size);
        let buffer = unsafe { memory::buffer(gpu.pool, &info, memory::Access::Device) }
            .map_err(|e| format!("constants buffer: {e}"))?;
        let uniforms = std::array::from_fn(|i| {
            vk::DescriptorBufferInfo::default()
                .buffer(vk::Buffer::from_raw(buffer.handle as u64))
                .offset(gpu.stride * (i as u64))
                .range(gpu.stride)
        });
        let mut renderer = Self {
            gpu,
            pipelines: Vec::with_capacity(plan::PASSES.len()),
            buffer,
            uniforms,
            samplers: [vk::DescriptorImageInfo::default(); 2],
            targets: None,
            logged: false,
        };
        let edge = vk::SamplerAddressMode::CLAMP_TO_EDGE;
        for (out, filter) in renderer
            .samplers
            .iter_mut()
            .zip([vk::Filter::NEAREST, vk::Filter::LINEAR])
        {
            let create = vk::SamplerCreateInfo::default()
                .min_filter(filter)
                .mag_filter(filter)
                .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                .address_mode_u(edge)
                .address_mode_v(edge)
                .address_mode_w(edge)
                .max_lod(vk::LOD_CLAMP_NONE);
            out.sampler = unsafe { renderer.gpu.device.create_sampler(&create, None) }
                .map_err(|e| format!("sampler: {e}"))?;
        }
        for pass in plan::PASSES {
            renderer
                .pipelines
                .push(Pipeline::new(renderer.gpu.clone(), pass)?);
        }
        Ok(renderer)
    }

    /// The two SPDs share a pyramid. Publish writes and finish all reads
    /// before that storage can be repurposed by the next pass.
    fn barrier(
        dev: &Device,
        cmd: vk::CommandBuffer,
        source: vk::PipelineStageFlags,
        dest: vk::PipelineStageFlags,
    ) {
        let dependency = vk::MemoryBarrier::default()
            .src_access_mask(vk::AccessFlags::MEMORY_WRITE)
            .dst_access_mask(vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE);
        unsafe {
            dev.cmd_pipeline_barrier(
                cmd,
                source,
                dest,
                vk::DependencyFlags::empty(),
                &[dependency],
                &[],
                &[],
            )
        }
    }

    unsafe fn render(
        &mut self,
        f: &Frame,
        reactive: Option<u32>,
        strength: f32,
    ) -> Result<(), String> {
        let Some(res) = plan::Resolution::for_frame(f) else {
            return Err(format!(
                "unsupported size {:?} -> {:?}",
                f.render, f.display
            ));
        };
        if self
            .targets
            .as_ref()
            .is_none_or(|old| old.resolution != res)
        {
            let new = Targets::new(self.gpu.clone(), res)?;
            if let Some(old) = self.targets.replace(new) {
                unsafe { backend::defer(move || drop(old)) }
            }
        }
        let targets = self.targets.as_mut().expect("targets prepared");
        let input = unsafe { Inputs::borrow(f, Access::Read)? };
        let mask = reactive
            .map(|name| unsafe { Texture::borrow(name, f.render, Access::Read) })
            .transpose()?;
        let cmd = backend::start_compute();
        if cmd.is_null() {
            return Err("no active graphics command buffer".into());
        }
        let dev = &self.gpu.device;
        type Stage = vk::PipelineStageFlags;
        let compute = Stage::COMPUTE_SHADER;
        Self::barrier(dev, cmd, Stage::ALL_COMMANDS, Stage::TRANSFER | compute);
        targets.begin(cmd, f, &input, mask.as_ref());
        let constants = targets.sequence.constants(f);
        let pyramid = res.pyramid();
        let sharp = plan::rcas(strength);
        // Inline updates avoid mapping or recycling CPU memory while a frame
        // is still in flight. The device buffer is reused in queue order.
        for (uniform, data) in self.uniforms.iter().zip([
            bytemuck::bytes_of(&constants),
            bytemuck::bytes_of(&pyramid),
            bytemuck::bytes_of(&sharp),
        ]) {
            unsafe { dev.cmd_update_buffer(cmd, uniform.buffer, uniform.offset, data) }
        }
        Self::barrier(dev, cmd, Stage::TRANSFER, compute);
        let mut dispatched = 0;
        for p in &self.pipelines {
            if p.dispatch(cmd, targets, &self.uniforms, &self.samplers, strength > 0.) {
                Self::barrier(dev, cmd, compute, compute);
                dispatched += 1;
            }
        }
        Self::barrier(dev, cmd, compute, Stage::ALL_COMMANDS);
        targets.commit(f);
        if !self.logged {
            eprintln!(
                "FSR 3.1.4 active, {dispatched} Vulkan compute passes, reactive mask {}, sharpness {strength}",
                mask.is_some()
            );
            self.logged = true;
        }
        Ok(())
    }
}

#[derive(Default)]
enum State {
    #[default]
    Idle,
    Supported(Rc<Gpu>),
    Live(Box<Renderer>),
    Unavailable,
}
thread_local! {static STATE:RefCell<State>=const{RefCell::new(State::Idle)};}

pub(crate) unsafe fn vk_ffx_available() -> bool {
    if !backend::vk_backend_ready() {
        return false;
    }
    STATE.with_borrow_mut(|state| {
        if matches!(state, State::Idle) {
            *state = match unsafe { Gpu::current() } {
                Ok(gpu) => State::Supported(gpu),
                Err(error) => {
                    eprintln!("FSR unavailable: {error}");
                    State::Unavailable
                }
            }
        }
        !matches!(state, State::Unavailable)
    })
}

pub(crate) unsafe fn vk_ffx_evaluate_fsr(f: &Frame, reactive: Option<u32>, strength: f32) -> bool {
    if !unsafe { vk_ffx_available() } {
        return false;
    }
    STATE.with_borrow_mut(|state| {
        if let State::Supported(gpu) = state {
            match Renderer::new(gpu.clone()) {
                Ok(renderer) => *state = State::Live(Box::new(renderer)),
                Err(e) => {
                    eprintln!("FSR initialization failed: {e}");
                    *state = State::Unavailable;
                    return false;
                }
            }
        }
        let State::Live(renderer) = state else {
            return false;
        };
        if let Err(e) = unsafe { renderer.render(f, reactive, strength) } {
            eprintln!("FSR resolve failed: {e}");
            let old = std::mem::replace(state, State::Unavailable);
            unsafe { backend::defer(move || drop(old)) }
            return false;
        }
        true
    })
}

/// Called after the graphics queue drains and before destroying the allocator.
pub(super) fn shutdown() {
    STATE.with_borrow_mut(|s| *s = State::Idle)
}
