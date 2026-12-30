//! Build missing SPIR-V modules with the compiler linked by Cargo.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use super::spirv;
use glslang_sys::{
    self as sys, glslang_messages_t as Messages, glslang_shader_options_t as Options,
    glslang_stage_t as Stage,
};
use std::{
    ffi::{CStr, c_char},
    ptr::{self, NonNull},
};

// Includes the glslang revision, since its generated version header alone
// doesn't identify the vendored compiler. Keep in step with Cargo.toml.
pub(super) const VERSION: &str = "glslang-sys-0.9.2-e1b562a";
const GRAPHICS: [(Stage, &str); 5] = [
    (Stage::Vertex, "vertex"),
    (Stage::TesselationControl, "tessellation control"),
    (Stage::TesselationEvaluation, "tessellation evaluation"),
    (Stage::Geometry, "geometry"),
    (Stage::Fragment, "fragment"),
];

pub(super) struct Compiler(&'static glslang::Compiler);

pub(super) fn load() -> Option<Compiler> {
    glslang::Compiler::acquire().map(Compiler)
}

// glslang-rs consumes its program on compile. We need a single link and
// location mapping for *all* graphics stages, then one module per stage.
struct Program {
    raw: NonNull<sys::glslang_program_t>,
    shaders: Vec<NonNull<sys::glslang_shader_t>>,
}

impl Drop for Program {
    fn drop(&mut self) {
        // SAFETY: the program borrows its shaders. Release it first, then
        // destroy each owned shader once, including after failed compilation.
        unsafe {
            sys::glslang_program_delete(self.raw.as_ptr());
            for shader in self.shaders.drain(..) {
                sys::glslang_shader_delete(shader.as_ptr());
            }
        }
    }
}

unsafe fn message(text: *const c_char) -> String {
    if text.is_null() {
        String::new()
    } else {
        // SAFETY: the caller retains the shader/program owning the C string.
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}

impl Program {
    fn create(_compiler: &'static glslang::Compiler) -> Result<Self, String> {
        // SAFETY: acquire() initialized glslang for the process.
        let raw = NonNull::new(unsafe { sys::glslang_program_create() })
            .ok_or("couldn't create shader program")?;
        Ok(Self {
            raw,
            shaders: Vec::new(),
        })
    }

    fn add(&mut self, stage: Stage, source: &CStr) -> Result<(), String> {
        static LIMITS: glslang::limits::ResourceLimits = glslang::limits::DEFAULT_LIMITS;
        let input = sys::glslang_input_t {
            language: sys::glslang_source_t::GLSL,
            stage,
            client: sys::glslang_client_t::Vulkan,
            client_version: sys::glslang_target_client_version_t::Vulkan1_2,
            target_language: sys::glslang_target_language_t::SPIRV,
            target_language_version: sys::glslang_target_language_version_t::SPIRV1_5,
            code: source.as_ptr(),
            default_version: if stage == Stage::Compute { 460 } else { 100 },
            default_profile: sys::glslang_profile_t::None,
            force_default_version_and_profile: 0,
            forward_compatible: 0,
            messages: Messages::SPV_RULES | Messages::VULKAN_RULES,
            // ResourceLimits is repr(transparent) over glslang_resource_t.
            resource: ptr::from_ref(&LIMITS).cast(),
            callbacks: sys::glsl_include_callbacks_t {
                include_system: None,
                include_local: None,
                free_include_result: None,
            },
            callbacks_ctx: ptr::null_mut(),
        };
        // SAFETY: input borrows live source and immutable, static limits.
        // Preprocess and parse complete synchronously. Retain each shader
        // until the program that references it has been destroyed.
        unsafe {
            let shader =
                NonNull::new(sys::glslang_shader_create(&input)).ok_or("couldn't create shader")?;
            self.shaders.push(shader);
            let shader = shader.as_ptr();
            if stage != Stage::Compute {
                let options = Options::AUTO_MAP_BINDINGS
                    | Options::AUTO_MAP_LOCATIONS
                    | Options::VULKAN_RULES_RELAXED;
                sys::glslang_shader_set_options(shader, options.0);
            }
            if sys::glslang_shader_preprocess(shader, &input) == 0
                || sys::glslang_shader_parse(shader, &input) == 0
            {
                return Err(message(sys::glslang_shader_get_info_log(shader)));
            }
            sys::glslang_program_add_shader(self.raw.as_ptr(), shader);
        }
        Ok(())
    }

    fn link(&mut self, map: bool) -> Result<(), String> {
        let program = self.raw.as_ptr();
        let flags = Messages::SPV_RULES | Messages::VULKAN_RULES;
        // SAFETY: the program retains every parsed shader for this link.
        unsafe {
            if sys::glslang_program_link(program, flags.0) == 0
                || (map && sys::glslang_program_map_io(program) == 0)
            {
                return Err(format!(
                    "link: {}",
                    message(sys::glslang_program_get_info_log(program))
                ));
            }
        }
        Ok(())
    }

    fn generate(&mut self, stage: Stage) -> Result<Vec<u32>, String> {
        let program = self.raw.as_ptr();
        // SAFETY: callers only generate stages present in a successful link.
        // Copy exactly the word count for this stage before generating another.
        unsafe {
            sys::glslang_program_SPIRV_generate(program, stage);
            let size = sys::glslang_program_SPIRV_get_size(program);
            if size == 0 {
                let why = message(sys::glslang_program_SPIRV_get_messages(program));
                return Err(if why.is_empty() {
                    "no SPIR-V".into()
                } else {
                    format!("no SPIR-V: {why}")
                });
            }
            let mut words = vec![0; size];
            sys::glslang_program_SPIRV_get(program, words.as_mut_ptr());
            Ok(words)
        }
    }
}

impl Compiler {
    pub(super) fn compute(&self, code: &CStr) -> Result<Vec<u32>, String> {
        let mut program = Program::create(self.0)?;
        program.add(Stage::Compute, code)?;
        program.link(false)?;
        program.generate(Stage::Compute)
    }

    pub(super) fn graphics(&self, sources: &[Option<&CStr>; 5]) -> Result<[Vec<u32>; 5], String> {
        let mut program = Program::create(self.0)?;
        for (source, (stage, name)) in sources.iter().zip(GRAPHICS) {
            if let Some(source) = source {
                program
                    .add(stage, source)
                    .map_err(|e| format!("{name} stage: {e}"))?;
            }
        }
        program.link(true)?;
        let mut out: [Vec<u32>; 5] = Default::default();
        for (i, (stage, name)) in GRAPHICS.into_iter().enumerate() {
            if sources[i].is_some() {
                out[i] = program
                    .generate(stage)
                    .map_err(|e| format!("{name} stage: {e}"))?;
            }
        }
        spirv::patch(&mut out)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linked_compiler_builds_graphics_and_compute_without_a_graphics_device() {
        let compiler = load().unwrap();
        let modules = compiler.graphics(&[
            Some(c"#version 450\nout vec3 rgb;\nvoid main(){rgb=vec3(1); gl_Position=vec4(0,0,0,1);}"),
            None, None, None,
            Some(c"#version 450\nin vec3 rgb; out vec4 color;\nvoid main(){color=vec4(rgb,1);}"),
        ]).unwrap();
        let compute = compiler
            .compute(c"#version 460\nlayout(local_size_x=1) in;\nvoid main(){}")
            .unwrap();
        for (module, expected) in [(&modules[0], 0), (&modules[4], 4), (&compute, 5)] {
            let spirv = rspirv::dr::load_words(module).unwrap();
            assert_eq!(spirv.entry_points.len(), 1);
            assert_eq!(
                spirv.entry_points[0].operands[0].unwrap_execution_model() as u32,
                expected
            );
        }
        assert!(modules[1..4].iter().all(Vec::is_empty));
    }

    #[test]
    fn broken_shader_reports_its_stage() {
        let failure = load()
            .unwrap()
            .graphics(&[Some(c"#version 450\nbroken"), None, None, None, None])
            .unwrap_err();
        assert!(failure.starts_with("vertex stage: "));
    }
}
