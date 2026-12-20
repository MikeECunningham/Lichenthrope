//! GUI/IMUI/im_divider from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_divider.cpp
//      Developer: Wolfire Games LLC
//    Description: Specialized container element class for creating adhoc GUIs
//                 as part of the UI tools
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
#[path = "bindings/im_divider.rs"]
mod ffi;

pub(crate) unsafe extern "C" fn orientation(this: Ptr) -> u32 {
    unsafe { *this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() }
}

use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const IM_DIVIDER_ORIENTATION: usize = 416;
const IM_DIVIDER_CONTENTS_NUM: usize = 420;
const IM_DIVIDER_CONTENTS_X_ALIGNMENT: usize = 424;
const IM_DIVIDER_CONTENTS_Y_ALIGNMENT: usize = 428;
const IM_ELEMENT_OWNER: usize = 160;
const IM_ELEMENT_PARENT: usize = 152;
const IM_DIVIDER_CONTAINERS: usize = 392;
const GUI_STATE_INHERITED_MOUSE_OVER: usize = 12;
const GUI_STATE_INHERITED_MOUSE_DOWN: usize = 13;
const GUI_STATE_INHERITED_MOUSE_STATE: usize = 16;
const IM_ELEMENT_DRAW_DISPLACEMENT: usize = 24;
const IM_CONTAINER_CONTENTS: usize = 440;
const IM_SPACER_IS_STATIC: usize = 396;
const IM_ELEMENT_NAME: usize = 120;
const DO_VERTICAL: u32 = 0u32;
const CA_CENTER: u32 = 1u32;
const DO_HORIZONTAL: u32 = 1u32;

// IMDivider::IMDivider
pub(crate) unsafe fn initialize_im_divider_im_divider(this: Ptr, _name: Ptr, orientation: u32) {
    unsafe {
        super::im_element::initialize_im_element_im_element(this, _name);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 40);

        Array::<8>::init(this.add(IM_DIVIDER_CONTAINERS));

        *this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() = DO_VERTICAL;
        *this.add(IM_DIVIDER_CONTENTS_NUM).cast::<i32>() = 0i32;
        *this.add(IM_DIVIDER_CONTENTS_X_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_DIVIDER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = CA_CENTER;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_divider_get_element_type_name(dst, this);
                }),
            );
        }
        *this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() = orientation;
    }
}

// IMDivider::IMDivider
pub(crate) unsafe fn initialize_im_divider_im_divider_2(this: Ptr, orientation: u32) {
    unsafe {
        super::im_element::initialize_unnamed(this);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 40);

        Array::<8>::init(this.add(IM_DIVIDER_CONTAINERS));

        *this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() = DO_VERTICAL;
        *this.add(IM_DIVIDER_CONTENTS_NUM).cast::<i32>() = 0i32;
        *this.add(IM_DIVIDER_CONTENTS_X_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_DIVIDER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = CA_CENTER;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_divider_get_element_type_name(dst, this);
                }),
            );
        }
        *this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() = orientation;
    }
}

// IMDivider::getElementTypeName
pub(crate) unsafe extern "C" fn im_divider_get_element_type_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, c_text(c"Divider"));
        output
    }
}

// IMDivider::setOwnerParent
pub(crate) unsafe extern "C" fn im_divider_set_owner_parent(this: Ptr, owner: Ptr, parent: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() = owner;
        *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() = parent;
        // Simply pass this on to the children
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        ffi::im_container_set_owner_parent(
                            *container.cast::<Ptr>(),
                            *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
                            this,
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// IMDivider::setAlignment
pub(crate) unsafe extern "C" fn im_divider_set_alignment(
    this: Ptr,
    x_alignment: u32,
    y_alignment: u32,
    reposition: bool,
) {
    unsafe {
        *this.add(IM_DIVIDER_CONTENTS_X_ALIGNMENT).cast::<u32>() = x_alignment;
        *this.add(IM_DIVIDER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = y_alignment;
        if reposition {
            {
                let range2: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                        let container: Ptr = view::cursor(begin2);
                        {
                            ffi::im_container_set_alignment(
                                *container.cast::<Ptr>(),
                                x_alignment,
                                y_alignment,
                            );
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
    }
}

// IMDivider::clear
pub(crate) unsafe extern "C" fn im_divider_clear(this: Ptr) {
    unsafe {
        let containers_copy_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let containers_copy = containers_copy_storage.create(|dst| {
            ffi::init_vector(dst, this.add(IM_DIVIDER_CONTAINERS));
        });
        {
            let range1: Ptr = containers_copy;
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
                    let iter: Ptr = view::cursor(begin1);
                    {
                        ffi::im_element_release(*iter.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::vector_resize(this.add(IM_DIVIDER_CONTAINERS), 0i32 as u64);
        ffi::im_element_on_relayout(this);
    }
}

// IMDivider::update
pub(crate) unsafe extern "C" fn im_divider_update(
    this: Ptr,
    delta: u64,
    mut draw_offset: crate::view::Components<2>,
    guistate: Ptr,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    unsafe {
        let mouse_over_state: bool = *guistate.add(GUI_STATE_INHERITED_MOUSE_OVER).cast::<bool>();
        let mouse_down_state: bool = *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>();
        let current_mouse_state: u32 = *guistate.add(GUI_STATE_INHERITED_MOUSE_STATE).cast::<u32>();
        // Do whatever the superclass wants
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
        let current_draw_offset_storage = std::pin::pin!(Storage::<8>::new(None));
        let current_draw_offset = current_draw_offset_storage.create(|dst| {
            ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
        });
        // Simply pass this on to the children
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_container_update(
                                *container.cast::<Ptr>(),
                                delta,
                                tmp_2.create(|dst| {
                                    copy_bytes(current_draw_offset, dst, 8);
                                }),
                                guistate,
                            );
                        }
                        if (*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() as i32)
                            == (DO_VERTICAL as i32)
                        {
                            {
                                let place = current_draw_offset.wrapping_add(4);
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    + ffi::im_element_get_size_y(*container.cast::<Ptr>());
                            };
                        } else {
                            {
                                let place = current_draw_offset.wrapping_add(0);
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    + ffi::im_element_get_size_x(*container.cast::<Ptr>());
                            };
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        *guistate.add(GUI_STATE_INHERITED_MOUSE_OVER).cast::<bool>() = mouse_over_state;
        *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>() = mouse_down_state;
        *guistate.add(GUI_STATE_INHERITED_MOUSE_STATE).cast::<u32>() = current_mouse_state;
    }
}

// IMDivider::render
pub(crate) unsafe extern "C" fn im_divider_render(
    this: Ptr,
    mut draw_offset: crate::view::Components<2>,
    _clip_pos: crate::view::Components<2>,
    mut clip_size: crate::view::Components<2>,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    let clip_size = (&raw mut clip_size).cast::<u8>();
    unsafe {
        // See if we need to adjust clip for this container
        let current_clip_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let current_clip_pos = current_clip_pos_storage.create(|dst| {
            ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
        });
        let current_clip_size_storage = std::pin::pin!(Storage::<8>::new(None));
        let current_clip_size = current_clip_size_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        if (ffi::im_element_get_size_x(this) == *ffi::global_undefinedsize().cast::<f32>())
            || (ffi::im_element_get_size_y(this) == *ffi::global_undefinedsize().cast::<f32>())
        {
            view::Components::<2>::load(clip_size).store(current_clip_size);
        } else {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    ffi::im_element_get_size(dst, this);
                }))
                .store(current_clip_size);
            }
        }
        // See if the superclass wants to do anything
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_render(
                this,
                crate::view::Components::<2>::load(tmp_2.create(|dst| {
                    copy_bytes(draw_offset, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_3.create(|dst| {
                    copy_bytes(current_clip_pos, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_4.create(|dst| {
                    copy_bytes(current_clip_size, dst, 8);
                })),
            );
        }
        // Simply pass this on to the children
        let current_draw_offset_storage = std::pin::pin!(Storage::<8>::new(None));
        let current_draw_offset = current_draw_offset_storage.create(|dst| {
            ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
        });
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_container_render(
                                *container.cast::<Ptr>(),
                                tmp_5.create(|dst| {
                                    copy_bytes(current_draw_offset, dst, 8);
                                }),
                                tmp_6.create(|dst| {
                                    copy_bytes(current_clip_pos, dst, 8);
                                }),
                                tmp_7.create(|dst| {
                                    copy_bytes(current_clip_size, dst, 8);
                                }),
                            );
                        }
                        if (*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() as i32)
                            == (DO_VERTICAL as i32)
                        {
                            if ffi::im_element_get_size_y(*container.cast::<Ptr>()) > (0i32 as f32)
                            {
                                {
                                    let place = current_draw_offset.wrapping_add(4);
                                    *place.cast::<f32>() = *place.cast::<f32>()
                                        + ffi::im_element_get_size_y(*container.cast::<Ptr>());
                                };
                            }
                        } else {
                            if ffi::im_element_get_size_x(*container.cast::<Ptr>()) > (0i32 as f32)
                            {
                                {
                                    let place = current_draw_offset.wrapping_add(0);
                                    *place.cast::<f32>() = *place.cast::<f32>()
                                        + ffi::im_element_get_size_x(*container.cast::<Ptr>());
                                };
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// IMDivider::checkRegions
pub(crate) unsafe extern "C" fn im_divider_check_regions(this: Ptr) {
    unsafe {
        // keep track of the dynamic spacers so we can resize them when we're done
        let dynamic_spacers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let dynamic_spacers = dynamic_spacers_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        let mut total_size: f32 = 0i32 as f32;
        if (*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() as i32) == (DO_VERTICAL as i32) {
            // First calculate the height
            {
                let range2: Ptr = this.add(IM_DIVIDER_CONTAINERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let container: Ptr = view::cursor(begin2);
                        {
                            // see if this element is a dynamic spacer
                            // first check if there is an element in this container
                            if *((*container.cast::<Ptr>()).add(IM_CONTAINER_CONTENTS))
                                .cast::<Ptr>()
                                != NULL
                            {
                                // now see if we can cast it
                                {
                                    let mut spacer: Ptr = ffi::cast_im_spacer(
                                        *((*container.cast::<Ptr>()).add(IM_CONTAINER_CONTENTS))
                                            .cast::<Ptr>(),
                                    );
                                    if !spacer.is_null() {
                                        if (spacer != NULL)
                                            && ((*spacer.add(IM_SPACER_IS_STATIC).cast::<bool>()
                                                as i32)
                                                == (false as i32))
                                        {
                                            // queue this up
                                            ffi::vector_push_back(
                                                dynamic_spacers,
                                                (&raw mut spacer).cast::<u8>(),
                                            );
                                            // skip the rest of the loop so we don't add this to the total
                                            break 'body_1;
                                        }
                                    }
                                }
                            }
                            // add to our total
                            total_size =
                                total_size + ffi::im_element_get_size_y(*container.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            let mut added_space: f32 = 0i32 as f32;
            // see if we've got dynamic spacers and spare space
            if (view::elements::<8>(dynamic_spacers).len() > (0i32 as u64))
                && (total_size
                    < ffi::im_element_get_size_y(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>()))
            {
                let spacer_size: f32 =
                    (ffi::im_element_get_size_y(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>())
                        - total_size)
                        / (view::elements::<8>(dynamic_spacers).len() as f32);
                {
                    let range3: Ptr = dynamic_spacers;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let dynamic_spacer: Ptr = view::cursor(begin3);
                            {
                                ffi::im_element_set_size_y(
                                    *dynamic_spacer.cast::<Ptr>(),
                                    spacer_size,
                                );
                                added_space = added_space + spacer_size;
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            total_size = total_size + added_space;
            ffi::im_element_set_size_y(this, total_size);
            // Now just fit the divider to the widest element
            let mut max_size: f32 = *ffi::global_undefinedsize().cast::<f32>();
            {
                let range2_2: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                        let container_2: Ptr = view::cursor(begin2_2);
                        {
                            if ffi::im_element_get_size_x(*container_2.cast::<Ptr>()) > max_size {
                                max_size = ffi::im_element_get_size_x(*container_2.cast::<Ptr>());
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            // if we've grown then resize the container and its elements
            {
                let range2_3: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                        let container_3: Ptr = view::cursor(begin2_3);
                        {
                            if ffi::im_element_get_size_x(*container_3.cast::<Ptr>()) != max_size {
                                ffi::im_container_set_size_x(*container_3.cast::<Ptr>(), max_size);
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 8);
                }
            }
            // finally, set our own dimensions
            ffi::im_element_set_size_x(this, max_size);
        } else {
            // First calculate the height
            {
                let range2_4: Ptr = this.add(IM_DIVIDER_CONTAINERS);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    'body_5: {
                        let container_4: Ptr = view::cursor(begin2_4);
                        {
                            // see if this element is a dynamic spacer
                            // first check if there is an element in this container
                            if *((*container_4.cast::<Ptr>()).add(IM_CONTAINER_CONTENTS))
                                .cast::<Ptr>()
                                != NULL
                            {
                                // now see if we can cast it
                                let mut spacer_2: Ptr = ffi::cast_im_spacer(
                                    *((*container_4.cast::<Ptr>()).add(IM_CONTAINER_CONTENTS))
                                        .cast::<Ptr>(),
                                );
                                if (spacer_2 != NULL)
                                    && ((*spacer_2.add(IM_SPACER_IS_STATIC).cast::<bool>() as i32)
                                        == (false as i32))
                                {
                                    // queue this up
                                    ffi::vector_push_back(
                                        dynamic_spacers,
                                        (&raw mut spacer_2).cast::<u8>(),
                                    );
                                    // skip the rest of the loop so we don't add this to the total
                                    break 'body_5;
                                }
                            }
                            // add to our total
                            total_size =
                                total_size + ffi::im_element_get_size_x(*container_4.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2_4, 8);
                }
            }
            let mut added_space_2: f32 = 0i32 as f32;
            // see if we've got dynamic spacers and spare space
            if (view::elements::<8>(dynamic_spacers).len() > (0i32 as u64))
                && (total_size
                    < ffi::im_element_get_size_x(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>()))
            {
                let spacer_size_2: f32 =
                    (ffi::im_element_get_size_x(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>())
                        - total_size)
                        / (view::elements::<8>(dynamic_spacers).len() as f32);
                {
                    let range3_2: Ptr = dynamic_spacers;
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).first);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).last);
                    });
                    while view::cursor(begin3_2) != view::cursor(end3_2) {
                        {
                            let dynamic_spacer_2: Ptr = view::cursor(begin3_2);
                            {
                                ffi::im_element_set_size_x(
                                    *dynamic_spacer_2.cast::<Ptr>(),
                                    spacer_size_2,
                                );
                                added_space_2 = added_space_2 + spacer_size_2;
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
            }
            total_size = total_size + added_space_2;
            ffi::im_element_set_size_x(this, total_size);
            // Now just fit the divider to the widest element
            let mut max_size_2: f32 = *ffi::global_undefinedsize().cast::<f32>();
            {
                let range2_5: Ptr = this.add(IM_DIVIDER_CONTAINERS);
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).first);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).last);
                });
                while view::cursor(begin2_5) != view::cursor(end2_5) {
                    {
                        let container_5: Ptr = view::cursor(begin2_5);
                        {
                            if ffi::im_element_get_size_y(*container_5.cast::<Ptr>()) > max_size_2 {
                                max_size_2 = ffi::im_element_get_size_y(*container_5.cast::<Ptr>());
                            }
                        }
                    }
                    view::advance_cursor(begin2_5, 8);
                }
            }
            // if we've grown then resize the container and its elements
            {
                let range2_6: Ptr = this.add(IM_DIVIDER_CONTAINERS);
                let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_6).first);
                });
                let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_6).last);
                });
                while view::cursor(begin2_6) != view::cursor(end2_6) {
                    {
                        let container_6: Ptr = view::cursor(begin2_6);
                        {
                            if ffi::im_element_get_size_y(*container_6.cast::<Ptr>()) != max_size_2
                            {
                                ffi::im_container_set_size_y(
                                    *container_6.cast::<Ptr>(),
                                    max_size_2,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_6, 8);
                }
            }
            // finally, set our own dimensions
            ffi::im_element_set_size_y(this, max_size_2);
        }
    }
}

// IMDivider::doRelayout
pub(crate) unsafe extern "C" fn im_divider_do_relayout(this: Ptr) {
    unsafe {
        // Invoke the parents relayout
        ffi::im_element_do_relayout(this);
        // First pass this down to the children
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        ffi::im_container_do_relayout(*container.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::im_divider_check_regions(this);
    }
}

// IMDivider::doScreenResize
pub(crate) unsafe extern "C" fn im_divider_do_screen_resize(this: Ptr) {
    unsafe {
        // Invoke the superclass's method
        ffi::im_element_do_screen_resize(this);
        // Pass this down to the children
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        ffi::im_container_do_screen_resize(*container.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::im_element_on_relayout(this);
    }
}

// IMDivider::appendSpacer
pub(crate) unsafe extern "C" fn im_divider_append_spacer(this: Ptr, size: f32) -> Ptr {
    unsafe {
        // Create a new spacer object
        let new_spacer: Ptr =
            ffi::new_im_spacer(*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>(), size);
        // Add this to the divider (with a referene)
        ffi::im_element_add_ref(new_spacer);
        let new_container: Ptr = ffi::im_divider_append(this, new_spacer);
        ffi::im_element_release(new_container);
        // return a reference to this object in case the
        // user needs to reference it (get the name, etc)
        new_spacer
    }
}

// IMDivider::appendDynamicSpacer
pub(crate) unsafe extern "C" fn im_divider_append_dynamic_spacer(this: Ptr) -> Ptr {
    unsafe {
        // Create a new spacer object
        let new_spacer: Ptr = ffi::new_im_spacer_2(*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>());
        // Add this to the divider
        ffi::im_divider_append(this, new_spacer);
        // return a reference to this object in case the
        // user needs to reference it (get the name, etc)
        new_spacer
    }
}

// IMDivider::getContainerCount
pub(crate) unsafe extern "C" fn im_divider_get_container_count(this: Ptr) -> u32 {
    unsafe { view::elements::<8>(this.add(IM_DIVIDER_CONTAINERS)).len() as u32 }
}

// IMDivider::getContainerAt
pub(crate) unsafe extern "C" fn im_divider_get_container_at(this: Ptr, i: u32) -> Ptr {
    unsafe {
        if (i as u64) >= view::elements::<8>(this.add(IM_DIVIDER_CONTAINERS)).len() {
            NULL
        } else {
            ffi::im_element_add_ref(
                *(view::elements::<8>(this.add(IM_DIVIDER_CONTAINERS)).get(i as u64)).cast::<Ptr>(),
            );
            *(view::elements::<8>(this.add(IM_DIVIDER_CONTAINERS)).get(i as u64)).cast::<Ptr>()
        }
    }
}

// IMDivider::getContainerOf
pub(crate) unsafe extern "C" fn im_divider_get_container_of(this: Ptr, name: Ptr) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (*((*container.cast::<Ptr>()).add(IM_CONTAINER_CONTENTS)).cast::<Ptr>()
                                != NULL)
                                && ffi::std_equal(
                                    tmp.create(|dst| {
                                        ffi::im_element_get_name(
                                            dst,
                                            *((*container.cast::<Ptr>())
                                                .add(IM_CONTAINER_CONTENTS))
                                            .cast::<Ptr>(),
                                        );
                                    }),
                                    name,
                                )
                        } {
                            return *container.cast::<Ptr>();
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        NULL
    }
}

// IMDivider::append
pub(crate) unsafe extern "C" fn im_divider_append(
    this: Ptr,
    new_element: Ptr,
    container_size: f32,
) -> Ptr {
    unsafe {
        // Link to this element/owning GUI
        ffi::im_element_set_owner_parent(
            new_element,
            *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
            this,
        );
        // Make sure it's in front of us
        ffi::im_element_set_z_ordering(
            new_element,
            ffi::im_element_get_z_ordering(this).wrapping_add(1i32),
        );
        // Make sure the element has a name
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_equal_2(
                tmp.create(|dst| {
                    ffi::im_element_get_name(dst, new_element);
                }),
                c_text(c""),
            )
        } {
            // build a new name
            {
                let place = this.add(IM_DIVIDER_CONTENTS_NUM);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::basic_ostream_append(
                ffi::std_append_2(
                    ffi::std_append(oss, this.add(IM_ELEMENT_NAME)),
                    c_text(c"_container_"),
                ),
                *this.add(IM_DIVIDER_CONTENTS_NUM).cast::<i32>(),
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    new_element.add(IM_ELEMENT_NAME),
                    tmp_2.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }),
                );
            }
        }
        // Make a new container for it
        let mut new_container: Ptr = NULL;
        if (*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() as i32) == (DO_VERTICAL as i32) {
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                new_container = ffi::new_im_container(
                    tmp_5.create(|dst| {
                        ffi::size_policy_overflow_clip(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::size_policy_expand(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *ffi::global_undefinedsize().cast::<f32>(),
                                        );
                                    }),
                                );
                            }),
                            true,
                        );
                    }),
                    tmp_8.create(|dst| {
                        ffi::size_policy_overflow_clip(
                            dst,
                            tmp_7.create(|dst| {
                                ffi::size_policy_expand(
                                    dst,
                                    tmp_6.create(|dst| {
                                        ffi::init_size_policy(dst, container_size);
                                    }),
                                );
                            }),
                            true,
                        );
                    }),
                );
            }
        } else {
            {
                let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_size_policy)));
                new_container = ffi::new_im_container(
                    tmp_11.create(|dst| {
                        ffi::size_policy_overflow_clip(
                            dst,
                            tmp_10.create(|dst| {
                                ffi::size_policy_expand(
                                    dst,
                                    tmp_9.create(|dst| {
                                        ffi::init_size_policy(dst, container_size);
                                    }),
                                );
                            }),
                            true,
                        );
                    }),
                    tmp_14.create(|dst| {
                        ffi::size_policy_overflow_clip(
                            dst,
                            tmp_13.create(|dst| {
                                ffi::size_policy_expand(
                                    dst,
                                    tmp_12.create(|dst| {
                                        ffi::init_size_policy(
                                            dst,
                                            *ffi::global_undefinedsize().cast::<f32>(),
                                        );
                                    }),
                                );
                            }),
                            true,
                        );
                    }),
                );
            }
        }
        // Add a reference as setElement is expecting it
        ffi::im_element_add_ref(new_element);
        ffi::im_container_set_element(new_container, new_element);
        ffi::im_element_set_z_ordering(new_container, ffi::im_element_get_z_ordering(this));
        // Link to this element/owning GUI
        ffi::im_container_set_owner_parent(
            new_container,
            *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
            this,
        );
        let new_size_storage = std::pin::pin!(Storage::<8>::new(None));
        let new_size = new_size_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        if (*this.add(IM_DIVIDER_ORIENTATION).cast::<u32>() as i32) == (DO_HORIZONTAL as i32) {
            // If we're not given a size, fit to the element size
            if container_size == *ffi::global_undefinedsize().cast::<f32>() {
                *new_size.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(new_element);
            } else {
                *new_size.wrapping_add(0).cast::<f32>() = container_size;
            }
            // Base the height on our current one
            *new_size.wrapping_add(4).cast::<f32>() = ffi::im_element_get_size_y(this);
        } else {
            // If we're not given a size, fit to the element size
            if container_size == *ffi::global_undefinedsize().cast::<f32>() {
                *new_size.wrapping_add(4).cast::<f32>() = ffi::im_element_get_size_y(new_element);
            } else {
                *new_size.wrapping_add(4).cast::<f32>() = container_size;
            }
            // Base the width on our current one
            *new_size.wrapping_add(0).cast::<f32>() = ffi::im_element_get_size_x(this);
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_container_set_size(
                new_container,
                tmp_15.create(|dst| {
                    copy_bytes(new_size, dst, 8);
                }),
            );
        }
        ffi::im_container_set_alignment(
            new_container,
            *this.add(IM_DIVIDER_CONTENTS_X_ALIGNMENT).cast::<u32>(),
            *this.add(IM_DIVIDER_CONTENTS_Y_ALIGNMENT).cast::<u32>(),
        );
        // Make sure we keep a reference to this
        ffi::im_element_add_ref(new_container);
        ffi::vector_push_back_2(
            this.add(IM_DIVIDER_CONTAINERS),
            (&raw mut new_container).cast::<u8>(),
        );
        // Signal that something new has changed
        ffi::im_element_on_relayout(this);
        // get rid of the reference we were given
        ffi::im_element_release(new_element);
        new_container
    }
}

// IMDivider::findElement
pub(crate) unsafe extern "C" fn im_divider_find_element(this: Ptr, element_name: Ptr) -> Ptr {
    unsafe {
        // Check if this is the droid we're looking for
        if ffi::std_equal(this.add(IM_ELEMENT_NAME), element_name) {
            // Up our reference count
            ffi::im_element_add_ref(this);
            this
        } else {
            {
                let range2: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                        let container: Ptr = view::cursor(begin2);
                        {
                            let results: Ptr = ffi::im_container_find_element(
                                *container.cast::<Ptr>(),
                                element_name,
                            );
                            if results != NULL {
                                return results;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            // if we've got this, far we don't have it and so report
            NULL
        }
    }
}

// IMDivider::setPauseBehaviors
pub(crate) unsafe extern "C" fn im_divider_set_pause_behaviors(this: Ptr, pause: bool) {
    unsafe {
        ffi::im_element_set_pause_behaviors(this, pause);
        {
            let range1: Ptr = this.add(IM_DIVIDER_CONTAINERS);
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
                    let container: Ptr = view::cursor(begin1);
                    {
                        ffi::im_container_set_pause_behaviors(*container.cast::<Ptr>(), pause);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// IMDivider::clense
pub(crate) unsafe extern "C" fn im_divider_clense(this: Ptr) {
    unsafe {
        ffi::im_element_clense(this);
        ffi::vector_clear(this.add(IM_DIVIDER_CONTAINERS));
    }
}

// IMDivider::~IMDivider
pub(crate) unsafe extern "C" fn destroy_im_divider_im_divider(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_divider_get_element_type_name(dst, this);
                }),
            );
        }
        let deletelist_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let deletelist = deletelist_storage.create(|dst| {
            ffi::init_vector(dst, this.add(IM_DIVIDER_CONTAINERS));
        });
        ffi::vector_clear(this.add(IM_DIVIDER_CONTAINERS));
        {
            let range1: Ptr = deletelist;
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

        Array::<8>::release(this.add(IM_DIVIDER_CONTAINERS));
        super::im_element::destroy_im_element_im_element(this);
    }
}

// IMDivider::DestroyedIMElement
pub(crate) unsafe extern "C" fn im_divider_destroyed_im_element(this: Ptr, element: Ptr) {
    unsafe {
        {
            let mut i: i32 = (view::elements::<8>(this.add(IM_DIVIDER_CONTAINERS)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IM_DIVIDER_CONTAINERS)).get(i as u64))
                        .cast::<Ptr>()
                        == element
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    this.add(IM_DIVIDER_CONTAINERS),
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
                                                                this.add(IM_DIVIDER_CONTAINERS),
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
        ffi::im_element_destroyed_im_element(this, element);
    }
}

// IMDivider::DestroyedIMGUI
pub(crate) unsafe extern "C" fn im_divider_destroyed_imgui(this: Ptr, imgui: Ptr) {
    unsafe {
        ffi::im_element_destroyed_imgui(this, imgui);
    }
}

pub(crate) unsafe fn append_default(this: Ptr, element: Ptr) -> Ptr {
    unsafe { im_divider_append(this, element, *ffi::global_undefinedsize().cast::<f32>()) }
}

use crate::view::nodes::{Array, Field};

unsafe extern "C" fn delete_widget(this: Ptr) {
    unsafe {
        destroy_im_divider_im_divider(this);
        crate::view::allocations::delete_scalar::<432>(this)
    }
}

crate::class::derived_class!("9IMDivider","9IMElement"; @table 95, {
    let mut entries=super::im_element::methods();
    entries[0]=im_divider_destroyed_im_element as *const ();
    entries[1]=im_divider_destroyed_imgui as *const ();
    entries[2]=im_divider_get_element_type_name as *const ();
    entries[3]=im_divider_set_owner_parent as *const ();
    entries[48]=im_divider_render as *const ();
    entries[61]=im_divider_update as *const ();
    entries[64]=im_divider_do_relayout as *const ();
    entries[65]=im_divider_do_screen_resize as *const ();
    entries[90]=im_divider_find_element as *const ();
    entries[91]=im_divider_clense as *const ();
    entries[92]=im_divider_set_pause_behaviors as *const ();
    entries[93]=destroy_im_divider_im_divider as *const ();
    entries[94]=delete_widget as *const ();
    entries
});
pub(super) const fn methods() -> [*const (); 95] {
    let mut out = [std::ptr::null(); 95];
    let mut i = 0;
    while i < 95 {
        out[i] = TABLE.0[i + 2];
        i += 1;
    }
    out
}
