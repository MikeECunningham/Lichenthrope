//! GUI/IMUI/im_image from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_image.cpp
//      Developer: Wolfire Games LLC
//    Description: Image element class for creating adhoc GUIs as part of
//                 the UI tools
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
#[path = "bindings/im_image.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const IM_IMAGE_SKIP_ASPECT_FITTING: usize = 390;
const IM_IMAGE_CENTER: usize = 391;
const IM_IMAGE_ROTATION: usize = 552;
const IM_IMAGE_IMAGE_FILE_NAME: usize = 392;
const IM_IMAGE_ORIGINAL_IMAGE_SIZE: usize = 544;
const IM_IMAGE_TEXTURE_OFFSET: usize = 556;
const IM_IMAGE_TEXTURE_SIZE: usize = 564;
const IM_IMAGE_IMUI_IMAGE: usize = 424;
const IM_ELEMENT_SHOW: usize = 320;
const IMUI_RENDERABLE_SKIP_ASPECT_FITTING: usize = 8;
const IM_ELEMENT_DRAW_DISPLACEMENT: usize = 24;
const SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE: usize = 32;
const SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE: usize = 36;
const IM_ELEMENT_IS_COLOR_EFFECTED: usize = 356;
const IM_ELEMENT_EFFECT_COLOR: usize = 340;
const IM_ELEMENT_COLOR: usize = 324;
const IM_ELEMENT_SHOULD_CLIP: usize = 321;
const IM_ELEMENT_OWNER: usize = 160;
const IMGUI_IMGUI_IMUI_CONTEXT: usize = 464;

// IMImage::IMImage
pub(crate) unsafe fn initialize_im_image_im_image_3(this: Ptr, image_name: Ptr) {
    unsafe {
        super::im_element::initialize_im_element_im_element(this, image_name);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 184);

        crate::text::empty(this.add(IM_IMAGE_IMAGE_FILE_NAME));
        super::imui::renderable::empty_image(this.add(IM_IMAGE_IMUI_IMAGE));

        *this.add(IM_IMAGE_SKIP_ASPECT_FITTING).cast::<bool>() = false;
        *this.add(IM_IMAGE_CENTER).cast::<bool>() = false;
        *this.add(IM_IMAGE_ROTATION).cast::<f32>() = 0.0f64 as f32;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_image_get_element_type_name(dst, this);
                }),
            );
        }
        ffi::im_image_set_image_file(this, image_name);
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_color(
                this,
                tmp_2.create(|dst| {
                    (view::Components::<4>([
                        (1.0f64 as f32),
                        (1.0f64 as f32),
                        (1.0f64 as f32),
                        (1.0f64 as f32),
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMImage::IMImage
pub(crate) unsafe fn initialize_im_image_im_image_4(this: Ptr, image_name: Ptr, abs_path: bool) {
    unsafe {
        super::im_element::initialize_im_element_im_element(this, image_name);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 184);

        crate::text::empty(this.add(IM_IMAGE_IMAGE_FILE_NAME));
        super::imui::renderable::empty_image(this.add(IM_IMAGE_IMUI_IMAGE));

        *this.add(IM_IMAGE_SKIP_ASPECT_FITTING).cast::<bool>() = false;
        *this.add(IM_IMAGE_CENTER).cast::<bool>() = false;
        *this.add(IM_IMAGE_ROTATION).cast::<f32>() = 0.0f64 as f32;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_image_get_element_type_name(dst, this);
                }),
            );
        }
        if abs_path {
            ffi::im_image_set_image_file_abs(this, image_name);
        } else {
            ffi::im_image_set_image_file(this, image_name);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_color(
                this,
                tmp_2.create(|dst| {
                    (view::Components::<4>([
                        (1.0f64 as f32),
                        (1.0f64 as f32),
                        (1.0f64 as f32),
                        (1.0f64 as f32),
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMImage::getElementTypeName
pub(crate) unsafe extern "C" fn im_image_get_element_type_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, c_text(c"Image"));
        output
    }
}

// IMImage::setSkipAspectFitting
pub(crate) unsafe extern "C" fn im_image_set_skip_aspect_fitting(this: Ptr, val: bool) {
    unsafe {
        *this.add(IM_IMAGE_SKIP_ASPECT_FITTING).cast::<bool>() = val;
    }
}

// IMImage::setCenter
pub(crate) unsafe extern "C" fn im_image_set_center(this: Ptr, val: bool) {
    unsafe {
        *this.add(IM_IMAGE_CENTER).cast::<bool>() = val;
    }
}

// IMImage::setImageFile
pub(crate) unsafe extern "C" fn im_image_set_image_file(this: Ptr, file_name: Ptr) {
    unsafe {
        if ffi::std_equal(file_name, c_text(c"")) {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                this.add(IM_IMAGE_IMAGE_FILE_NAME),
                tmp.create(|dst| {
                    ffi::std_add(dst, c_text(c"Data/"), file_name);
                }),
            );
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::imui_image_load_image(
                this.add(IM_IMAGE_IMUI_IMAGE),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, this.add(IM_IMAGE_IMAGE_FILE_NAME));
                }),
            ))
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error"));
                    }),
                    tmp_4.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"Unable to locate image "),
                            this.add(IM_IMAGE_IMAGE_FILE_NAME),
                        );
                    }),
                );
            }
            return;
        }
        // Get the size
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_5.create(|dst| {
                (view::Components::<2>([
                    (ffi::imui_image_get_texture_width(this.add(IM_IMAGE_IMUI_IMAGE)) as i32)
                        as f32,
                    (ffi::imui_image_get_texture_height(this.add(IM_IMAGE_IMUI_IMAGE)) as i32)
                        as f32,
                ]))
                .store(dst);
            }))
            .store(this.add(IM_IMAGE_ORIGINAL_IMAGE_SIZE));
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                tmp_6.create(|dst| {
                    copy_bytes(this.add(IM_IMAGE_ORIGINAL_IMAGE_SIZE), dst, 8);
                }),
            );
        }
    }
}

// IMImage::setImageFileAbs
pub(crate) unsafe extern "C" fn im_image_set_image_file_abs(this: Ptr, file_name: Ptr) {
    unsafe {
        if ffi::std_equal(file_name, c_text(c"")) {
            return;
        }
        ffi::basic_string_assign(this.add(IM_IMAGE_IMAGE_FILE_NAME), file_name);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::imui_image_load_image(
                this.add(IM_IMAGE_IMUI_IMAGE),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, this.add(IM_IMAGE_IMAGE_FILE_NAME));
                }),
            ))
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error"));
                    }),
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"Unable to locate image "),
                            this.add(IM_IMAGE_IMAGE_FILE_NAME),
                        );
                    }),
                );
            }
            return;
        }
        // Get the size
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_4.create(|dst| {
                (view::Components::<2>([
                    (ffi::imui_image_get_texture_width(this.add(IM_IMAGE_IMUI_IMAGE)) as i32)
                        as f32,
                    (ffi::imui_image_get_texture_height(this.add(IM_IMAGE_IMUI_IMAGE)) as i32)
                        as f32,
                ]))
                .store(dst);
            }))
            .store(this.add(IM_IMAGE_ORIGINAL_IMAGE_SIZE));
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                tmp_5.create(|dst| {
                    copy_bytes(this.add(IM_IMAGE_ORIGINAL_IMAGE_SIZE), dst, 8);
                }),
            );
        }
    }
}

// IMImage::scaleToSizeX
pub(crate) unsafe extern "C" fn im_image_scale_to_size_x(this: Ptr, new_size: f32) {
    unsafe {
        let new_y_size: f32 = (*this
            .add(IM_IMAGE_ORIGINAL_IMAGE_SIZE)
            .wrapping_add(4)
            .cast::<f32>()
            / *this
                .add(IM_IMAGE_ORIGINAL_IMAGE_SIZE)
                .wrapping_add(0)
                .cast::<f32>())
            * new_size;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                tmp.create(|dst| {
                    (view::Components::<2>([new_size, new_y_size])).store(dst);
                }),
            );
        }
    }
}

// IMImage::scaleToSizeY
pub(crate) unsafe extern "C" fn im_image_scale_to_size_y(this: Ptr, new_size: f32) {
    unsafe {
        let new_x_size: f32 = (*this
            .add(IM_IMAGE_ORIGINAL_IMAGE_SIZE)
            .wrapping_add(0)
            .cast::<f32>()
            / *this
                .add(IM_IMAGE_ORIGINAL_IMAGE_SIZE)
                .wrapping_add(4)
                .cast::<f32>())
            * new_size;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                tmp.create(|dst| {
                    (view::Components::<2>([new_x_size, new_size])).store(dst);
                }),
            );
        }
    }
}

// IMImage::render
pub(crate) unsafe extern "C" fn im_image_render(
    this: Ptr,
    mut draw_offset: crate::view::Components<2>,
    mut current_clip_pos: crate::view::Components<2>,
    mut current_clip_size: crate::view::Components<2>,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    let current_clip_pos = (&raw mut current_clip_pos).cast::<u8>();
    let current_clip_size = (&raw mut current_clip_size).cast::<u8>();
    unsafe {
        let _graphics: Ptr = ffi::graphics_instance();
        // Make sure we have an an image and we're supposed draw it
        if ffi::std_different(this.add(IM_IMAGE_IMAGE_FILE_NAME), c_text(c""))
            && *this.add(IM_ELEMENT_SHOW).cast::<bool>()
        {
            let gui_render_pos_storage = std::pin::pin!(Storage::<8>::new(None));
            let gui_render_pos = gui_render_pos_storage.create(|dst| {
                (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
            });
            *this
                .add(IM_IMAGE_IMUI_IMAGE)
                .add(IMUI_RENDERABLE_SKIP_ASPECT_FITTING)
                .cast::<bool>() = *this.add(IM_IMAGE_SKIP_ASPECT_FITTING).cast::<bool>();
            if *this.add(IM_IMAGE_CENTER).cast::<bool>() {
                let diff_x: f32 = ffi::screen_metrics_get_screen_width(ffi::global_screen_metrics())
                    - ffi::im_element_get_size_x(this);
                let diff_y: f32 =
                    ffi::screen_metrics_get_screen_height(ffi::global_screen_metrics())
                        - ffi::im_element_get_size_y(this);
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp.create(|dst| {
                        (view::Components::<2>([(diff_x / 2.0f32), (diff_y / 2.0f32)])).store(dst);
                    }))
                    .store(gui_render_pos);
                }
            } else {
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp_2.create(|dst| {
                        ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
                    }))
                    .store(gui_render_pos);
                }
            }
            if *this.add(IM_IMAGE_SKIP_ASPECT_FITTING).cast::<bool>() {
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::imui_image_set_render_size(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<2>::load(tmp_3.create(|dst| {
                            (view::Components::<2>([
                                ffi::im_element_get_size_x(this),
                                ffi::im_element_get_size_y(this),
                            ]))
                            .store(dst);
                        })),
                    );
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::imui_renderable_set_position(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<3>::load(tmp_4.create(|dst| {
                            (view::Components::<3>([
                                *gui_render_pos.wrapping_add(0).cast::<f32>(),
                                *gui_render_pos.wrapping_add(4).cast::<f32>(),
                                (ffi::im_element_get_z_ordering(this) as f32),
                            ]))
                            .store(dst);
                        })),
                    );
                }
            } else {
                let screen_render_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let screen_render_pos = {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    screen_render_pos_storage.create(|dst| {
                        ffi::screen_metrics_gui_to_screen(
                            ffi::global_screen_metrics(),
                            crate::view::Components::<2>::load(tmp_5.create(|dst| {
                                copy_bytes(gui_render_pos, dst, 8);
                            })),
                        )
                        .store(dst);
                    })
                };
                {
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::imui_image_set_render_size(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<2>::load(tmp_6.create(|dst| {
                            (view::Components::<2>([
                                (ffi::im_element_get_size_x(this)
                                    * *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE)
                                        .cast::<f32>()),
                                (ffi::im_element_get_size_y(this)
                                    * *ffi::global_screen_metrics()
                                        .add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE)
                                        .cast::<f32>()),
                            ]))
                            .store(dst);
                        })),
                    );
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::imui_renderable_set_position(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<3>::load(tmp_7.create(|dst| {
                            (view::Components::<3>([
                                *screen_render_pos.wrapping_add(0).cast::<f32>(),
                                *screen_render_pos.wrapping_add(4).cast::<f32>(),
                                (ffi::im_element_get_z_ordering(this) as f32),
                            ]))
                            .store(dst);
                        })),
                    );
                }
            }
            if *this.add(IM_ELEMENT_IS_COLOR_EFFECTED).cast::<bool>() {
                {
                    let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::imui_renderable_set_color(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<4>::load(tmp_8.create(|dst| {
                            copy_bytes(this.add(IM_ELEMENT_EFFECT_COLOR), dst, 16);
                        })),
                    );
                }
            } else {
                {
                    let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::imui_renderable_set_color(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<4>::load(tmp_9.create(|dst| {
                            copy_bytes(this.add(IM_ELEMENT_COLOR), dst, 16);
                        })),
                    );
                }
            }
            ffi::imui_renderable_set_rotation(
                this.add(IM_IMAGE_IMUI_IMAGE),
                *this.add(IM_IMAGE_ROTATION).cast::<f32>(),
            );
            if (*this
                .add(IM_IMAGE_TEXTURE_SIZE)
                .wrapping_add(0)
                .cast::<f32>()
                != (0i32 as f32))
                && (*this
                    .add(IM_IMAGE_TEXTURE_SIZE)
                    .wrapping_add(4)
                    .cast::<f32>()
                    != (0i32 as f32))
            {
                {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::imui_image_set_render_offset(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<2>::load(tmp_10.create(|dst| {
                            (view::Components::<2>([
                                *this
                                    .add(IM_IMAGE_TEXTURE_OFFSET)
                                    .wrapping_add(0)
                                    .cast::<f32>(),
                                *this
                                    .add(IM_IMAGE_TEXTURE_OFFSET)
                                    .wrapping_add(4)
                                    .cast::<f32>(),
                            ]))
                            .store(dst);
                        })),
                        crate::view::Components::<2>::load(tmp_11.create(|dst| {
                            (view::Components::<2>([
                                *this
                                    .add(IM_IMAGE_TEXTURE_SIZE)
                                    .wrapping_add(0)
                                    .cast::<f32>(),
                                *this
                                    .add(IM_IMAGE_TEXTURE_SIZE)
                                    .wrapping_add(4)
                                    .cast::<f32>(),
                            ]))
                            .store(dst);
                        })),
                    );
                }
            }
            // Add clipping (if we need it)
            if (*this.add(IM_ELEMENT_SHOULD_CLIP).cast::<bool>()
                && (*current_clip_size.wrapping_add(0).cast::<f32>()
                    != crate::gui::imui::UNDEFINED_SIZE))
                && (*current_clip_size.wrapping_add(4).cast::<f32>()
                    != crate::gui::imui::UNDEFINED_SIZE)
            {
                let adjusted_clip_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let adjusted_clip_pos = {
                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                    adjusted_clip_pos_storage.create(|dst| {
                        ffi::screen_metrics_gui_to_screen(
                            ffi::global_screen_metrics(),
                            crate::view::Components::<2>::load(tmp_12.create(|dst| {
                                copy_bytes(current_clip_pos, dst, 8);
                            })),
                        )
                        .store(dst);
                    })
                };
                {
                    let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::imui_renderable_set_clipping(
                        this.add(IM_IMAGE_IMUI_IMAGE),
                        crate::view::Components::<2>::load(tmp_13.create(|dst| {
                            (view::Components::<2>([
                                *adjusted_clip_pos.wrapping_add(0).cast::<f32>(),
                                *adjusted_clip_pos.wrapping_add(4).cast::<f32>(),
                            ]))
                            .store(dst);
                        })),
                        crate::view::Components::<2>::load(tmp_14.create(|dst| {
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
                        })),
                    );
                }
            }
            if *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() != NULL {
                ffi::imui_context_queue_image(
                    *((*this.add(IM_ELEMENT_OWNER).cast::<Ptr>()).add(IMGUI_IMGUI_IMUI_CONTEXT))
                        .cast::<Ptr>(),
                    this.add(IM_IMAGE_IMUI_IMAGE),
                );
            }
        }
        // Call the superclass to make sure any element specific rendering is done
        {
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_render(
                this,
                crate::view::Components::<2>::load(tmp_15.create(|dst| {
                    copy_bytes(draw_offset, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_16.create(|dst| {
                    copy_bytes(current_clip_pos, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_17.create(|dst| {
                    copy_bytes(current_clip_size, dst, 8);
                })),
            );
        }
    }
}

// IMImage::update
pub(crate) unsafe extern "C" fn im_image_update(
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
    }
}

// IMImage::setRotation
pub(crate) unsafe extern "C" fn im_image_set_rotation(this: Ptr, rotation: f32) {
    unsafe {
        *this.add(IM_IMAGE_ROTATION).cast::<f32>() = rotation;
        ffi::imui_renderable_set_rotation(
            this.add(IM_IMAGE_IMUI_IMAGE),
            *this.add(IM_IMAGE_ROTATION).cast::<f32>(),
        );
    }
}

// IMImage::getRotation
pub(crate) unsafe extern "C" fn im_image_get_rotation(this: Ptr) -> f32 {
    unsafe { *this.add(IM_IMAGE_ROTATION).cast::<f32>() }
}

// IMImage::setImageOffset
pub(crate) unsafe extern "C" fn im_image_set_image_offset(
    this: Ptr,
    mut offset: crate::view::Components<2>,
    mut size: crate::view::Components<2>,
) {
    let offset = (&raw mut offset).cast::<u8>();
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        view::Components::<2>::load(offset).store(this.add(IM_IMAGE_TEXTURE_OFFSET));
        view::Components::<2>::load(size).store(this.add(IM_IMAGE_TEXTURE_SIZE));
    }
}

// IMImage::clense
pub(crate) unsafe extern "C" fn im_image_clense(this: Ptr) {
    unsafe {
        ffi::im_element_clense(this);
    }
}

// IMImage::~IMImage
pub(crate) unsafe extern "C" fn destroy_im_image_im_image(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_image_get_element_type_name(dst, this);
                }),
            );
        }

        super::imui::renderable::destroy_image(this.add(IM_IMAGE_IMUI_IMAGE));
        crate::text::destroy(this.add(IM_IMAGE_IMAGE_FILE_NAME));
        super::im_element::destroy_im_element_im_element(this);
    }
}

unsafe extern "C" fn delete_widget(this: Ptr) {
    unsafe {
        destroy_im_image_im_image(this);
        crate::view::allocations::delete_scalar::<576>(this)
    }
}

crate::class::derived_class!("7IMImage", crate::gui::imui::im_element::INFO; @table 95, {
    let mut entries=super::im_element::methods();
    entries[2]=im_image_get_element_type_name as *const ();
    entries[48]=im_image_render as *const ();
    entries[61]=im_image_update as *const ();
    entries[91]=im_image_clense as *const ();
    entries[93]=destroy_im_image_im_image as *const ();
    entries[94]=delete_widget as *const ();
    entries
});
