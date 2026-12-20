//! GUI/difficulty_hud from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/difficulty_hud.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_SCREEN: usize = 16;
const IM_VEC2_X: usize = 0;
const IM_VEC2_Y: usize = 4;
const RECT_LEFT: usize = 0;
const RECT_TOP: usize = 12;
const RECT_RIGHT: usize = 8;
const RECT_BOTTOM: usize = 4;
const ARRAY_VALUE: u32 = 6u32;
const OBJECT_VALUE: u32 = 7u32;
const K_IN_GAME: u32 = 0u32;
const IM_GUI_COND_ALWAYS: u32 = 1u32;
const IM_GUI_STYLE_VAR_WINDOW_PADDING: u32 = 2u32;
const IM_GUI_STYLE_VAR_WINDOW_BORDER_SIZE: u32 = 4u32;
const IM_GUI_WINDOW_FLAGS_NO_DECORATION: u32 = 43u32;
const IM_GUI_WINDOW_FLAGS_NO_INPUTS: u32 = 786944u32;
const IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS: u32 = 256u32;
const IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING: u32 = 4096u32;
const IM_GUI_WINDOW_FLAGS_NO_BRING_TO_FRONT_ON_FOCUS: u32 = 8192u32;
const IM_GUI_WINDOW_FLAGS_NO_BACKGROUND: u32 = 128u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOCONVERT: u32 = 4u32;
const PX_NOREDUCE: u32 = 16u32;
const K_ANY_PATH: u32 = 31u32;

// DifficultyHUD::(anonymous namespace)::Artwork
pub(crate) unsafe extern "C" fn difficulty_hud_anonymous_namespace_artwork(
    draw: Ptr,
    texture: Ptr,
    a: Ptr,
    b: Ptr,
    color: u32,
) {
    unsafe {
        if !ffi::asset_ref_valid(texture) {
            return;
        }
        ffi::textures_ensure_in_vram(ffi::textures_instance(), texture);
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_image(
                draw,
                ffi::textures_im_gui_texture_id(ffi::textures_instance(), texture),
                a,
                b,
                tmp.create(|dst| {
                    ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                }),
                tmp_2.create(|dst| {
                    ffi::init_im_vec2(dst, 1_f32, 1_f32);
                }),
                color,
            );
        }
    }
}

// DifficultyHUD::(anonymous namespace)::Rect
pub(crate) unsafe extern "C" fn difficulty_hud_anonymous_namespace_rect(
    output: Ptr,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_value(dst, ARRAY_VALUE);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let range2: Ptr = tmp_2.create(|dst| {
                {
                    let items = tmp.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<f32>() = left;
                            *dst.add(4).cast::<f32>() = top;
                            *dst.add(8).cast::<f32>() = right;
                            *dst.add(12).cast::<f32>() = bottom;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 4;
                };
            });
            let mut begin2: Ptr = ffi::initializer_list_begin(range2);
            let end2: Ptr = ffi::initializer_list_end(range2);
            while begin2 != end2 {
                {
                    let value: f32 = *begin2.cast::<f32>();
                    {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                result_2,
                                tmp_3.create(|dst| {
                                    ffi::init_value_2(dst, value as f64);
                                }),
                            );
                        }
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        ffi::init_value_3(output, result_2);
        output
    }
}

// DifficultyHUD::BeginFrame
pub(crate) unsafe extern "C" fn difficulty_hud_begin_frame() {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp.create(|dst| {
                (view::Components::<2>::splat(0.0f32)).store(dst);
            }))
            .store(ffi::global_shop_inset());
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::global_layout(),
                tmp_2.create(|dst| {
                    ffi::init_value(dst, OBJECT_VALUE);
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::global_layout(), c_text(c"drawn")),
                tmp_3.create(|dst| {
                    ffi::init_value_4(dst, false);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::global_layout(), c_text(c"rows")),
                tmp_4.create(|dst| {
                    ffi::init_value(dst, ARRAY_VALUE);
                }),
            );
        }
    }
}

// DifficultyHUD::Inspect
pub(crate) unsafe extern "C" fn difficulty_hud_inspect() -> Ptr {
    unsafe { ffi::global_layout() }
}

// DifficultyHUD::ShopInset
pub(crate) unsafe extern "C" fn difficulty_hud_shop_inset(
    player: u32,
) -> crate::view::Components<2> {
    unsafe {
        if player == *ffi::global_shop_host().cast::<u32>() {
            crate::view::Components::load(ffi::global_shop_inset())
        } else {
            crate::view::Components::splat(0.0)
        }
    }
}

// DifficultyHUD::Dispose
pub(crate) unsafe extern "C" fn difficulty_hud_dispose() {
    unsafe {
        ffi::asset_ref_clear(ffi::global_panel_art());
        ffi::asset_ref_clear(ffi::global_heading_art());
        ffi::basic_string_clear(ffi::global_cached_payload());
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::global_cached_snapshot(),
                tmp.create(|dst| {
                    ffi::init_value_5(dst);
                }),
            );
        }
    }
}

// DifficultyHUD::Draw
pub(crate) unsafe extern "C" fn difficulty_hud_draw(engine: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let scene: Ptr = ffi::engine_get_scene_graph(engine);
        if {
            (((((((((((!(crate::internal::config::lookup::boolean(
                "show_difficulty_readout",
            )) || !crate::gui::controls::initialized())
                || !ffi::engine_is_level_loaded(engine))
                || scene.is_null())
                || (*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
                || (*scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null())
                || ((*((*scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                    .cast::<u32>() as i32)
                    != (K_IN_GAME as i32)))
                || ffi::graphics_media_mode(graphics))
                || *engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
                || (ffi::online_is_active(online)
                    && ((ffi::online_lobby_waiting(online) || ffi::online_lobby_build(online))
                        || ffi::online_build_session(online))))
                || ffi::online_coop_cutscene(online))
                || ffi::online_remote_cutscene_active(online))
                || ffi::level_dialogue_camera_control(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
        } {
            return;
        }
        let mut local_index: i32 = 0i32;
        let mut camera: i32 = 0i32;
        let mut screen: i32 = 1i32;
        let mut host: u32 = 255i32 as u32;
        let mut count: i32 = 1i32;
        if ffi::online_is_active(online) {
            let mut local_host: bool = false;
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2: Ptr = tmp_2.create(|dst| {
                    ffi::online_get_local_player_states(dst, online);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                'cycle_1: while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let player: Ptr = view::cursor(begin2);
                        {
                            if !(ffi::online_is_lobby_host(
                                online,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            )) {
                                break 'body_1;
                            }
                            local_host = true;
                            host = *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            local_index =
                                *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as i32;
                            screen = *player.add(PLAYER_STATE_SCREEN).cast::<i32>();
                            camera = screen.wrapping_sub(1i32);
                            break 'cycle_1;
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
            if !local_host {
                return;
            }
            {
                count = crate::math::scalar::maximum::<u32>(
                    1u32,
                    ffi::online_local_lobby_player_count(online),
                ) as i32;
            }
        }
        // PlayerHasMenu also reports the progression shop, which replaces the personal pause menus.
        let survival_shop: bool =
            ffi::online_is_survival_mode(online) && ffi::friendly_progression_shop_open();
        if (!survival_shop
            && ffi::engine_player_has_menu(
                engine,
                ffi::input_get_local_player_input_id(ffi::input_instance(), local_index as u32),
            ))
            || ffi::level_has_script_focus(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
        {
            return;
        }
        if !ffi::engine_get_split_screen(engine) {
            camera = 0i32;
            count = 1i32;
        }
        let view_storage = std::pin::pin!(Storage::<16>::new(None));
        let view = view_storage.create(|dst| {
            ffi::local_viewports_for_player(dst, camera, count);
        });
        // ImGui positions use logical window coordinates, including on HiDPI displays.
        let width: f32 = crate::gui::controls::display()[0];
        let height: f32 = crate::gui::controls::display()[1];
        let top_left_storage = std::pin::pin!(Storage::<8>::new(None));
        let top_left = top_left_storage.create(|dst| {
            ffi::init_im_vec2(
                dst,
                ffi::std_round(*view.add(RECT_LEFT).cast::<f32>() * width),
                ffi::std_round((1.0f32 - *view.add(RECT_TOP).cast::<f32>()) * height),
            );
        });
        let bottom_right_storage = std::pin::pin!(Storage::<8>::new(None));
        let bottom_right = bottom_right_storage.create(|dst| {
            ffi::init_im_vec2(
                dst,
                ffi::std_round(*view.add(RECT_RIGHT).cast::<f32>() * width),
                ffi::std_round((1.0f32 - *view.add(RECT_BOTTOM).cast::<f32>()) * height),
            );
        });
        let view_width: f32 =
            *bottom_right.add(IM_VEC2_X).cast::<f32>() - *top_left.add(IM_VEC2_X).cast::<f32>();
        let view_height: f32 =
            *bottom_right.add(IM_VEC2_Y).cast::<f32>() - *top_left.add(IM_VEC2_Y).cast::<f32>();
        if (view_width < 180.0f32) || (view_height < 140.0f32) {
            return;
        }
        let payload_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let payload = payload_storage.create(|dst| {
            ffi::online_difficulty_hud_snapshot(dst, online);
        });
        if ffi::std_different(payload, ffi::global_cached_payload()) {
            let incoming_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let incoming = incoming_storage.create(|dst| {
                ffi::init_value_5(dst);
            });
            if !ffi::reader_parse(payload, incoming, false) || !ffi::value_is_object(incoming) {
                return;
            }
            ffi::basic_string_assign(ffi::global_cached_payload(), payload);
            ffi::value_assign(ffi::global_cached_snapshot(), incoming);
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            !(ffi::value_as_bool(tmp_6.create(|dst| {
                ffi::value_get(
                    dst,
                    ffi::global_cached_snapshot(),
                    c_text(c"visible"),
                    tmp_5.create(|dst| {
                        ffi::init_value_4(dst, false);
                    }),
                );
            }))) || !(ffi::value_is_array(ffi::value_at(
                ffi::global_cached_snapshot(),
                c_text(c"lines"),
            )))
        } {
            return;
        }
        let rows_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let rows = rows_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range1: Ptr = ffi::value_at(ffi::global_cached_snapshot(), c_text(c"lines"));
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let row: Ptr = ffi::value_iterator_star(begin1);
                    {
                        if {
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (ffi::value_is_string(row)
                                && !(view::characters(tmp_7.create(|dst| {
                                    ffi::value_as_string(dst, row);
                                }))
                                .is_empty()))
                                && (view::elements::<32>(rows).len() < (7i32 as u64))
                        } {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::vector_push_back(
                                    rows,
                                    tmp_8.create(|dst| {
                                        ffi::value_as_string(dst, row);
                                    }),
                                );
                            }
                        }
                    }
                }
                ffi::value_iterator_next(begin1);
            }
        }
        if view::elements::<32>(rows).is_empty() {
            return;
        }
        let mut body: Ptr = ffi::im_gui_impl_sdl_gl3_menu_font(false);
        let mut heading: Ptr = ffi::im_gui_impl_sdl_gl3_menu_font(true);
        if body.is_null() {
            body = ffi::im_gui_get_font();
        }
        if heading.is_null() {
            heading = body;
        }
        let compact: bool = survival_shop && ((view_width < 1180.0f32) || (view_height < 320.0f32));
        let scale: f32 = {
            crate::math::scalar::maximum::<f32>(
                0.9_f32,
                crate::math::scalar::minimum::<f32>(1.25f32, view_height / 720.0f32),
            )
        };
        let margin: f32 = (if compact { 4.0f32 } else { 16.0f32 }) * scale;
        let padding: f32 = (if compact { 5.0f32 } else { 14.0f32 }) * scale;
        let gap: f32 = (if compact { 2.0f32 } else { 6.0f32 }) * scale;
        let font_size: f32 = (if compact { 17.0f32 } else { 22.0f32 }) * scale;
        let title_size: f32 = (if compact { 19.0f32 } else { 30.0f32 }) * scale;
        let mut panel_width: f32 = {
            crate::math::scalar::minimum::<f32>(540.0f32 * scale, view_width - (2.0f32 * margin))
        };
        if compact {
            // Leave the equipment lists and controller actions room in small or split viewports.
            let next_storage = std::pin::pin!(Storage::<96>::new(None));
            let next = next_storage.zeroed();
            ffi::snprintf(
                next,
                96u64,
                c_text(c"Next wave ~%.1fx  |  Pressure %+.1f%%"),
                ffi::value_as_double(ffi::value_at(
                    ffi::value_at(ffi::global_cached_snapshot(), c_text(c"rating")),
                    c_text(c"next"),
                )),
                100.0f64
                    * ffi::value_as_double(ffi::value_at(
                        ffi::value_at(ffi::global_cached_snapshot(), c_text(c"progression")),
                        c_text(c"pressure"),
                    )),
            );
            let title_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let title = title_storage.create(|dst| {
                ffi::init_basic_string_2(dst, view::elements::<32>(rows).first);
            });
            panel_width = view_width - (2_f32 * margin);
            let summary_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let summary = {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                summary_storage.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_14.create(|dst| {
                            ffi::std_add(dst, title, c_text(c"  |  "));
                        }),
                        next,
                    );
                })
            };
            if {
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                *((tmp_15.create(|dst| {
                    ffi::im_font_calc_text_size_a(
                        dst,
                        heading,
                        title_size,
                        3.402_823_5E38_f32,
                        0i32 as f32,
                        view::characters(summary).first,
                    );
                }))
                .add(IM_VEC2_X))
                .cast::<f32>()
                    <= (panel_width - (2_f32 * padding))
            } {
                {
                    let tmp_16 = std::pin::pin!(Storage::<32>::new({
                        unsafe extern "C" fn destroy_values(base: Ptr) {
                            for i in (0..1).rev() {
                                unsafe { ffi::drop_basic_string(base.add(i * 32)) }
                            }
                        }
                        Some(destroy_values)
                    }));
                    let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::vector_assign(
                        rows,
                        tmp_17.create(|dst| {
                            {
                                let items = tmp_16.create(|dst| {
                                    {
                                        zero_bytes(dst, 32);
                                        ffi::init_basic_string_2(dst.add(0), summary);
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 1;
                            };
                        }),
                    );
                }
            } else {
                {
                    let tmp_18 = std::pin::pin!(Storage::<64>::new({
                        unsafe extern "C" fn destroy_values(base: Ptr) {
                            for i in (0..2).rev() {
                                unsafe { ffi::drop_basic_string(base.add(i * 32)) }
                            }
                        }
                        Some(destroy_values)
                    }));
                    let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::vector_assign(
                        rows,
                        tmp_19.create(|dst| {
                            {
                                let items = tmp_18.create(|dst| {
                                    {
                                        zero_bytes(dst, 64);
                                        ffi::init_basic_string_2(dst.add(0), title);
                                        ffi::init_basic_string(dst.add(32), next);
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 2;
                            };
                        }),
                    );
                }
            }
        } else {
            if survival_shop {
                {
                    panel_width =
                        crate::math::scalar::minimum::<f32>(panel_width, view_width * 0.32_f32);
                }
            }
        }
        let text_width: f32 = panel_width - (2.0f32 * padding);
        let row_heights_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let row_heights = row_heights_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        let mut panel_height: f32 = 2.0f32 * padding;
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<32>(rows).len() {
                {
                    let font: Ptr = if i == (0i32 as u64) { heading } else { body };
                    let size: f32 = if i == (0i32 as u64) {
                        title_size
                    } else {
                        font_size
                    };
                    let mut row_height: f32 = {
                        let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                        *((tmp_21.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                font,
                                size,
                                3.402_823_5E38_f32,
                                text_width,
                                view::characters(view::elements::<32>(rows).get(i)).first,
                            );
                        }))
                        .add(IM_VEC2_Y))
                        .cast::<f32>()
                    };
                    ffi::vector_push_back_2(row_heights, (&raw mut row_height).cast::<u8>());
                    panel_height = panel_height
                        + (row_height
                            + (if i.wrapping_add(1i32 as u64) < view::elements::<32>(rows).len() {
                                gap
                            } else {
                                0.0f32
                            }));
                }
                i = i.wrapping_add(1u64);
            }
        }
        {
            panel_height =
                crate::math::scalar::minimum::<f32>(panel_height, view_height - (2.0f32 * margin));
        }
        let at_storage = std::pin::pin!(Storage::<8>::new(None));
        let at = at_storage.create(|dst| {
            ffi::init_im_vec2(
                dst,
                (*bottom_right.add(IM_VEC2_X).cast::<f32>() - margin) - panel_width,
                if compact {
                    (*bottom_right.add(IM_VEC2_Y).cast::<f32>() - margin) - panel_height
                } else {
                    *top_left.add(IM_VEC2_Y).cast::<f32>() + margin
                },
            );
        });
        let end_storage = std::pin::pin!(Storage::<8>::new(None));
        let end = end_storage.create(|dst| {
            ffi::init_im_vec2(
                dst,
                *at.add(IM_VEC2_X).cast::<f32>() + panel_width,
                *at.add(IM_VEC2_Y).cast::<f32>() + panel_height,
            );
        });
        ffi::im_gui_set_next_window_pos(at, IM_GUI_COND_ALWAYS as i32);
        {
            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_size(
                tmp_23.create(|dst| {
                    ffi::init_im_vec2(dst, panel_width, panel_height);
                }),
                IM_GUI_COND_ALWAYS as i32,
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_push_style_var(
                IM_GUI_STYLE_VAR_WINDOW_PADDING as i32,
                tmp_24.create(|dst| {
                    ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                }),
            );
        }
        ffi::im_gui_push_style_var_2(IM_GUI_STYLE_VAR_WINDOW_BORDER_SIZE as i32, 0.0f32);
        let flags: i32 = (((((IM_GUI_WINDOW_FLAGS_NO_DECORATION as i32)
            | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_BRING_TO_FRONT_ON_FOCUS as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_BACKGROUND as i32);
        if ffi::im_gui_begin(c_text(c"##host_difficulty_conditions"), NULL, flags) {
            if survival_shop {
                *ffi::global_shop_host().cast::<u32>() = host;
                {
                    let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(if compact {
                        tmp_25.create(|dst| {
                            (view::Components::<2>([0.0f32, (panel_height + (2_f32 * margin))]))
                                .store(dst);
                        })
                    } else {
                        tmp_26.create(|dst| {
                            (view::Components::<2>([(panel_width + (2_f32 * margin)), 0.0f32]))
                                .store(dst);
                        })
                    })
                    .store(ffi::global_shop_inset());
                }
                let dock_min_storage = std::pin::pin!(Storage::<8>::new(None));
                let dock_min = dock_min_storage.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        if compact {
                            *top_left.add(IM_VEC2_X).cast::<f32>()
                        } else {
                            *bottom_right.add(IM_VEC2_X).cast::<f32>()
                                - *ffi::global_shop_inset().wrapping_add(0).cast::<f32>()
                        },
                        if compact {
                            *bottom_right.add(IM_VEC2_Y).cast::<f32>()
                                - *ffi::global_shop_inset().wrapping_add(4).cast::<f32>()
                        } else {
                            *top_left.add(IM_VEC2_Y).cast::<f32>()
                        },
                    );
                });
                ffi::im_draw_list_add_rect_filled(
                    ffi::im_gui_get_background_draw_list(),
                    dock_min,
                    bottom_right,
                    (((249i32 as u32).wrapping_shl(24i32 as u32)
                        | (19i32 as u32).wrapping_shl(16i32 as u32))
                        | (21i32 as u32).wrapping_shl(8i32 as u32))
                        | (24i32 as u32).wrapping_shl(0i32 as u32),
                );
                {
                    let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(ffi::global_layout(), c_text(c"shop_inset")),
                        tmp_27.create(|dst| {
                            ffi::init_value(dst, ARRAY_VALUE);
                        }),
                    );
                }
                {
                    let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_append(
                        ffi::value_at(ffi::global_layout(), c_text(c"shop_inset")),
                        tmp_28.create(|dst| {
                            ffi::init_value_2(
                                dst,
                                *ffi::global_shop_inset().wrapping_add(0).cast::<f32>() as f64,
                            );
                        }),
                    );
                }
                {
                    let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_append(
                        ffi::value_at(ffi::global_layout(), c_text(c"shop_inset")),
                        tmp_29.create(|dst| {
                            ffi::init_value_2(
                                dst,
                                *ffi::global_shop_inset().wrapping_add(4).cast::<f32>() as f64,
                            );
                        }),
                    );
                }
            }
            let art_flags: u32 =
                (((PX_NOMIPMAP as i32) | (PX_NOCONVERT as i32)) | (PX_NOREDUCE as i32)) as u32;
            if {
                let tmp_30 = std::pin::pin!(Storage::<4108>::new(None));
                !(ffi::asset_ref_valid(ffi::global_panel_art()))
                    && ffi::path_is_valid(tmp_30.create(|dst| {
                        ffi::find_file_path(
                            dst,
                            c_text(c"Data/Textures/ui/menus/main/black_square.png"),
                            K_ANY_PATH as i32,
                            false,
                        );
                    }))
            } {
                {
                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_32 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        ffi::global_panel_art(),
                        tmp_32.create(|dst| {
                            ffi::asset_manager_load_sync(
                                dst,
                                ffi::engine_get_asset_manager(engine),
                                tmp_31.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Textures/ui/menus/main/black_square.png"),
                                    );
                                }),
                                art_flags,
                                0i32 as u32,
                            );
                        }),
                    );
                }
            }
            if {
                let tmp_33 = std::pin::pin!(Storage::<4108>::new(None));
                !(ffi::asset_ref_valid(ffi::global_heading_art()))
                    && ffi::path_is_valid(tmp_33.create(|dst| {
                        ffi::find_file_path(
                            dst,
                            c_text(c"Data/Textures/ui/menus/main/brushStroke.png"),
                            K_ANY_PATH as i32,
                            false,
                        );
                    }))
            } {
                {
                    let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_35 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        ffi::global_heading_art(),
                        tmp_35.create(|dst| {
                            ffi::asset_manager_load_sync(
                                dst,
                                ffi::engine_get_asset_manager(engine),
                                tmp_34.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Textures/ui/menus/main/brushStroke.png"),
                                    );
                                }),
                                art_flags,
                                0i32 as u32,
                            );
                        }),
                    );
                }
            }
            let draw: Ptr = ffi::im_gui_get_window_draw_list();
            {
                let tmp_36 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_push_clip_rect(
                    draw,
                    tmp_36.create(|dst| {
                        copy_bytes(top_left, dst, 8);
                    }),
                    tmp_37.create(|dst| {
                        copy_bytes(bottom_right, dst, 8);
                    }),
                    true,
                );
            }
            if ffi::asset_ref_valid(ffi::global_panel_art()) {
                ffi::difficulty_hud_anonymous_namespace_artwork(
                    draw,
                    ffi::global_panel_art(),
                    at,
                    end,
                    (((215i32 as u32).wrapping_shl(24i32 as u32)
                        | (255i32 as u32).wrapping_shl(16i32 as u32))
                        | (255i32 as u32).wrapping_shl(8i32 as u32))
                        | (255i32 as u32).wrapping_shl(0i32 as u32),
                );
            } else {
                ffi::im_draw_list_add_rect_filled(
                    draw,
                    at,
                    end,
                    (((215i32 as u32).wrapping_shl(24i32 as u32)
                        | (0i32 as u32).wrapping_shl(16i32 as u32))
                        | (0i32 as u32).wrapping_shl(8i32 as u32))
                        | (0i32 as u32).wrapping_shl(0i32 as u32),
                );
            }
            {
                let tmp_38 = std::pin::pin!(Storage::<8>::new(None));
                ffi::difficulty_hud_anonymous_namespace_artwork(
                    draw,
                    ffi::global_heading_art(),
                    at,
                    tmp_38.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *end.add(IM_VEC2_X).cast::<f32>(),
                            (*at.add(IM_VEC2_Y).cast::<f32>()
                                + *(view::elements::<4>(row_heights).first).cast::<f32>())
                                + (2_f32 * padding),
                        );
                    }),
                    (((255i32 as u32).wrapping_shl(24i32 as u32)
                        | (255i32 as u32).wrapping_shl(16i32 as u32))
                        | (255i32 as u32).wrapping_shl(8i32 as u32))
                        | (255i32 as u32).wrapping_shl(0i32 as u32),
                );
            }
            let mut y: f32 = *at.add(IM_VEC2_Y).cast::<f32>() + padding;
            {
                let mut i_2: u64 = 0i32 as u64;
                'cycle_4: while i_2 < view::elements::<32>(rows).len() {
                    {
                        if (y + *(view::elements::<4>(row_heights).get(i_2)).cast::<f32>())
                            > ((*end.add(IM_VEC2_Y).cast::<f32>() - padding) + 0.5f32)
                        {
                            break 'cycle_4;
                        }
                        let font_2: Ptr = if i_2 == (0i32 as u64) { heading } else { body };
                        let size_2: f32 = if i_2 == (0i32 as u64) {
                            title_size
                        } else {
                            font_size
                        };
                        let color: u32 = if i_2 == (0i32 as u64) {
                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (235i32 as u32).wrapping_shl(16i32 as u32))
                                | (235i32 as u32).wrapping_shl(8i32 as u32))
                                | (235i32 as u32).wrapping_shl(0i32 as u32)
                        } else {
                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (225i32 as u32).wrapping_shl(16i32 as u32))
                                | (225i32 as u32).wrapping_shl(8i32 as u32))
                                | (225i32 as u32).wrapping_shl(0i32 as u32)
                        };
                        {
                            let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_text(
                                draw,
                                font_2,
                                size_2,
                                tmp_39.create(|dst| {
                                    ffi::init_im_vec2(
                                        dst,
                                        *at.add(IM_VEC2_X).cast::<f32>() + padding,
                                        y,
                                    );
                                }),
                                color,
                                view::characters(view::elements::<32>(rows).get(i_2)).first,
                                NULL,
                                text_width,
                            );
                        }
                        {
                            let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at(ffi::global_layout(), c_text(c"rows")),
                                tmp_40.create(|dst| {
                                    ffi::init_value_6(dst, view::elements::<32>(rows).get(i_2));
                                }),
                            );
                        }
                        y = y + (*(view::elements::<4>(row_heights).get(i_2)).cast::<f32>() + gap);
                    }
                    i_2 = i_2.wrapping_add(1u64);
                }
            }
            ffi::im_draw_list_pop_clip_rect(draw);
            {
                let tmp_41 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"drawn")),
                    tmp_41.create(|dst| {
                        ffi::init_value_4(dst, true);
                    }),
                );
            }
            {
                let tmp_42 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"host_player")),
                    tmp_42.create(|dst| {
                        ffi::init_value_7(dst, host);
                    }),
                );
            }
            {
                let tmp_43 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"local_index")),
                    tmp_43.create(|dst| {
                        ffi::init_value_8(dst, local_index);
                    }),
                );
            }
            {
                let tmp_44 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"camera")),
                    tmp_44.create(|dst| {
                        ffi::init_value_8(dst, camera);
                    }),
                );
            }
            {
                let tmp_45 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"screen")),
                    tmp_45.create(|dst| {
                        ffi::init_value_8(dst, screen);
                    }),
                );
            }
            {
                let tmp_46 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"viewport")),
                    tmp_46.create(|dst| {
                        difficulty_hud_anonymous_namespace_rect(
                            dst,
                            *top_left.add(IM_VEC2_X).cast::<f32>(),
                            *top_left.add(IM_VEC2_Y).cast::<f32>(),
                            *bottom_right.add(IM_VEC2_X).cast::<f32>(),
                            *bottom_right.add(IM_VEC2_Y).cast::<f32>(),
                        );
                    }),
                );
            }
            {
                let tmp_47 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"rect")),
                    tmp_47.create(|dst| {
                        difficulty_hud_anonymous_namespace_rect(
                            dst,
                            *at.add(IM_VEC2_X).cast::<f32>(),
                            *at.add(IM_VEC2_Y).cast::<f32>(),
                            *end.add(IM_VEC2_X).cast::<f32>(),
                            *end.add(IM_VEC2_Y).cast::<f32>(),
                        );
                    }),
                );
            }
            {
                let tmp_48 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"body_font_size")),
                    tmp_48.create(|dst| {
                        ffi::init_value_2(dst, font_size as f64);
                    }),
                );
            }
            {
                let tmp_49 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::global_layout(), c_text(c"heading_font_size")),
                    tmp_49.create(|dst| {
                        ffi::init_value_2(dst, title_size as f64);
                    }),
                );
            }
        }
        ffi::im_gui_end();
        ffi::im_gui_pop_style_var(2i32);
    }
}
