//! Each shader has its own descriptor layout. Image and sampler descriptors
//! are embedded in the command buffer, not reused by the next frame.
// SPDX-License-Identifier: Apache-2.0
use super::super::vk_compile;
use super::{
    Gpu,
    plan::{Extra, Pass, Slot},
    resources::Targets,
    shader,
};
use ash::vk;
use std::rc::Rc;

const MAX_BINDINGS: usize = 15;
type Kind = vk::DescriptorType;
#[derive(Clone, Copy)]
enum Resource {
    Texture(Slot),
    Sampler(usize),
    Uniform(usize),
}

struct Binding {
    number: u32,
    kind: Kind,
    resource: Resource,
}

fn bindings(p: &Pass) -> Vec<Binding> {
    let mut result = Vec::with_capacity(MAX_BINDINGS);
    for (i, &slot) in p.read.iter().chain(p.write).enumerate() {
        if slot != Slot::Unused {
            result.push(Binding {
                number: i as u32,
                kind: if i < p.read.len() {
                    Kind::SAMPLED_IMAGE
                } else {
                    Kind::STORAGE_IMAGE
                },
                resource: Resource::Texture(slot),
            });
        }
    }
    let index = (p.read.len() + p.write.len()) as u32;
    result.push(Binding {
        number: index,
        kind: Kind::UNIFORM_BUFFER,
        resource: Resource::Uniform(0),
    });
    if let Some(extra) = p.extra {
        result.push(Binding {
            number: index + 1,
            kind: Kind::UNIFORM_BUFFER,
            resource: Resource::Uniform(match extra {
                Extra::Downsample => 1,
                Extra::Sharpen => 2,
            }),
        });
    }
    for i in 0..2 {
        result.push(Binding {
            number: 1000 + i as u32,
            kind: Kind::SAMPLER,
            resource: Resource::Sampler(i),
        });
    }
    result
}

pub(super) struct Pipeline {
    gpu: Rc<Gpu>,
    pass: &'static Pass,
    layout: vk::PipelineLayout,
    descriptors: vk::DescriptorSetLayout,
    handle: vk::Pipeline,
    bindings: Vec<Binding>,
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        unsafe {
            self.gpu.device.destroy_pipeline(self.handle, None);
            self.gpu.device.destroy_pipeline_layout(self.layout, None);
            self.gpu
                .device
                .destroy_descriptor_set_layout(self.descriptors, None);
        }
    }
}
impl Pipeline {
    pub fn new(gpu: Rc<Gpu>, pass: &'static Pass) -> Result<Self, String> {
        let src = shader::compute(pass.file, pass.sharpen.unwrap_or(true));
        let spirv = vk_compile::compile_compute(&src)
            .map_err(|e| format!("compiling {}: {e}", pass.file))?;
        let bindings = bindings(pass);
        if bindings.len() > MAX_BINDINGS {
            return Err(format!("{} has too many bindings", pass.file));
        }
        let mut this = Self {
            gpu,
            pass,
            layout: vk::PipelineLayout::null(),
            descriptors: vk::DescriptorSetLayout::null(),
            handle: vk::Pipeline::null(),
            bindings,
        };
        let entries = this
            .bindings
            .iter()
            .map(|b| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(b.number)
                    .descriptor_type(b.kind)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::COMPUTE)
            })
            .collect::<Vec<_>>();
        let descriptor_info = vk::DescriptorSetLayoutCreateInfo::default()
            .bindings(&entries)
            .flags(vk::DescriptorSetLayoutCreateFlags::PUSH_DESCRIPTOR_KHR);
        let device = &this.gpu.device;
        // A failed creation also drops any earlier layouts. The shader module
        // is transient and can be released as soon as the pipeline is compiled.
        unsafe {
            this.descriptors = device
                .create_descriptor_set_layout(&descriptor_info, None)
                .map_err(|e| e.to_string())?;
            let sets = [this.descriptors];
            this.layout = device
                .create_pipeline_layout(
                    &vk::PipelineLayoutCreateInfo::default().set_layouts(&sets),
                    None,
                )
                .map_err(|e| e.to_string())?;
            let module = device
                .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spirv), None)
                .map_err(|e| e.to_string())?;
            let stage = vk::PipelineShaderStageCreateInfo::default()
                .module(module)
                .stage(vk::ShaderStageFlags::COMPUTE)
                .name(c"main");
            let create = vk::ComputePipelineCreateInfo::default()
                .layout(this.layout)
                .stage(stage);
            let pipeline =
                device.create_compute_pipelines(vk::PipelineCache::null(), &[create], None);
            device.destroy_shader_module(module, None);
            this.handle = match pipeline {
                Ok(handles) => handles[0],
                Err((created, e)) => {
                    for p in created {
                        device.destroy_pipeline(p, None)
                    }
                    return Err(format!("creating {}: {e}", pass.file));
                }
            };
        }
        Ok(this)
    }

    pub fn dispatch(
        &self,
        cmd: vk::CommandBuffer,
        targets: &Targets,
        uniforms: &[vk::DescriptorBufferInfo; 3],
        samplers: &[vk::DescriptorImageInfo; 2],
        sharpen: bool,
    ) -> bool {
        if !self.pass.active(sharpen) {
            return false;
        }
        let mut writes = [vk::WriteDescriptorSet::default(); MAX_BINDINGS];
        for (out, b) in writes.iter_mut().zip(&self.bindings) {
            let write = vk::WriteDescriptorSet::default()
                .dst_binding(b.number)
                .descriptor_type(b.kind);
            *out = match b.resource {
                Resource::Texture(s) => {
                    write.image_info(std::slice::from_ref(&targets.descriptors[s as usize]))
                }
                Resource::Sampler(i) => write.image_info(std::slice::from_ref(&samplers[i])),
                Resource::Uniform(i) => write.buffer_info(std::slice::from_ref(&uniforms[i])),
            };
        }
        let [x, y] = self.pass.groups(targets.resolution);
        let dev = &self.gpu.device;
        let compute = vk::PipelineBindPoint::COMPUTE;
        unsafe {
            dev.cmd_bind_pipeline(cmd, compute, self.handle);
            self.gpu.push.cmd_push_descriptor_set(
                cmd,
                compute,
                self.layout,
                0,
                &writes[..self.bindings.len()],
            );
            dev.cmd_dispatch(cmd, x, y, 1);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_aliased_bindings() {
        for pass in super::super::plan::PASSES {
            let entries = bindings(pass);
            assert!(entries.len() <= MAX_BINDINGS);
            for window in entries.windows(2) {
                assert!(window[0].number < window[1].number);
            }
        }
    }
}
