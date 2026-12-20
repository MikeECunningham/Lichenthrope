//! Program link-time texture units and uniform block bindings.
//! Derived from Graphics/shaders.cpp. Copyright 2022 Wolfire Games LLC
//! and Overgrowth Online contributors. SPDX-License-Identifier: Apache-2.0
use super::{PROGRAM_GL_PROGRAM, PROGRAM_SAMPLER_UNITS, PROGRAM_TEX_UNIFORM, Ptr, ffi, view};
use std::{ffi::CStr, sync::LazyLock};

use crate::graphics::drivers::gl;

const SAMPLERS: [&CStr; 32] = [
    c"tex0", c"tex1", c"tex2", c"tex3", c"tex4", c"tex5", c"tex6", c"tex7", c"tex8", c"tex9",
    c"tex10", c"tex11", c"tex12", c"tex13", c"tex14", c"tex15", c"tex16", c"tex17", c"tex18",
    c"tex19", c"tex20", c"tex21", c"tex22", c"tex23", c"tex24", c"tex25", c"tex26", c"tex27",
    c"tex28", c"tex29", c"tex30", c"tex31",
];
const BLOCKS: [(&CStr, u32); 4] = [
    (c"InstanceInfo", 0),
    (c"ClusterInfo", 1),
    (c"ShadowCascades", 2),
    (c"LightProbeInfo", 4),
];

static CHECK: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("LICH_VALIDATE_SAMPLERS").is_some_and(|v| v == "1"));

/// A location is an opaque program-specific ID. Only -1 is inactive.
/// Mesa can assign locations in the thousands after large uniform arrays.
fn assign(mut query: impl FnMut(&CStr) -> i32, mut bind: impl FnMut(i32, i32)) -> [i32; 32] {
    std::array::from_fn(|index| {
        let location = query(SAMPLERS[index]);
        if location != -1 {
            bind(location, index as i32)
        }
        location
    })
}

/// # Safety
/// A successfully linked Program in a live GL context. The sampler and
/// location vectors are exclusive for the duration of this operation.
pub(super) unsafe fn initialize(program: Ptr) {
    unsafe {
        let id = *program.add(PROGRAM_GL_PROGRAM).cast::<u32>();
        let active = program.add(PROGRAM_SAMPLER_UNITS);
        let uniforms = program.add(PROGRAM_TEX_UNIFORM);
        ffi::vector_clear_6(active);
        ffi::vector_resize(uniforms, SAMPLERS.len() as u64);
        let validate = *CHECK;
        let locations = gl(|ctx| {
            assign(
                |name| ctx.GetUniformLocation(id, name.as_ptr()),
                |location, mut unit| {
                    ctx.ProgramUniform1i(id, location, unit);
                    ffi::vector_push_back_6(active, (&raw mut unit).cast());
                    if validate {
                        // A mod may use texN for a non-sampler matrix.
                        let mut actual = [i32::MIN; 16];
                        ctx.GetUniformiv(id, location, actual.as_mut_ptr());
                        if actual[0] != unit {
                            eprintln!(
                                "GL sampler mismatch in program {id} at location {location}, expected tex{unit}, read {}",
                                actual[0]
                            );
                        }
                    }
                },
            )
        });
        view::elements::<4>(uniforms)
            .first
            .cast::<[i32; 32]>()
            .write_unaligned(locations);
        if validate {
            let count = locations.iter().filter(|&&location| location >= 0).count();
            if count > 0 {
                let last = locations.into_iter().max().unwrap();
                eprintln!("GL sampler check {id}, {count} active, max location {last}");
            }
        }
    }
}

/// # Safety
/// Same program and context requirements as initialize.
pub(super) unsafe fn bind_blocks(program: Ptr) {
    unsafe {
        let id = *program.add(PROGRAM_GL_PROGRAM).cast::<u32>();
        for (name, binding) in BLOCKS {
            gl(|ctx| {
                let index = ctx.GetUniformBlockIndex(id, name.as_ptr());
                if index != u32::MAX {
                    ctx.UniformBlockBinding(id, index, binding);
                }
            });
        }
    }
}

#[test]
fn sampler_locations_are_distinct_from_texture_units() {
    let mut binds = Vec::new();
    let slots = assign(
        |name| match name.to_bytes() {
            b"tex0" => 4114,
            b"tex9" => 0,
            b"tex31" => 127,
            _ => -1,
        },
        |loc, n| binds.push((loc, n)),
    );
    assert_eq!(slots[0], 4114);
    assert_eq!(slots[1], -1);
    assert_eq!(slots[9], 0);
    assert_eq!(binds, [(4114, 0), (0, 9), (127, 31)]);
}
