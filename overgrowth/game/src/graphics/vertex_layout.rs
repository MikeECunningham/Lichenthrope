// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! A single description supplies both GL vertex arrays and Vulkan pipeline
//! inputs. Only live buffers and active shader inputs can reach the driver.
mod formats;
use super::{
    driver_debug::{self, Binding},
    drivers::{api as gl, gl as context},
    graphics, resources, shaders,
    vulkan::vk_draw::{self, Attribute, VertexInput},
};
use crate::{Ptr, globals::explicit_renderer, services::shaders_instance};
pub(super) use formats::last_label;
use formats::{Field, Format};
pub(crate) use formats::{Layout, Source, cached, positions, relink};
use std::cell::Cell;

thread_local! {
    static INDEXED: Cell<bool> = const {Cell::new(false)};
}
pub(super) fn unbind() {
    INDEXED.set(false)
}
pub(super) fn indexed() -> bool {
    INDEXED.get()
}

pub(super) unsafe fn reset(delete: bool) {
    INDEXED.set(false);
    let delete = delete && !explicit_renderer() && resources::live();
    formats::clear(|name| {
        if delete {
            // SAFETY: each GL name belongs to precisely one array in this context.
            context(|gl| unsafe { gl.DeleteVertexArrays(1, &name) });
        }
    });
}

impl Source {
    /// A non-null pointer must refer to a live model VBO record.
    pub(crate) unsafe fn model(vbo: Ptr) -> Self {
        if vbo.is_null() {
            return Self::default();
        }
        Self::packed(unsafe { super::vbocontainer::vbo_id(vbo) }, 0, 0)
    }

    /// A non-null pointer must refer to a live stream VBO record.
    pub(crate) unsafe fn ring(vbo: Ptr) -> Self {
        if vbo.is_null() {
            return Self::default();
        }
        unsafe { super::vboringcontainer::vertex_source(vbo) }
    }
}

impl Field {
    fn attribute(&self, location: u32) -> Attribute {
        Attribute {
            location,
            binding: self.binding,
            size: self.size,
            kind: self.kind,
            normalized: self.normalized,
            offset: self.offset,
        }
    }
}

/// Called with the current driver, on its owner thread.
unsafe fn create(format: &Format, locations: &[i32]) -> u32 {
    if explicit_renderer() {
        return super::state::next_render_id();
    }
    context(|gl| unsafe {
        let mut name = 0;
        gl.CreateVertexArrays(1, &mut name);
        for (field, &loc) in format.fields.iter().zip(locations) {
            if let Ok(loc) = u32::try_from(loc) {
                gl.VertexArrayAttribFormat(
                    name,
                    loc,
                    field.size,
                    field.kind,
                    field.normalized.into(),
                    field.offset,
                );
                gl.VertexArrayAttribBinding(name, loc, field.binding);
            }
        }
        for (i, &divisor) in format.divisors.iter().enumerate() {
            gl.VertexArrayBindingDivisor(name, i as u32, divisor);
        }
        name
    })
}

/// The owner guarantees that graphics and the shader catalog are live.
/// Source order follows binding numbers, independent of shader locations.
#[track_caller]
pub(crate) unsafe fn begin(
    graphics: Ptr,
    layout: Layout,
    program: i32,
    streams: &[Source],
    element: u32,
) {
    let site = std::panic::Location::caller();
    layout.with(|cache| {
        let (format, vao) = cache.resolve(
            program,
            |name| unsafe {
                shaders::shaders_return_shader_attrib(shaders_instance(), name, program)
            },
            |format, locations| unsafe { create(format, locations) },
        );
        unsafe { graphics::bind_vertex_array(graphics, vao.name) }
        let inputs = format
            .fields
            .iter()
            .zip(&vao.locations)
            .enumerate()
            .filter_map(|(index, (field, &location))| {
                if location < 0 {
                    return None;
                }
                Some((index, field, location as u32, field.source(streams)?))
            });
        if explicit_renderer() {
            let mut data = VertexInput::default();
            let mut active = 0u32;
            for (i, attr, loc, src) in inputs {
                active |= 1 << i;
                data.push(
                    attr.attribute(loc),
                    src.buffer,
                    src.offset,
                    src.stride.into(),
                );
            }
            data.bind(
                element,
                format.divisors.iter().copied(),
                active,
                &mut vao.vertex_hash,
            );
            INDEXED.set(element != 0);
            vk_draw::vk_draw_set_vertex_input(data);
            return;
        }
        resources::buffers::with(|names| {
            context(|gl| {
                let mut active = 0;
                let mut bound = 0u32;
                for (i, attr, _, src) in inputs {
                    if bound & (1 << attr.binding) != 0 {
                        active |= 1 << i;
                        continue;
                    }
                    let binding = Binding::Vertex {
                        program,
                        vao: vao.name,
                        slot: attr.binding,
                    };
                    if !names.contains(src.buffer) {
                        driver_debug::rejected(binding, src.buffer, site);
                        continue;
                    }
                    active |= 1 << i;
                    bound |= 1 << attr.binding;
                    // SAFETY: the registered name and VAO belong to this context.
                    driver_debug::binding(binding, src.buffer, site, || unsafe {
                        gl.VertexArrayVertexBuffer(
                            vao.name,
                            attr.binding,
                            src.buffer,
                            src.offset as isize,
                            src.stride as i32,
                        )
                    });
                }
                let mut changed = active ^ vao.enabled;
                while changed != 0 {
                    let i = changed.trailing_zeros() as usize;
                    let loc = vao.locations[i] as u32;
                    unsafe {
                        if active & (1 << i) != 0 {
                            gl.EnableVertexArrayAttrib(vao.name, loc);
                        } else {
                            gl.DisableVertexArrayAttrib(vao.name, loc);
                        }
                    }
                    changed &= changed - 1;
                }
                vao.enabled = active;
                let index = if element == 0 || names.contains(element) {
                    element
                } else {
                    driver_debug::rejected(
                        Binding::Index {
                            program,
                            vao: vao.name,
                        },
                        element,
                        site,
                    );
                    0
                };
                INDEXED.set(index != 0);
                let binding = Binding::Index {
                    program,
                    vao: vao.name,
                };
                // The selected VAO is already current. Use its ordinary
                // binding path here, including when detaching old indices.
                vao.elements.bind(index, |buffer| {
                    driver_debug::binding(binding, buffer, site, || unsafe {
                        gl.BindBuffer(gl::ELEMENT_ARRAY_BUFFER, buffer)
                    });
                });
            })
        });
    })
}
