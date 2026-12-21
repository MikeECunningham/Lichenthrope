// SPDX-License-Identifier: Apache-2.0
//! Resolve the same engine state and texture names as the Vulkan path.
//! All Direct3D objects stay in the shared Windows driver.
use super::super::{dx, vk_programs};
use super::*;
use ash::vk;

pub(super) fn input(input: VertexInput) {
    let mut out = dx::Input::default();
    for (src, dst) in input.attributes.iter().zip(&mut out.attrs) {
        *dst = dx::Attribute {
            location: src.location,
            binding: src.binding,
            size: src.size as u32,
            kind: src.kind,
            normalized: src.normalized.into(),
            offset: src.offset,
        };
        out.len += 1;
    }
    for (i, src) in input.sources.iter().enumerate() {
        out.streams[i] = dx::Stream {
            buffer: src.buffer,
            offset: src.offset as u32,
            stride: src.stride as u32,
            divisor: input.divisors[i],
        };
    }
    out.indices = input.element;
    dx::dx_input(&out);
}

pub(super) unsafe fn draw(s: State, d: Draw) {
    if d.count == 0 || d.instances == 0 {
        return;
    }
    let Some(info) = vk_programs::get(d.program) else {
        return;
    };
    let target = pass::direct_target();
    let mut mask = 0;
    for i in 0..target.count.min(info.outputs) {
        mask |= u32::from(s.color_mask & 15) << (4 * i);
    }
    let style = dx::Style {
        blend: s.blend.into(),
        src: s.blend_src,
        dst: s.blend_dst,
        src_alpha: s.blend_alpha_src,
        dst_alpha: s.blend_alpha_dst,
        test: s.depth_test.into(),
        write: s.depth_write.into(),
        func: s.depth_func,
        cull: s.cull.into(),
        bias: s.polygon_offset.into(),
        coverage: s.alpha_to_coverage.into(),
        mask,
        wire: s.wireframe.into(),
    };
    let state = dx::State {
        style,
        viewport: s.viewport,
        scissor: s.scissor,
        clip: s.scissor_test.into(),
    };
    let (index_type, offset) = d.indices.unwrap_or_default();
    let cmd = dx::Command {
        program: d.program,
        topology: d.mode,
        first: d.first,
        count: d.count,
        index_type,
        offset: offset as u32,
        instances: d.instances,
    };
    let textures = unsafe { ffi::textures_instance() };
    let mut units = [dx::TextureUnit::default(); dx::NUNIT];
    for b in &info.bindings {
        use vk::{DescriptorType as Ty, ImageViewType as View};
        let Some(unit) = units.get_mut(b.unit as usize) else {
            continue;
        };
        let kind = match Ty::from_raw(b.ty as i32) {
            Ty::UNIFORM_TEXEL_BUFFER => K_UNIT_BUFFER,
            Ty::COMBINED_IMAGE_SAMPLER => match View::from_raw(b.view as i32) {
                View::CUBE => K_UNIT_CUBE,
                View::TYPE_2D_ARRAY => K_UNIT2_D_ARRAY,
                View::TYPE_3D => K_UNIT3_D,
                View::CUBE_ARRAY => K_UNIT_CUBE_ARRAY,
                _ if b.multisample => K_UNIT2_D_MULTISAMPLE,
                _ => K_UNIT2_D,
            },
            _ => continue,
        };
        (unit.texture, unit.sampler) = unsafe { descriptors::unit(textures, b, kind) };
    }
    dx::dx_draw(&target, &state, &cmd, &units);
}
