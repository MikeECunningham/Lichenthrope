//! GPU passes shared by TAA, FSR and DLSS. No references to a Bevy view
//! survive a resolve. The output history only advances after the last blit.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::graphics::{
    state::GlState,
    vulkan::upscale::{Frame, RayGuides},
};
use crate::{NULL, OnceValue, Storage, c_text};
use std::ffi::CStr;
type Size = [i32; 2];

pub(super) unsafe fn blit(g: Ptr, src: Ptr, [w, h]: Size, dst: Ptr, [ow, oh]: Size, linear: bool) {
    unsafe {
        let a = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
        let b = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
        let from = a.create(|p| ffi::init_render_target(p));
        let to = b.create(|p| ffi::init_render_target(p));
        ffi::render_target_color(from, src);
        ffi::render_target_color(to, dst);
        let mut region = [0, 0, w, h];
        let mut destination = [0, 0, ow, oh];
        ffi::graphics_blit_render_target_2(
            g,
            from,
            0,
            (&raw mut region).cast(),
            to,
            0,
            (&raw mut destination).cast(),
            false,
            linear,
        );
    }
}

unsafe fn name<R>(key: &'static CStr, f: impl FnOnce(Ptr) -> R) -> R {
    let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
    let key = unsafe { storage.create(|p| ffi::init_basic_string(p, c_text(key))) };
    f(key)
}
pub(super) unsafe fn matrix(shaders: Ptr, key: &'static CStr, m: &[f32; 16]) {
    unsafe {
        name(key, |k| {
            ffi::shaders_set_uniform_mat4(shaders, k, m.as_ptr().cast_mut().cast())
        })
    }
}
struct Quad {
    g: Ptr,
    shaders: Ptr,
    textures: Ptr,
    vertices: Ptr,
    indices: Ptr,
}
impl Drop for Quad {
    fn drop(&mut self) {
        // Constructed only after both pushes, destroyed within resolve.
        unsafe {
            ffi::graphics_pop_render_target(self.g);
            ffi::graphics_pop_viewport(self.g);
            ffi::graphics_reset_vertex_attrib_arrays(self.g);
        }
    }
}
impl Quad {
    unsafe fn begin(vertices: Ptr, indices: Ptr, size: Size) -> Self {
        unsafe {
            let g = ffi::graphics_instance();
            let mut flags = GlState::DEFAULT;
            ffi::graphics_set_gl_state(g, (&raw mut flags).cast());
            ffi::graphics_push_viewport(g);
            ffi::graphics_push_render_target(g);
            ffi::graphics_set_viewport(g, 0, 0, size[0], size[1]);
            Self {
                g,
                vertices,
                indices,
                shaders: ffi::shaders_instance(),
                textures: ffi::textures_instance(),
            }
        }
    }
    unsafe fn program(&self, key: &'static CStr, size: Option<Size>) -> i32 {
        unsafe {
            let program = name(key, |p| ffi::shaders_return_program(self.shaders, p));
            ffi::shaders_set_program(self.shaders, program);
            if let Some([w, h]) = size {
                self.int(c"screen_width", w);
                self.int(c"screen_height", h);
            }
            program
        }
    }
    unsafe fn int(&self, key: &'static CStr, mut value: i32) {
        unsafe {
            name(key, |p| {
                ffi::shaders_set_uniform_int(self.shaders, p, (&raw mut value).cast())
            })
        }
    }
    unsafe fn float(&self, key: &'static CStr, mut value: f32) {
        unsafe {
            name(key, |p| {
                ffi::shaders_set_uniform_float(self.shaders, p, (&raw mut value).cast())
            })
        }
    }
    unsafe fn draw(&self, program: i32, sources: &[Ptr], first: i32, out: Ptr) {
        unsafe {
            for (i, &tex) in sources.iter().enumerate() {
                ffi::textures_bind_texture(self.textures, tex, first + i as i32);
            }
            ffi::graphics_bind_render_target(self.g, out);
            static LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = LAYOUT.get(|p| {
                ffi::init_vertex_layout(p);
                ffi::vertex_layout_add(p, c_text(c"vert_attrib"), 0, 2);
            });
            let mut id = ffi::vbo_container_id(self.vertices);
            let mut offset = 0i64;
            let mut stride = 8i32;
            ffi::graphics_begin_vertex_layout(
                self.g,
                layout,
                program,
                u32::from(ffi::vbo_container_valid(self.vertices)),
                (&raw mut id).cast(),
                (&raw mut offset).cast(),
                (&raw mut stride).cast(),
                ffi::vbo_container_id(self.indices),
            );
            ffi::graphics_draw_elements(self.g, gl::TRIANGLES, 6, gl::UNSIGNED_INT, NULL);
            ffi::graphics_end_vertex_layout(self.g);
        }
    }

    unsafe fn upscale(&self, h: &History, t: &mut Targets, plan: &state::Resolve) -> bool {
        let dlss = plan.requested == DLSS;
        unsafe {
            let _scope = gpu_zone(if dlss { c"DLSS" } else { c"FSR" });
            t.output.make(
                [h.out_width, h.out_height],
                gl::RGBA16F,
                if dlss {
                    c"DLSS::Output"
                } else {
                    c"FSR::Output"
                },
            );
            let (jitter, motion_scale) = if dlss {
                state::vectors(h, float("dlss_jitter_sign"), float("dlss_motion_sign"))
            } else {
                state::vectors(h, 1., -1.)
            };
            let fetch = |slot| ffi::textures_return_texture(self.textures, self.g.add(slot));
            let frame = Frame {
                color: fetch(GRAPHICS_SCREEN_COLOR_TEX),
                depth: fetch(GRAPHICS_SCREEN_DEPTH_TEX),
                motion: t.motion.id(),
                output: t.output.id(),
                render: [h.width as u32, h.height as u32],
                display: [h.out_width as u32, h.out_height as u32],
                jitter,
                motion_scale,
                reset: plan.reset,
                elapsed_ms: h.frame_ms,
                near: h.camera_near,
                fov_y: h.fov_vertical,
            };
            if !dlss {
                let reactive = h.opaque_drawn.then(|| {
                    let _zone = gpu_zone(c"FSR reactive mask");
                    let program = self.program(c"taa #REACTIVE", None);
                    self.draw(
                        program,
                        &[t.opaque.handle(), self.g.add(GRAPHICS_SCREEN_COLOR_TEX)],
                        0,
                        t.reactive.handle(),
                    );
                    t.reactive.id()
                });
                return ffi::vk_ffx_evaluate_fsr(
                    &frame,
                    reactive,
                    float("fsr_sharpness").clamp(0., 1.),
                );
            }
            let guides = [
                GRAPHICS_SCREEN_RR_ALBEDO_TEX,
                GRAPHICS_SCREEN_RR_SPECULAR_TEX,
                GRAPHICS_SCREEN_RR_NORMAL_TEX,
            ];
            let rays = (self.g.add(GRAPHICS_RR_GUIDES).cast::<bool>().read()
                && temporal_ray_reconstruction_wanted())
            .then(|| {
                let [diffuse, specular, normal] = guides.map(fetch);
                let mut ray = RayGuides {
                    diffuse,
                    specular,
                    normal,
                    world_to_view: [0.; 16],
                    view_to_clip: [0.; 16],
                    preset: integer("rr_preset"),
                };
                state::ray_view(h, &mut ray.world_to_view, &mut ray.view_to_clip);
                ray
            });
            let ok = ffi::vk_ngx_evaluate_dlss(
                &frame,
                plan.quality,
                integer("dlss_preset"),
                rays.as_ref(),
            );
            if ok && rays.is_some() {
                let guide = integer("rr_debug_guide");
                if (1..=3).contains(&guide) {
                    blit(
                        self.g,
                        self.g.add(guides[guide as usize - 1]),
                        [h.width, h.height],
                        t.output.handle(),
                        [h.out_width, h.out_height],
                        false,
                    )
                }
            }
            ok
        }
    }
}

pub(super) unsafe fn resolve(
    vertices: Ptr,
    indices: Ptr,
    h: &History,
    t: &mut Targets,
    plan: &state::Resolve,
) -> state::Post {
    unsafe {
        let size = [h.width, h.height];
        let q = Quad::begin(vertices, indices, size);
        let color = q.g.add(GRAPHICS_SCREEN_COLOR_TEX);
        let depth = q.g.add(GRAPHICS_SCREEN_DEPTH_TEX);
        {
            let _zone = gpu_zone(c"Motion");
            let program = q.program(c"taa #MOTION", Some(size));
            matrix(q.shaders, c"reprojection", &plan.reprojection);
            q.draw(
                program,
                &[depth, q.g.add(GRAPHICS_SCREEN_MV_TEX)],
                1,
                t.motion.handle(),
            );
        }
        let upscaled = matches!(plan.requested, DLSS | FSR) && q.upscale(h, t, plan);
        let src = if upscaled {
            t.output.handle()
        } else {
            let _zone = gpu_zone(c"Resolve");
            let program = q.program(c"taa #RESOLVE", Some(size));
            let mut jitter = h.jitter;
            name(c"jitter", |key| {
                ffi::shaders_set_uniform_vec2(q.shaders, key, (&raw mut jitter).cast())
            });
            q.float(c"history_valid", plan.taa_history);
            q.int(c"debug_view", integer("temporal_aa_debug"));
            let out = t.history[plan.write as usize].handle();
            q.draw(
                program,
                &[
                    color,
                    depth,
                    t.motion.handle(),
                    t.history[plan.read as usize].handle(),
                ],
                0,
                out,
            );
            out
        };
        let dest = ffi::graphics_post_color(q.g);
        let dst_size = if ffi::graphics_upscaling(q.g) {
            q.g.add(GRAPHICS_RENDER_DIMS).cast::<Size>().read()
        } else {
            size
        };
        let mut post = state::Post::default();
        let dlss = upscaled && plan.requested == DLSS;
        let fsr = upscaled && plan.requested == FSR;
        let sharp = if fsr {
            0.
        } else if dlss {
            float("dlss_sharpness")
        } else {
            float("temporal_aa_sharpness")
        };
        state::post(h, dlss, fsr, sharp, dst_size[0], dst_size[1], &mut post);
        if post.resize {
            let _zone = gpu_zone(c"Upscale (plain)");
            blit(
                q.g,
                src,
                [post.source_width, post.source_height],
                dest,
                dst_size,
                true,
            );
        } else if post.sharpness > 0. {
            let _zone = gpu_zone(c"Sharpen");
            ffi::graphics_set_viewport(q.g, 0, 0, dst_size[0], dst_size[1]);
            let program = q.program(c"taa #SHARPEN", Some(dst_size));
            q.float(c"sharpness", post.sharpness);
            q.draw(program, &[src], 0, dest);
        } else {
            let _zone = gpu_zone(c"Copy");
            blit(q.g, src, dst_size, dest, dst_size, false);
        }
        post
    }
}
