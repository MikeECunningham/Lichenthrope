// SPDX-License-Identifier: Apache-2.0
//! Test-only C entry points for side-by-side engine checks. No production
//! object is ever treated as a C++ texture or a Dear ImGui drawing list.
use crate::{
    Ptr,
    blood::Crossing,
    graphics::modelsurfacewalker as walker,
    images::texture_data::{
        self as tex,
        surface::{Plane, Texture},
    },
};
use std::{
    io::{self, Write},
    sync::Arc,
};

#[path = "../src/graphics/heightmap/samples.rs"]
mod samples;

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_height_sample(
    data: *const f32,
    count: usize,
    width: i32,
    depth: i32,
    x: i32,
    z: i32,
    s: f32,
    t: f32,
    interp: bool,
) -> f32 {
    assert_eq!(count, (width * depth) as usize);
    let grid = samples::Grid {
        data: unsafe { std::slice::from_raw_parts(data, count) },
        width,
        depth,
    };
    if interp {
        grid.sample(s, t)
    } else {
        grid.at(x, z)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn trace_init(w: Ptr) {
    unsafe { walker::initialize_surface_walker_surface_walker(w) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn trace_attach(w: Ptr, vertices: Ptr, faces: Ptr) {
    unsafe { walker::model_surface_walker_attach_to(w, vertices, faces) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn trace_move(
    w: Ptr,
    sw: Ptr,
    points: Ptr,
    dir: Ptr,
    dist: f32,
    line: Ptr,
) -> Crossing {
    unsafe { walker::model_surface_walker_move(w, sw, points, dir, dist, line) }
}

#[unsafe(no_mangle)]
extern "C" fn trace_texture(
    id: u32,
    width: u32,
    height: u32,
    levels: u32,
    faces: u32,
    state: &mut u32,
) {
    let mut pixels = Vec::new();
    let mut original = Texture {
        source: "test texture".into(),
        faces,
        levels,
        id,
        ..Default::default()
    };
    for _ in 0..faces {
        for m in 0..levels {
            let size = dds::Size {
                width: (width >> m).max(1),
                height: (height >> m).max(1),
            };
            let bytes = if original.compressed() {
                let block = if matches!(id, 0x31545844 | 0x41315844) {
                    8
                } else {
                    16
                };
                block * size.width.div_ceil(4) * size.height.div_ceil(4)
            } else {
                size.width * size.height * 4
            };
            let start = pixels.len();
            pixels.extend((0..bytes).map(|_| {
                *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (*state >> 24) as u8
            }));
            original.planes.push(Plane {
                size,
                range: start..pixels.len(),
            });
        }
    }
    original.pixels = Some(Arc::new(pixels));
    let mut t = original.clone();
    assert_ne!(original.planes.as_ptr(), t.planes.as_ptr());
    drop(original);
    let mut out = io::stdout().lock();
    for space in [1, 0] {
        let r = (&raw mut t).cast();
        unsafe {
            tex::texture_data_set_color_space(r, space);
            for n in [
                tex::texture_data_get_width(r),
                tex::texture_data_get_height(r),
                tex::texture_data_get_num_faces(r),
                tex::texture_data_get_mip_levels(r),
                tex::texture_data_is_compressed(r) as u32,
                tex::texture_data_is_cube(r) as u32,
                tex::texture_data_has_mipmaps(r) as u32,
                tex::texture_data_get_gl_base_format(r),
                tex::texture_data_get_gl_internal_format(r),
                tex::texture_data_get_gl_type(r),
            ] {
                out.write_all(&n.to_le_bytes()).unwrap();
            }
            for face in 0..faces {
                for mip in 0..levels {
                    let n = tex::texture_data_get_mip_data_size(r, face, mip);
                    for v in [
                        tex::texture_data_get_mip_width(r, mip),
                        tex::texture_data_get_mip_height(r, mip),
                        n,
                    ] {
                        out.write_all(&v.to_le_bytes()).unwrap();
                    }
                    let plane = tex::texture_data_get_mip_data(r, face, mip);
                    out.write_all(std::slice::from_raw_parts(plane, n as usize))
                        .unwrap();
                }
            }
            let bgra = t.bgra().unwrap();
            out.write_all(&bgra).unwrap();
        }
    }
    out.flush().unwrap();
}

#[path = "../../tests/fixtures/draw_trace.rs"]
mod draw_trace;
