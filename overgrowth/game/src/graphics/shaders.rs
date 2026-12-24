//! Graphics/shaders from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: shaders.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

mod catalog;
pub(crate) mod data;
mod link;
pub(crate) mod program;
mod samplers;
mod source;
mod uniforms;

use crate::{
    Ptr, c_text,
    globals::explicit_renderer,
    graphics::{drivers, drivers::gl, textures, vulkan::vk_programs},
    internal::{config::lookup, printing},
    text,
};
use program::{Program, UNLOADED};
use std::ffi::CString;
pub(crate) use uniforms::*;

const SHADERS_BOUND_PROGRAM: usize = 48;
const SHADERS_SHADER_DIR_PATH: usize = 56;
const SHADERS_LEVEL_PATH: usize = 88;
const SHADERS_CREATE_PROGRAM_WARNING: usize = 4196;
const SHADERS_COMPILE_FAILURES: usize = 4200;
const VERTEX: u32 = 0;
const FRAGMENT: u32 = 1;
const GEOM: u32 = 2;
const TESS_CTRL: u32 = 3;
const TESS_EVAL: u32 = 4;
const K_GEOMETRY: u32 = 1;
const K_TESSELATION: u32 = 2;

fn features() -> source::Features {
    source::Features {
        vulkan: explicit_renderer(),
        sample_shading: drivers::global_gl_arb_sample_shading(),
        lod: drivers::global_gl_arb_shader_texture_lod(),
    }
}

unsafe fn fatal(message: String) {
    let error = CString::new(message).unwrap_or_else(|_| c"Invalid shader source".to_owned());
    unsafe {
        printing::fatal_s(
            c_text(c"Shader error"),
            c_text(c"%s"),
            error.as_ptr().cast_mut().cast(),
        )
    }
}

unsafe fn destroy_program(program: &mut Program) {
    unsafe {
        if program.handle != UNLOADED {
            if explicit_renderer() {
                vk_programs::vk_programs_destroy(program.handle);
            } else {
                gl(|ctx| ctx.DeleteProgram(program.handle));
            }
        }
        program.reset();
    }
}

pub(crate) unsafe fn shaders_dispose(this: Ptr) {
    unsafe {
        for program in data::programs_mut(this).iter_mut() {
            destroy_program(program);
        }
        data::programs_mut(this).clear();
        super::vertex_layout::relink();
        let catalog = data::catalog_mut(this);
        if !explicit_renderer() {
            for shader in &catalog.shaders {
                if shader.handle != UNLOADED {
                    gl(|ctx| ctx.DeleteShader(shader.handle));
                }
            }
        }
        *catalog = catalog::Catalog::default();
        this.add(SHADERS_BOUND_PROGRAM).cast::<i32>().write(-1);
    }
}

pub(crate) unsafe fn shaders_reset_vram(this: Ptr) {
    unsafe {
        super::vertex_layout::reset(false);
        for shader in &mut data::catalog_mut(this).shaders {
            shader.handle = UNLOADED;
        }
        for program in data::programs_mut(this).iter_mut() {
            program.reset();
        }
        this.add(SHADERS_BOUND_PROGRAM).cast::<i32>().write(-1);
    }
}

pub(crate) unsafe fn shaders_reload(this: Ptr, force: bool) {
    unsafe {
        let dir = text::bytes(this.add(SHADERS_SHADER_DIR_PATH));
        let catalog = data::catalog_mut(this);
        let mut changed = vec![false; catalog.shaders.len()];
        for (shader, dirty) in catalog.shaders.iter_mut().zip(&mut changed) {
            if force || shader.changed() {
                match shader.reload(dir, features()) {
                    Ok(old) => {
                        *dirty = true;
                        if old != UNLOADED && !explicit_renderer() {
                            gl(|ctx| ctx.DeleteShader(old));
                        }
                    }
                    Err(e) => {
                        crate::logging::Line::new(16, b"__", b"shaders.rs", line!() as i32)
                            .bytes(e.as_bytes())
                            .newline();
                    }
                }
            }
        }
        if changed.iter().any(|v| *v) {
            super::vertex_layout::relink();
        }
        let bound = this.add(SHADERS_BOUND_PROGRAM).cast::<i32>();
        for (i, program) in data::programs_mut(this).iter_mut().enumerate() {
            if (force && program.failed)
                || program
                    .stages
                    .iter()
                    .any(|&id| changed.get(id as usize) == Some(&true))
            {
                if bound.read() == i as i32 {
                    shaders_no_program(this);
                }
                destroy_program(program);
            }
        }
    }
}

pub(crate) unsafe fn shaders_program_sources_exist(this: Ptr, name: Ptr) -> bool {
    unsafe {
        catalog::exists(
            text::bytes(this.add(SHADERS_SHADER_DIR_PATH)),
            text::bytes(name),
        )
    }
}

pub(crate) unsafe fn get_shader_path(output: Ptr, name: Ptr, dir: Ptr, kind: u32) -> Ptr {
    unsafe {
        let path = catalog::path(text::bytes(dir), text::bytes(name), kind);
        crate::EngineText::create(output.cast(), &path);
    }
    output
}

pub(crate) unsafe fn shaders_return_program(this: Ptr, name: Ptr, optional: u32) -> i32 {
    unsafe { lookup_program(this, text::bytes(name), optional) }
}

pub(crate) unsafe fn lookup_program(this: Ptr, name: &[u8], optional: u32) -> i32 {
    unsafe {
        if let Some(slot) = data::programs(this).find(name) {
            return slot;
        }
        let _zone = crate::graphics::frame_timers::zone(c"Assemble shader program");
        if lookup::boolean("shader_manifest") {
            catalog::manifest(name, optional);
        }
        let directory = text::bytes(this.add(SHADERS_SHADER_DIR_PATH));
        match data::catalog_mut(this).assemble(directory, name, optional, features) {
            Ok(stages) => data::programs_mut(this).insert(name, optional, stages),
            Err(message) => {
                fatal(message);
                -1
            }
        }
    }
}

pub(crate) unsafe fn shaders_create_program(this: Ptr, which: i32) {
    unsafe {
        let Some(slot) = data::programs(this).get(which) else {
            return;
        };
        if slot.handle != UNLOADED || slot.failed {
            return;
        }
        let _zone = crate::graphics::frame_timers::zone(c"Shaders::createProgram");
        // Work on a private candidate while compilation can pump driver
        // callbacks or show a retry prompt. Publish the interface in one step.
        let mut candidate = Program {
            name: slot.name.clone(),
            flags: slot.flags,
            stages: slot.stages,
            handle: UNLOADED,
            failed: false,
            interface: Default::default(),
        };
        link::build(this, &mut candidate);
        // Shader errors are tied to a source revision and graphics context.
        // Retrying FXC for every subsequent draw can stall the whole frame.
        // Reloading a stage or resetting video memory clears this failure.
        candidate.failed = candidate.handle == UNLOADED;
        // A cold level can need many seconds of shader compilation. Keep
        // servicing the window even while no loading frame can be drawn.
        // Input stays queued until the regular game loop consumes it.
        #[cfg(windows)]
        lichenthrope_platform::window::pump_pending();
        if let Some(target) = data::programs_mut(this).get_mut(which)
            && target.handle == UNLOADED
            && std::sync::Arc::ptr_eq(&target.name, &candidate.name)
        {
            *target = candidate;
        } else {
            destroy_program(&mut candidate);
        }
    }
}

pub(crate) unsafe fn shaders_get_tex_uniform(this: Ptr, which: i32) -> i32 {
    unsafe {
        data::bound(this)
            .and_then(|p| p.interface.samplers.get(which as usize))
            .copied()
            .unwrap_or(-1)
    }
}

pub(crate) unsafe fn shaders_set_program(this: Ptr, which: i32) {
    unsafe {
        let Some(program) = data::programs(this).get(which) else {
            return shaders_no_program(this);
        };
        let bound = this.add(SHADERS_BOUND_PROGRAM).cast::<i32>();
        if bound.read() == which {
            return;
        }
        if program.failed {
            return shaders_no_program(this);
        }
        if program.handle == UNLOADED {
            if *this.add(SHADERS_CREATE_PROGRAM_WARNING).cast::<bool>() {
                crate::logging::Line::new(8, b"__", b"shaders.cpp", 1151)
                    .bytes(b"Loading shader which should be preloaded. ")
                    .c_string(crate::internal::path::original(
                        this.add(SHADERS_LEVEL_PATH),
                    ))
                    .bytes(b": ")
                    .bytes(&program.name)
                    .newline();
            }
            shaders_create_program(this, which);
        }
        let Some(program) = data::programs(this).get(which) else {
            return shaders_no_program(this);
        };
        if program.handle == UNLOADED {
            return shaders_no_program(this);
        }
        if !explicit_renderer() {
            gl(|ctx| ctx.UseProgram(program.handle));
        }
        // A draw which leaves a sampler unbound must see zero, without
        // invalidating unrelated texture units between programs.
        textures::textures_clear_units(
            crate::services::textures_instance(),
            &program.interface.units,
        );
        bound.write(which);
    }
}

pub(crate) unsafe fn shaders_no_program(this: Ptr) {
    unsafe {
        let bound = this.add(SHADERS_BOUND_PROGRAM).cast::<i32>();
        if bound.read() != -1 {
            if !explicit_renderer() {
                gl(|ctx| ctx.UseProgram(0));
            }
            bound.write(-1);
        }
    }
}

unsafe fn stage<'a>(this: Ptr, id: i32, stage: u32) -> Option<&'a catalog::Shader> {
    unsafe {
        let id = *data::programs(this).get(id)?.stages.get(stage as usize)?;
        data::catalog(this).get(id)
    }
}

pub(crate) unsafe fn shaders_is_program_transparent(this: Ptr, id: i32) -> bool {
    unsafe { stage(this, id, FRAGMENT).is_some_and(|s| s.stage().transparent) }
}

pub(crate) unsafe fn shaders_use_large_batches(this: Ptr, id: i32) -> bool {
    [VERTEX, FRAGMENT].into_iter().all(|kind| unsafe {
        stage(this, id, kind).is_some_and(|s| {
            let [major, minor] = s.stage().game_version;
            major >= 1 && minor >= 5
        })
    })
}

pub(crate) unsafe fn shaders_get_program_blend_src(this: Ptr, id: i32) -> i32 {
    unsafe { stage(this, id, FRAGMENT).map_or(0, |s| s.stage().blend[0]) }
}
pub(crate) unsafe fn shaders_get_program_blend_dst(this: Ptr, id: i32) -> i32 {
    unsafe { stage(this, id, FRAGMENT).map_or(0, |s| s.stage().blend[1]) }
}

/// Copy the optional dump name for the live diagnostic shader inspector.
pub(crate) unsafe fn stage_dump_name(out: Ptr, this: Ptr, program: i32, which: i32) {
    unsafe {
        let name = stage(this, program, which as u32).map_or(&[][..], |s| s.dump.as_slice());
        crate::EngineText::create(out.cast(), name);
    }
}

/// A custom detail shader can omit either field or declare a shorter array.
/// Limit each upload to both the reflected block and its CPU scratch storage.
pub(crate) fn draw_capacity(
    size: i32,
    capacity: usize,
    offsets: [Option<usize>; 2],
    requested: i32,
) -> usize {
    let Ok(bytes) = usize::try_from(size) else {
        return 0;
    };
    if bytes == 0 || bytes > capacity || matches!(offsets,[Some(a),Some(b)] if a==b) {
        return 0;
    }
    offsets
        .into_iter()
        .zip([64, 16])
        .fold(requested.max(0) as usize, |limit, (offset, width)| {
            let Some(start) = offset else { return limit };
            if start % 4 != 0 {
                return 0;
            }
            let end = offsets
                .into_iter()
                .flatten()
                .filter(|&o| o > start)
                .min()
                .unwrap_or(bytes)
                .min(bytes);
            limit.min(end.saturating_sub(start) / width)
        })
}

#[test]
fn detail_batches_never_cross_into_another_field_or_outgrow_the_upload() {
    assert_eq!(
        draw_capacity(16_000, 131_072, [Some(0), Some(12_800)], 800),
        200
    );
    assert_eq!(
        draw_capacity(16_000, 131_072, [Some(3200), Some(0)], 800),
        200
    );
    assert_eq!(draw_capacity(16_000, 131_072, [None, Some(0)], 800), 800);
    assert_eq!(draw_capacity(16_000, 131_072, [Some(1), None], 800), 0);
    assert_eq!(draw_capacity(16_000, 131_072, [None, Some(16_000)], 800), 0);
    assert_eq!(draw_capacity(16_000, 8192, [Some(0), Some(64)], 800), 0);
    assert_eq!(draw_capacity(-1, 131_072, [None, None], 800), 0);
}
