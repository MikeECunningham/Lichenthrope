// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Dynamic state and Vulkan command recording. No request borrows the
//! device or command stream across engine callbacks or attachment changes.
use super::*;
use ash::vk;

/// All varying dynamic state except vertex bindings, which still go out
/// with each draw because their offsets and strides often change.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Dynamic {
    viewport: [i32; 4],
    scissor: vk::Rect2D,
    line_width: f32,
    cull: bool,
    topology: vk::PrimitiveTopology,
    depth_test: bool,
    depth_write: bool,
    depth_compare: vk::CompareOp,
    polygon_offset: bool,
}

pub(crate) struct State {
    pub blend: bool,
    pub blend_src: u32,
    pub blend_dst: u32,
    pub blend_alpha_src: u32,
    pub blend_alpha_dst: u32,
    pub depth_test: bool,
    pub depth_write: bool,
    pub depth_func: u32,
    pub cull: bool,
    pub polygon_offset: bool,
    pub alpha_to_coverage: bool,
    pub color_mask: u8,
    pub wireframe: bool,
    pub line_width: f32,
    pub scissor_test: bool,
    pub scissor: [i32; 4],
    pub viewport: [i32; 4],
}

pub(super) fn scissor(width: u32, height: u32, clip: Option<[i32; 4]>) -> vk::Rect2D {
    let whole = vk::Extent2D { width, height };
    let Some([x, y, w, h]) = clip else {
        return vk::Rect2D::default().extent(whole);
    };
    let axis = |start: i32, n: i32, limit: u32| {
        let a = start.max(0) as u32;
        let b = (start.saturating_add(n).max(0) as u32).min(limit);
        (a.min(limit) as i32, b.saturating_sub(a))
    };
    let (x, width) = axis(x, w, width);
    let (y, height) = axis(y, h, height);
    vk::Rect2D {
        offset: vk::Offset2D { x, y },
        extent: vk::Extent2D { width, height },
    }
}

/// Changing from a depth attachment to sampling the same image (or back to
/// writing it) requires a pass boundary. A read-only pass may keep reading.
fn split_depth(read_only: bool, sampling: bool, writing: bool) -> bool {
    if sampling {
        !read_only
    } else {
        read_only && writing
    }
}

const SLOTS: usize = pipeline::BINDINGS + 1;
struct VertexBuffers {
    buffers: [vk::Buffer; SLOTS],
    offsets: [u64; SLOTS],
    strides: [u64; SLOTS],
}
impl VertexBuffers {
    fn read(input: &VertexInput) -> Self {
        let fallback = buffer_handle(fallback::get().vertex);
        let mut out = Self {
            buffers: [fallback; SLOTS],
            offsets: [0; SLOTS],
            strides: [0; SLOTS],
        };
        for (i, source) in input.sources.iter().enumerate() {
            if source.buffer != 0
                && let Some((buffer, _)) = gpu::lookup(source.buffer)
            {
                out.buffers[i] = buffer;
                out.offsets[i] = source.offset;
                out.strides[i] = source.stride;
            }
        }
        out
    }
}

pub(crate) struct Draw {
    pub program: u32,
    pub mode: u32,
    pub first: u32,
    pub count: u32,
    pub indices: Option<(u32, u64)>,
    pub instances: u32,
}

impl Draw {
    unsafe fn submit(&self, state: &State, input: &VertexInput) -> Option<()> {
        const GRAPHICS: vk::PipelineBindPoint = vk::PipelineBindPoint::GRAPHICS;
        let info = super::super::vk_programs::get(self.program)?;
        unsafe {
            if self.count == 0 || self.instances == 0 {
                return None;
            }
            if matches!(self.indices, Some((0x1401, _))) {
                warning("8-bit indices (not supported)");
                return None;
            }
            fallback::get();
            let scene = descriptors::Scene::resolve(info.needs_scene)?;
            let mut descriptors = descriptors::Descriptors::collect(&info, &scene)?;
            let reads = descriptors.reads_depth;
            let writes = state.depth_test && state.depth_write;
            if pass::active().is_some_and(|active| {
                active.depth != 0 && split_depth(active.read_only, reads, writes)
            }) {
                pass::end();
            }
            let active = pass::begin(reads)?;
            if reads && writes {
                warning("a draw that samples the depth it writes (its depth writes dropped)");
            }
            let topology = vk::PrimitiveTopology::from_raw(vk_draw_anonymous_namespace_topology(
                self.mode,
            ) as i32);
            let key = draw_key(&info, state, topology.as_raw() as u32, active, input.hash);
            let pipeline = bake::resolve(key, &info, input)?;
            let pass::Surface {
                width,
                height,
                read_only,
                ..
            } = active;
            let depth = active.depth != 0;
            let [x, y, w, h] = state.viewport;
            let viewport = vk::Viewport {
                x: x as f32,
                y: y as f32,
                width: w.max(1) as f32,
                height: h.max(1) as f32,
                min_depth: 0.,
                max_depth: 1.,
            };
            let rect = scissor(width, height, state.scissor_test.then_some(state.scissor));
            let compare = vk::CompareOp::from_raw(vk_draw_anonymous_namespace_compare_op(
                state.depth_func,
            ) as i32);
            let vertices = VertexBuffers::read(input);
            let indices = if let Some((kind, offset)) = self.indices {
                let buffer = buffer_handle(input.element);
                if buffer == vk::Buffer::null() {
                    warning("an indexed draw with no index buffer");
                    return None;
                }
                let (format, size) = if kind == 0x1403 {
                    (vk::IndexType::UINT16, 2)
                } else {
                    (vk::IndexType::UINT32, 4)
                };
                Some((buffer, format, (offset / size) as u32))
            } else {
                None
            };
            backend::record_draw(|dev, push, cmd, wide_lines| {
                let dynamic = Dynamic {
                    viewport: state.viewport,
                    scissor: rect,
                    line_width: if wide_lines {
                        state.line_width.max(1.)
                    } else {
                        1.
                    },
                    cull: state.cull,
                    topology,
                    depth_test: state.depth_test && depth,
                    depth_write: writes && depth && !read_only,
                    depth_compare: compare,
                    polygon_offset: state.polygon_offset,
                };
                let (bind, configure) = pass::changes(pipeline, dynamic);
                if bind {
                    dev.cmd_bind_pipeline(cmd, GRAPHICS, pipeline);
                }
                if configure {
                    dev.cmd_set_viewport(cmd, 0, &[viewport]);
                    dev.cmd_set_scissor(cmd, 0, &[rect]);
                    dev.cmd_set_line_width(cmd, dynamic.line_width);
                    dev.cmd_set_depth_bias(cmd, 0., 0., 0.);
                    dev.cmd_set_cull_mode(
                        cmd,
                        if dynamic.cull {
                            vk::CullModeFlags::BACK
                        } else {
                            vk::CullModeFlags::NONE
                        },
                    );
                    dev.cmd_set_front_face(cmd, vk::FrontFace::CLOCKWISE);
                    dev.cmd_set_primitive_topology(cmd, dynamic.topology);
                    dev.cmd_set_depth_test_enable(cmd, dynamic.depth_test);
                    dev.cmd_set_depth_write_enable(cmd, dynamic.depth_write);
                    dev.cmd_set_depth_compare_op(cmd, dynamic.depth_compare);
                    dev.cmd_set_depth_bias_enable(cmd, dynamic.polygon_offset);
                    dev.cmd_set_primitive_restart_enable(cmd, false);
                }
                dev.cmd_bind_vertex_buffers2(
                    cmd,
                    0,
                    &vertices.buffers,
                    &vertices.offsets,
                    None,
                    Some(&vertices.strides),
                );
                descriptors.push(push, cmd, &info);
                if info.traces {
                    dev.cmd_bind_descriptor_sets(
                        cmd,
                        GRAPHICS,
                        info.program.layout,
                        1,
                        &[scene.textures],
                        &[],
                    );
                }
                if let Some((buffer, format, first)) = indices {
                    dev.cmd_bind_index_buffer(cmd, buffer, 0, format);
                    dev.cmd_draw_indexed(cmd, self.count, self.instances, first, 0, 0);
                } else {
                    dev.cmd_draw(cmd, self.count, self.instances, self.first, 0);
                }
            });
        }
        Some(())
    }
}

pub(crate) unsafe fn vk_draw_draw(state: State, draw: Draw) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return unsafe { direct::draw(state, draw) };
    }
    unsafe {
        let drawn = input::INPUT
            .with_borrow(|slot| draw.submit(&state, slot.as_ref()?))
            .is_some();
        let mut stats = STATS.get();
        if drawn {
            stats.draws = stats.draws.wrapping_add(1);
        } else {
            stats.skipped = stats.skipped.wrapping_add(1);
        }
        STATS.set(stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pipeline_and_dynamic_changes_are_independent_within_one_pass() {
        use ash::vk::Handle;
        let a = vk::Pipeline::from_raw(1);
        let b = vk::Pipeline::from_raw(2);
        let draw = Dynamic::default();
        let write = Dynamic {
            depth_write: true,
            ..draw
        };
        pass::reset();
        assert_eq!(pass::changes(a, draw), (true, true));
        assert_eq!(pass::changes(a, draw), (false, false));
        assert_eq!(pass::changes(b, draw), (true, false));
        assert_eq!(pass::changes(b, write), (false, true));
        pass::reset();
        assert_eq!(pass::changes(b, write), (true, true));
        pass::reset();
    }

    #[test]
    fn read_only_pass_survives_until_a_write_without_sampling() {
        for write in [false, true] {
            assert!(split_depth(false, true, write));
            assert!(!split_depth(false, false, write));
            assert!(!split_depth(true, true, write));
            assert_eq!(split_depth(true, false, write), write);
        }
    }
    #[test]
    fn scissor_stays_inside_the_target_on_resizes() {
        for (clip, expected) in [
            (None, (0, 0, 120, 65)),
            (Some([-3, 7, 44, 100]), (0, 7, 41, 58)),
            (Some([144, -9, 10, 7]), (120, 0, 0, 0)),
            (Some([90, 0, i32::MAX, 20]), (90, 0, 30, 20)),
        ] {
            let r = scissor(120, 65, clip);
            assert_eq!(
                (r.offset.x, r.offset.y, r.extent.width, r.extent.height),
                expected
            );
        }
    }
}
