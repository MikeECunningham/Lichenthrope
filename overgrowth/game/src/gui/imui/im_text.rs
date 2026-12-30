//! GUI/IMUI/im_text from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_text.cpp
//      Developer: Wolfire Games LLC
//    Description: Text element class for creating adhoc GUIs as part of the
//                 UI tools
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
#[path = "bindings/im_text.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const IM_TEXT_FONT_OBJ_DIRTY: usize = 568;
const IM_TEXT_FONT_OBJ_INIT: usize = 569;
const IM_TEXT_FONT_SETUP: usize = 576;
const IM_TEXT_TEXT: usize = 640;
const IM_TEXT_SCREEN_FONT_SIZE: usize = 672;
const IM_TEXT_SCREEN_SIZE: usize = 676;
const IM_ELEMENT_OWNER: usize = 160;
const SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE: usize = 36;
const FONT_SETUP_SIZE: usize = 32;
const FONT_SETUP_FONT_NAME: usize = 0;
const IM_TEXT_IMUI_TEXT: usize = 392;
const IMGUI_IMGUI_IMUI_CONTEXT: usize = 464;
const FONT_SETUP_SHADOWED: usize = 56;
const FONT_SETUP_ROTATION: usize = 52;
const SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE: usize = 32;
const FONT_SETUP_COLOR: usize = 36;
const IM_ELEMENT_SHOW: usize = 320;
const IM_ELEMENT_PADDING_L: usize = 48;
const IM_ELEMENT_PADDING_U: usize = 40;
const IM_ELEMENT_DRAW_DISPLACEMENT: usize = 24;
const IM_ELEMENT_IS_COLOR_EFFECTED: usize = 356;
const IM_ELEMENT_EFFECT_COLOR: usize = 340;
const IM_ELEMENT_COLOR: usize = 324;
const IM_ELEMENT_SHOULD_CLIP: usize = 321;
const K_SMALL_LOWERCASE: u32 = 1u32;
const K_TEXT_SHADOW: u32 = 1u32;

// IMText::IMText
pub(crate) unsafe fn initialize_im_text_im_text_2(this: Ptr, _name: Ptr) {
    unsafe {
        super::im_element::initialize_im_element_im_element(this, _name);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 296);

        super::imui::renderable::empty_text(this.add(IM_TEXT_IMUI_TEXT));
        super::style::default_font(this.add(IM_TEXT_FONT_SETUP));
        crate::text::empty(this.add(IM_TEXT_TEXT));

        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_text_get_element_type_name(dst, this);
                }),
            );
        }
    }
}

// IMText::getElementTypeName
pub(crate) unsafe extern "C" fn im_text_get_element_type_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, c_text(c"Text"));
        output
    }
}

// IMText::IMText
pub(crate) unsafe fn initialize_im_text_im_text_3(
    this: Ptr,
    text: Ptr,
    font_name: Ptr,
    font_size: i32,
    tint: crate::view::Components<4>,
) {
    unsafe {
        super::im_element::initialize_unnamed(this);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 296);

        super::imui::renderable::empty_text(this.add(IM_TEXT_IMUI_TEXT));
        super::style::default_font(this.add(IM_TEXT_FONT_SETUP));
        crate::text::empty(this.add(IM_TEXT_TEXT));

        let color: Ptr = (&raw const tint).cast_mut().cast();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_text_get_element_type_name(dst, this);
                }),
            );
        }
        ffi::im_text_set_text(this, text);
        ffi::im_text_set_font_by_name(this, font_name, font_size);
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_color(
                this,
                tmp_2.create(|dst| {
                    copy_bytes(color, dst, 16);
                }),
            );
        }
    }
}

// IMText::IMText
pub(crate) unsafe fn initialize_im_text_im_text_4(this: Ptr, text: Ptr, font_setup: Ptr) {
    unsafe {
        super::im_element::initialize_unnamed(this);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 296);

        super::imui::renderable::empty_text(this.add(IM_TEXT_IMUI_TEXT));
        super::style::default_font(this.add(IM_TEXT_FONT_SETUP));
        crate::text::empty(this.add(IM_TEXT_TEXT));

        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_text_get_element_type_name(dst, this);
                }),
            );
        }
        ffi::im_text_set_text(this, text);
        {
            let tmp_2 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_font_setup)));
            ffi::im_text_set_font(
                this,
                tmp_2.create(|dst| {
                    ffi::init_font_setup(dst, font_setup);
                }),
            );
        }
    }
}

// IMText::updateEngineTextObject
pub(crate) unsafe extern "C" fn im_text_update_engine_text_object(this: Ptr) {
    unsafe {
        // only bother if we have text, an owner and we haven't done it yet
        if (ffi::std_different(this.add(IM_TEXT_TEXT), c_text(c""))
            && (*this.add(IM_ELEMENT_OWNER).cast::<Ptr>() != NULL))
            && *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>()
        {
            // update the actual screen resize
            *this.add(IM_TEXT_SCREEN_FONT_SIZE).cast::<i32>() = (*ffi::global_screen_metrics()
                .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
                .cast::<f32>()
                * (*this
                    .add(IM_TEXT_FONT_SETUP)
                    .add(FONT_SETUP_SIZE)
                    .cast::<i32>() as f32))
                as i32;
            // get a new text object
            let mut flags: i32 = 0i32;
            if ffi::std_equal(
                this.add(IM_TEXT_FONT_SETUP).add(FONT_SETUP_FONT_NAME),
                c_text(c"edosz"),
            ) {
                flags = K_SMALL_LOWERCASE as i32;
            }
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<176>::new(Some(ffi::drop_imui_text)));
                ffi::imui_text_assign(
                    this.add(IM_TEXT_IMUI_TEXT),
                    tmp_3.create(|dst| {
                        ffi::imui_context_make_text(
                            dst,
                            *((*this.add(IM_ELEMENT_OWNER).cast::<Ptr>())
                                .add(IMGUI_IMGUI_IMUI_CONTEXT))
                            .cast::<Ptr>(),
                            tmp_2.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"Data/Fonts/"),
                                            this.add(IM_TEXT_FONT_SETUP).add(FONT_SETUP_FONT_NAME),
                                        );
                                    }),
                                    c_text(c".ttf"),
                                );
                            }),
                            *this.add(IM_TEXT_SCREEN_FONT_SIZE).cast::<i32>(),
                            flags,
                        );
                    }),
                );
            }
            *this.add(IM_TEXT_FONT_OBJ_INIT).cast::<bool>() = true;
            // update its attributes
            ffi::imui_text_set_text(this.add(IM_TEXT_IMUI_TEXT), this.add(IM_TEXT_TEXT));
            if *this
                .add(IM_TEXT_FONT_SETUP)
                .add(FONT_SETUP_SHADOWED)
                .cast::<bool>()
            {
                ffi::imui_text_set_render_flags(this.add(IM_TEXT_IMUI_TEXT), K_TEXT_SHADOW as i32);
            }
            ffi::imui_text_set_rotation(
                this.add(IM_TEXT_IMUI_TEXT),
                *this
                    .add(IM_TEXT_FONT_SETUP)
                    .add(FONT_SETUP_ROTATION)
                    .cast::<f32>(),
            );
            // ask the engine for the text dimensions
            let bounding_box_storage = std::pin::pin!(Storage::<8>::new(None));
            let bounding_box = bounding_box_storage.create(|dst| {
                ffi::imui_text_get_bounding_box_dimensions(dst, this.add(IM_TEXT_IMUI_TEXT));
            });
            *this.add(IM_TEXT_SCREEN_SIZE).wrapping_add(0).cast::<f32>() =
                *bounding_box.wrapping_add(0).cast::<f32>() + 0.5f32;
            *this.add(IM_TEXT_SCREEN_SIZE).wrapping_add(4).cast::<f32>() =
                *bounding_box.wrapping_add(4).cast::<f32>() + 0.5f32;
            let new_size_storage = std::pin::pin!(Storage::<8>::new(None));
            let new_size = new_size_storage.create(|dst| {
                (view::Components::<2>([
                    ((*this.add(IM_TEXT_SCREEN_SIZE).wrapping_add(0).cast::<f32>()
                        / *ffi::global_screen_metrics()
                            .add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE)
                            .cast::<f32>())
                        + 0.5f32),
                    ((*this.add(IM_TEXT_SCREEN_SIZE).wrapping_add(4).cast::<f32>()
                        / *ffi::global_screen_metrics()
                            .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
                            .cast::<f32>())
                        + 0.5f32),
                ]))
                .store(dst);
            });
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_size(
                    this,
                    tmp_4.create(|dst| {
                        copy_bytes(new_size, dst, 8);
                    }),
                );
            }
            *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = false;
            ffi::im_element_on_relayout(this);
        }
    }
}

// IMText::doRelayout
pub(crate) unsafe extern "C" fn im_text_do_relayout(this: Ptr) {
    unsafe {
        if *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() {
            ffi::im_text_update_engine_text_object(this);
        }
    }
}

// IMText::doScreenResize
pub(crate) unsafe extern "C" fn im_text_do_screen_resize(this: Ptr) {
    unsafe {
        *this.add(IM_TEXT_SCREEN_FONT_SIZE).cast::<i32>() = (*ffi::global_screen_metrics()
            .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
            .cast::<f32>()
            * (*this
                .add(IM_TEXT_FONT_SETUP)
                .add(FONT_SETUP_SIZE)
                .cast::<i32>() as f32))
            as i32;
        *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = true;
    }
}

// IMText::setFont
pub(crate) unsafe extern "C" fn im_text_set_font(this: Ptr, font_setup: Ptr) {
    unsafe {
        ffi::font_setup_assign(this.add(IM_TEXT_FONT_SETUP), font_setup);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_color(
                this,
                tmp.create(|dst| {
                    copy_bytes(this.add(IM_TEXT_FONT_SETUP).add(FONT_SETUP_COLOR), dst, 16);
                }),
            );
        }
        *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = true;
    }
}

// IMText::setFontByName
pub(crate) unsafe extern "C" fn im_text_set_font_by_name(
    this: Ptr,
    font_name: Ptr,
    font_size: i32,
) {
    unsafe {
        ffi::basic_string_assign(
            this.add(IM_TEXT_FONT_SETUP).add(FONT_SETUP_FONT_NAME),
            font_name,
        );
        *this
            .add(IM_TEXT_FONT_SETUP)
            .add(FONT_SETUP_SIZE)
            .cast::<i32>() = font_size;
        *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = true;
    }
}

// IMText::setText
pub(crate) unsafe extern "C" fn im_text_set_text(this: Ptr, text: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(IM_TEXT_TEXT), text);
        *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = true;
    }
}

// IMText::getText
pub(crate) unsafe extern "C" fn im_text_get_text(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, this.add(IM_TEXT_TEXT));
        output
    }
}

// IMText::setShadowed
pub(crate) unsafe extern "C" fn im_text_set_shadowed(this: Ptr, should_shadow: bool) {
    unsafe {
        *this
            .add(IM_TEXT_FONT_SETUP)
            .add(FONT_SETUP_SHADOWED)
            .cast::<bool>() = should_shadow;
        *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = true;
    }
}

// IMText::setRotation
pub(crate) unsafe extern "C" fn im_text_set_rotation(this: Ptr, rotation: f32) {
    unsafe {
        *this
            .add(IM_TEXT_FONT_SETUP)
            .add(FONT_SETUP_ROTATION)
            .cast::<f32>() = rotation;
        *this.add(IM_TEXT_FONT_OBJ_DIRTY).cast::<bool>() = true;
    }
}

// IMText::getRotation
pub(crate) unsafe extern "C" fn im_text_get_rotation(this: Ptr) -> f32 {
    unsafe {
        *this
            .add(IM_TEXT_FONT_SETUP)
            .add(FONT_SETUP_ROTATION)
            .cast::<f32>()
    }
}

// IMText::update
pub(crate) unsafe extern "C" fn im_text_update(
    this: Ptr,
    delta: u64,
    mut draw_offset: crate::view::Components<2>,
    guistate: Ptr,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_update(
                this,
                delta,
                crate::view::Components::<2>::load(tmp.create(|dst| {
                    copy_bytes(draw_offset, dst, 8);
                })),
                guistate,
            );
        }
        // update the text object, if any
        ffi::im_text_update_engine_text_object(this);
    }
}

// IMText::render
pub(crate) unsafe extern "C" fn im_text_render(
    this: Ptr,
    mut draw_offset: crate::view::Components<2>,
    mut current_clip_pos: crate::view::Components<2>,
    mut current_clip_size: crate::view::Components<2>,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    let current_clip_pos = (&raw mut current_clip_pos).cast::<u8>();
    let current_clip_size = (&raw mut current_clip_size).cast::<u8>();
    unsafe {
        // Make sure we're supposed draw (and have something to draw)
        if (*this.add(IM_ELEMENT_SHOW).cast::<bool>()
            && ffi::std_different(this.add(IM_TEXT_TEXT), c_text(c"")))
            && *this.add(IM_TEXT_FONT_OBJ_INIT).cast::<bool>()
        {
            let gui_render_pos_storage = std::pin::pin!(Storage::<8>::new(None));
            let gui_render_pos = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                gui_render_pos_storage.create(|dst| {
                    ffi::vec2_add(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::vec2_add(
                                dst,
                                draw_offset,
                                tmp.create(|dst| {
                                    (view::Components::<2>([
                                        *this.add(IM_ELEMENT_PADDING_L).cast::<f32>(),
                                        *this.add(IM_ELEMENT_PADDING_U).cast::<f32>(),
                                    ]))
                                    .store(dst);
                                }),
                            );
                        }),
                        this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                    );
                })
            };
            let screen_render_pos_storage = std::pin::pin!(Storage::<8>::new(None));
            let screen_render_pos = {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                screen_render_pos_storage.create(|dst| {
                    ffi::screen_metrics_gui_to_screen(
                        ffi::global_screen_metrics(),
                        crate::view::Components::<2>::load(tmp_3.create(|dst| {
                            copy_bytes(gui_render_pos, dst, 8);
                        })),
                    )
                    .store(dst);
                })
            };
            {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                ffi::imui_renderable_set_position(
                    this.add(IM_TEXT_IMUI_TEXT),
                    crate::view::Components::<3>::load(tmp_4.create(|dst| {
                        (view::Components::<3>([
                            *screen_render_pos.wrapping_add(0).cast::<f32>(),
                            *screen_render_pos.wrapping_add(4).cast::<f32>(),
                            (ffi::im_element_get_z_ordering(this) as f32),
                        ]))
                        .store(dst);
                    })),
                );
            }
            if *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() {
                {
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::imui_renderable_set_color(
                        this.add(IM_TEXT_IMUI_TEXT),
                        crate::view::Components::<4>::load(tmp_5.create(|dst| {
                            copy_bytes(this.add(IM_ELEMENT_EFFECT_COLOR), dst, 16);
                        })),
                    );
                }
            } else {
                {
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::imui_renderable_set_color(
                        this.add(IM_TEXT_IMUI_TEXT),
                        crate::view::Components::<4>::load(tmp_6.create(|dst| {
                            copy_bytes(this.add(IM_ELEMENT_COLOR), dst, 16);
                        })),
                    );
                }
            }
            if (*this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>()
                && (*current_clip_size.wrapping_add(0).cast::<f32>()
                    != crate::gui::imui::UNDEFINED_SIZE))
                && (*current_clip_size.wrapping_add(4).cast::<f32>()
                    != crate::gui::imui::UNDEFINED_SIZE)
            {
                let adjusted_clip_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let adjusted_clip_pos = {
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    adjusted_clip_pos_storage.create(|dst| {
                        ffi::screen_metrics_gui_to_screen(
                            ffi::global_screen_metrics(),
                            crate::view::Components::<2>::load(tmp_7.create(|dst| {
                                ffi::vec2_add(
                                    dst,
                                    current_clip_pos,
                                    this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                );
                            })),
                        )
                        .store(dst);
                    })
                };
                let screen_clip_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let screen_clip_pos = screen_clip_pos_storage.create(|dst| {
                    (view::Components::<2>([
                        *adjusted_clip_pos.wrapping_add(0).cast::<f32>(),
                        *adjusted_clip_pos.wrapping_add(4).cast::<f32>(),
                    ]))
                    .store(dst);
                });
                let screen_clip_size_storage = std::pin::pin!(Storage::<8>::new(None));
                let screen_clip_size = screen_clip_size_storage.create(|dst| {
                    (view::Components::<2>([
                        (*current_clip_size.wrapping_add(0).cast::<f32>()
                            * *ffi::global_screen_metrics()
                                .add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE)
                                .cast::<f32>()),
                        (*current_clip_size.wrapping_add(4).cast::<f32>()
                            * *ffi::global_screen_metrics()
                                .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
                                .cast::<f32>()),
                    ]))
                    .store(dst);
                });
                {
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::imui_renderable_set_clipping(
                        this.add(IM_TEXT_IMUI_TEXT),
                        crate::view::Components::<2>::load(tmp_8.create(|dst| {
                            copy_bytes(screen_clip_pos, dst, 8);
                        })),
                        crate::view::Components::<2>::load(tmp_9.create(|dst| {
                            copy_bytes(screen_clip_size, dst, 8);
                        })),
                    );
                }
            }
            if *this
                .add(IM_TEXT_FONT_SETUP)
                .add(FONT_SETUP_SHADOWED)
                .cast::<bool>()
            {
                ffi::imui_text_set_render_flags(this.add(IM_TEXT_IMUI_TEXT), K_TEXT_SHADOW as i32);
            }
            if *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() != NULL {
                ffi::imui_context_queue_text(
                    *((*this.add(IM_ELEMENT_OWNER).cast::<Ptr>()).add(IMGUI_IMGUI_IMUI_CONTEXT))
                        .cast::<Ptr>(),
                    this.add(IM_TEXT_IMUI_TEXT),
                );
            }
        }
        // Call the superclass to make sure any element specific rendering is done
        {
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_render(
                this,
                crate::view::Components::<2>::load(tmp_10.create(|dst| {
                    copy_bytes(draw_offset, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_11.create(|dst| {
                    copy_bytes(current_clip_pos, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_12.create(|dst| {
                    copy_bytes(current_clip_size, dst, 8);
                })),
            );
        }
    }
}

// IMText::clense
pub(crate) unsafe extern "C" fn im_text_clense(_this: Ptr) {
    {}
}

// IMText::~IMText
pub(crate) unsafe extern "C" fn destroy_im_text_im_text(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_text_get_element_type_name(dst, this);
                }),
            );
        }

        crate::text::destroy(this.add(IM_TEXT_TEXT));
        crate::text::destroy(this.add(IM_TEXT_FONT_SETUP));
        super::imui::renderable::destroy_text(this.add(IM_TEXT_IMUI_TEXT));
        super::im_element::destroy_im_element_im_element(this);
    }
}

unsafe extern "C" fn delete_widget(this: Ptr) {
    unsafe {
        destroy_im_text_im_text(this);
        crate::view::allocations::delete_scalar::<688>(this)
    }
}

crate::class::derived_class!("6IMText", crate::gui::imui::im_element::INFO; @table 95, {
    let mut entries=super::im_element::methods();
    entries[2]=im_text_get_element_type_name as *const ();
    entries[48]=im_text_render as *const ();
    entries[61]=im_text_update as *const ();
    entries[64]=im_text_do_relayout as *const ();
    entries[65]=im_text_do_screen_resize as *const ();
    entries[91]=im_text_clense as *const ();
    entries[93]=destroy_im_text_im_text as *const ();
    entries[94]=delete_widget as *const ();
    entries
});
