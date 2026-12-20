//! Graphics/Cursor from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: Cursor.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Singleton graphical cursor.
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
#[path = "bindings/cursor.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const GAME_CURSOR_VISIBLE: usize = 0;
const GAME_CURSOR_M_TEXTURE_REF: usize = 188;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const GAME_CURSOR_M_OFFSET_X: usize = 208;
const GAME_CURSOR_M_OFFSET_Y: usize = 212;
const GAME_CURSOR_M_SIZE: usize = 196;
const GAME_CURSOR_M_ROTATION: usize = 192;
const GAME_CURSOR_DEFAULT_CURSOR_ASSET: usize = 152;
const GAME_CURSOR_M_TYPE: usize = 184;
const GAME_CURSOR_TRANSLATE_CURSOR_ASSET: usize = 136;
const GAME_CURSOR_SCALE_CURSOR_ASSET: usize = 120;
const GAME_CURSOR_ROTATE_CURSOR_ASSET: usize = 104;
const GAME_CURSOR_ROTATE_CIRCLE_CURSOR_ASSET: usize = 88;
const GAME_CURSOR_ADD_CURSOR_ASSET: usize = 72;
const GAME_CURSOR_REMOVE_CURSOR_ASSET: usize = 56;
const GAME_CURSOR_LINK_CURSOR_ASSET: usize = 24;
const GAME_CURSOR_UNLINK_CURSOR_ASSET: usize = 40;
const GAME_CURSOR_HAND_CURSOR_ASSET: usize = 8;
const GAME_CURSOR_EXTERNAL_CURSOR_ASSET: usize = 168;
const DEFAULT_CURSOR: u32 = 0u32;
const TRANSLATE_CURSOR: u32 = 1u32;
const SCALE_CURSOR: u32 = 2u32;
const ROTATE_CURSOR: u32 = 3u32;
const ROTATE_CIRCLE_CURSOR: u32 = 4u32;
const ADD_CURSOR: u32 = 5u32;
const REMOVE_CURSOR: u32 = 6u32;
const LINK_CURSOR: u32 = 7u32;
const UNLINK_CURSOR: u32 = 8u32;
const HAND_CURSOR: u32 = 9u32;
const PX_SRGB: u32 = 1u32;
const PX_NOREDUCE: u32 = 16u32;

// GameCursor::Draw
pub(crate) unsafe extern "C" fn game_cursor_draw(this: Ptr) {
    unsafe {
        if ffi::graphics_media_mode(ffi::graphics_instance()) {
            ffi::ui_show_cursor(true);
            return;
        }
        if !(*this.add(GAME_CURSOR_VISIBLE).cast::<bool>())
            || !(ffi::texture_ref_valid(this.add(GAME_CURSOR_M_TEXTURE_REF)))
        {
            return;
        }
        let mouse_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let mouse_pos = mouse_pos_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        if !ffi::read_window_pointer().menu_position(mouse_pos) {
            return;
        }
        let window_dims: Ptr = ffi::graphics_instance().add(GRAPHICS_WINDOW_DIMS);
        if (((*mouse_pos.wrapping_add(0).cast::<f32>() < (0i32 as f32))
            || (*mouse_pos.wrapping_add(4).cast::<f32>() < (0i32 as f32)))
            || (*mouse_pos.wrapping_add(0).cast::<f32>() >= (*window_dims.cast::<i32>() as f32)))
            || (*mouse_pos.wrapping_add(4).cast::<f32>()
                >= (*window_dims.wrapping_add(4).cast::<i32>() as f32))
        {
            return;
        }
        let draw_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let draw_pos = draw_pos_storage.create(|dst| {
            (view::Components::<3>([
                (*(mouse_pos.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                    + (*this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() as f32)),
                (((*window_dims.wrapping_add(4).cast::<i32>() as f32)
                    - *(mouse_pos.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
                    - (*this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() as f32)),
                0.0f32,
            ]))
            .store(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::textures_draw_texture(
                ffi::textures_instance(),
                tmp_2.create(|dst| {
                    ffi::init_texture_ref(dst, this.add(GAME_CURSOR_M_TEXTURE_REF));
                }),
                tmp_3.create(|dst| {
                    copy_bytes(draw_pos, dst, 12);
                }),
                *this.add(GAME_CURSOR_M_SIZE).cast::<f32>(),
                *this.add(GAME_CURSOR_M_ROTATION).cast::<f32>(),
            );
        }
    }
}

// GameCursor::SetCursor
pub(crate) unsafe extern "C" fn game_cursor_set_cursor(this: Ptr, t: u32) {
    unsafe {
        {
            match t as i32 {
                key if key == (DEFAULT_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_DEFAULT_CURSOR_ASSET))) {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_DEFAULT_CURSOR_ASSET),
                                tmp_2.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/cursor_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_3.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_DEFAULT_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = DEFAULT_CURSOR;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                }
                key if key == (TRANSLATE_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_TRANSLATE_CURSOR_ASSET))) {
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_5 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                            this.add(GAME_CURSOR_TRANSLATE_CURSOR_ASSET),
                             tmp_5.create(|dst|{
                                ffi::asset_manager_load_sync(
                                    dst,
                                     ffi::engine_get_asset_manager(ffi::engine_instance()),
                                     tmp_4.create(|dst|{
                                        ffi::init_basic_string(dst, c_text(c"Data/Textures/Cursors/translate_nocompress.png"));
                                    }),
                                     ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                     0i32 as u32
                                );
                            })
                        );
                        }
                    }
                    {
                        let tmp_6 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_6.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(
                                        this.add(GAME_CURSOR_TRANSLATE_CURSOR_ASSET),
                                    ),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = TRANSLATE_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (SCALE_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_SCALE_CURSOR_ASSET))) {
                        {
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_8 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_SCALE_CURSOR_ASSET),
                                tmp_8.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/scale_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_9 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_9.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_SCALE_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = SCALE_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (ROTATE_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_ROTATE_CURSOR_ASSET))) {
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_11 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_ROTATE_CURSOR_ASSET),
                                tmp_11.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_10.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/rotate_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_12 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_12.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_ROTATE_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = ROTATE_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (ROTATE_CIRCLE_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_ROTATE_CIRCLE_CURSOR_ASSET))) {
                        {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_14 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                            this.add(GAME_CURSOR_ROTATE_CIRCLE_CURSOR_ASSET),
                             tmp_14.create(|dst|{
                                ffi::asset_manager_load_sync(
                                    dst,
                                     ffi::engine_get_asset_manager(ffi::engine_instance()),
                                     tmp_13.create(|dst|{
                                        ffi::init_basic_string(dst, c_text(c"Data/Textures/Cursors/rotate_circle_nocompress.png"));
                                    }),
                                     ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                     0i32 as u32
                                );
                            })
                        );
                        }
                    }
                    {
                        let tmp_15 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_15.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(
                                        this.add(GAME_CURSOR_ROTATE_CIRCLE_CURSOR_ASSET),
                                    ),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = ROTATE_CIRCLE_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 36.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = {
                        let place = this.add(GAME_CURSOR_M_OFFSET_Y);
                        *place.cast::<i32>() = 0i32;
                        *place.cast::<i32>()
                    };
                }
                key if key == (ADD_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_ADD_CURSOR_ASSET))) {
                        {
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_17 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_ADD_CURSOR_ASSET),
                                tmp_17.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_16.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/plus_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_18 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_18.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_ADD_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = ADD_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (REMOVE_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_REMOVE_CURSOR_ASSET))) {
                        {
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_20 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_REMOVE_CURSOR_ASSET),
                                tmp_20.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_19.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/minus_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_21 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_21.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_REMOVE_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = REMOVE_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (LINK_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_LINK_CURSOR_ASSET))) {
                        {
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_23 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_LINK_CURSOR_ASSET),
                                tmp_23.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_22.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/link_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_24 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_24.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_LINK_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = LINK_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (UNLINK_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_UNLINK_CURSOR_ASSET))) {
                        {
                            let tmp_25 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_26 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_UNLINK_CURSOR_ASSET),
                                tmp_26.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_25.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/unlink_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_27 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_27.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_UNLINK_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = UNLINK_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                key if key == (HAND_CURSOR as i32) => {
                    if !(ffi::asset_ref_valid(this.add(GAME_CURSOR_HAND_CURSOR_ASSET))) {
                        {
                            let tmp_28 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_29 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::asset_ref_assign(
                                this.add(GAME_CURSOR_HAND_CURSOR_ASSET),
                                tmp_29.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_28.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"Data/Textures/Cursors/pointer_nocompress.png",
                                                ),
                                            );
                                        }),
                                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                                        0i32 as u32,
                                    );
                                }),
                            );
                        }
                    }
                    {
                        let tmp_30 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(GAME_CURSOR_M_TEXTURE_REF),
                            tmp_30.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(GAME_CURSOR_HAND_CURSOR_ASSET)),
                                );
                            }),
                        );
                    }
                    *this.add(GAME_CURSOR_M_TYPE).cast::<u32>() = HAND_CURSOR;
                    *this.add(GAME_CURSOR_M_SIZE).cast::<f32>() = 32.0f32;
                    *this.add(GAME_CURSOR_M_OFFSET_X).cast::<i32>() = 12i32;
                    *this.add(GAME_CURSOR_M_OFFSET_Y).cast::<i32>() = 15i32;
                }
                _ => {}
            }
        }
    }
}

// GameCursor::SetVisible
pub(crate) unsafe extern "C" fn game_cursor_set_visible(this: Ptr, visible: bool) {
    unsafe {
        *this.add(GAME_CURSOR_VISIBLE).cast::<bool>() = visible;
    }
}

/// # Safety
/// The owner is still live. Drop its asset references while textures and
/// the asset manager can both service the final release.
pub(crate) unsafe fn release_textures(owner: Ptr) {
    for field in [
        GAME_CURSOR_DEFAULT_CURSOR_ASSET,
        GAME_CURSOR_TRANSLATE_CURSOR_ASSET,
        GAME_CURSOR_SCALE_CURSOR_ASSET,
        GAME_CURSOR_ROTATE_CURSOR_ASSET,
        GAME_CURSOR_ROTATE_CIRCLE_CURSOR_ASSET,
        GAME_CURSOR_ADD_CURSOR_ASSET,
        GAME_CURSOR_REMOVE_CURSOR_ASSET,
        GAME_CURSOR_LINK_CURSOR_ASSET,
        GAME_CURSOR_UNLINK_CURSOR_ASSET,
        GAME_CURSOR_HAND_CURSOR_ASSET,
        GAME_CURSOR_EXTERNAL_CURSOR_ASSET,
    ] {
        unsafe { crate::asset::assetref::clear(owner.add(field)) }
    }
}
