//! Input and indexed UI mesh submission for the desktop client.
//  Copyright(c) 2014 - 2022 Omar Cornut
//
//  Permission is hereby granted, free of charge, to any person obtaining a copy
//  of this software and associated documentation files(the "Software"), to deal
//  in the Software without restriction, including without limitation the rights
//  to use, copy, modify, merge, publish, distribute, sublicense, and /or sell
//  copies of the Software, and to permit persons to whom the Software is
//  furnished to do so, subject to the following conditions :
//
//  The above copyright noticeand this permission notice shall be included in all
//  copies or substantial portions of the Software.
//
//  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//  IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//  FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.IN NO EVENT SHALL THE
//  AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//  OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//  SOFTWARE.
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/backend.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, copy_bytes, gui::controls};
use lichenthrope_interface::{Device, MenuFrame};
use lichenthrope_platform::event::{Record, UiEvent, menu_key, ui_event};
use std::cell::Cell;

const SHADERS_BOUND_PROGRAM: usize = 48;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_BLEND_SRC: usize = 4;
const GL_STATE_BLEND_DST: usize = 8;
const GL_STATE_BLEND_ALPHA_SRC: usize = 16;
const GL_STATE_BLEND_ALPHA_DST: usize = 12;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const PAIR_SECOND: usize = 32;
const KEY_STATE_COUNT: usize = 0;
const KEY_STATE_DEPTH: usize = 8;
const PLAYER_INPUT_ENABLED: usize = 0;
const PLAYER_INPUT_REMOTE_CONTROLLED: usize = 1;
const K_ANY_PATH: u32 = 31u32;
const CONTROLLER: i32 = 2i32;
const KEYBOARD: i32 = 1i32;
thread_local! {
    static LAST_SERIAL: Cell<u64> = const { Cell::new(0) };
}
pub(crate) unsafe fn menu_font(heading: bool) -> Ptr {
    unsafe {
        if heading {
            *ffi::global_g_menu_heading_font().cast::<Ptr>()
        } else {
            *ffi::global_g_menu_body_font().cast::<Ptr>()
        }
    }
}

/// Submit the egui meshes through the same graphics state, dynamic
/// vertex ring and texture manager as the scene on both renderers.
pub(crate) unsafe fn draw_interface() {
    unsafe {
        let ([w, h], [sx, sy]) = controls::with(|ui| {
            (
                ui.state.io.display_size,
                ui.state.io.display_framebuffer_scale,
            )
        });
        let fb_width = (w * sx) as i32;
        let fb_height = (h * sy) as i32;
        if (fb_width == 0i32) || (fb_height == 0i32) {
            return;
        }

        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        // What it changes, to restore after
        let last_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let last_state = last_state_storage.create(|dst| {
            copy_bytes(ffi::graphics_current_gl_state(graphics), dst, 20);
        });
        let last_scissor_test: bool = ffi::graphics_scissor_test_enabled(graphics);
        let last_program: i32 = *shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>();
        ffi::graphics_push_viewport(graphics);
        // Render state: alpha-blending enabled, no face culling, no depth testing, scissor enabled
        let state_storage = std::pin::pin!(Storage::<20>::new(None));
        let state = state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *state.add(GL_STATE_BLEND_SRC).cast::<i32>() = 770i32;
        *state.add(GL_STATE_BLEND_DST).cast::<i32>() = 771i32;
        *state.add(GL_STATE_BLEND_ALPHA_SRC).cast::<i32>() = 770i32;
        *state.add(GL_STATE_BLEND_ALPHA_DST).cast::<i32>() = 771i32;
        *state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, state);
        ffi::graphics_set_viewport(graphics, 0i32, 0i32, fb_width, fb_height);
        ffi::graphics_set_scissor_test(graphics, true);
        // Orthographic projection
        let mut matrix = [
            2. / w,
            0.,
            0.,
            0.,
            0.,
            -2. / h,
            0.,
            0.,
            0.,
            0.,
            -1.,
            0.,
            -1.,
            1.,
            0.,
            1.,
        ];
        let ortho_projection = matrix.as_mut_ptr().cast();
        let proj_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj = {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            proj_storage.create(|dst| {
                ffi::reverse_z(
                    dst,
                    tmp.create(|dst| {
                        ffi::glm_make_mat4(dst, ortho_projection);
                    }),
                );
            })
        };
        let shader_id: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"imgui"));
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ProjMtx"));
                }),
                proj,
            );
        }
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(
                layout,
                c_text(c"Position"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                0u64 as u32,
            );
            ffi::vertex_layout_add(
                layout,
                c_text(c"UV"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                8u64 as u32,
            );
            ffi::vertex_layout_add(
                layout,
                c_text(c"Color"),
                0i32 as u32,
                4i32,
                5121i32 as u32,
                1i32 as u8,
                16u64 as u32,
            );
        }
        crate::gui::controls::submit(|frame| {
            use crate::graphics::vboringcontainer::upload;
            let font_texture = ffi::global_g_font_texture();
            for mut update in frame.uploads.drain(..) {
                let [width, height] = update.size.map(|n| n as i32);
                let data = update.rgba.as_mut_ptr().cast();
                if let Some([x, y]) = update.origin {
                    if ffi::texture_ref_valid(font_texture) {
                        crate::graphics::textures::textures_update_region(
                            textures,
                            font_texture,
                            0,
                            x as i32,
                            y as i32,
                            width,
                            height,
                            6408,
                            5121,
                            data,
                        );
                    }
                } else {
                    let temp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        font_texture,
                        temp.create(|dst| {
                            ffi::textures_make_texture(
                                dst, textures, width, height, 6408, 6408, false, data,
                            );
                        }),
                    );
                    ffi::textures_set_texture_name(textures, font_texture, c_text(c"UI glyphs"));
                    for param in [10241, 10240] {
                        ffi::textures_set_sampling_parameter(textures, font_texture, param, 9729);
                    }
                }
            }
            for batch in &frame.batches {
                if batch.indices.is_empty() || batch.vertices.is_empty() {
                    continue;
                }
                let vertices = upload(&batch.vertices, 20);
                let indices = upload(&batch.indices, 4);
                let mut buffers = [vertices.buffer; 3];
                let mut offsets = [i64::from(vertices.offset); 3];
                let mut strides = [20i32; 3];
                ffi::graphics_begin_vertex_layout(
                    graphics,
                    layout,
                    shader_id,
                    7,
                    buffers.as_mut_ptr().cast(),
                    offsets.as_mut_ptr().cast(),
                    strides.as_mut_ptr().cast(),
                    indices.buffer,
                );
                for command in &batch.commands {
                    let clip = command.clip;
                    let x0 = ((clip.min.x * sx).round() as i32).clamp(0, fb_width);
                    let x1 = ((clip.max.x * sx).round() as i32).clamp(0, fb_width);
                    let y0 = ((clip.min.y * sy).round() as i32).clamp(0, fb_height);
                    let y1 = ((clip.max.y * sy).round() as i32).clamp(0, fb_height);
                    if x1 <= x0 || y1 <= y0 {
                        continue;
                    }
                    if let Some(texture) = command.texture {
                        let Some(mut slot) =
                            texture.checked_sub(1).and_then(|i| u32::try_from(i).ok())
                        else {
                            continue;
                        };
                        ffi::textures_bind_texture(textures, (&raw mut slot).cast(), 0);
                    } else if ffi::texture_ref_valid(font_texture) {
                        ffi::textures_bind_texture(textures, font_texture, 0);
                    } else {
                        continue;
                    }
                    ffi::graphics_set_scissor_rect(graphics, x0, fb_height - y1, x1 - x0, y1 - y0);
                    let start = indices.offset as usize + command.first * size_of::<u16>();
                    ffi::graphics_draw_elements(
                        graphics,
                        4,
                        command.count as u32,
                        5123,
                        std::ptr::without_provenance_mut(start),
                    );
                }
                ffi::graphics_end_vertex_layout(graphics);
            }
        });
        // Restore what it changed
        ffi::graphics_pop_viewport(graphics);
        ffi::graphics_set_gl_state(graphics, last_state);
        ffi::graphics_set_scissor_test(graphics, last_scissor_test);
        if last_program >= 0i32 {
            ffi::shaders_set_program(shaders, last_program);
        } else {
            ffi::shaders_no_program(shaders);
        }
    }
}

// LobbyBlocksKeyboardMouse
pub(crate) unsafe fn lobby_blocks_keyboard_mouse() -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        (ffi::online_is_active(online) && ffi::online_lobby_waiting(online))
            && !(ffi::online_can_drive_lobby_menu(
                online,
                ffi::input_local_keyboard_player_index(ffi::input_instance()),
            ))
    }
}

/// The input pump passes one initialized platform record per event.
pub(crate) unsafe fn receive(event: Ptr) {
    let Some(input) = ui_event(unsafe { &*event.cast::<Record>() }) else {
        return;
    };
    if !matches!(input, UiEvent::LostFocus | UiEvent::Key { down: false, .. })
        && unsafe { lobby_blocks_keyboard_mouse() }
    {
        return;
    }
    controls::with(|ui| match input {
        UiEvent::Button(button) => ui.pressed(button),
        UiEvent::Text(text) => ui.state.io.text.push_str(text),
        UiEvent::Wheel(delta) => ui.wheel(delta),
        UiEvent::LostFocus => ui.release_input(),
        UiEvent::Key {
            index,
            down,
            repeat,
            modifiers,
        } => {
            let io = &mut ui.state.io;
            if !repeat && let Some(i) = index {
                io.keys_down[i] = down;
                if i == io.key(13) {
                    super::chat::return_event(down);
                }
            }
            io.key_shift = modifiers & 3 != 0;
            io.key_ctrl = modifiers & 192 != 0;
            io.key_alt = modifiers & 768 != 0;
            io.key_super = modifiers & 3072 != 0;
        }
    });
}
pub(crate) unsafe fn release_texture() {
    unsafe {
        if ffi::texture_ref_valid(ffi::global_g_font_texture()) {
            ffi::texture_ref_clear(ffi::global_g_font_texture());
        }
    }
}

unsafe fn font(file: &'static std::ffi::CStr, size: f32) -> Ptr {
    unsafe {
        let path = std::pin::pin!(Storage::<4108>::new(None));
        let path =
            path.create(|dst| ffi::find_file_path(dst, c_text(file), K_ANY_PATH as i32, false));
        if ffi::path_is_valid(path) {
            let font = ffi::im_font_atlas_add_font_from_file_ttf(
                NULL,
                ffi::path_get_full_path(path),
                size,
            );
            if !font.is_null() {
                return font;
            }
        }
        ffi::im_font_atlas_add_font_default(NULL)
    }
}
pub(crate) unsafe fn init(_window: Ptr) -> bool {
    unsafe {
        ffi::global_g_menu_body_font()
            .cast::<Ptr>()
            .write(font(c"Data/Fonts/Cella.ttf", 22.));
        ffi::global_g_menu_heading_font()
            .cast::<Ptr>()
            .write(font(c"Data/Fonts/edosz.ttf", 28.));
    }
    // Physical USB usages retain the script API's named key indices.
    const SCANS: [u32; 25] = [
        43, 80, 79, 82, 81, 75, 78, 74, 77, 73, 76, 42, 44, 40, 41, 88, 4, 6, 25, 27, 28, 29, 225,
        229, 88,
    ];
    controls::with(|ui| {
        ui.state.io.config_flags |= 3;
        for (key, scan) in ui.state.io.key_map.iter_mut().zip(SCANS) {
            *key = menu_key(lichenthrope_platform::keys::symbol(scan)).map_or(-1, |v| v as i32);
        }
    });
    LAST_SERIAL.set(0);
    true
}
pub(crate) unsafe fn shutdown() {
    unsafe {
        release_texture();
        crate::gui::controls::shutdown();
    }
}

// MenuInputDepth
pub(crate) unsafe fn menu_input_depth(input: Ptr, binding: Ptr) -> f32 {
    unsafe {
        let key_value_storage = std::pin::pin!(Storage::<8>::new(None));
        let key_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            key_value_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    input.add(PLAYER_INPUT_KEY_DOWN),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, binding);
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                key_value,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, input.add(PLAYER_INPUT_KEY_DOWN));
                }),
            ) || (*ffi::rb_tree_const_iterator_get(key_value)
                .add(PAIR_SECOND)
                .add(KEY_STATE_COUNT)
                .cast::<i32>()
                <= 0i32)
        } {
            return 0.0f32;
        }
        let value: f32 = *ffi::rb_tree_const_iterator_get(key_value)
            .add(PAIR_SECOND)
            .add(KEY_STATE_DEPTH)
            .cast::<f32>();
        if value < 0.0f32 {
            0.0f32
        } else {
            if value > 1.0f32 { 1.0f32 } else { value }
        }
    }
}

unsafe fn gather_navigation(frame: &mut MenuFrame) {
    unsafe {
        let devices = ffi::input_instance();
        let online = ffi::online_instance();
        let lobby = ffi::online_lobby_waiting(online);
        let mut actual = ffi::input_get_local_player_input_id(devices, 0);
        if lobby && ffi::online_is_active(online) {
            let candidates = 0..ffi::input_get_num_local_players(devices);
            let allowed = |&i: &u32| ffi::online_can_drive_lobby_menu(online, i as i32);
            let keyboard = ffi::input_local_keyboard_player_index(devices);
            let choose = |seat: i32| {
                ffi::string_variant_assign(
                    ffi::config_get_ref(ffi::global_config(), c_text(c"controller_menu_owner")),
                    seat,
                );
            };
            for local in candidates.clone().filter(allowed) {
                let candidate = ffi::input_get_local_player_input_id(devices, local);
                let serial = ffi::input_get_menu_input_serial(devices, candidate);
                if serial > LAST_SERIAL.get()
                    && (ffi::input_get_menu_input_source(devices, candidate) == CONTROLLER
                        || local as i32 == keyboard)
                {
                    if !frame.ignored {
                        choose(local as i32);
                    }
                    LAST_SERIAL.set(serial);
                }
            }
            let mut owner = crate::internal::config::lookup::integer("controller_menu_owner");
            if !ffi::online_can_drive_lobby_menu(online, owner) {
                let Some(first) = candidates.filter(allowed).next() else {
                    return;
                };
                owner = first as i32;
                choose(owner);
            }
            actual = ffi::input_get_local_player_input_id(devices, owner as u32);
        } else {
            LAST_SERIAL.set(
                LAST_SERIAL
                    .get()
                    .max(ffi::input_get_menu_input_serial(devices, actual)),
            );
        }
        frame.seat = actual;
        frame.device = match ffi::input_get_menu_input_source(devices, actual) {
            CONTROLLER => Device::Controller,
            KEYBOARD => Device::Keyboard,
            _ => Device::Mouse,
        };
        if frame.ignored || frame.device == Device::Mouse {
            return;
        }
        let input = ffi::input_get_controller(devices, actual);
        if input.is_null()
            || !input.add(PLAYER_INPUT_ENABLED).cast::<bool>().read()
            || input
                .add(PLAYER_INPUT_REMOTE_CONTROLLED)
                .cast::<bool>()
                .read()
        {
            return;
        }
        let depth = |name: &'static std::ffi::CStr| menu_input_depth(input, c_text(name));
        if lobby || !ffi::input_get_grab_mouse(devices) {
            frame.scroll = depth(c"menu_scroll_down") - depth(c"menu_scroll_up");
        }
        for (out, name) in frame.navigation.iter_mut().zip([
            c"menu_return",
            c"menu_cancel",
            c"menu_input",
            c"menu_window",
            c"menu_left",
            c"menu_right",
            c"menu_up",
            c"menu_down",
            c"menu_stick_left",
            c"menu_stick_right",
            c"menu_stick_up",
            c"menu_stick_down",
            c"menu_prev_tab",
            c"menu_next_tab",
        ]) {
            *out = depth(name);
        }
        frame.navigation.copy_within(12..14, 14);
    }
}

pub(crate) unsafe fn begin(window: Ptr, ignored: bool) {
    unsafe {
        let mut w = 0i32;
        let mut h = 0i32;
        let mut x = 0i32;
        let mut y = 0i32;
        ffi::sdl_get_window_size(window, (&raw mut w).cast(), (&raw mut h).cast());
        if ffi::use_vulkan() {
            ffi::vk_backend_get_drawable_size(window, (&raw mut x).cast(), (&raw mut y).cast());
        } else {
            ffi::sdl_gl_get_drawable_size(window, (&raw mut x).cast(), (&raw mut y).cast());
        }
        let blocked = lobby_blocks_keyboard_mouse();
        let mut frame = MenuFrame {
            size: [w, h],
            pixels: [x, y],
            tick_ms: ffi::sdl_get_ticks(),
            blocked,
            ignored,
            ..Default::default()
        };
        if !ignored && !blocked {
            let pointer = ffi::read_window_pointer();
            frame.pointer = pointer
                .available
                .then_some([pointer.x as f32, pointer.y as f32]);
            frame.buttons = [1, 4, 2].map(|mask| pointer.buttons & mask != 0);
        }
        gather_navigation(&mut frame);
        controls::with(|ui| ui.prepare_input(frame));
        ffi::im_gui_new_frame();
    }
}
