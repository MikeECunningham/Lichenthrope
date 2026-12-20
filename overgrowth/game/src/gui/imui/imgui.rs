//! GUI/IMUI/imgui from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: imgui.cpp
//      Developer: Wolfire Games LLC
//    Description: Main class for creating adhoc GUIs as part of the UI tools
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

#[rustfmt::skip]
#[path = "bindings/imgui.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const IMGUI_ELEMENT_COUNT: usize = 16;
const IMGUI_MAIN_OFFSET: usize = 216;
const IMGUI_FOOTER_OFFSET: usize = 220;
const IMGUI_HEADER_HEIGHT: usize = 224;
const IMGUI_FOOTER_HEIGHT: usize = 228;
const IMGUI_MAIN_HEIGHT: usize = 232;
const IMGUI_HEADER_PANEL_GAP: usize = 312;
const IMGUI_FOOTER_PANEL_GAP: usize = 316;
const IMGUI_MAIN_PANEL_GAP: usize = 320;
const IMGUI_PENDING_FG_LAYERS: usize = 324;
const IMGUI_PENDING_BG_LAYERS: usize = 328;
const IMGUI_PENDING_HEADER_HEIGHT: usize = 332;
const IMGUI_PENDING_FOOTER_HEIGHT: usize = 336;
const IMGUI_REF_COUNT: usize = 424;
const IMGUI_GUIID: usize = 428;
const IMGUI_SCREEN_SIZE: usize = 416;
const IMGUI_LAST_UPDATE_TIME: usize = 8;
const IMGUI_NEEDS_RELAYOUT: usize = 20;
const IMGUI_SHOW_GUIDES: usize = 56;
const IMGUI_IMGUI_IMUI_CONTEXT: usize = 464;
const IMGUI_PENDING_HEADER_PANELS: usize = 344;
const IMGUI_PENDING_MAIN_PANELS: usize = 368;
const IMGUI_PENDING_FOOTER_PANELS: usize = 392;
pub(super) const IMGUI_HEADER: usize = 144;
pub(super) const IMGUI_FOOTER: usize = 168;
pub(super) const IMGUI_MAIN: usize = 192;
const SCREEN_METRICS_MAIN_SIZE: usize = 0;
const SCREEN_METRICS_GUI_SPACE: usize = 16;
const IMGUI_FOREGROUNDS: usize = 120;
const IMGUI_BACKGROUNDS: usize = 96;
const IMGUI_MESSAGE_QUEUE: usize = 72;
const IMGUI_REPORTED_ERRORS: usize = 24;
const TIMER_GAME_TIME: usize = 16;
const SCREEN_METRICS_RENDER_OFFSET: usize = 24;
const SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE: usize = 32;
const IMGUI_MOUSE_POSITION: usize = 60;
const SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE: usize = 36;
const IMGUI_LEFT_MOUSE_STATE: usize = 68;
const IMGUI_GUISTATE: usize = 436;
const GUI_STATE_MOUSE_POSITION: usize = 0;
const GUI_STATE_LEFT_MOUSE_STATE: usize = 8;
const IMGUI_MENU_INPUT_PLAYER: usize = 432;
const GUI_STATE_INHERITED_MOUSE_DOWN: usize = 13;
const GUI_STATE_INHERITED_MOUSE_OVER: usize = 12;
const GUI_STATE_CLICK_HANDLED: usize = 20;
const MOUSE: i32 = 0i32;
const K_MOUSE_STILL_UP: u32 = 2u32;
const INFO: u32 = 4u32;

// IMGUI::IMGUI
pub(crate) unsafe fn initialize_imgui_imgui(this: Ptr) {
    unsafe {
        this.write_bytes(0, 472);
        this.cast::<*const ()>().write(observer::TABLE_PTR);
        crate::text::empty(this.add(IMGUI_REPORTED_ERRORS));
        this.add(IMGUI_MENU_INPUT_PLAYER).cast::<i32>().write(-1);
        for offset in VECTORS {
            view::owners::vector(this.add(offset));
        }

        *this.add(IMGUI_ELEMENT_COUNT).cast::<u32>() = 1i32 as u32;
        *this.add(IMGUI_MAIN_OFFSET).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_HEADER_HEIGHT).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_FOOTER_HEIGHT).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_MAIN_HEIGHT).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>() = 0.0f64 as f32;
        *this.add(IMGUI_PENDING_FG_LAYERS).cast::<u32>() = 1i32 as u32;
        *this.add(IMGUI_PENDING_BG_LAYERS).cast::<u32>() = 1i32 as u32;
        *this.add(IMGUI_PENDING_HEADER_HEIGHT).cast::<f32>() = 0.0f32;
        *this.add(IMGUI_PENDING_FOOTER_HEIGHT).cast::<f32>() = 0.0f32;
        *this.add(IMGUI_REF_COUNT).cast::<i32>() = 1i32;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"IMGUI"));
                }),
            );
        }
        {
            let place = ffi::global_guicount();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        *this.add(IMGUI_GUIID).cast::<i32>() = *ffi::global_guicount().cast::<i32>();
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_2.create(|dst| {
                ffi::screen_metrics_get_metrics(ffi::global_screen_metrics()).store(dst);
            }))
            .store(this.add(IMGUI_SCREEN_SIZE));
        }
        *this.add(IMGUI_LAST_UPDATE_TIME).cast::<u64>() = 0i32 as u64;
        *this.add(IMGUI_NEEDS_RELAYOUT).cast::<bool>() = false;
        *this.add(IMGUI_SHOW_GUIDES).cast::<bool>() = false;
        *this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>() = ffi::new_imui_context();
        ffi::imui_context_init(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
        ffi::im_events_register_listener(ffi::global_imevents(), this);
    }
}

// IMGUI::AddRef
pub(crate) unsafe extern "C" fn imgui_add_ref(this: Ptr) {
    unsafe {
        // Increase the reference counter
        {
            let place = this.add(IMGUI_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
    }
}

// IMGUI::Release
pub(crate) unsafe extern "C" fn imgui_release(this: Ptr) {
    unsafe {
        // Decrease ref count and delete if it reaches 0
        if ({
            let place = this.add(IMGUI_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            *place.cast::<i32>()
        } == 0i32)
        {
            ffi::delete_imgui(this);
        }
    }
}

// IMGUI::setBackgroundLayers
pub(crate) unsafe extern "C" fn imgui_set_background_layers(this: Ptr, num_layers: u32) {
    unsafe {
        *this.add(IMGUI_PENDING_BG_LAYERS).cast::<u32>() = num_layers;
    }
}

// IMGUI::setForegroundLayers
pub(crate) unsafe extern "C" fn imgui_set_foreground_layers(this: Ptr, num_layers: u32) {
    unsafe {
        *this.add(IMGUI_PENDING_FG_LAYERS).cast::<u32>() = num_layers;
    }
}

// IMGUI::setHeaderHeight
pub(crate) unsafe extern "C" fn imgui_set_header_height(this: Ptr, header_size: f32) {
    unsafe {
        *this.add(IMGUI_PENDING_HEADER_HEIGHT).cast::<f32>() = header_size;
    }
}

// IMGUI::setFooterHeight
pub(crate) unsafe extern "C" fn imgui_set_footer_height(this: Ptr, footer_size: f32) {
    unsafe {
        *this.add(IMGUI_PENDING_FOOTER_HEIGHT).cast::<f32>() = footer_size;
    }
}

// IMGUI::setHeaderPanels
pub(crate) unsafe extern "C" fn imgui_set_header_panels(
    this: Ptr,
    mut first: f32,
    mut second: f32,
    mut third: f32,
) {
    unsafe {
        if (first as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_HEADER_PANELS),
                (&raw mut first).cast::<u8>(),
            );
        }
        if (second as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_HEADER_PANELS),
                (&raw mut second).cast::<u8>(),
            );
        }
        if (third as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_HEADER_PANELS),
                (&raw mut third).cast::<u8>(),
            );
        }
    }
}

// IMGUI::setMainPanels
pub(crate) unsafe extern "C" fn imgui_set_main_panels(
    this: Ptr,
    mut first: f32,
    mut second: f32,
    mut third: f32,
) {
    unsafe {
        if (first as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_MAIN_PANELS),
                (&raw mut first).cast::<u8>(),
            );
        }
        if (second as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_MAIN_PANELS),
                (&raw mut second).cast::<u8>(),
            );
        }
        if (third as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_MAIN_PANELS),
                (&raw mut third).cast::<u8>(),
            );
        }
    }
}

// IMGUI::setFooterPanels
pub(crate) unsafe extern "C" fn imgui_set_footer_panels(
    this: Ptr,
    mut first: f32,
    mut second: f32,
    third: f32,
) {
    unsafe {
        if (first as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_FOOTER_PANELS),
                (&raw mut first).cast::<u8>(),
            );
        }
        if (second as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_FOOTER_PANELS),
                (&raw mut second).cast::<u8>(),
            );
        }
        if (third as f64) > 0.0f64 {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_FOOTER_PANELS),
                (&raw mut first).cast::<u8>(),
            );
        }
    }
}

// IMGUI::setup
pub(crate) unsafe extern "C" fn imgui_setup(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(IMGUI_HEADER);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let it: Ptr = view::cursor(begin1);
                    {
                        ffi::im_element_release(*it.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = this.add(IMGUI_FOOTER);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let it_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::im_element_release(*it_2.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        {
            let range1_3: Ptr = this.add(IMGUI_MAIN);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let it_3: Ptr = view::cursor(begin1_3);
                    {
                        ffi::im_element_release(*it_3.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        ffi::vector_clear(this.add(IMGUI_HEADER));
        ffi::vector_clear(this.add(IMGUI_FOOTER));
        ffi::vector_clear(this.add(IMGUI_MAIN));
        // Make sure we at least some values
        if view::elements::<4>(this.add(IMGUI_PENDING_MAIN_PANELS)).len() == (0i32 as u64) {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_MAIN_PANELS),
                ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0),
            );
        }
        if view::elements::<4>(this.add(IMGUI_PENDING_HEADER_PANELS)).len() == (0i32 as u64) {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_HEADER_PANELS),
                ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0),
            );
        }
        if view::elements::<4>(this.add(IMGUI_PENDING_FOOTER_PANELS)).len() == (0i32 as u64) {
            ffi::vector_push_back(
                this.add(IMGUI_PENDING_FOOTER_PANELS),
                ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0),
            );
        }
        // Sanity check
        if (*this.add(IMGUI_PENDING_HEADER_HEIGHT).cast::<f32>()
            + *this.add(IMGUI_PENDING_FOOTER_HEIGHT).cast::<f32>())
            > *ffi::global_screen_metrics()
                .add(SCREEN_METRICS_MAIN_SIZE)
                .wrapping_add(4)
                .cast::<f32>()
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Header/footer too large"));
                    }),
                );
            }
        }
        let numbering_storage = std::pin::pin!(Storage::<96>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..3).rev() {
                    unsafe { ffi::drop_basic_string(base.add(i * 32)) }
                }
            }
            Some(destroy_values)
        }));
        let numbering = numbering_storage.create(|dst| {
            {
                zero_bytes(dst, 96);
                ffi::init_basic_string(dst.add(0), c_text(c"0"));
                ffi::init_basic_string(dst.add(32), c_text(c"1"));
                ffi::init_basic_string(dst.add(64), c_text(c"2"));
            };
        });
        // Now build the panels
        if *this.add(IMGUI_PENDING_HEADER_HEIGHT).cast::<f32>() > (0i32 as f32) {
            *this.add(IMGUI_HEADER_HEIGHT).cast::<f32>() =
                *this.add(IMGUI_PENDING_HEADER_HEIGHT).cast::<f32>();
            let mut total_width: f32 = 0i32 as f32;
            // Go through the list of pending panels, create them and total their widths
            let panel_count: i32 = 0i32;
            {
                let range2: Ptr = this.add(IMGUI_PENDING_HEADER_PANELS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let pending_header_panel: Ptr = view::cursor(begin2);
                        {
                            let mut panel: Ptr = {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                                let tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                                ffi::new_im_container(
                                    tmp_3.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"header"),
                                            array_element::<32>(numbering, panel_count as isize),
                                        );
                                    }),
                                    tmp_4.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *pending_header_panel.cast::<f32>(),
                                        );
                                    }),
                                    tmp_5.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *this.add(IMGUI_HEADER_HEIGHT).cast::<f32>(),
                                        );
                                    }),
                                )
                            };
                            ffi::im_container_set_owner_parent(panel, this, NULL);
                            ffi::vector_push_back_2(
                                this.add(IMGUI_HEADER),
                                (&raw mut panel).cast::<u8>(),
                            );
                            total_width = total_width + *pending_header_panel.cast::<f32>();
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            // Sanity check
            if total_width
                > *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
            {
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::im_display_error(
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"GUI Error"));
                        }),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Header panels too wide"));
                        }),
                    );
                }
            }
            // determine the gap size
            if (view::elements::<8>(this.add(IMGUI_HEADER)).len() == (1i32 as u64))
                || (view::elements::<8>(this.add(IMGUI_HEADER)).len() == (3i32 as u64))
            {
                *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>() = (*ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
                    - total_width)
                    / 2_f32;
            } else {
                *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>() = *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
                    - total_width;
            }
        }
        if *this.add(IMGUI_PENDING_FOOTER_HEIGHT).cast::<f32>() > (0i32 as f32) {
            *this.add(IMGUI_FOOTER_HEIGHT).cast::<f32>() =
                *this.add(IMGUI_PENDING_FOOTER_HEIGHT).cast::<f32>();
            let mut total_width_2: f32 = 0i32 as f32;
            // Go through the list of pending panels, create them and total their widths
            let panel_count_2: i32 = 0i32;
            {
                let range2_2: Ptr = this.add(IMGUI_PENDING_FOOTER_PANELS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let pending_footer_panel: Ptr = view::cursor(begin2_2);
                        {
                            let mut panel_2: Ptr = {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_9 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                                let tmp_10 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                                ffi::new_im_container(
                                    tmp_8.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"footer"),
                                            array_element::<32>(numbering, panel_count_2 as isize),
                                        );
                                    }),
                                    tmp_9.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *pending_footer_panel.cast::<f32>(),
                                        );
                                    }),
                                    tmp_10.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *this.add(IMGUI_FOOTER_HEIGHT).cast::<f32>(),
                                        );
                                    }),
                                )
                            };
                            ffi::im_container_set_owner_parent(panel_2, this, NULL);
                            ffi::vector_push_back_2(
                                this.add(IMGUI_FOOTER),
                                (&raw mut panel_2).cast::<u8>(),
                            );
                            total_width_2 = total_width_2 + *pending_footer_panel.cast::<f32>();
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
            // Sanity check
            if total_width_2
                > *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
            {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::im_display_error(
                        tmp_11.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"GUI Error"));
                        }),
                        tmp_12.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Footer panels too wide"));
                        }),
                    );
                }
            }
            // determine the gap size
            if (view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (1i32 as u64))
                || (view::elements::<8>(this.add(IMGUI_MAIN)).len() == (3i32 as u64))
            {
                *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>() = (*ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
                    - total_width_2)
                    / 2_f32;
            } else {
                *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>() = *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
                    - total_width_2;
            }
        }
        *this.add(IMGUI_MAIN_HEIGHT).cast::<f32>() = *ffi::global_screen_metrics()
            .add(SCREEN_METRICS_MAIN_SIZE)
            .wrapping_add(4)
            .cast::<f32>()
            - (*this.add(IMGUI_HEADER_HEIGHT).cast::<f32>()
                + *this.add(IMGUI_FOOTER_HEIGHT).cast::<f32>());
        {
            let mut total_width_3: f32 = 0i32 as f32;
            // Go through the list of pending panels, create them and total their widths
            let panel_count_3: i32 = 0i32;
            {
                let range1_4: Ptr = this.add(IMGUI_PENDING_MAIN_PANELS);
                let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_4 = begin1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1_4).first);
                });
                let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_4 = end1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1_4).last);
                });
                while view::cursor(begin1_4) != view::cursor(end1_4) {
                    {
                        let pending_main_panel: Ptr = view::cursor(begin1_4);
                        {
                            let mut panel_3: Ptr = {
                                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_14 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                                let tmp_15 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                                ffi::new_im_container(
                                    tmp_13.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"main"),
                                            array_element::<32>(numbering, panel_count_3 as isize),
                                        );
                                    }),
                                    tmp_14.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *pending_main_panel.cast::<f32>(),
                                        );
                                    }),
                                    tmp_15.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *this.add(IMGUI_MAIN_HEIGHT).cast::<f32>(),
                                        );
                                    }),
                                )
                            };
                            ffi::im_container_set_owner_parent(panel_3, this, NULL);
                            ffi::vector_push_back_2(
                                this.add(IMGUI_MAIN),
                                (&raw mut panel_3).cast::<u8>(),
                            );
                            total_width_3 = total_width_3 + *pending_main_panel.cast::<f32>();
                        }
                    }
                    view::advance_cursor(begin1_4, 4);
                }
            }
            // Sanity check
            if total_width_3
                > *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
            {
                {
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::im_display_error(
                        tmp_16.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"GUI Error"));
                        }),
                        tmp_17.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Main panels too wide"));
                        }),
                    );
                }
            }
            // determine the gap size for rendering
            if (view::elements::<8>(this.add(IMGUI_MAIN)).len() == (1i32 as u64))
                || (view::elements::<8>(this.add(IMGUI_MAIN)).len() == (3i32 as u64))
            {
                *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>() = (*ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
                    - total_width_3)
                    / 2_f32;
            } else {
                *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>() = *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_MAIN_SIZE)
                    .wrapping_add(0)
                    .cast::<f32>()
                    - total_width_3;
            }
        }
        // setup background layers
        {
            let mut i: u32 = 0i32 as u32;
            while i < *this.add(IMGUI_PENDING_FG_LAYERS).cast::<u32>() {
                {
                    let mut new_container: Ptr = {
                        let tmp_18 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                        let tmp_19 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                        ffi::new_im_container_2(
                            tmp_18.create(|dst| {
                                ffi::init_size_policy(
                                    dst,
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(0)
                                        .cast::<f32>(),
                                );
                            }),
                            tmp_19.create(|dst| {
                                ffi::init_size_policy(
                                    dst,
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(4)
                                        .cast::<f32>(),
                                );
                            }),
                        )
                    };
                    ffi::im_container_set_owner_parent(new_container, this, NULL);
                    ffi::vector_push_back_2(
                        this.add(IMGUI_FOREGROUNDS),
                        (&raw mut new_container).cast::<u8>(),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let mut i_2: u32 = 0i32 as u32;
            while i_2 < *this.add(IMGUI_PENDING_BG_LAYERS).cast::<u32>() {
                {
                    let mut new_container_2: Ptr = {
                        let tmp_20 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                        let tmp_21 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                        ffi::new_im_container_2(
                            tmp_20.create(|dst| {
                                ffi::init_size_policy(
                                    dst,
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(0)
                                        .cast::<f32>(),
                                );
                            }),
                            tmp_21.create(|dst| {
                                ffi::init_size_policy(
                                    dst,
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(4)
                                        .cast::<f32>(),
                                );
                            }),
                        )
                    };
                    ffi::im_container_set_owner_parent(new_container_2, this, NULL);
                    ffi::vector_push_back_2(
                        this.add(IMGUI_BACKGROUNDS),
                        (&raw mut new_container_2).cast::<u8>(),
                    );
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        ffi::imgui_derive_panel_offsets(this);
        ffi::imgui_do_relayout(this);
        *this.add(IMGUI_PENDING_FG_LAYERS).cast::<u32>() = 1i32 as u32;
        *this.add(IMGUI_PENDING_BG_LAYERS).cast::<u32>() = 1i32 as u32;
        *this.add(IMGUI_PENDING_HEADER_HEIGHT).cast::<f32>() = 0.0f32;
        *this.add(IMGUI_PENDING_FOOTER_HEIGHT).cast::<f32>() = 0.0f32;
        ffi::vector_clear_2(this.add(IMGUI_PENDING_HEADER_PANELS));
        ffi::vector_clear_2(this.add(IMGUI_PENDING_FOOTER_PANELS));
        ffi::vector_clear_2(this.add(IMGUI_PENDING_MAIN_PANELS));
    }
}

// IMGUI::derivePanelOffsets
pub(crate) unsafe extern "C" fn imgui_derive_panel_offsets(this: Ptr) {
    unsafe {
        let mut header_end: f32 = 1i32.wrapping_neg() as f32;
        if view::elements::<8>(this.add(IMGUI_HEADER)).len() != (0i32 as u64) {
            header_end = *this.add(IMGUI_HEADER_HEIGHT).cast::<f32>() - 1_f32;
        }
        *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>() = *ffi::global_screen_metrics()
            .add(SCREEN_METRICS_GUI_SPACE)
            .wrapping_add(4)
            .cast::<f32>();
        if view::elements::<8>(this.add(IMGUI_FOOTER)).len() != (0i32 as u64) {
            *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>() = *ffi::global_screen_metrics()
                .add(SCREEN_METRICS_GUI_SPACE)
                .wrapping_add(4)
                .cast::<f32>()
                - *this.add(IMGUI_FOOTER_HEIGHT).cast::<f32>();
        }
        if view::elements::<8>(this.add(IMGUI_MAIN)).len() != (0i32 as u64) {
            // see if we have any space
            if ((*this.add(IMGUI_HEADER_HEIGHT).cast::<f32>()
                + *this.add(IMGUI_FOOTER_HEIGHT).cast::<f32>())
                + *this.add(IMGUI_MAIN_HEIGHT).cast::<f32>())
                < *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_GUI_SPACE)
                    .wrapping_add(4)
                    .cast::<f32>()
            {
                // first center the main panel
                *this.add(IMGUI_MAIN_OFFSET).cast::<f32>() = (*ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_GUI_SPACE)
                    .wrapping_add(4)
                    .cast::<f32>()
                    / 2.0f32)
                    - (*this.add(IMGUI_MAIN_HEIGHT).cast::<f32>() / 2.0f32);
                // now check if we're going over our bounds
                if *this.add(IMGUI_MAIN_OFFSET).cast::<f32>() <= header_end {
                    {
                        let place = this.add(IMGUI_MAIN_OFFSET);
                        *place.cast::<f32>() = *place.cast::<f32>()
                            + ((header_end - *this.add(IMGUI_MAIN_OFFSET).cast::<f32>()) + 1_f32);
                    };
                }
                let main_end: f32 = (*this.add(IMGUI_MAIN_OFFSET).cast::<f32>()
                    + *this.add(IMGUI_MAIN_HEIGHT).cast::<f32>())
                    - 1_f32;
                if main_end >= *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>() {
                    // we can do these two checks independently as we know there's enough room for all three
                    {
                        let place = this.add(IMGUI_MAIN_OFFSET);
                        *place.cast::<f32>() = *place.cast::<f32>()
                            - ((main_end - *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>()) + 1_f32);
                    };
                }
            } else {
                *this.add(IMGUI_MAIN_OFFSET).cast::<f32>() = header_end + 1_f32;
            }
        }
    }
}

// IMGUI::clear
pub(crate) unsafe extern "C" fn imgui_clear(this: Ptr) {
    unsafe {
        let container_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let container_list = container_list_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            tmp_5.create(|dst| {
                ffi::vector_insert(
                    dst,
                    container_list,
                    tmp_2.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(container_list).last);
                            }),
                        );
                    }),
                    tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).first,
                        );
                    }),
                    tmp_4.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).last,
                        );
                    }),
                );
            });
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            tmp_10.create(|dst| {
                ffi::vector_insert(
                    dst,
                    container_list,
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_6.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(container_list).last);
                            }),
                        );
                    }),
                    tmp_8.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).first,
                        );
                    }),
                    tmp_9.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).last,
                        );
                    }),
                );
            });
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            tmp_15.create(|dst| {
                ffi::vector_insert(
                    dst,
                    container_list,
                    tmp_12.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_11.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(container_list).last);
                            }),
                        );
                    }),
                    tmp_13.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(IMGUI_HEADER)).first);
                    }),
                    tmp_14.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(IMGUI_HEADER)).last);
                    }),
                );
            });
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
            tmp_20.create(|dst| {
                ffi::vector_insert(
                    dst,
                    container_list,
                    tmp_17.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_16.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(container_list).last);
                            }),
                        );
                    }),
                    tmp_18.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(IMGUI_FOOTER)).first);
                    }),
                    tmp_19.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(IMGUI_FOOTER)).last);
                    }),
                );
            });
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
            tmp_25.create(|dst| {
                ffi::vector_insert(
                    dst,
                    container_list,
                    tmp_22.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_21.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(container_list).last);
                            }),
                        );
                    }),
                    tmp_23.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(IMGUI_MAIN)).first);
                    }),
                    tmp_24.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(IMGUI_MAIN)).last);
                    }),
                );
            });
        }
        ffi::vector_clear(this.add(IMGUI_BACKGROUNDS));
        ffi::vector_clear(this.add(IMGUI_FOREGROUNDS));
        ffi::vector_clear(this.add(IMGUI_HEADER));
        ffi::vector_clear(this.add(IMGUI_FOOTER));
        ffi::vector_clear(this.add(IMGUI_MAIN));
        {
            let mut i: i32 = (view::elements::<8>(container_list).len() as i32).wrapping_sub(1i32);
            while i >= 0i32 {
                {
                    ffi::im_element_release(
                        *(view::elements::<8>(container_list).get(i as u64)).cast::<Ptr>(),
                    );
                }
                i = i.wrapping_sub(1i32);
            }
        }
        {
            let range1: Ptr = this.add(IMGUI_MESSAGE_QUEUE);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i_2: Ptr = view::cursor(begin1);
                    {
                        crate::gui::imui::message::release_message(*i_2.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::vector_clear_3(this.add(IMGUI_MESSAGE_QUEUE));
    }
}

// IMGUI::setGuides
pub(crate) unsafe extern "C" fn imgui_set_guides(this: Ptr, setting: bool) {
    unsafe {
        *this.add(IMGUI_SHOW_GUIDES).cast::<bool>() = setting;
    }
}

// IMGUI::onRelayout
pub(crate) unsafe extern "C" fn imgui_on_relayout(this: Ptr) {
    unsafe {
        // Record this
        *this.add(IMGUI_NEEDS_RELAYOUT).cast::<bool>() = true;
    }
}

// IMGUI::reportError
pub(crate) unsafe extern "C" fn imgui_report_error(this: Ptr, new_error: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_add_assign(
                this.add(IMGUI_REPORTED_ERRORS),
                tmp.create(|dst| {
                    ffi::std_add_2(dst, new_error, c_text(c"\x0a"));
                }),
            );
        }
    }
}

// IMGUI::receiveMessage
pub(crate) unsafe extern "C" fn imgui_receive_message(this: Ptr, message: Ptr) {
    unsafe {
        let mut message_copy: Ptr = crate::gui::imui::message::duplicate(message);
        ffi::vector_push_back_3(
            this.add(IMGUI_MESSAGE_QUEUE),
            (&raw mut message_copy).cast::<u8>(),
        );
        crate::gui::imui::message::release_message(message);
    }
}

// IMGUI::getMessageQueueSize
pub(crate) unsafe extern "C" fn imgui_get_message_queue_size(this: Ptr) -> u32 {
    unsafe { view::elements::<8>(this.add(IMGUI_MESSAGE_QUEUE)).len() as u32 }
}

// IMGUI::getNextMessage
pub(crate) unsafe extern "C" fn imgui_get_next_message(this: Ptr) -> Ptr {
    unsafe {
        // Again, I'm aware this isn't very efficient, but we're only dealing with at most
        // a half dozen of these a frame
        let message: Ptr = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            *(view::cursor(tmp.create(|dst| {
                view::set_pointer(
                    dst,
                    view::elements::<8>(this.add(IMGUI_MESSAGE_QUEUE)).first,
                );
            })))
            .cast::<Ptr>()
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            tmp_4.create(|dst| {
                ffi::vector_erase(
                    dst,
                    this.add(IMGUI_MESSAGE_QUEUE),
                    tmp_3.create(|dst| {
                        ffi::init_normal_iterator_2(
                            dst,
                            tmp_2.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<8>(this.add(IMGUI_MESSAGE_QUEUE)).first,
                                );
                            }),
                        );
                    }),
                );
            });
        }
        message
    }
}

// IMGUI::getBackgroundLayer
pub(crate) unsafe extern "C" fn imgui_get_background_layer(this: Ptr, layer_num: u32) -> Ptr {
    unsafe {
        if (layer_num as u64) >= view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).len() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Unknown background layer "));
                    }),
                );
            }
            return NULL;
        }
        let container: Ptr =
            *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer_num as u64)).cast::<Ptr>();
        ffi::im_element_add_ref(container);
        container
    }
}

// IMGUI::getForegroundLayer
pub(crate) unsafe extern "C" fn imgui_get_foreground_layer(this: Ptr, layer_num: u32) -> Ptr {
    unsafe {
        if (layer_num as u64) >= view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).len() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Unknown foreground layer "));
                    }),
                );
            }
            return NULL;
        }
        let container: Ptr =
            *(view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).get(layer_num as u64)).cast::<Ptr>();
        ffi::im_element_add_ref(container);
        container
    }
}

// IMGUI::doRelayout
pub(crate) unsafe extern "C" fn imgui_do_relayout(this: Ptr) {
    unsafe {
        let mut relayout_count: i32 = 0i32;
        while *this.add(IMGUI_NEEDS_RELAYOUT).cast::<bool>() {
            relayout_count = relayout_count.wrapping_add(1i32);
            // clear the error string
            ffi::basic_string_assign(this.add(IMGUI_REPORTED_ERRORS), c_text(c""));
            *this.add(IMGUI_NEEDS_RELAYOUT).cast::<bool>() = false;
            {
                let mut layer: i32 = (view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).len()
                    as i32)
                    .wrapping_sub(1i32);
                while layer >= 0i32 {
                    {
                        ffi::im_container_do_relayout(
                            *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer as u64))
                                .cast::<Ptr>(),
                        );
                    }
                    layer = layer.wrapping_sub(1i32);
                }
            }
            {
                let range2: Ptr = this.add(IMGUI_HEADER);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let it: Ptr = view::cursor(begin2);
                        {
                            ffi::im_container_do_relayout(*it.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let range2_2: Ptr = this.add(IMGUI_FOOTER);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let it_2: Ptr = view::cursor(begin2_2);
                        {
                            ffi::im_container_do_relayout(*it_2.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            {
                let range2_3: Ptr = this.add(IMGUI_MAIN);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let it_3: Ptr = view::cursor(begin2_3);
                        {
                            ffi::im_container_do_relayout(*it_3.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2_3, 8);
                }
            }
            {
                let range2_4: Ptr = this.add(IMGUI_FOREGROUNDS);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let foreground: Ptr = view::cursor(begin2_4);
                        {
                            ffi::im_container_do_relayout(*foreground.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2_4, 8);
                }
            }
        }
    }
}

// IMGUI::update
pub(crate) unsafe extern "C" fn imgui_update(this: Ptr) {
    unsafe {
        // Do relayout as necessary
        ffi::imgui_do_relayout(this);
        // If we haven't updated yet, set the time
        if *this.add(IMGUI_LAST_UPDATE_TIME).cast::<u64>() == (0i32 as u64) {
            *this.add(IMGUI_LAST_UPDATE_TIME).cast::<u64>() =
                (*ffi::global_ui_timer().add(TIMER_GAME_TIME).cast::<f32>() * 1000_f32) as u64;
        }
        // Calculate the delta time
        let delta: u64 = ((*ffi::global_ui_timer().add(TIMER_GAME_TIME).cast::<f32>() * 1000_f32)
            as u64)
            .wrapping_sub(*this.add(IMGUI_LAST_UPDATE_TIME).cast::<u64>());
        // Update the time
        *this.add(IMGUI_LAST_UPDATE_TIME).cast::<u64>() =
            (*ffi::global_ui_timer().add(TIMER_GAME_TIME).cast::<f32>() * 1000_f32) as u64;
        // Get the input from the engine
        ffi::imui_context_update_controls(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
        let engine_mouse_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let engine_mouse_pos = engine_mouse_pos_storage.create(|dst| {
            ffi::imui_context_get_mouse_position(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>())
                .store(dst);
        });
        // Translate to GUISpace
        *this.add(IMGUI_MOUSE_POSITION).wrapping_add(0).cast::<f32>() =
            (*engine_mouse_pos.wrapping_add(0).cast::<f32>()
                - *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_RENDER_OFFSET)
                    .wrapping_add(0)
                    .cast::<f32>())
                / *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE)
                    .cast::<f32>();
        *this.add(IMGUI_MOUSE_POSITION).wrapping_add(4).cast::<f32>() =
            ((ffi::screen_metrics_get_screen_height(ffi::global_screen_metrics())
                - *engine_mouse_pos.wrapping_add(4).cast::<f32>())
                + *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_RENDER_OFFSET)
                    .wrapping_add(4)
                    .cast::<f32>())
                / *ffi::global_screen_metrics()
                    .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
                    .cast::<f32>();
        *this.add(IMGUI_LEFT_MOUSE_STATE).cast::<u32>() = ffi::imui_context_get_left_mouse_state(
            *this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>(),
        );
        // Fill in our GUI structure
        view::Components::<2>::load(this.add(IMGUI_MOUSE_POSITION))
            .store(this.add(IMGUI_GUISTATE).add(GUI_STATE_MOUSE_POSITION));
        *this
            .add(IMGUI_GUISTATE)
            .add(GUI_STATE_LEFT_MOUSE_STATE)
            .cast::<u32>() = *this.add(IMGUI_LEFT_MOUSE_STATE).cast::<u32>();
        if (*this.add(IMGUI_MENU_INPUT_PLAYER).cast::<i32>() >= 0i32)
            && (ffi::input_get_menu_input_source(
                ffi::input_instance(),
                *this.add(IMGUI_MENU_INPUT_PLAYER).cast::<i32>(),
            ) != MOUSE)
        {
            // A parked pointer must stop hovering or dragging when navigation takes over.
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>::splat(-(1.0E+5f32))).store(dst);
                }))
                .store(this.add(IMGUI_GUISTATE).add(GUI_STATE_MOUSE_POSITION));
            }
            *this
                .add(IMGUI_GUISTATE)
                .add(GUI_STATE_LEFT_MOUSE_STATE)
                .cast::<u32>() = K_MOUSE_STILL_UP;
        }
        *this
            .add(IMGUI_GUISTATE)
            .add(GUI_STATE_INHERITED_MOUSE_DOWN)
            .cast::<bool>() = false;
        *this
            .add(IMGUI_GUISTATE)
            .add(GUI_STATE_INHERITED_MOUSE_OVER)
            .cast::<bool>() = false;
        *this
            .add(IMGUI_GUISTATE)
            .add(GUI_STATE_CLICK_HANDLED)
            .cast::<bool>() = false;
        // Do relayout as necessary
        ffi::imgui_do_relayout(this);
        let draw_offset_storage = std::pin::pin!(Storage::<8>::new(None));
        let draw_offset = draw_offset_storage.create(|dst| {
            (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
        });
        // update the backgrounds
        {
            let mut layer: i32 =
                (view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).len() as i32).wrapping_sub(1i32);
            while layer >= 0i32 {
                {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_2.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                }
                layer = layer.wrapping_sub(1i32);
            }
        }
        if view::elements::<8>(this.add(IMGUI_HEADER)).len() == (1i32 as u64) {
            *draw_offset.wrapping_add(0).cast::<f32>() =
                *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>();
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_container_update(
                    *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64)).cast::<Ptr>(),
                    delta,
                    tmp_3.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    this.add(IMGUI_GUISTATE),
                );
            }
        } else {
            if view::elements::<8>(this.add(IMGUI_HEADER)).len() == (2i32 as u64) {
                {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_update(
                        *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64))
                            .cast::<Ptr>(),
                        delta,
                        tmp_4.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        this.add(IMGUI_GUISTATE),
                    );
                }
                *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                    *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64)).cast::<Ptr>(),
                ) + *this
                    .add(IMGUI_HEADER_PANEL_GAP)
                    .cast::<f32>();
                {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_update(
                        *(view::elements::<8>(this.add(IMGUI_HEADER)).get(1i32 as u64))
                            .cast::<Ptr>(),
                        delta,
                        tmp_5.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        this.add(IMGUI_GUISTATE),
                    );
                }
            } else {
                if view::elements::<8>(this.add(IMGUI_HEADER)).len() == (3i32 as u64) {
                    {
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_6.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_7.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(2i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_8.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                }
            }
        }
        *draw_offset.wrapping_add(0).cast::<f32>() = 0i32 as f32;
        *draw_offset.wrapping_add(4).cast::<f32>() = *this.add(IMGUI_MAIN_OFFSET).cast::<f32>();
        if view::elements::<8>(this.add(IMGUI_MAIN)).len() == (1i32 as u64) {
            *draw_offset.wrapping_add(0).cast::<f32>() =
                *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>();
            {
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_container_update(
                    *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                    delta,
                    tmp_9.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    this.add(IMGUI_GUISTATE),
                );
            }
        } else {
            if view::elements::<8>(this.add(IMGUI_MAIN)).len() == (2i32 as u64) {
                {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_update(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                        delta,
                        tmp_10.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        this.add(IMGUI_GUISTATE),
                    );
                }
                *draw_offset.wrapping_add(0).cast::<f32>() =
                    ffi::im_element_get_size_x(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                    ) + *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>();
                {
                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_update(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(1i32 as u64)).cast::<Ptr>(),
                        delta,
                        tmp_11.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        this.add(IMGUI_GUISTATE),
                    );
                }
            } else {
                if view::elements::<8>(this.add(IMGUI_MAIN)).len() == (3i32 as u64) {
                    {
                        let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_12.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                    ) + *this
                        .add(IMGUI_MAIN_PANEL_GAP)
                        .cast::<f32>();
                    {
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_MAIN)).get(1i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_13.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(1i32 as u64)).cast::<Ptr>(),
                    ) + *this
                        .add(IMGUI_MAIN_PANEL_GAP)
                        .cast::<f32>();
                    {
                        let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_MAIN)).get(2i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_14.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                }
            }
        }
        *draw_offset.wrapping_add(0).cast::<f32>() = 0i32 as f32;
        *draw_offset.wrapping_add(4).cast::<f32>() = *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>();
        if view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (1i32 as u64) {
            *draw_offset.wrapping_add(0).cast::<f32>() =
                *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>();
            {
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_container_update(
                    *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64)).cast::<Ptr>(),
                    delta,
                    tmp_15.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    this.add(IMGUI_GUISTATE),
                );
            }
        } else {
            if view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (2i32 as u64) {
                {
                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_update(
                        *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64))
                            .cast::<Ptr>(),
                        delta,
                        tmp_16.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        this.add(IMGUI_GUISTATE),
                    );
                }
                *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                    *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64)).cast::<Ptr>(),
                ) + *this
                    .add(IMGUI_FOOTER_PANEL_GAP)
                    .cast::<f32>();
                {
                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_update(
                        *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(1i32 as u64))
                            .cast::<Ptr>(),
                        delta,
                        tmp_17.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        this.add(IMGUI_GUISTATE),
                    );
                }
            } else {
                if view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (3i32 as u64) {
                    {
                        let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_18.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_19.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(2i32 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_20.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                }
            }
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_21.create(|dst| {
                (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
            }))
            .store(draw_offset);
        }
        // update the backgrounds
        {
            let mut layer_2: i32 =
                (view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).len() as i32).wrapping_sub(1i32);
            while layer_2 >= 0i32 {
                {
                    {
                        let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_update(
                            *(view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).get(layer_2 as u64))
                                .cast::<Ptr>(),
                            delta,
                            tmp_22.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            this.add(IMGUI_GUISTATE),
                        );
                    }
                }
                layer_2 = layer_2.wrapping_sub(1i32);
            }
        }
        // See if this triggered any relayout events
        ffi::imgui_do_relayout(this);
        // If we've got here and still have an error, report it
        if ffi::std_different(this.add(IMGUI_REPORTED_ERRORS), c_text(c"")) {
            {
                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp_23.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    this.add(IMGUI_REPORTED_ERRORS),
                );
            }
        }
    }
}

// IMGUI::doScreenResize
pub(crate) unsafe extern "C" fn imgui_do_screen_resize(this: Ptr) {
    unsafe {
        ffi::screen_metrics_check_metrics(
            ffi::global_screen_metrics(),
            this.add(IMGUI_SCREEN_SIZE),
        );
        // All the font sizes will likely have changed
        ffi::imui_context_clear_text_atlases(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
        // Move our panels around (if necessary)
        ffi::imgui_derive_panel_offsets(this);
        // We need to inform the elements
        {
            let mut layer: i32 =
                (view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).len() as i32).wrapping_sub(1i32);
            while layer >= 0i32 {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                        let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                        ffi::im_container_set_size_policy(
                            *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer as u64))
                                .cast::<Ptr>(),
                            tmp.create(|dst| {
                                ffi::init_size_policy(
                                    dst,
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(0)
                                        .cast::<f32>(),
                                );
                            }),
                            tmp_2.create(|dst| {
                                ffi::init_size_policy(
                                    dst,
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(4)
                                        .cast::<f32>(),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_set_size(
                            *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer as u64))
                                .cast::<Ptr>(),
                            tmp_3.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(0)
                                        .cast::<f32>(),
                                    *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GUI_SPACE)
                                        .wrapping_add(4)
                                        .cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    ffi::im_container_do_screen_resize(
                        *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer as u64))
                            .cast::<Ptr>(),
                    );
                }
                layer = layer.wrapping_sub(1i32);
            }
        }
        {
            let range1: Ptr = this.add(IMGUI_HEADER);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let it: Ptr = view::cursor(begin1);
                    {
                        ffi::im_container_do_screen_resize(*it.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = this.add(IMGUI_FOOTER);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let it_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::im_container_do_screen_resize(*it_2.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        {
            let range1_3: Ptr = this.add(IMGUI_MAIN);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let it_3: Ptr = view::cursor(begin1_3);
                    {
                        ffi::im_container_do_screen_resize(*it_3.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        {
            let range1_4: Ptr = this.add(IMGUI_FOREGROUNDS);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                {
                    let foreground: Ptr = view::cursor(begin1_4);
                    {
                        // reset the size
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                            let tmp_5 =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                            ffi::im_container_set_size_policy(
                                *foreground.cast::<Ptr>(),
                                tmp_4.create(|dst| {
                                    ffi::init_size_policy(
                                        dst,
                                        *ffi::global_screen_metrics()
                                            .add(SCREEN_METRICS_GUI_SPACE)
                                            .wrapping_add(0)
                                            .cast::<f32>(),
                                    );
                                }),
                                tmp_5.create(|dst| {
                                    ffi::init_size_policy(
                                        dst,
                                        *ffi::global_screen_metrics()
                                            .add(SCREEN_METRICS_GUI_SPACE)
                                            .wrapping_add(4)
                                            .cast::<f32>(),
                                    );
                                }),
                            );
                        }
                        ffi::im_container_do_screen_resize(*foreground.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1_4, 8);
            }
        }
        ffi::imgui_do_relayout(this);
    }
}

// IMGUI::render
pub(crate) unsafe extern "C" fn imgui_render(this: Ptr) {
    unsafe {
        let origin_storage = std::pin::pin!(Storage::<8>::new(None));
        let origin = origin_storage.create(|dst| {
            (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
        });
        // render the backgrounds
        {
            let mut layer: i32 =
                (view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).len() as i32).wrapping_sub(1i32);
            while layer >= 0i32 {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(layer as u64))
                                .cast::<Ptr>(),
                            tmp.create(|dst| {
                                copy_bytes(origin, dst, 8);
                            }),
                            tmp_2.create(|dst| {
                                copy_bytes(origin, dst, 8);
                            }),
                            tmp_3.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    ffi::imui_context_render(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
                }
                layer = layer.wrapping_sub(1i32);
            }
        }
        // render the main content
        let draw_offset_storage = std::pin::pin!(Storage::<8>::new(None));
        let draw_offset = draw_offset_storage.create(|dst| {
            (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
        });
        if view::elements::<8>(this.add(IMGUI_HEADER)).len() == (1i32 as u64) {
            *draw_offset.wrapping_add(0).cast::<f32>() =
                *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>();
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_container_render(
                    *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64)).cast::<Ptr>(),
                    tmp_4.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_5.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_6.create(|dst| {
                        (view::Components::<2>([
                            *ffi::global_undefinedsize().cast::<f32>(),
                            *ffi::global_undefinedsize().cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                );
            }
        } else {
            if view::elements::<8>(this.add(IMGUI_HEADER)).len() == (2i32 as u64) {
                {
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_render(
                        *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64))
                            .cast::<Ptr>(),
                        tmp_7.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_8.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_9.create(|dst| {
                            (view::Components::<2>([
                                *ffi::global_undefinedsize().cast::<f32>(),
                                *ffi::global_undefinedsize().cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                }
                *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                    *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64)).cast::<Ptr>(),
                ) + *this
                    .add(IMGUI_HEADER_PANEL_GAP)
                    .cast::<f32>();
                {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_render(
                        *(view::elements::<8>(this.add(IMGUI_HEADER)).get(1i32 as u64))
                            .cast::<Ptr>(),
                        tmp_10.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_11.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_12.create(|dst| {
                            (view::Components::<2>([
                                *ffi::global_undefinedsize().cast::<f32>(),
                                *ffi::global_undefinedsize().cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                }
            } else {
                if view::elements::<8>(this.add(IMGUI_HEADER)).len() == (3i32 as u64) {
                    {
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                            tmp_13.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_14.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_15.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                            tmp_16.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_17.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_18.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_HEADER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_HEADER)).get(2i32 as u64))
                                .cast::<Ptr>(),
                            tmp_19.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_20.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_21.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                }
            }
        }
        *draw_offset.wrapping_add(0).cast::<f32>() = 0i32 as f32;
        *draw_offset.wrapping_add(4).cast::<f32>() = *this.add(IMGUI_MAIN_OFFSET).cast::<f32>();
        if view::elements::<8>(this.add(IMGUI_MAIN)).len() == (1i32 as u64) {
            *draw_offset.wrapping_add(0).cast::<f32>() =
                *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>();
            {
                let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_container_render(
                    *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                    tmp_22.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_23.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_24.create(|dst| {
                        (view::Components::<2>([
                            *ffi::global_undefinedsize().cast::<f32>(),
                            *ffi::global_undefinedsize().cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                );
            }
        } else {
            if view::elements::<8>(this.add(IMGUI_MAIN)).len() == (2i32 as u64) {
                {
                    let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_render(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                        tmp_25.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_26.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_27.create(|dst| {
                            (view::Components::<2>([
                                *ffi::global_undefinedsize().cast::<f32>(),
                                *ffi::global_undefinedsize().cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                }
                *draw_offset.wrapping_add(0).cast::<f32>() =
                    ffi::im_element_get_size_x(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                    ) + *this.add(IMGUI_MAIN_PANEL_GAP).cast::<f32>();
                {
                    let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_render(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(1i32 as u64)).cast::<Ptr>(),
                        tmp_28.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_29.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_30.create(|dst| {
                            (view::Components::<2>([
                                *ffi::global_undefinedsize().cast::<f32>(),
                                *ffi::global_undefinedsize().cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                }
            } else {
                if view::elements::<8>(this.add(IMGUI_MAIN)).len() == (3i32 as u64) {
                    {
                        let tmp_31 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_33 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64))
                                .cast::<Ptr>(),
                            tmp_31.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_32.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_33.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(0i32 as u64)).cast::<Ptr>(),
                    ) + *this
                        .add(IMGUI_MAIN_PANEL_GAP)
                        .cast::<f32>();
                    {
                        let tmp_34 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_35 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_36 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_MAIN)).get(1i32 as u64))
                                .cast::<Ptr>(),
                            tmp_34.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_35.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_36.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                        *(view::elements::<8>(this.add(IMGUI_MAIN)).get(1i32 as u64)).cast::<Ptr>(),
                    ) + *this
                        .add(IMGUI_MAIN_PANEL_GAP)
                        .cast::<f32>();
                    {
                        let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_38 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_MAIN)).get(2i32 as u64))
                                .cast::<Ptr>(),
                            tmp_37.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_38.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_39.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                }
            }
        }
        *draw_offset.wrapping_add(0).cast::<f32>() = 0i32 as f32;
        *draw_offset.wrapping_add(4).cast::<f32>() = *this.add(IMGUI_FOOTER_OFFSET).cast::<f32>();
        if view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (1i32 as u64) {
            *draw_offset.wrapping_add(0).cast::<f32>() =
                *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>();
            {
                let tmp_40 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_41 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_42 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_container_render(
                    *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64)).cast::<Ptr>(),
                    tmp_40.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_41.create(|dst| {
                        copy_bytes(draw_offset, dst, 8);
                    }),
                    tmp_42.create(|dst| {
                        (view::Components::<2>([
                            *ffi::global_undefinedsize().cast::<f32>(),
                            *ffi::global_undefinedsize().cast::<f32>(),
                        ]))
                        .store(dst);
                    }),
                );
            }
        } else {
            if view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (2i32 as u64) {
                {
                    let tmp_43 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_44 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_render(
                        *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64))
                            .cast::<Ptr>(),
                        tmp_43.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_44.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_45.create(|dst| {
                            (view::Components::<2>([
                                *ffi::global_undefinedsize().cast::<f32>(),
                                *ffi::global_undefinedsize().cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                }
                *draw_offset.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(
                    *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64)).cast::<Ptr>(),
                ) + *this
                    .add(IMGUI_FOOTER_PANEL_GAP)
                    .cast::<f32>();
                {
                    let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_47 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_48 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_container_render(
                        *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(1i32 as u64))
                            .cast::<Ptr>(),
                        tmp_46.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_47.create(|dst| {
                            copy_bytes(draw_offset, dst, 8);
                        }),
                        tmp_48.create(|dst| {
                            (view::Components::<2>([
                                *ffi::global_undefinedsize().cast::<f32>(),
                                *ffi::global_undefinedsize().cast::<f32>(),
                            ]))
                            .store(dst);
                        }),
                    );
                }
            } else {
                if view::elements::<8>(this.add(IMGUI_FOOTER)).len() == (3i32 as u64) {
                    {
                        let tmp_49 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_50 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_51 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                            tmp_49.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_50.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_51.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(0i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_53 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_54 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                            tmp_52.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_53.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_54.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                    *draw_offset.wrapping_add(0).cast::<f32>() =
                        ffi::im_element_get_size_x(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(1i32 as u64))
                                .cast::<Ptr>(),
                        ) + *this.add(IMGUI_FOOTER_PANEL_GAP).cast::<f32>();
                    {
                        let tmp_55 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_56 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_57 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_container_render(
                            *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(2i32 as u64))
                                .cast::<Ptr>(),
                            tmp_55.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_56.create(|dst| {
                                copy_bytes(draw_offset, dst, 8);
                            }),
                            tmp_57.create(|dst| {
                                (view::Components::<2>([
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                    *ffi::global_undefinedsize().cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                }
            }
        }
        ffi::imui_context_render(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
        // render the foregrounds
        {
            let range1: Ptr = this.add(IMGUI_FOREGROUNDS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let foreground: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_58 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_59 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_60 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_container_render(
                                *foreground.cast::<Ptr>(),
                                tmp_58.create(|dst| {
                                    copy_bytes(origin, dst, 8);
                                }),
                                tmp_59.create(|dst| {
                                    copy_bytes(origin, dst, 8);
                                }),
                                tmp_60.create(|dst| {
                                    (view::Components::<2>([
                                        *ffi::global_undefinedsize().cast::<f32>(),
                                        *ffi::global_undefinedsize().cast::<f32>(),
                                    ]))
                                    .store(dst);
                                }),
                            );
                        }
                        ffi::imui_context_render(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::imui_context_render(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
    }
}

// IMGUI::drawBox
pub(crate) unsafe extern "C" fn imgui_draw_box(
    this: Ptr,
    mut box_pos: crate::view::Components<2>,
    mut box_size: crate::view::Components<2>,
    mut box_color: crate::view::Components<4>,
    z_order: i32,
    should_clip: bool,
    mut current_clip_pos: crate::view::Components<2>,
    mut current_clip_size: crate::view::Components<2>,
) {
    let box_pos = (&raw mut box_pos).cast::<u8>();
    let box_size = (&raw mut box_size).cast::<u8>();
    let box_color = (&raw mut box_color).cast::<u8>();
    let current_clip_pos = (&raw mut current_clip_pos).cast::<u8>();
    let current_clip_size = (&raw mut current_clip_size).cast::<u8>();
    unsafe {
        let box_image_storage = std::pin::pin!(Storage::<120>::new(Some(ffi::drop_imui_image)));
        let box_image = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            box_image_storage.create(|dst| {
                ffi::init_imui_image(
                    dst,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Data/Textures/ui/whiteblock.tga"));
                    }),
                );
            })
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::imui_renderable_set_position(
                box_image,
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    (view::Components::<3>([
                        *box_pos.wrapping_add(0).cast::<f32>(),
                        *box_pos.wrapping_add(4).cast::<f32>(),
                        (z_order as f32),
                    ]))
                    .store(dst);
                })),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::imui_renderable_set_color(
                box_image,
                crate::view::Components::<4>::load(tmp_3.create(|dst| {
                    copy_bytes(box_color, dst, 16);
                })),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::imui_image_set_render_size(
                box_image,
                crate::view::Components::<2>::load(tmp_4.create(|dst| {
                    (view::Components::<2>([
                        *box_size.wrapping_add(0).cast::<f32>(),
                        *box_size.wrapping_add(4).cast::<f32>(),
                    ]))
                    .store(dst);
                })),
            );
        }
        if (should_clip
            && (*current_clip_size.wrapping_add(0).cast::<f32>()
                != *ffi::global_undefinedsize().cast::<f32>()))
            && (*current_clip_size.wrapping_add(4).cast::<f32>()
                != *ffi::global_undefinedsize().cast::<f32>())
        {
            let screen_clip_pos_storage = std::pin::pin!(Storage::<8>::new(None));
            let screen_clip_pos = {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                screen_clip_pos_storage.create(|dst| {
                    ffi::screen_metrics_gui_to_screen(
                        ffi::global_screen_metrics(),
                        crate::view::Components::<2>::load(tmp_5.create(|dst| {
                            copy_bytes(current_clip_pos, dst, 8);
                        })),
                    )
                    .store(dst);
                })
            };
            let screen_clip_size_storage = std::pin::pin!(Storage::<8>::new(None));
            let screen_clip_size = screen_clip_size_storage.create(|dst| {
                (view::Components::<2>([
                    ((*current_clip_size.wrapping_add(0).cast::<f32>()
                        * *ffi::global_screen_metrics()
                            .add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE)
                            .cast::<f32>())
                        + 0.5f32),
                    ((*current_clip_size.wrapping_add(4).cast::<f32>()
                        * *ffi::global_screen_metrics()
                            .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
                            .cast::<f32>())
                        + 0.5f32),
                ]))
                .store(dst);
            });
            {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                ffi::imui_renderable_set_clipping(
                    box_image,
                    crate::view::Components::<2>::load(tmp_6.create(|dst| {
                        (view::Components::<2>([
                            *screen_clip_pos.wrapping_add(0).cast::<f32>(),
                            *screen_clip_pos.wrapping_add(4).cast::<f32>(),
                        ]))
                        .store(dst);
                    })),
                    crate::view::Components::<2>::load(tmp_7.create(|dst| {
                        (view::Components::<2>([
                            *screen_clip_size.wrapping_add(0).cast::<f32>(),
                            *screen_clip_size.wrapping_add(4).cast::<f32>(),
                        ]))
                        .store(dst);
                    })),
                );
            }
        }
        ffi::imui_context_queue_image(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>(), box_image);
    }
}

// IMGUI::findElement
pub(crate) unsafe extern "C" fn imgui_find_element(this: Ptr, element_name: Ptr) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(IMGUI_HEADER);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let it: Ptr = view::cursor(begin1);
                    {
                        let found_element: Ptr =
                            ffi::im_container_find_element(*it.cast::<Ptr>(), element_name);
                        if found_element != NULL {
                            ffi::im_element_add_ref(found_element);
                            return found_element;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = this.add(IMGUI_FOOTER);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let it_2: Ptr = view::cursor(begin1_2);
                    {
                        let found_element_2: Ptr =
                            ffi::im_container_find_element(*it_2.cast::<Ptr>(), element_name);
                        if found_element_2 != NULL {
                            ffi::im_element_add_ref(found_element_2);
                            return found_element_2;
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        {
            let range1_3: Ptr = this.add(IMGUI_MAIN);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let it_3: Ptr = view::cursor(begin1_3);
                    {
                        let found_element_3: Ptr =
                            ffi::im_container_find_element(*it_3.cast::<Ptr>(), element_name);
                        if found_element_3 != NULL {
                            ffi::im_element_add_ref(found_element_3);
                            return found_element_3;
                        }
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        NULL
    }
}

// IMGUI::getUniqueName
pub(crate) unsafe extern "C" fn imgui_get_unique_name(
    output: Ptr,
    this: Ptr,
    type_value: Ptr,
) -> Ptr {
    unsafe {
        {
            let place = this.add(IMGUI_ELEMENT_COUNT);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1i32 as u32);
        };
        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let oss = oss_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        ffi::basic_ostream_append(
            ffi::std_append(oss, type_value),
            *this.add(IMGUI_ELEMENT_COUNT).cast::<u32>(),
        );
        ffi::basic_ostringstream_str(output, oss);
        output
    }
}

// IMGUI::clense
pub(crate) unsafe extern "C" fn imgui_clense(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(IMGUI_BACKGROUNDS));
        ffi::vector_clear(this.add(IMGUI_FOREGROUNDS));
        ffi::vector_clear(this.add(IMGUI_HEADER));
        ffi::vector_clear(this.add(IMGUI_FOOTER));
        ffi::vector_clear(this.add(IMGUI_MAIN));
    }
}

// IMGUI::~IMGUI
pub(crate) unsafe extern "C" fn destroy_imgui_imgui(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"IMGUI"));
                }),
            );
        }
        ffi::imgui_clear(this);
        ffi::delete_imui_context(*this.add(IMGUI_IMGUI_IMUI_CONTEXT).cast::<Ptr>());
        ffi::im_events_de_register_listener(ffi::global_imevents(), this);
        ffi::im_events_trigger_destroyed(ffi::global_imevents(), this);
        for offset in VECTORS.into_iter().rev() {
            view::owners::free(this.add(offset));
        }
        crate::text::destroy(this.add(IMGUI_REPORTED_ERRORS));
        super::im_events::listener::initialize(this);
    }
}

// IMGUI::DestroyedIMElement
pub(crate) unsafe extern "C" fn imgui_destroyed_im_element(this: Ptr, element: Ptr) {
    unsafe {
        {
            let mut i: i32 = (view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IMGUI_BACKGROUNDS)).get(i as u64))
                        .cast::<Ptr>()
                        == element
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase_2(
                                    dst,
                                    this.add(IMGUI_BACKGROUNDS),
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                this.add(IMGUI_BACKGROUNDS),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                i = i.wrapping_sub(1i32);
            }
        }
        {
            let mut i_2: i32 = (view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i_2 >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IMGUI_FOREGROUNDS)).get(i_2 as u64))
                        .cast::<Ptr>()
                        == element
                    {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_8.create(|dst| {
                                ffi::vector_erase_2(
                                    dst,
                                    this.add(IMGUI_FOREGROUNDS),
                                    tmp_7.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_6.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp_5.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                this.add(IMGUI_FOREGROUNDS),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i_2 as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                i_2 = i_2.wrapping_sub(1i32);
            }
        }
        {
            let mut i_3: i32 = (view::elements::<8>(this.add(IMGUI_HEADER)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i_3 >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IMGUI_HEADER)).get(i_3 as u64)).cast::<Ptr>()
                        == element
                    {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_12.create(|dst| {
                                ffi::vector_erase_2(
                                    dst,
                                    this.add(IMGUI_HEADER),
                                    tmp_11.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_10.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp_9.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                this.add(IMGUI_HEADER),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i_3 as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                i_3 = i_3.wrapping_sub(1i32);
            }
        }
        {
            let mut i_4: i32 = (view::elements::<8>(this.add(IMGUI_FOOTER)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i_4 >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IMGUI_FOOTER)).get(i_4 as u64)).cast::<Ptr>()
                        == element
                    {
                        {
                            crate::logging::Line::new(INFO, b"__", b"imgui.cpp", 1091)
                                .bytes(b"Removing footer ")
                                .pointer((element) as *mut u8)
                                .newline();
                        }
                        {
                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_17.create(|dst| {
                                ffi::vector_erase_2(
                                    dst,
                                    this.add(IMGUI_FOOTER),
                                    tmp_16.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_15.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp_14.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                this.add(IMGUI_FOOTER),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i_4 as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                i_4 = i_4.wrapping_sub(1i32);
            }
        }
        {
            let mut i_5: i32 =
                (view::elements::<8>(this.add(IMGUI_MAIN)).len()).wrapping_sub(1i32 as u64) as i32;
            while i_5 >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IMGUI_MAIN)).get(i_5 as u64)).cast::<Ptr>()
                        == element
                    {
                        {
                            crate::logging::Line::new(INFO, b"__", b"imgui.cpp", 1098)
                                .bytes(b"Removing main ")
                                .pointer((element) as *mut u8)
                                .newline();
                        }
                        {
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_22.create(|dst| {
                                ffi::vector_erase_2(
                                    dst,
                                    this.add(IMGUI_MAIN),
                                    tmp_21.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_20.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp_19.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                this.add(IMGUI_MAIN),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i_5 as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                i_5 = i_5.wrapping_sub(1i32);
            }
        }
    }
}

// IMGUI::DestroyedIMGUI
pub(crate) unsafe extern "C" fn imgui_destroyed_imgui(_this: Ptr, _imgui: Ptr) {
    {}
}

const VECTORS: [usize; 12] = [
    IMGUI_MESSAGE_QUEUE,
    IMGUI_BACKGROUNDS,
    IMGUI_FOREGROUNDS,
    IMGUI_HEADER,
    IMGUI_FOOTER,
    IMGUI_MAIN,
    240,
    264,
    288, // header, footer and main panel width arrays
    IMGUI_PENDING_HEADER_PANELS,
    IMGUI_PENDING_MAIN_PANELS,
    IMGUI_PENDING_FOOTER_PANELS,
];
mod observer {
    use super::{
        delete, destroy_imgui_imgui, imgui_clense, imgui_destroyed_im_element,
        imgui_destroyed_imgui,
    };
    crate::class::derived_class!("5IMGUI","15IMEventListener";
        imgui_destroyed_im_element,imgui_destroyed_imgui,imgui_clense,destroy_imgui_imgui,delete);
    pub(super) const TABLE_PTR: *const () = VIRTUALS;
}
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        destroy_imgui_imgui(p);
        view::allocations::delete_scalar::<472>(p)
    }
}
