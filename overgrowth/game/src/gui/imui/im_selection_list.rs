//! GUI/IMUI/im_selection_list from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_selection_list.cpp
//      Developer: Wolfire Games LLC
//    Description: Divider types for making selection lists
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
#[path = "bindings/im_selection_list.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text};

const IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR: usize = 432;
const IM_TEXT_SELECTION_LIST_ITEM_X_ALIGNMENT: usize = 520;
const IM_TEXT_SELECTION_LIST_ITEM_Y_ALIGNMENT: usize = 524;
const IM_TEXT_SELECTION_LIST_FONT: usize = 440;
const IM_TEXT_SELECTION_LIST_BETWEEN_SPACE: usize = 504;
const IM_TEXT_SELECTION_LIST_MOUSE_OVER: usize = 512;
const CA_CENTER: u32 = 1u32;

// IMTextSelectionList::IMTextSelectionList
pub(crate) unsafe fn initialize_im_text_selection_list_im_text_selection_list(
    this: Ptr,
    _name: Ptr,
    font: Ptr,
    between_space: f32,
    mouse_over: Ptr,
) {
    unsafe {
        super::im_divider::initialize_im_divider_im_divider(this, _name, 0);
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(432).write_bytes(0, 96);

        super::style::default_font(this.add(IM_TEXT_SELECTION_LIST_FONT));

        *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>() = NULL;
        *this
            .add(IM_TEXT_SELECTION_LIST_ITEM_X_ALIGNMENT)
            .cast::<u32>() = CA_CENTER;
        *this
            .add(IM_TEXT_SELECTION_LIST_ITEM_Y_ALIGNMENT)
            .cast::<u32>() = CA_CENTER;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_add_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_text_selection_list_get_element_type_name(dst, this);
                }),
            );
        }
        // let our superclass set us up
        ffi::font_setup_assign(this.add(IM_TEXT_SELECTION_LIST_FONT), font);
        *this.add(IM_TEXT_SELECTION_LIST_BETWEEN_SPACE).cast::<f32>() = between_space;
        *this.add(IM_TEXT_SELECTION_LIST_MOUSE_OVER).cast::<Ptr>() = mouse_over;
    }
}

// IMTextSelectionList::setAlignment
pub(crate) unsafe extern "C" fn im_text_selection_list_set_alignment(
    this: Ptr,
    x_alignment: u32,
    y_alignment: u32,
) {
    unsafe {
        *this
            .add(IM_TEXT_SELECTION_LIST_ITEM_X_ALIGNMENT)
            .cast::<u32>() = x_alignment;
        *this
            .add(IM_TEXT_SELECTION_LIST_ITEM_Y_ALIGNMENT)
            .cast::<u32>() = y_alignment;
    }
}

// IMTextSelectionList::setItemUpdateBehaviour
pub(crate) unsafe extern "C" fn im_text_selection_list_set_item_update_behaviour(
    this: Ptr,
    behavior: Ptr,
) {
    unsafe {
        if *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>() != NULL {
            ffi::im_update_behavior_release(
                *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>(),
            );
        }
        *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>() =
            ffi::im_update_behavior_clone(behavior);
        // release the reference we were given
        ffi::im_update_behavior_release(behavior);
    }
}

// IMTextSelectionList::addEntry
pub(crate) unsafe extern "C" fn im_text_selection_list_add_entry(
    this: Ptr,
    name: Ptr,
    text: Ptr,
    message: Ptr,
) {
    unsafe {
        let empty_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let empty = empty_storage.create(|dst| {
            ffi::init_basic_string(dst, c_text(c""));
        });
        ffi::im_text_selection_list_add_entry_param(this, name, text, message, empty);
    }
}

// IMTextSelectionList::addEntryParam
pub(crate) unsafe extern "C" fn im_text_selection_list_add_entry_param(
    this: Ptr,
    name: Ptr,
    text: Ptr,
    message: Ptr,
    param: Ptr,
) {
    unsafe {
        // build the new object
        let new_text: Ptr = {
            let tmp = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_font_setup)));
            ffi::new_im_text(
                text,
                tmp.create(|dst| {
                    ffi::init_font_setup(dst, this.add(IM_TEXT_SELECTION_LIST_FONT));
                }),
            )
        };
        ffi::im_element_set_name(new_text, name);
        let mut click_behavior: Ptr = NULL;
        if ffi::std_equal(param, c_text(c"")) {
            click_behavior = ffi::new_im_fixed_message_on_click(message);
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                click_behavior = ffi::new_im_fixed_message_on_click_2(
                    message,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, param);
                    }),
                );
            }
        }
        ffi::im_mouse_click_behavior_add_ref(click_behavior);
        {
            let name = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
            let empty = name.create(|dst| crate::text::empty(dst));
            ffi::im_element_add_left_mouse_click_behavior(new_text, click_behavior, empty);
        }
        ffi::im_mouse_click_behavior_release(click_behavior);
        if *this.add(IM_TEXT_SELECTION_LIST_MOUSE_OVER).cast::<Ptr>() != NULL {
            // make a new copy of the mouseover behaviour
            let new_behavior: Ptr = ffi::im_mouse_over_behavior_clone(
                *this.add(IM_TEXT_SELECTION_LIST_MOUSE_OVER).cast::<Ptr>(),
            );
            ffi::im_mouse_over_behavior_add_ref(new_behavior);
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_element_add_mouse_over_behavior(
                    new_text,
                    new_behavior,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                );
            }
            ffi::im_mouse_over_behavior_release(new_behavior);
        }
        if *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>() != NULL {
            let new_behavior_2: Ptr = ffi::im_update_behavior_clone(
                *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>(),
            );
            ffi::im_update_behavior_add_ref(new_behavior_2);
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_element_add_update_behavior(
                    new_text,
                    new_behavior_2,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                );
            }
            ffi::im_update_behavior_release(new_behavior_2);
        }
        // if we have been given space and we have at least on element, add the space
        if (*this.add(IM_TEXT_SELECTION_LIST_BETWEEN_SPACE).cast::<f32>() > (0i32 as f32))
            && (ffi::im_divider_get_container_count(this) > (0i32 as u32))
        {
            let new_spacer: Ptr = ffi::im_divider_append_spacer(
                this,
                *this.add(IM_TEXT_SELECTION_LIST_BETWEEN_SPACE).cast::<f32>(),
            );
            ffi::im_element_release(new_spacer);
        }
        // .. and add it to the list
        let new_container: Ptr = ffi::im_divider_append(this, new_text);
        ffi::im_element_release(new_container);
    }
}

// IMTextSelectionList::~IMTextSelectionList
pub(crate) unsafe extern "C" fn destroy_im_text_selection_list_im_text_selection_list(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::im_reference_count_tracker_remove_ref_count_object(
                ffi::global_i_mref_count_tracker(),
                tmp.create(|dst| {
                    ffi::im_text_selection_list_get_element_type_name(dst, this);
                }),
            );
        }
        if *this.add(IM_TEXT_SELECTION_LIST_MOUSE_OVER).cast::<Ptr>() != NULL {
            ffi::im_mouse_over_behavior_release(
                *this.add(IM_TEXT_SELECTION_LIST_MOUSE_OVER).cast::<Ptr>(),
            );
        }
        if *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>() != NULL {
            ffi::im_update_behavior_release(
                *this.add(IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR).cast::<Ptr>(),
            );
        }

        crate::text::destroy(this.add(IM_TEXT_SELECTION_LIST_FONT));
        super::im_divider::destroy_im_divider_im_divider(this);
    }
}

unsafe extern "C" fn list_name(dst: Ptr, _this: Ptr) -> Ptr {
    unsafe {
        crate::text::from_c(dst, crate::c_text(c"TextSelectionList"));
        dst
    }
}

unsafe extern "C" fn delete_widget(this: Ptr) {
    unsafe {
        destroy_im_text_selection_list_im_text_selection_list(this);
        crate::view::allocations::delete_scalar::<528>(this)
    }
}

crate::class::derived_class!("19IMTextSelectionList", crate::gui::imui::im_divider::INFO; @table 95, {
    let mut entries=super::im_divider::methods();
    entries[2]=list_name as *const ();
    entries[93]=destroy_im_text_selection_list_im_text_selection_list as *const ();
    entries[94]=delete_widget as *const ();
    entries
});
