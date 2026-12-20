// SPDX-License-Identifier: Apache-2.0
//! Embedded FSR 3.1.4 GPU source. See shaders/README.md for provenance.
use std::ffi::CString;

const OPTIONS: &str = "\
#define FFX_GPU 1
#define FFX_GLSL 1
#define FFX_HALF 0
#define FFX_FSR3UPSCALER_OPTION_UPSAMPLE_SAMPLERS_USE_DATA_HALF 0
#define FFX_FSR3UPSCALER_OPTION_ACCUMULATE_SAMPLERS_USE_DATA_HALF 0
#define FFX_FSR3UPSCALER_OPTION_REPROJECT_SAMPLERS_USE_DATA_HALF 1
#define FFX_FSR3UPSCALER_OPTION_POSTPROCESSLOCKSTATUS_SAMPLERS_USE_DATA_HALF 0
#define FFX_FSR3UPSCALER_OPTION_UPSAMPLE_USE_LANCZOS_TYPE 2
#define FFX_FSR3UPSCALER_OPTION_REPROJECT_USE_LANCZOS_TYPE 0
#define FFX_FSR3UPSCALER_OPTION_HDR_COLOR_INPUT 1
#define FFX_FSR3UPSCALER_OPTION_LOW_RESOLUTION_MOTION_VECTORS 1
#define FFX_FSR3UPSCALER_OPTION_JITTERED_MOTION_VECTORS 0
#define FFX_FSR3UPSCALER_OPTION_INVERTED_DEPTH 1
";

fn source(name: &str) -> &'static str {
    macro_rules! shader_files {
    ($($name:literal),+ $(,)?) => {match name {
     $($name => include_str!(concat!("shaders/",$name)),)+
     _ => unreachable!("unknown embedded shader {name}"),
    }}
 }
    shader_files!(
        "accumulate.glsl",
        "accumulate_pass.glsl",
        "callbacks_glsl.glsl",
        "common.glsl",
        "common_types.glsl",
        "core.glsl",
        "core_glsl.glsl",
        "core_gpu_common.glsl",
        "core_gpu_common_half.glsl",
        "core_portability.glsl",
        "fsr1.glsl",
        "luma_instability.glsl",
        "luma_instability_pass.glsl",
        "luma_pyramid.glsl",
        "luma_pyramid_pass.glsl",
        "prepare_inputs.glsl",
        "prepare_inputs_pass.glsl",
        "prepare_reactivity.glsl",
        "prepare_reactivity_pass.glsl",
        "rcas.glsl",
        "rcas_pass.glsl",
        "reproject.glsl",
        "resources.glsl",
        "sample.glsl",
        "shading_change.glsl",
        "shading_change_pass.glsl",
        "shading_change_pyramid.glsl",
        "shading_change_pyramid_pass.glsl",
        "spd.glsl",
        "upsample.glsl",
    )
}

// Only embedded files participate. The in-process glslang API does not
// need a filesystem callback or access to an SDK on the target machine.
fn expand(text: &str, out: &mut String) {
    for line in text.lines() {
        if let Some(path) = line
            .trim()
            .strip_prefix("#include \"")
            .and_then(|p| p.strip_suffix('"'))
        {
            expand(source(path), out);
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
}

pub(super) fn compute(file: &str, sharpen: bool) -> CString {
    let mut text = String::from("#version 450\n");
    text.push_str(OPTIONS);
    text.push_str(if sharpen {
        "#define FFX_FSR3UPSCALER_OPTION_APPLY_SHARPENING 1\n"
    } else {
        "#define FFX_FSR3UPSCALER_OPTION_APPLY_SHARPENING 0\n"
    });
    let (_, body) = source(file)
        .split_once("#version 450")
        .expect("shader version");
    expand(body, &mut text);
    CString::new(text).expect("invalid shader source")
}
