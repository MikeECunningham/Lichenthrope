//! Link a program from the selected package or its live sources. Source
//! stages are shared between programs. Package stages are private to a link.
//! Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
//! SPDX-License-Identifier: Apache-2.0
use super::{
    FRAGMENT, GEOM, Program, SHADERS_COMPILE_FAILURES, SHADERS_SHADER_DIR_PATH, TESS_CTRL,
    TESS_EVAL, UNLOADED, VERTEX, catalog::Packages, data, explicit_renderer, features, gl, lookup,
    printing, samplers, text, uniforms,
};
use crate::{
    Ptr,
    graphics::vulkan::{vk_compile, vk_programs},
};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, CString},
    path::Path,
    sync::OnceLock,
};

// Preserve the original source compilation/attachment order.
const ORDER: [u32; 5] = [VERTEX, GEOM, TESS_CTRL, TESS_EVAL, FRAGMENT];
const GL_TYPE: [u32; 5] = [0x8B31, 0x8B30, 0x8DD9, 0x8E88, 0x8E87];

unsafe fn package(name: &[u8], flags: u32) -> Option<&'static Path> {
    static PACKAGES: OnceLock<Packages> = OnceLock::new();
    PACKAGES
        .get_or_init(|| unsafe {
            Packages::load(
                text::bytes(lookup::global_value("shader_vulkan_glsl")),
                text::bytes(lookup::global_value("shader_vulkan_glsl_filter")),
            )
        })
        .lookup(name, flags)
}

/// Publish a copy, never a borrow into a driver-owned log.
unsafe fn failure(this: Ptr, error: &[u8]) {
    crate::logging::Line::new(16, b"__", b"shaders.rs", line!() as i32)
        .bytes(error)
        .newline();
    unsafe {
        crate::calls::with_text(error, |s| {
            crate::sdk::vector_push_back_v2(this.add(SHADERS_COMPILE_FAILURES), s)
        });
    }
}

unsafe fn retry(title: &[u8], body: &[u8]) -> bool {
    let title = CString::new(title).unwrap_or_else(|_| c"Shader error".to_owned());
    let body = CString::new(body).unwrap_or_else(|_| c"Invalid driver message".to_owned());
    unsafe {
        printing::prompt_kind(
            title.as_ptr().cast_mut().cast(),
            body.as_ptr().cast_mut().cast(),
            0,
        ) == 0
    }
}

unsafe fn compile(kind: u32, source: &CStr) -> Result<u32, Vec<u8>> {
    unsafe {
        gl(|ctx| {
            let shader = ctx.CreateShader(GL_TYPE[kind as usize]);
            if shader == 0 {
                return Err(b"Could not create shader".to_vec());
            }
            ctx.ShaderSource(shader, 1, &source.as_ptr(), std::ptr::null());
            ctx.CompileShader(shader);
            let mut ok = 0;
            ctx.GetShaderiv(shader, 0x8b81, &mut ok);
            if ok != 0 {
                return Ok(shader);
            }
            let mut output = [0u8; 4096];
            let mut length = 0;
            ctx.GetShaderInfoLog(
                shader,
                output.len() as i32,
                &mut length,
                output.as_mut_ptr().cast(),
            );
            ctx.DeleteShader(shader);
            Err(output[..length.clamp(0, output.len() as i32) as usize].to_vec())
        })
    }
}

unsafe fn reload(this: Ptr, id: i32) -> bool {
    unsafe {
        let directory = text::bytes(this.add(SHADERS_SHADER_DIR_PATH));
        let Some(shader) = data::catalog_mut(this).get_mut(id) else {
            return false;
        };
        match shader.reload(directory, features()) {
            Ok(old) => {
                if old != UNLOADED && !explicit_renderer() {
                    gl(|ctx| ctx.DeleteShader(old));
                }
                true
            }
            Err(e) => {
                failure(this, e.as_bytes());
                false
            }
        }
    }
}

unsafe fn ensure_stage(this: Ptr, id: i32, debug: bool) -> bool {
    unsafe {
        loop {
            let Some(shader) = data::catalog_mut(this).get_mut(id) else {
                return false;
            };
            if shader.handle != UNLOADED {
                return true;
            }
            if debug {
                shader.dump_source();
            }
            if explicit_renderer() {
                shader.handle = crate::graphics::state::next_render_id();
                return true;
            }
            match compile(shader.kind, shader.source()) {
                Ok(handle) => {
                    shader.handle = handle;
                    return true;
                }
                Err(log) => {
                    let filename = shader
                        .full_name
                        .rsplit(|c| matches!(c, b'/' | b'\\'))
                        .next()
                        .unwrap_or_default();
                    let error = [shader.full_name.as_ref(), b": ", &log].concat();
                    if retry(
                        &[b"Error(s) in ".as_slice(), filename].concat(),
                        &[filename, b"\n", &log].concat(),
                    ) && reload(this, id)
                    {
                        continue;
                    }
                    failure(this, &error);
                    return false;
                }
            }
        }
    }
}

unsafe fn attach_sources(this: Ptr, program: &Program) {
    unsafe {
        let catalog = data::catalog(this);
        let Some(fragment) = catalog.get(program.stages[FRAGMENT as usize]) else {
            return;
        };
        let stage = fragment.stage();
        let id = program.handle;
        gl(|ctx| {
            if !stage.depth_only {
                if stage.color {
                    ctx.BindFragDataLocation(id, 0, c"out_color".as_ptr());
                }
                if !stage.particle && stage.velocity {
                    ctx.BindFragDataLocation(id, 1, c"out_vel".as_ptr());
                    ctx.BindFragDataLocation(id, 2, c"out_mv".as_ptr());
                }
            }
            for kind in ORDER {
                if let Some(stage) = catalog.get(program.stages[kind as usize]) {
                    ctx.AttachShader(id, stage.handle);
                }
            }
        });
    }
}

unsafe fn attach_package(this: Ptr, handle: u32, dir: &Path) -> bool {
    for (kind, file) in [
        (VERTEX, "vert.gl"),
        (FRAGMENT, "frag.gl"),
        (GEOM, "geom.gl"),
        (TESS_CTRL, "tesc.gl"),
        (TESS_EVAL, "tese.gl"),
    ] {
        let path = dir.join(file);
        let Ok(mut bytes) = std::fs::read(&path) else {
            continue;
        };
        bytes.push(0);
        let source = CStr::from_bytes_until_nul(&bytes).expect("appended NUL");
        unsafe {
            match compile(kind, source) {
                Ok(shader) => gl(|ctx| {
                    ctx.AttachShader(handle, shader);
                    // GL keeps an attached shader alive through linking.
                    ctx.DeleteShader(shader);
                }),
                Err(log) => {
                    failure(this, &[path.as_os_str().as_bytes(), b": ", &log].concat());
                    return false;
                }
            }
        }
    }
    true
}

unsafe fn link_vk(this: Ptr, program: &mut Program, package: Option<&Path>) {
    unsafe {
        let compiled;
        let dir = if let Some(dir) = package {
            dir
        } else {
            let catalog = data::catalog(this);
            let stages = [VERTEX, TESS_CTRL, TESS_EVAL, GEOM, FRAGMENT].map(|stage| {
                catalog
                    .get(program.stages[stage as usize])
                    .map(|s| s.source())
            });
            compiled = vk_compile::program(&program.name, &stages);
            let Some(path) = compiled.as_deref() else {
                failure(
                    this,
                    &[b"no SPIR-V build of ".as_slice(), &program.name].concat(),
                );
                return;
            };
            path
        };
        let id = crate::graphics::state::next_render_id();
        if vk_programs::vk_programs_create(id, dir.as_os_str().as_bytes(), program) {
            program.handle = id;
        } else {
            failure(
                this,
                &[
                    b"SPIR-V program ".as_slice(),
                    &program.name,
                    b" (",
                    dir.as_os_str().as_bytes(),
                    b")",
                ]
                .concat(),
            );
        }
    }
}

unsafe fn describe(program: &Program) {
    unsafe {
        let id = program.handle;
        gl(|ctx| {
            let mut count = 0;
            let mut len = 0;
            ctx.GetProgramiv(id, 0x8b86, &mut count);
            ctx.GetProgramiv(id, 0x8b87, &mut len);
            let mut buffer = vec![0u8; len.max(1) as usize];
            crate::logging::Line::new(4, b"__", b"shaders.rs", line!() as i32)
                .bytes(b"Shader: ")
                .bytes(&program.name)
                .bytes(b", active uniforms: ")
                .number(count)
                .newline();
            for index in 0..count {
                let (mut actual, mut size, mut kind) = (0, 0, 0);
                ctx.GetActiveUniform(
                    id,
                    index as u32,
                    len,
                    &mut actual,
                    &mut size,
                    &mut kind,
                    buffer.as_mut_ptr().cast(),
                );
                crate::logging::Line::new(4, b"__", b"shaders.rs", line!() as i32)
                    .bytes(b"Uniform #")
                    .number(index)
                    .bytes(b" ")
                    .bytes(&buffer[..actual as usize])
                    .bytes(b", size ")
                    .number(size)
                    .bytes(b" type ")
                    .number(kind)
                    .newline();
            }
        });
    }
}

pub(super) unsafe fn build(this: Ptr, program: &mut Program) {
    unsafe {
        let debug = lookup::boolean("shader_debug");
        let package = package(&program.name, program.flags);
        loop {
            if package.is_none() {
                for kind in ORDER {
                    let slot = &mut program.stages[kind as usize];
                    if *slot >= 0 && !ensure_stage(this, *slot, debug) {
                        if matches!(kind, VERTEX | FRAGMENT) {
                            return;
                        }
                        *slot = -1;
                    }
                }
            }
            if explicit_renderer() {
                return link_vk(this, program, package);
            }
            let id = gl(|ctx| ctx.CreateProgram());
            if id == 0 {
                failure(this, b"Could not create shader program");
                return;
            }
            program.handle = id;
            if let Some(dir) = package {
                if !attach_package(this, id, dir) {
                    return super::destroy_program(program);
                }
            } else {
                attach_sources(this, program);
            }
            let mut status = 0;
            let mut len = 0;
            let mut buffer = [0u8; 4096];
            gl(|ctx| {
                ctx.LinkProgram(id);
                ctx.GetProgramiv(id, 0x8b82, &mut status);
                ctx.GetProgramInfoLog(
                    id,
                    buffer.len() as i32,
                    &mut len,
                    buffer.as_mut_ptr().cast(),
                );
            });
            let log = &buffer[..len.clamp(0, buffer.len() as i32) as usize];
            if !log.is_empty() || status == 0 {
                let title = [
                    b"Error(s) linking program \"".as_slice(),
                    program.name.as_ref(),
                    b"\"",
                ]
                .concat();
                if (status == 0 || debug) && retry(&title, log) {
                    super::destroy_program(program);
                    for &stage in &program.stages {
                        if stage >= 0 && !reload(this, stage) {
                            return;
                        }
                    }
                    continue;
                }
                if status == 0 {
                    failure(
                        this,
                        &[b"link ".as_slice(), &program.name, b": ", log].concat(),
                    );
                    return super::destroy_program(program);
                }
                crate::logging::Line::new(8, b"__", b"shaders.rs", line!() as i32)
                    .bytes(&program.name)
                    .bytes(b" ")
                    .bytes(log)
                    .newline();
            }
            if debug {
                describe(program);
            }
            samplers::initialize(program);
            samplers::bind_blocks(program);
            uniforms::reflect(program);
            return;
        }
    }
}
