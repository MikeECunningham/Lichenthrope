//! By-value TextureRef parameters retain their resource until the pass
//! returns. In particular an assignment can release the caller's only
//! other reference before the callee has finished reading it.
use super::textureref::{
    destroy_texture_ref_texture_ref as destroy, initialize_texture_ref_texture_ref as empty,
    initialize_texture_ref_texture_ref_3 as copy, texture_ref_assign,
};
use crate::{
    Ptr, Storage,
    graphics::{cubemap, graphics, sky, textures},
    main::engine,
};

unsafe fn hold(texture: Ptr, f: impl FnOnce(Ptr)) {
    let value = std::pin::pin!(Storage::<4>::new(Some(destroy)));
    let retained = unsafe { value.create(|out| copy(out, texture)) };
    f(retained);
}

pub(crate) unsafe extern "C" fn swap(a: Ptr, b: Ptr) {
    unsafe {
        hold(a, |tmp| {
            texture_ref_assign(a, b);
            texture_ref_assign(b, tmp);
        });
    }
}

pub(crate) unsafe extern "C" fn init_batch(out: Ptr) {
    for i in 0..32 {
        unsafe { empty(out.add(i * 4)) }
    }
}

pub(crate) unsafe extern "C" fn bind(g: Ptr, color: Ptr) {
    unsafe { bind_level(g, color, 0) }
}

pub(crate) unsafe extern "C" fn bind_level(g: Ptr, color: Ptr, level: i32) {
    unsafe {
        let unused = std::pin::pin!(Storage::<4>::new(Some(destroy)));
        let depth = unused.create(|p| empty(p));
        hold(color, |c| {
            graphics::graphics_bind_render_target_2(g, c, level, depth, 0)
        });
    }
}

pub(crate) unsafe extern "C" fn bind_depth(g: Ptr, color: Ptr, level: i32, depth: Ptr, mip: i32) {
    unsafe {
        hold(depth, |d| {
            hold(color, |c| {
                graphics::graphics_bind_render_target_2(g, c, level, d, mip)
            })
        });
    }
}

pub(crate) unsafe extern "C" fn cube_mips(texture: Ptr, enabled: u32, hemisphere: Ptr) {
    unsafe {
        hold(texture, |t| {
            cubemap::cubemap_mip_chain(t, enabled, hemisphere)
        })
    }
}
pub(crate) unsafe extern "C" fn save_cube(texture: Ptr, name: Ptr, width: i32) {
    unsafe {
        hold(texture, |t| {
            textures::textures_save_cube_map_mipmaps_hdr(t, name, width)
        })
    }
}
pub(crate) unsafe extern "C" fn specular(owner: Ptr, texture: Ptr) {
    unsafe {
        hold(texture, |t| {
            sky::sky_set_specular_cube_map_texture(owner, t)
        })
    }
}
pub(crate) unsafe extern "C" fn process(src: Ptr, dst: Ptr) {
    unsafe {
        hold(dst, |d| {
            hold(src, |s| sky::anonymous_namespace_process_cube_map(s, d))
        })
    }
}
pub(crate) unsafe extern "C" fn draw_cube(g: Ptr, texture: Ptr, pos: Ptr, kind: u32) {
    unsafe { hold(texture, |t| engine::engine_draw_cube_map(g, t, pos, kind)) }
}
pub(crate) unsafe extern "C" fn average(out: Ptr, texture: Ptr) {
    unsafe {
        hold(texture, |t| {
            engine::read_average_colors_from_cubemap(out, t)
        })
    }
}
pub(crate) unsafe extern "C" fn draw(g: Ptr, texture: Ptr, pos: Ptr, size: f32) {
    unsafe { draw_rotated(g, texture, pos, size, 0.) }
}
pub(crate) unsafe extern "C" fn draw_rotated(
    g: Ptr,
    texture: Ptr,
    pos: Ptr,
    size: f32,
    angle: f32,
) {
    unsafe {
        let p = crate::view::Components::load(pos);
        hold(texture, |t| {
            textures::textures_draw_texture(g, t, p, size, angle)
        });
    }
}
pub(crate) unsafe extern "C" fn rgba(out: Ptr, g: Ptr, width: i32, height: i32) {
    const GL_RGBA: i32 = 0x1908;
    unsafe {
        textures::textures_make_texture_color(
            out, g, width, height, GL_RGBA, GL_RGBA, 1., 1., 1., 1., false,
        );
    }
}
