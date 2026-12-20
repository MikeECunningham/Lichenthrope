//! GUI/IMUI/im_container from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_container.cpp
//      Developer: Wolfire Games LLC
//    Description: Most basic container, fixed size that simply serves to
//                 contain a single element (and supports a number of
//                 'floating' elements)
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
#[path = "bindings/im_container.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const SIZE_POLICY_ERROR_ON_OVERFLOW: usize = 8;
const SIZE_POLICY_DEFAULT_SIZE: usize = 12;
const SIZE_POLICY_MAX_SIZE: usize = 16;
const SIZE_POLICY_EXPANSION_POLICY: usize = 20;
const AH_FLOATING_ELEMENT_ELEMENT: usize = 8;
pub(super) const IM_CONTAINER_CONTENTS: usize = 440;
const IM_CONTAINER_CONTENTS_X_ALIGNMENT: usize = 456;
const IM_CONTAINER_CONTENTS_Y_ALIGNMENT: usize = 460;
const IM_CONTAINER_BACKGROUND_IMAGE: usize = 464;
const IM_CONTAINER_SIZE_POLICY_X: usize = 472;
const IM_CONTAINER_SIZE_POLICY_Y: usize = 496;
const IM_ELEMENT_OWNER: usize = 160;
const IM_ELEMENT_PARENT: usize = 152;
const IM_CONTAINER_FLOATING_CONTENTS: usize = 392;
const PAIR_SECOND: usize = 32;
const IM_ELEMENT_SIZE: usize = 8;
const IM_CONTAINER_CONTENTS_OFFSET: usize = 448;
const GUI_STATE_INHERITED_MOUSE_OVER: usize = 12;
const GUI_STATE_INHERITED_MOUSE_DOWN: usize = 13;
const GUI_STATE_INHERITED_MOUSE_STATE: usize = 16;
const IM_ELEMENT_DRAW_DISPLACEMENT: usize = 24;
const AH_FLOATING_ELEMENT_RELATIVE_POS: usize = 20;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_2: usize = 1;
const IM_ELEMENT_NAME: usize = 120;
const CONTAINER_EXPANSION_STATIC: u32 = 0u32;
const CONTAINER_EXPANSION_EXPAND: u32 = 1u32;
const CONTAINER_EXPANSION_INHERIT_MAX: u32 = 2u32;
const CA_CENTER: u32 = 1u32;
const CA_LEFT: u32 = 0u32;
const CA_RIGHT: u32 = 2u32;
const CA_TOP: u32 = 0u32;
const CA_BOTTOM: u32 = 2u32;

// SizePolicy::SizePolicy
pub(crate) unsafe extern "C" fn initialize_size_policy_size_policy(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(policy::TABLE_PTR);
        *this.add(SIZE_POLICY_ERROR_ON_OVERFLOW).cast::<bool>() = true;
        *this.add(SIZE_POLICY_DEFAULT_SIZE).cast::<f32>() =
            *ffi::global_undefinedsize().cast::<f32>();
        *this.add(SIZE_POLICY_MAX_SIZE).cast::<f32>() = *ffi::global_undefinedsize().cast::<f32>();
        *this.add(SIZE_POLICY_EXPANSION_POLICY).cast::<u32>() = CONTAINER_EXPANSION_STATIC;
    }
}

// SizePolicy::SizePolicy
pub(crate) unsafe extern "C" fn initialize_size_policy_size_policy_2(this: Ptr, default_size: f32) {
    unsafe {
        this.cast::<*const ()>().write(policy::TABLE_PTR);
        *this.add(SIZE_POLICY_ERROR_ON_OVERFLOW).cast::<bool>() = true;
        *this.add(SIZE_POLICY_EXPANSION_POLICY).cast::<u32>() = CONTAINER_EXPANSION_STATIC;
        *this.add(SIZE_POLICY_DEFAULT_SIZE).cast::<f32>() = default_size;
        *this.add(SIZE_POLICY_MAX_SIZE).cast::<f32>() = default_size;
    }
}

// SizePolicy::expand
pub(crate) unsafe extern "C" fn size_policy_expand(output: Ptr, this: Ptr, max_size: f32) -> Ptr {
    unsafe {
        *this.add(SIZE_POLICY_EXPANSION_POLICY).cast::<u32>() = CONTAINER_EXPANSION_EXPAND;
        *this.add(SIZE_POLICY_MAX_SIZE).cast::<f32>() = max_size;
        ffi::init_size_policy(output, this);
        output
    }
}

// SizePolicy::inheritMax
pub(crate) unsafe extern "C" fn size_policy_inherit_max(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        *this.add(SIZE_POLICY_EXPANSION_POLICY).cast::<u32>() = CONTAINER_EXPANSION_INHERIT_MAX;
        ffi::init_size_policy(output, this);
        output
    }
}

// SizePolicy::staticMax
pub(crate) unsafe extern "C" fn size_policy_static_max(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        *this.add(SIZE_POLICY_EXPANSION_POLICY).cast::<u32>() = CONTAINER_EXPANSION_STATIC;
        ffi::init_size_policy(output, this);
        output
    }
}

// SizePolicy::overflowClip
pub(crate) unsafe extern "C" fn size_policy_overflow_clip(
    output: Ptr,
    this: Ptr,
    should_clip: bool,
) -> Ptr {
    unsafe {
        *this.add(SIZE_POLICY_ERROR_ON_OVERFLOW).cast::<bool>() = !should_clip;
        ffi::init_size_policy(output, this);
        output
    }
}

// AHFloatingElement::AHFloatingElement
pub(crate) unsafe fn initialize_ah_floating_element_ah_floating_element(this: Ptr) {
    unsafe {
        this.write_bytes(0, 32);
        this.cast::<*const ()>().write(floating::TABLE_PTR);
        *this.add(AH_FLOATING_ELEMENT_ELEMENT).cast::<Ptr>() = NULL;
    }
}

// AHFloatingElement::setElement
pub(crate) unsafe extern "C" fn ah_floating_element_set_element(this: Ptr, element: Ptr) {
    unsafe {
        if *this.add(AH_FLOATING_ELEMENT_ELEMENT).cast::<Ptr>() != NULL {
            ffi::im_element_release(*this.add(AH_FLOATING_ELEMENT_ELEMENT).cast::<Ptr>());
        }
        if element != NULL {
            ffi::im_element_add_ref(element);
        }
        *this.add(AH_FLOATING_ELEMENT_ELEMENT).cast::<Ptr>() = element;
    }
}

// AHFloatingElement::~AHFloatingElement
pub(crate) unsafe extern "C" fn destroy_ah_floating_element_ah_floating_element(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(floating::TABLE_PTR);
        if *this.add(AH_FLOATING_ELEMENT_ELEMENT).cast::<Ptr>() != NULL {
            ffi::im_element_release(*this.add(AH_FLOATING_ELEMENT_ELEMENT).cast::<Ptr>());
        }
    }
}

// IMContainer::IMContainer
pub(crate) unsafe fn initialize_im_container_im_container(
    this: Ptr,
    _name: Ptr,
    _size_x: Ptr,
    _size_y: Ptr,
) {
    unsafe {
        super::im_element::initialize_im_element_im_element(this, _name);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 128);

        FloatingChildren::init(this.add(IM_CONTAINER_FLOATING_CONTENTS));
        super::style::copy_policy(this.add(IM_CONTAINER_SIZE_POLICY_X), _size_x);
        super::style::copy_policy(this.add(IM_CONTAINER_SIZE_POLICY_Y), _size_y);

        *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() = NULL;
        *this.add(IM_CONTAINER_CONTENTS_X_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_CONTAINER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = NULL;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_container_get_element_type_name(dst, this);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_container_set_size(
                this,
                tmp_2.create(|dst| {
                    (view::Components::<2>([
                        *this
                            .add(IM_CONTAINER_SIZE_POLICY_X)
                            .add(SIZE_POLICY_DEFAULT_SIZE)
                            .cast::<f32>(),
                        *this
                            .add(IM_CONTAINER_SIZE_POLICY_Y)
                            .add(SIZE_POLICY_DEFAULT_SIZE)
                            .cast::<f32>(),
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMContainer::IMContainer
pub(crate) unsafe fn initialize_im_container_im_container_2(this: Ptr, _size_x: Ptr, _size_y: Ptr) {
    unsafe {
        super::im_element::initialize_unnamed(this);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(392).write_bytes(0, 128);

        FloatingChildren::init(this.add(IM_CONTAINER_FLOATING_CONTENTS));
        super::style::copy_policy(this.add(IM_CONTAINER_SIZE_POLICY_X), _size_x);
        super::style::copy_policy(this.add(IM_CONTAINER_SIZE_POLICY_Y), _size_y);

        *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() = NULL;
        *this.add(IM_CONTAINER_CONTENTS_X_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_CONTAINER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = NULL;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_container_get_element_type_name(dst, this);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_container_set_size(
                this,
                tmp_2.create(|dst| {
                    (view::Components::<2>([
                        *this
                            .add(IM_CONTAINER_SIZE_POLICY_X)
                            .add(SIZE_POLICY_DEFAULT_SIZE)
                            .cast::<f32>(),
                        *this
                            .add(IM_CONTAINER_SIZE_POLICY_Y)
                            .add(SIZE_POLICY_DEFAULT_SIZE)
                            .cast::<f32>(),
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMContainer::setOwnerParent
pub(crate) unsafe extern "C" fn im_container_set_owner_parent(this: Ptr, owner: Ptr, parent: Ptr) {
    unsafe {
        *this.add(IM_ELEMENT_OWNER).cast::<Ptr>() = owner;
        *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() = parent;
        // Simply pass this on to the children
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            ffi::im_element_set_owner_parent(
                *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>(),
                owner,
                this,
            );
        }
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        ffi::im_element_set_owner_parent(
                            ffi::ah_floating_element_get_element(
                                *floating_content.add(PAIR_SECOND).cast::<Ptr>(),
                            ),
                            owner,
                            this,
                        );
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// IMContainer::setSizePolicy
pub(crate) unsafe extern "C" fn im_container_set_size_policy(this: Ptr, size_x: Ptr, size_y: Ptr) {
    unsafe {
        ffi::size_policy_assign(this.add(IM_CONTAINER_SIZE_POLICY_X), size_x);
        ffi::size_policy_assign(this.add(IM_CONTAINER_SIZE_POLICY_Y), size_y);
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_container_set_size(
                this,
                tmp.create(|dst| {
                    (view::Components::<2>([
                        *this
                            .add(IM_CONTAINER_SIZE_POLICY_X)
                            .add(SIZE_POLICY_DEFAULT_SIZE)
                            .cast::<f32>(),
                        *this
                            .add(IM_CONTAINER_SIZE_POLICY_Y)
                            .add(SIZE_POLICY_DEFAULT_SIZE)
                            .cast::<f32>(),
                    ]))
                    .store(dst);
                }),
            );
        }
    }
}

// IMContainer::getElementTypeName
pub(crate) unsafe extern "C" fn im_container_get_element_type_name(output: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, c_text(c"Container"));
        output
    }
}

// IMContainer::setSize
pub(crate) unsafe extern "C" fn im_container_set_size(
    this: Ptr,
    mut size: crate::view::Components<2>,
) {
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        // resize the container
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                crate::view::Components::<2>::load(tmp.create(|dst| {
                    copy_bytes(size, dst, 8);
                })),
            );
        }
        // Now reposition our contents
        ffi::im_container_position_by_alignment(this);
    }
}

// IMContainer::setSizeX
pub(crate) unsafe extern "C" fn im_container_set_size_x(this: Ptr, x: f32) {
    unsafe {
        // resize the container
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                crate::view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>([
                        x,
                        *this.add(IM_ELEMENT_SIZE).wrapping_add(4).cast::<f32>(),
                    ]))
                    .store(dst);
                })),
            );
        }
        // Now reposition our contents
        ffi::im_container_position_by_alignment(this);
    }
}

// IMContainer::setSizeY
pub(crate) unsafe extern "C" fn im_container_set_size_y(this: Ptr, y: f32) {
    unsafe {
        // resize the container
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size(
                this,
                crate::view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>([
                        *this.add(IM_ELEMENT_SIZE).wrapping_add(0).cast::<f32>(),
                        y,
                    ]))
                    .store(dst);
                })),
            );
        }
        // Now reposition our contents
        ffi::im_container_position_by_alignment(this);
    }
}

// IMContainer::clear
pub(crate) unsafe extern "C" fn im_container_clear(this: Ptr) {
    unsafe {
        let deletemap_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let deletemap = deletemap_storage.create(|dst| {
            ffi::init_map(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
        });
        ffi::map_clear(this.add(IM_CONTAINER_FLOATING_CONTENTS));
        {
            let range1: Ptr = deletemap;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let it: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        ffi::delete_ah_floating_element(*it.add(PAIR_SECOND).cast::<Ptr>());
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        // clear the contained element
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            ffi::im_element_release(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
        }
        *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() = NULL;
        *this.add(IM_CONTAINER_CONTENTS_X_ALIGNMENT).cast::<u32>() = CA_CENTER;
        *this.add(IM_CONTAINER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = CA_CENTER;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp.create(|dst| {
                (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
            }))
            .store(this.add(IM_CONTAINER_CONTENTS_OFFSET));
        }
        if *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() != NULL {
            ffi::im_element_release(*this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>());
        }
        // clear the background
        *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = NULL;
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_container_set_size(
                this,
                tmp_2.create(|dst| {
                    ffi::im_element_get_default_size(dst, this);
                }),
            );
        }
        ffi::im_element_set_displacement(this);
        ffi::im_element_on_relayout(this);
    }
}

// IMContainer::update
pub(crate) unsafe extern "C" fn im_container_update(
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
        // Simply pass this on to the children
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_update_2(
                    *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>(),
                    delta,
                    tmp_3.create(|dst| {
                        ffi::vec2_add(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::vec2_add(
                                    dst,
                                    draw_offset,
                                    this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                );
                            }),
                            this.add(IM_CONTAINER_CONTENTS_OFFSET),
                        );
                    }),
                    guistate,
                );
            }
        }
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            'cycle_1: while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let floating_element: Ptr =
                            *floating_content.add(PAIR_SECOND).cast::<Ptr>();
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_element_update_2(
                                ffi::ah_floating_element_get_element(floating_element),
                                delta,
                                tmp_5.create(|dst| {
                                    ffi::vec2_add(
                                        dst,
                                        tmp_4.create(|dst| {
                                            ffi::vec2_add(
                                                dst,
                                                draw_offset,
                                                this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                            );
                                        }),
                                        floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS),
                                    );
                                }),
                                guistate,
                            );
                        }
                        if ffi::map_empty(this.add(IM_CONTAINER_FLOATING_CONTENTS)) {
                            break 'cycle_1;
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        *guistate.add(GUI_STATE_INHERITED_MOUSE_OVER).cast::<bool>() = mouse_over_state;
        *guistate.add(GUI_STATE_INHERITED_MOUSE_DOWN).cast::<bool>() = mouse_down_state;
        *guistate.add(GUI_STATE_INHERITED_MOUSE_STATE).cast::<u32>() = current_mouse_state;
    }
}

// IMContainer::render
pub(crate) unsafe extern "C" fn im_container_render(
    this: Ptr,
    mut draw_offset: crate::view::Components<2>,
    mut clip_pos: crate::view::Components<2>,
    mut clip_size: crate::view::Components<2>,
) {
    let draw_offset = (&raw mut draw_offset).cast::<u8>();
    let clip_pos = (&raw mut clip_pos).cast::<u8>();
    let clip_size = (&raw mut clip_size).cast::<u8>();
    unsafe {
        // See if we need to adjust clip for this container
        let current_clip_pos_storage = std::pin::pin!(Storage::<8>::new(None));
        let current_clip_pos = current_clip_pos_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        let current_clip_size_storage = std::pin::pin!(Storage::<8>::new(None));
        let current_clip_size = current_clip_size_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        if (ffi::im_element_get_size_x(this) == *ffi::global_undefinedsize().cast::<f32>())
            || (ffi::im_element_get_size_y(this) == *ffi::global_undefinedsize().cast::<f32>())
        {
            view::Components::<2>::load(clip_pos).store(current_clip_pos);
            view::Components::<2>::load(clip_size).store(current_clip_size);
        } else {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
                }))
                .store(current_clip_pos);
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_2.create(|dst| {
                    ffi::im_element_get_size(dst, this);
                }))
                .store(current_clip_size);
            }
        }
        // Do whatever the superclass wants
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_render(
                this,
                crate::view::Components::<2>::load(tmp_3.create(|dst| {
                    copy_bytes(draw_offset, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_4.create(|dst| {
                    copy_bytes(current_clip_pos, dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_5.create(|dst| {
                    copy_bytes(current_clip_size, dst, 8);
                })),
            );
        }
        // Render the background, if any
        if *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() != NULL {
            {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_image_render(
                    *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>(),
                    tmp_6.create(|dst| {
                        ffi::vec2_add(dst, draw_offset, this.add(IM_ELEMENT_DRAW_DISPLACEMENT));
                    }),
                    tmp_7.create(|dst| {
                        copy_bytes(current_clip_pos, dst, 8);
                    }),
                    tmp_8.create(|dst| {
                        copy_bytes(current_clip_size, dst, 8);
                    }),
                );
            }
        }
        // Render the contents
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            {
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_render_2(
                    *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>(),
                    tmp_10.create(|dst| {
                        ffi::vec2_add(
                            dst,
                            tmp_9.create(|dst| {
                                ffi::vec2_add(
                                    dst,
                                    draw_offset,
                                    this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                );
                            }),
                            this.add(IM_CONTAINER_CONTENTS_OFFSET),
                        );
                    }),
                    tmp_11.create(|dst| {
                        copy_bytes(current_clip_pos, dst, 8);
                    }),
                    tmp_12.create(|dst| {
                        copy_bytes(current_clip_size, dst, 8);
                    }),
                );
            }
        }
        // Render the floating elements
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let floating_element: Ptr =
                            *floating_content.add(PAIR_SECOND).cast::<Ptr>();
                        {
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_element_render_2(
                                ffi::ah_floating_element_get_element(floating_element),
                                tmp_14.create(|dst| {
                                    ffi::vec2_add(
                                        dst,
                                        tmp_13.create(|dst| {
                                            ffi::vec2_add(
                                                dst,
                                                draw_offset,
                                                this.add(IM_ELEMENT_DRAW_DISPLACEMENT),
                                            );
                                        }),
                                        floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS),
                                    );
                                }),
                                tmp_15.create(|dst| {
                                    copy_bytes(current_clip_pos, dst, 8);
                                }),
                                tmp_16.create(|dst| {
                                    copy_bytes(current_clip_size, dst, 8);
                                }),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// IMContainer::doRelayout
pub(crate) unsafe extern "C" fn im_container_do_relayout(this: Ptr) {
    unsafe {
        // Invoke the elements relayout
        ffi::im_element_do_relayout(this);
        // Make sure background image has kept up with any resizing
        if *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() != NULL {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_element_set_size_2(
                    *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>(),
                    tmp.create(|dst| {
                        ffi::im_element_get_size(dst, this);
                    }),
                );
            }
        }
        // Make sure background image has kept up with any resizing
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            ffi::im_element_do_relayout_2(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
        }
        // Now trigger the children
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let felement: Ptr = *floating_content.add(PAIR_SECOND).cast::<Ptr>();
                        // see if we need to center this element
                        if (*ffi::ah_floating_element_centering(felement)
                            .add(PAIR_FIRST)
                            .cast::<bool>()
                            && (ffi::im_element_get_size_x(this)
                                != *ffi::global_undefinedsize().cast::<f32>()))
                            && (ffi::im_element_get_size_x(ffi::ah_floating_element_get_element(
                                felement,
                            )) != *ffi::global_undefinedsize().cast::<f32>())
                        {
                            let center: f32 = ffi::im_element_get_size_x(this) / 2.0f32;
                            *felement
                                .add(AH_FLOATING_ELEMENT_RELATIVE_POS)
                                .wrapping_add(0)
                                .cast::<f32>() = center
                                - (ffi::im_element_get_size_x(
                                    ffi::ah_floating_element_get_element(felement),
                                ) / 2.0f32);
                        }
                        if (*ffi::ah_floating_element_centering(felement)
                            .add(PAIR_SECOND_2)
                            .cast::<bool>()
                            && (ffi::im_element_get_size_y(this)
                                != *ffi::global_undefinedsize().cast::<f32>()))
                            && (ffi::im_element_get_size_y(ffi::ah_floating_element_get_element(
                                felement,
                            )) != *ffi::global_undefinedsize().cast::<f32>())
                        {
                            let center_2: f32 = ffi::im_element_get_size_y(this) / 2.0f32;
                            *felement
                                .add(AH_FLOATING_ELEMENT_RELATIVE_POS)
                                .wrapping_add(4)
                                .cast::<f32>() = center_2
                                - (ffi::im_element_get_size_y(
                                    ffi::ah_floating_element_get_element(felement),
                                ) / 2.0f32);
                        }
                        ffi::im_element_do_relayout_2(ffi::ah_floating_element_get_element(
                            felement,
                        ));
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        // now make sure everything is fine with our container
        ffi::im_container_check_region(this);
    }
}

// IMContainer::checkRegion
pub(crate) unsafe extern "C" fn im_container_check_region(this: Ptr) {
    unsafe {
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() == NULL {
            // we have nothing to do
            return;
        }
        // first reposition our element
        ffi::im_container_position_by_alignment(this);
        // now see if we exceed the dimensions of container in any direction
        let ul_storage = std::pin::pin!(Storage::<8>::new(None));
        let ul = ul_storage.create(|dst| {
            copy_bytes(this.add(IM_CONTAINER_CONTENTS_OFFSET), dst, 8);
        });
        let lr_storage = std::pin::pin!(Storage::<8>::new(None));
        let lr = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            lr_storage.create(|dst| {
                ffi::vec2_add(
                    dst,
                    this.add(IM_CONTAINER_CONTENTS_OFFSET),
                    tmp.create(|dst| {
                        ffi::im_element_get_size(
                            dst,
                            *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>(),
                        );
                    }),
                );
            })
        };
        // see if we're over in the x dimension
        if (*ul.wrapping_add(0).cast::<f32>() != *ffi::global_undefinedsize().cast::<f32>())
            && ((*ul.wrapping_add(0).cast::<f32>() < (0i32 as f32))
                || (*lr.wrapping_add(0).cast::<f32>() > ffi::im_element_get_size_x(this)))
        {
            let needed_size: f32 =
                ffi::im_element_get_size_x(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
            let mut max_size: f32 = *ffi::global_undefinedsize().cast::<f32>();
            if (*this
                .add(IM_CONTAINER_SIZE_POLICY_X)
                .add(SIZE_POLICY_EXPANSION_POLICY)
                .cast::<u32>() as i32)
                == (CONTAINER_EXPANSION_INHERIT_MAX as i32)
            {
                if *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() != NULL {
                    max_size =
                        ffi::im_element_get_size_x(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>());
                } else {
                    max_size = *this
                        .add(IM_CONTAINER_SIZE_POLICY_X)
                        .add(SIZE_POLICY_MAX_SIZE)
                        .cast::<f32>();
                }
            }
            // if we have no max, just treat it as the size we need
            if max_size == *ffi::global_undefinedsize().cast::<f32>() {
                max_size =
                    ffi::im_element_get_size_x(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
            }
            let new_size: f32 = crate::math::scalar::minimum::<f32>(needed_size, max_size);
            if new_size != ffi::im_element_get_size_x(this) {
                ffi::im_container_set_size_x(this, new_size);
                // see if we need to (and should) through an overflow error
                if (ffi::im_element_get_size_x(this) > max_size)
                    && *this
                        .add(IM_CONTAINER_SIZE_POLICY_X)
                        .add(SIZE_POLICY_ERROR_ON_OVERFLOW)
                        .cast::<bool>()
                {
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::im_element_on_error(
                            this,
                            tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"Container overflow for object "),
                                    (*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>())
                                        .add(IM_ELEMENT_NAME),
                                );
                            }),
                        );
                    }
                }
            }
        }
        // see if we're over in the y dimension
        if (*ul.wrapping_add(4).cast::<f32>() != *ffi::global_undefinedsize().cast::<f32>())
            && ((*ul.wrapping_add(4).cast::<f32>() < (0i32 as f32))
                || (*lr.wrapping_add(4).cast::<f32>() > ffi::im_element_get_size_y(this)))
        {
            let needed_size_2: f32 =
                ffi::im_element_get_size_y(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
            let mut max_size_2: f32 = *ffi::global_undefinedsize().cast::<f32>();
            if (*this
                .add(IM_CONTAINER_SIZE_POLICY_Y)
                .add(SIZE_POLICY_EXPANSION_POLICY)
                .cast::<u32>() as i32)
                == (CONTAINER_EXPANSION_INHERIT_MAX as i32)
            {
                if *this.add(IM_ELEMENT_PARENT).cast::<Ptr>() != NULL {
                    max_size_2 =
                        ffi::im_element_get_size_y(*this.add(IM_ELEMENT_PARENT).cast::<Ptr>());
                } else {
                    max_size_2 = *this
                        .add(IM_CONTAINER_SIZE_POLICY_Y)
                        .add(SIZE_POLICY_MAX_SIZE)
                        .cast::<f32>();
                }
            }
            // if we have no max, just treat it as the size we need
            if max_size_2 == *ffi::global_undefinedsize().cast::<f32>() {
                max_size_2 =
                    ffi::im_element_get_size_y(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
            }
            let new_size_2: f32 = crate::math::scalar::minimum::<f32>(needed_size_2, max_size_2);
            if new_size_2 != ffi::im_element_get_size_y(this) {
                ffi::im_container_set_size_y(this, new_size_2);
                // see if we need to (and should) through an overflow error
                if (ffi::im_element_get_size_y(this) > max_size_2)
                    && *this
                        .add(IM_CONTAINER_SIZE_POLICY_X)
                        .add(SIZE_POLICY_ERROR_ON_OVERFLOW)
                        .cast::<bool>()
                {
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::im_element_on_error(
                            this,
                            tmp_3.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"Container overflow for object "),
                                    (*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>())
                                        .add(IM_ELEMENT_NAME),
                                );
                            }),
                        );
                    }
                }
            }
        }
    }
}

// IMContainer::doScreenResize
pub(crate) unsafe extern "C" fn im_container_do_screen_resize(this: Ptr) {
    unsafe {
        // Invoke the superclass's method
        ffi::im_element_do_screen_resize(this);
        // Now trigger the children
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            ffi::im_element_do_screen_resize_2(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
        }
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        ffi::im_element_do_screen_resize_2(ffi::ah_floating_element_get_element(
                            *floating_content.add(PAIR_SECOND).cast::<Ptr>(),
                        ));
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// IMContainer::addFloatingElement
pub(crate) unsafe extern "C" fn im_container_add_floating_element(
    this: Ptr,
    element: Ptr,
    name: Ptr,
    mut position: crate::view::Components<2>,
    z: i32,
) {
    let position = (&raw mut position).cast::<u8>();
    unsafe {
        let centering_storage = std::pin::pin!(Storage::<2>::new(None));
        let centering = centering_storage.create(|dst| {
            ffi::init_pair(dst);
        });
        // see if we've got real coordinates and if not, make some
        if *position.wrapping_add(0).cast::<f32>() == *ffi::global_undefinedsize().cast::<f32>() {
            *centering.add(PAIR_FIRST).cast::<bool>() = true;
            *position.wrapping_add(0).cast::<f32>() = 0.0f32;
        } else {
            *centering.add(PAIR_FIRST).cast::<bool>() = false;
        }
        if *position.wrapping_add(4).cast::<f32>() == *ffi::global_undefinedsize().cast::<f32>() {
            *centering.add(PAIR_SECOND_2).cast::<bool>() = true;
            *position.wrapping_add(4).cast::<f32>() = 0.0f32;
        } else {
            *centering.add(PAIR_SECOND_2).cast::<bool>() = false;
        }
        // Make sure the element has the name
        ffi::im_element_set_name(element, name);
        let floating_element: Ptr = ffi::new_ah_floating_element();
        view::Components::<2>::load(position)
            .store(floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS));
        ffi::ah_floating_element_set_element(floating_element, element);
        ffi::pair_assign(
            ffi::ah_floating_element_centering(floating_element),
            centering,
        );
        // See if we're replacing an element
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS), name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                }),
            )
        } {
            ffi::delete_ah_floating_element(
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>(),
            );
        }
        *(ffi::map_at(this.add(IM_CONTAINER_FLOATING_CONTENTS), name)).cast::<Ptr>() =
            floating_element;
        // Link to this element/owning GUI
        ffi::im_element_set_owner_parent(element, *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(), this);
        // Make sure it's in front of us
        if z < 1i32 {
            ffi::im_element_set_z_ordering(
                element,
                ffi::im_element_get_z_ordering(this)
                    .wrapping_add(ffi::im_element_get_z_ordering(element)),
            );
        } else {
            ffi::im_element_set_z_ordering(
                element,
                ffi::im_element_get_z_ordering(this).wrapping_add(z),
            );
        }
        // Signal that something new has changed
        ffi::im_element_on_relayout(this);
        // release the ref we were given for this method
        ffi::im_element_release(element);
    }
}

// IMContainer::setElement
pub(crate) unsafe extern "C" fn im_container_set_element(this: Ptr, element: Ptr) {
    unsafe {
        if !(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>()).is_null() {
            ffi::im_element_release(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
        }
        *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() = element;
        ffi::im_element_set_owner_parent(
            *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>(),
            *this.add(IM_ELEMENT_OWNER).cast::<Ptr>(),
            this,
        );
        ffi::im_container_position_by_alignment(this);
        ffi::im_element_on_relayout(this);
    }
}

// IMContainer::positionByAlignment
pub(crate) unsafe extern "C" fn im_container_position_by_alignment(this: Ptr) {
    unsafe {
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() == NULL {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>([0i32 as f32, 0i32 as f32])).store(dst);
                }))
                .store(this.add(IM_CONTAINER_CONTENTS_OFFSET));
            }
            return;
        }
        // compute the horizontal position
        if (*this.add(IM_CONTAINER_CONTENTS_X_ALIGNMENT).cast::<u32>() as i32) == (CA_LEFT as i32) {
            *this
                .add(IM_CONTAINER_CONTENTS_OFFSET)
                .wrapping_add(0)
                .cast::<f32>() = 0i32 as f32;
        } else {
            if (*this.add(IM_CONTAINER_CONTENTS_X_ALIGNMENT).cast::<u32>() as i32)
                == (CA_RIGHT as i32)
            {
                *this
                    .add(IM_CONTAINER_CONTENTS_OFFSET)
                    .wrapping_add(0)
                    .cast::<f32>() = ffi::im_element_get_size_x(this)
                    - ffi::im_element_get_size_x(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
            } else {
                *this
                    .add(IM_CONTAINER_CONTENTS_OFFSET)
                    .wrapping_add(0)
                    .cast::<f32>() = (ffi::im_element_get_size_x(this) / 2_f32)
                    - (ffi::im_element_get_size_x(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>())
                        / 2_f32);
            }
        }
        // figure out the vertical position
        if (*this.add(IM_CONTAINER_CONTENTS_Y_ALIGNMENT).cast::<u32>() as i32) == (CA_TOP as i32) {
            *this
                .add(IM_CONTAINER_CONTENTS_OFFSET)
                .wrapping_add(4)
                .cast::<f32>() = 0.0f64 as f32;
        } else {
            if (*this.add(IM_CONTAINER_CONTENTS_Y_ALIGNMENT).cast::<u32>() as i32)
                == (CA_BOTTOM as i32)
            {
                *this
                    .add(IM_CONTAINER_CONTENTS_OFFSET)
                    .wrapping_add(4)
                    .cast::<f32>() = ffi::im_element_get_size_y(this)
                    - ffi::im_element_get_size_y(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>());
            } else {
                *this
                    .add(IM_CONTAINER_CONTENTS_OFFSET)
                    .wrapping_add(4)
                    .cast::<f32>() = (ffi::im_element_get_size_y(this) / 2_f32)
                    - (ffi::im_element_get_size_y(*this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>())
                        / 2_f32);
            }
        }
    }
}

// IMContainer::setAlignment
pub(crate) unsafe extern "C" fn im_container_set_alignment(
    this: Ptr,
    x_alignment: u32,
    y_alignment: u32,
) {
    unsafe {
        *this.add(IM_CONTAINER_CONTENTS_X_ALIGNMENT).cast::<u32>() = x_alignment;
        *this.add(IM_CONTAINER_CONTENTS_Y_ALIGNMENT).cast::<u32>() = y_alignment;
        ffi::im_container_position_by_alignment(this);
    }
}

// IMContainer::removeElement
pub(crate) unsafe extern "C" fn im_container_remove_element(this: Ptr, name: Ptr) -> Ptr {
    unsafe {
        // make sure it exists
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS), name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                }),
            )
        } {
            let floating_element: Ptr =
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>();
            let element: Ptr = ffi::ah_floating_element_get_element(floating_element);
            // since we're returning it
            ffi::im_element_add_ref(element);
            // get rid of the storage
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(IM_CONTAINER_FLOATING_CONTENTS),
                        tmp_2.create(|dst| {
                            copy_bytes(it, dst, 8);
                        }),
                    );
                });
            }
            ffi::delete_ah_floating_element(floating_element);
            // Signal that something new has changed
            ffi::im_element_on_relayout(this);
            element
        } else {
            // If not, let the caller know
            NULL
        }
    }
}

// IMContainer::moveElement
pub(crate) unsafe extern "C" fn im_container_move_element(
    this: Ptr,
    name: Ptr,
    mut new_pos: crate::view::Components<2>,
) {
    let new_pos = (&raw mut new_pos).cast::<u8>();
    unsafe {
        // make sure it exists
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS), name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                }),
            )
        } {
            let floating_element: Ptr =
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>();
            view::Components::<2>::load(new_pos)
                .store(floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS));
        } else {
            // If not, throw an error
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    tmp_4.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_add(dst, c_text(c"Unable to find element "), name);
                            }),
                            c_text(c" to move"),
                        );
                    }),
                );
            }
        }
    }
}

// IMContainer::moveElementRelative
pub(crate) unsafe extern "C" fn im_container_move_element_relative(
    this: Ptr,
    name: Ptr,
    mut pos_change: crate::view::Components<2>,
) {
    let pos_change = (&raw mut pos_change).cast::<u8>();
    unsafe {
        // make sure it exists
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS), name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                }),
            )
        } {
            let floating_element: Ptr =
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>();
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_2.create(|dst| {
                    ffi::vec2_add(
                        dst,
                        floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS),
                        pos_change,
                    );
                }))
                .store(floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS));
            }
        } else {
            // If not, throw an error
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    tmp_5.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_add(dst, c_text(c"Unable to find element "), name);
                            }),
                            c_text(c" to move"),
                        );
                    }),
                );
            }
        }
    }
}

// IMContainer::getElementPosition
pub(crate) unsafe extern "C" fn im_container_get_element_position(
    this: Ptr,
    name: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        // make sure it exists
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS), name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                }),
            )
        } {
            let floating_element: Ptr =
                *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>();
            crate::view::Components::<2>::load(
                floating_element.add(AH_FLOATING_ELEMENT_RELATIVE_POS),
            )
        } else {
            // If not, throw an error
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"GUI Error"));
                    }),
                    tmp_4.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_add(dst, c_text(c"Unable to find element "), name);
                            }),
                            c_text(c" to move"),
                        );
                    }),
                );
            }
            view::Components::<2>([
                *ffi::global_undefinedsize().cast::<f32>(),
                *ffi::global_undefinedsize().cast::<f32>(),
            ])
        }
    }
}

// IMContainer::findElement
pub(crate) unsafe extern "C" fn im_container_find_element(this: Ptr, element_name: Ptr) -> Ptr {
    unsafe {
        // Check if this is the droid we're looking for
        if ffi::std_equal(this.add(IM_ELEMENT_NAME), element_name) {
            ffi::im_element_add_ref(this);
            this
        } else {
            // If not, look at the children
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    this.add(IM_CONTAINER_FLOATING_CONTENTS),
                    this.add(IM_ELEMENT_NAME),
                );
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                    }),
                )
            } {
                let floating_element: Ptr =
                    *ffi::rb_tree_iterator_get(it).add(PAIR_SECOND).cast::<Ptr>();
                let element: Ptr = ffi::ah_floating_element_get_element(floating_element);
                ffi::im_element_add_ref(element);
                element
            } else {
                // If not, let the caller know
                NULL
            }
        }
    }
}

// IMContainer::setBackgroundImage
pub(crate) unsafe extern "C" fn im_container_set_background_image(
    this: Ptr,
    file_name: Ptr,
    mut color: crate::view::Components<4>,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        // See if we already have a background
        if *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() != NULL {
            ffi::im_element_release(*this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>());
        }
        if ffi::std_equal_2(file_name, c_text(c"")) {
            *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = NULL;
            return;
        }
        if (ffi::im_element_get_size_x(this) == *ffi::global_undefinedsize().cast::<f32>())
            || (ffi::im_element_get_size_y(this) == *ffi::global_undefinedsize().cast::<f32>())
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_display_error(
                    tmp.create(|dst|{ffi::init_basic_string(dst, c_text(c"GUI Error"));}),
                     tmp_2.create(|dst|{
                        ffi::init_basic_string(
                            dst,
                             c_text(c"Cannot add a background image to a container with an undefined dimension")
                        );
                    })
                );
            }
        }
        *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = ffi::new_im_image(file_name);
        // Load the image
        ffi::im_image_set_image_file(
            *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>(),
            file_name,
        );
        // Set the size to be the same as this container
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_element_set_size_2(
                *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>(),
                tmp_3.create(|dst| {
                    ffi::im_element_get_size(dst, this);
                }),
            );
        }
        // Set the color
        {
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_element_set_color(
                *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>(),
                tmp_4.create(|dst| {
                    copy_bytes(color, dst, 16);
                }),
            );
        }
        // Set the appropriate rendering order
        ffi::im_element_set_z_ordering(
            *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>(),
            ffi::im_element_get_z_ordering(this),
        );
    }
}

// IMContainer::setPauseBehaviors
pub(crate) unsafe extern "C" fn im_container_set_pause_behaviors(this: Ptr, pause: bool) {
    unsafe {
        ffi::im_element_set_pause_behaviors(this, pause);
        if *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() != NULL {
            ffi::im_element_set_pause_behaviors_2(
                *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>(),
                pause,
            );
        }
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let floating_element: Ptr =
                            *floating_content.add(PAIR_SECOND).cast::<Ptr>();
                        ffi::im_element_set_pause_behaviors_2(
                            ffi::ah_floating_element_get_element(floating_element),
                            pause,
                        );
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// IMContainer::clense
pub(crate) unsafe extern "C" fn im_container_clense(this: Ptr) {
    unsafe {
        ffi::im_element_clense(this);
        ffi::map_clear(this.add(IM_CONTAINER_FLOATING_CONTENTS));
        *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() = NULL;
        *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = NULL;
    }
}

// IMContainer::getFloatingContents
pub(crate) unsafe extern "C" fn im_container_get_floating_contents(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let elements_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let elements = elements_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_reserve(
            elements,
            ffi::map_size(this.add(IM_CONTAINER_FLOATING_CONTENTS)),
        );
        {
            let range1: Ptr = this.add(IM_CONTAINER_FLOATING_CONTENTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let floating_content: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let mut element: Ptr = ffi::ah_floating_element_get_element(
                            *floating_content.add(PAIR_SECOND).cast::<Ptr>(),
                        );
                        ffi::vector_push_back(elements, (&raw mut element).cast::<u8>());
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        ffi::init_vector_2(output, elements);
        output
    }
}

// IMContainer::~IMContainer
pub(crate) unsafe extern "C" fn destroy_im_container_im_container(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_container_get_element_type_name(dst, this);
                }),
            );
        }
        ffi::im_container_clear(this);

        FloatingChildren::release(this.add(IM_CONTAINER_FLOATING_CONTENTS));
        super::im_element::destroy_im_element_im_element(this);
    }
}

// IMContainer::DestroyedIMElement
pub(crate) unsafe extern "C" fn im_container_destroyed_im_element(this: Ptr, element: Ptr) {
    unsafe {
        if element == *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() {
            *this.add(IM_CONTAINER_CONTENTS).cast::<Ptr>() = NULL;
        }
        if element == *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() {
            *this.add(IM_CONTAINER_BACKGROUND_IMAGE).cast::<Ptr>() = NULL;
        }
        let feit_storage = std::pin::pin!(Storage::<8>::new(None));
        let feit = feit_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    feit,
                    tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    feit,
                    tmp_3.create(|dst| {
                        ffi::map_end(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                    }),
                )
            } {
                {
                    if ffi::ah_floating_element_get_element(
                        *ffi::rb_tree_iterator_get(feit)
                            .add(PAIR_SECOND)
                            .cast::<Ptr>(),
                    ) == element
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_5.create(|dst| {
                                ffi::map_erase(
                                    dst,
                                    this.add(IM_CONTAINER_FLOATING_CONTENTS),
                                    tmp_4.create(|dst| {
                                        copy_bytes(feit, dst, 8);
                                    }),
                                );
                            });
                        }
                        {
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_iterator_assign(
                                feit,
                                tmp_6.create(|dst| {
                                    ffi::map_begin(dst, this.add(IM_CONTAINER_FLOATING_CONTENTS));
                                }),
                            );
                        }
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::rb_tree_iterator_next_2(dst, feit, 0i32);
                    });
                }
            }
        }
        ffi::im_element_destroyed_im_element(this, element);
    }
}

// IMContainer::DestroyedIMGUI
pub(crate) unsafe extern "C" fn im_container_destroyed_imgui(this: Ptr, imgui: Ptr) {
    unsafe {
        ffi::im_element_destroyed_imgui(this, imgui);
    }
}

pub(crate) unsafe extern "C" fn expand(dst: Ptr, policy: Ptr) {
    unsafe {
        size_policy_expand(dst, policy, *ffi::global_undefinedsize().cast::<f32>());
    }
}

use crate::view::nodes::{Field, Ordered, Text, Word};
type FloatingChildren = Ordered<Text, Word>;
mod policy {
    use super::*;
    unsafe extern "C" fn destroy(_: Ptr) {}
    unsafe extern "C" fn delete(ptr: Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<24>(ptr) }
    }
    crate::class::root_class!("10SizePolicy";destroy,delete);
    pub(super) const TABLE_PTR: *const () = VIRTUALS;
}
mod floating {
    use super::*;
    unsafe extern "C" fn destroy(p: Ptr) {
        unsafe { destroy_ah_floating_element_ah_floating_element(p) }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            destroy(p);
            crate::view::allocations::delete_scalar::<32>(p)
        }
    }
    crate::class::root_class!("17AHFloatingElement";destroy,delete);
    pub(super) const TABLE_PTR: *const () = VIRTUALS;
}

unsafe extern "C" fn delete_widget(this: Ptr) {
    unsafe {
        destroy_im_container_im_container(this);
        crate::view::allocations::delete_scalar::<520>(this)
    }
}

crate::class::derived_class!("11IMContainer","9IMElement"; @table 95, {
    let mut entries=super::im_element::methods();
    entries[0]=im_container_destroyed_im_element as *const ();
    entries[1]=im_container_destroyed_imgui as *const ();
    entries[2]=im_container_get_element_type_name as *const ();
    entries[3]=im_container_set_owner_parent as *const ();
    entries[48]=im_container_render as *const ();
    entries[61]=im_container_update as *const ();
    entries[64]=im_container_do_relayout as *const ();
    entries[65]=im_container_do_screen_resize as *const ();
    entries[83]=im_container_set_size as *const ();
    entries[84]=im_container_set_size_x as *const ();
    entries[85]=im_container_set_size_y as *const ();
    entries[90]=im_container_find_element as *const ();
    entries[91]=im_container_clense as *const ();
    entries[92]=im_container_set_pause_behaviors as *const ();
    entries[93]=destroy_im_container_im_container as *const ();
    entries[94]=delete_widget as *const ();
    entries
});
