//! Owned state for creation of Vulkan graphics pipelines. No pointer into
//! mutable shader reflection or vertex data crosses a worker boundary.
//! Derived from Overgrowth Online's vk_draw.cpp (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
use super::pipeline::{ATTACHMENTS, Attribute, BINDINGS, Key};
use ash::vk;
use std::sync::Arc;

const DUMMY: u32 = BINDINGS as u32;
const DYNAMIC: [vk::DynamicState; 13] = {
    type State = vk::DynamicState;
    [
        State::VIEWPORT,
        State::SCISSOR,
        State::LINE_WIDTH,
        State::DEPTH_BIAS,
        State::CULL_MODE,
        State::FRONT_FACE,
        State::PRIMITIVE_TOPOLOGY,
        State::VERTEX_INPUT_BINDING_STRIDE,
        State::DEPTH_TEST_ENABLE,
        State::DEPTH_WRITE_ENABLE,
        State::DEPTH_COMPARE_OP,
        State::DEPTH_BIAS_ENABLE,
        State::PRIMITIVE_RESTART_ENABLE,
    ]
};

use super::super::vk_programs::Program;

pub(super) struct Job {
    pub key: Key,
    pub program: Arc<Program>,
    pub attributes: Vec<Attribute>,
    pub divisors: [u32; BINDINGS],
}

fn format(a: Attribute) -> vk::Format {
    type F = vk::Format;
    let formats = match (a.kind, a.normalized) {
        (crate::graphics::drivers::api::FLOAT, _) => [
            F::R32_SFLOAT,
            F::R32G32_SFLOAT,
            F::R32G32B32_SFLOAT,
            F::R32G32B32A32_SFLOAT,
        ],
        (crate::graphics::drivers::api::HALF_FLOAT, _) => [
            F::R16_SFLOAT,
            F::R16G16_SFLOAT,
            F::R16G16B16_SFLOAT,
            F::R16G16B16A16_SFLOAT,
        ],
        (crate::graphics::drivers::api::UNSIGNED_BYTE, true) => [
            F::R8_UNORM,
            F::R8G8_UNORM,
            F::R8G8B8_UNORM,
            F::R8G8B8A8_UNORM,
        ],
        (crate::graphics::drivers::api::UNSIGNED_BYTE, false) => [
            F::R8_USCALED,
            F::R8G8_USCALED,
            F::R8G8B8_USCALED,
            F::R8G8B8A8_USCALED,
        ],
        (crate::graphics::drivers::api::BYTE, true) => [
            F::R8_SNORM,
            F::R8G8_SNORM,
            F::R8G8B8_SNORM,
            F::R8G8B8A8_SNORM,
        ],
        (crate::graphics::drivers::api::BYTE, false) => [
            F::R8_SSCALED,
            F::R8G8_SSCALED,
            F::R8G8B8_SSCALED,
            F::R8G8B8A8_SSCALED,
        ],
        (crate::graphics::drivers::api::UNSIGNED_SHORT, true) => [
            F::R16_UNORM,
            F::R16G16_UNORM,
            F::R16G16B16_UNORM,
            F::R16G16B16A16_UNORM,
        ],
        (crate::graphics::drivers::api::UNSIGNED_SHORT, false) => [
            F::R16_USCALED,
            F::R16G16_USCALED,
            F::R16G16B16_USCALED,
            F::R16G16B16A16_USCALED,
        ],
        (crate::graphics::drivers::api::SHORT, true) => [
            F::R16_SNORM,
            F::R16G16_SNORM,
            F::R16G16B16_SNORM,
            F::R16G16B16A16_SNORM,
        ],
        (crate::graphics::drivers::api::SHORT, false) => [
            F::R16_SSCALED,
            F::R16G16_SSCALED,
            F::R16G16B16_SSCALED,
            F::R16G16B16A16_SSCALED,
        ],
        _ => return F::R32_SFLOAT,
    };
    formats[a.size.clamp(1, 4) as usize - 1]
}

pub(super) fn topology_class(topology: u32) -> vk::PrimitiveTopology {
    type T = vk::PrimitiveTopology;
    match T::from_raw(topology as i32) {
        T::POINT_LIST => T::POINT_LIST,
        T::LINE_LIST | T::LINE_STRIP => T::LINE_LIST,
        T::PATCH_LIST => T::PATCH_LIST,
        _ => T::TRIANGLE_LIST,
    }
}

fn vertex_layout(
    inputs: &[(u32, vk::Format)],
    attributes: &[Attribute],
    divisors: &[u32; BINDINGS],
) -> (
    Vec<vk::VertexInputAttributeDescription>,
    Vec<vk::VertexInputBindingDescription>,
) {
    let mut used = 0u32;
    let attributes = inputs
        .iter()
        .map(|&(location, fallback)| {
            let (binding, format, offset) = match attributes.iter().find(|a| a.location == location)
            {
                Some(&a) if a.binding < DUMMY => (a.binding, format(a), a.offset),
                _ => (
                    DUMMY,
                    if fallback == vk::Format::UNDEFINED {
                        vk::Format::R32G32B32A32_SFLOAT
                    } else {
                        fallback
                    },
                    0,
                ),
            };
            used |= 1 << binding;
            vk::VertexInputAttributeDescription {
                location,
                binding,
                format,
                offset,
            }
        })
        .collect();
    let bindings = (0..=DUMMY)
        .filter(|b| used & (1 << b) != 0)
        .map(|binding| {
            let rate = if binding < DUMMY && divisors[binding as usize] != 0 {
                vk::VertexInputRate::INSTANCE
            } else {
                vk::VertexInputRate::VERTEX
            };
            vk::VertexInputBindingDescription::default()
                .binding(binding)
                .input_rate(rate)
        })
        .collect();
    (attributes, bindings)
}

fn color_blend(key: &Key, index: usize) -> vk::PipelineColorBlendAttachmentState {
    let factor = |shift: u32| vk::BlendFactor::from_raw(((key.blend >> shift) & 0xff) as i32);
    vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(key.blend & 1 != 0)
        .src_color_blend_factor(factor(4))
        .dst_color_blend_factor(factor(12))
        .src_alpha_blend_factor(factor(20))
        .dst_alpha_blend_factor(vk::BlendFactor::from_raw(key.blend_alpha_dst as i32))
        .color_write_mask(vk::ColorComponentFlags::from_raw(
            (key.write_masks >> (index * 4)) & 15,
        ))
}

impl Job {
    /// SAFETY: device, cache, shader modules and layout remain live through
    /// this call. The cache was created without EXTERNALLY_SYNCHRONIZED.
    pub(super) unsafe fn build(
        &self,
        device: &ash::Device,
        cache: vk::PipelineCache,
    ) -> Option<vk::Pipeline> {
        let key = &self.key;
        let program = &self.program;
        let n = key.num_color as usize;
        if n > ATTACHMENTS || !key.samples.is_power_of_two() || key.samples > 64 {
            return None;
        }
        let stages: Vec<_> = program
            .stages
            .iter()
            .map(|&(stage, module)| {
                vk::PipelineShaderStageCreateInfo::default()
                    .name(c"main")
                    .stage(stage)
                    .module(module)
            })
            .collect();
        let (attrs, bindings) = vertex_layout(&program.inputs, &self.attributes, &self.divisors);
        let vi = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&bindings)
            .vertex_attribute_descriptions(&attrs);
        let ia = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(topology_class(key.topology));
        let ts = vk::PipelineTessellationStateCreateInfo::default().patch_control_points(3);
        let vp = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vk::PolygonMode::from_raw(key.polygon_mode as i32))
            .line_width(1.);
        let ms = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::from_raw(key.samples))
            .alpha_to_coverage_enable(key.alpha_to_coverage != 0);
        let depth = vk::PipelineDepthStencilStateCreateInfo::default();
        let mut blends = [vk::PipelineColorBlendAttachmentState::default(); ATTACHMENTS];
        for (i, dst) in blends[..n].iter_mut().enumerate() {
            *dst = color_blend(key, i);
        }
        let color = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blends[..n]);
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&DYNAMIC);
        let formats = key.color_formats.map(|x| vk::Format::from_raw(x as i32));
        let mut rendering = vk::PipelineRenderingCreateInfo::default()
            .color_attachment_formats(&formats[..n])
            .depth_attachment_format(vk::Format::from_raw(key.depth_format as i32));
        let mut info = vk::GraphicsPipelineCreateInfo::default()
            .push_next(&mut rendering)
            .stages(&stages)
            .vertex_input_state(&vi)
            .input_assembly_state(&ia)
            .viewport_state(&vp)
            .rasterization_state(&raster)
            .multisample_state(&ms)
            .color_blend_state(&color)
            .dynamic_state(&dynamic)
            .layout(program.layout);
        if program.tessellation {
            info = info.tessellation_state(&ts);
        }
        if key.depth_format != 0 {
            info = info.depth_stencil_state(&depth);
        }
        match unsafe { device.create_graphics_pipelines(cache, &[info], None) } {
            Ok(mut ready) => ready.pop(),
            Err((partial, _)) => {
                for p in partial.into_iter().filter(|p| *p != vk::Pipeline::null()) {
                    unsafe {
                        device.destroy_pipeline(p, None);
                    }
                }
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_binding_and_instanced_input_are_independent() {
        let a = Attribute {
            location: 1,
            binding: 4,
            size: 2,
            kind: crate::graphics::drivers::api::SHORT,
            normalized: true,
            offset: 8,
        };
        let mut divisors = [0; BINDINGS];
        divisors[4] = 1;
        let (attrs, bindings) = vertex_layout(
            &[
                (0, vk::Format::UNDEFINED),
                (1, vk::Format::R32_SFLOAT),
                (2, vk::Format::R32_UINT),
            ],
            &[a],
            &divisors,
        );
        assert_eq!(attrs[0].binding, DUMMY);
        assert_eq!(attrs[0].format, vk::Format::R32G32B32A32_SFLOAT);
        assert_eq!(attrs[1].format, vk::Format::R16G16_SNORM);
        assert_eq!(attrs[1].offset, 8);
        assert_eq!(attrs[2].format, vk::Format::R32_UINT);
        assert_eq!(bindings.len(), 2);
        assert_eq!(bindings[0].input_rate, vk::VertexInputRate::INSTANCE);
        assert_eq!(bindings[1].input_rate, vk::VertexInputRate::VERTEX);
    }
    #[test]
    fn shapes_keep_their_dynamic_topology_class() {
        for (a, b) in [(0, 0), (1, 1), (2, 1), (3, 3), (4, 3), (5, 3), (10, 10)] {
            assert_eq!(topology_class(a).as_raw(), b);
        }
    }
}
