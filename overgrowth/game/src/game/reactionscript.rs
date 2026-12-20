//! Game/reactionscript from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: reactionscript.cpp
//      Developer: Wolfire Games LLC
//    Description:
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
#[path = "bindings/reactionscript.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, view};

const REACTION_SCRIPT_GETTER_PATH: usize = 24;
const REACTION_SCRIPT_GETTER_MIRROR: usize = 16;
const REACTION_SCRIPT_GETTER_ITEMS: usize = 56;
const REACTION_SCRIPT_GETTER_REACTION_REF: usize = 0;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;

// ReactionScriptGetter::Load
pub(crate) unsafe extern "C" fn reaction_script_getter_load(this: Ptr, path: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(REACTION_SCRIPT_GETTER_PATH), path);
        if ((*(view::characters(path).get(view::characters(path).len().wrapping_sub(2i32 as u64)))
            .cast::<i8>() as i32)
            == (32i8 as i32))
            && ((*(view::characters(path)
                .get(view::characters(path).len().wrapping_sub(1i32 as u64)))
            .cast::<i8>() as i32)
                == (109i8 as i32))
        {
            *this.add(REACTION_SCRIPT_GETTER_MIRROR).cast::<bool>() = true;
            ffi::basic_string_resize(
                this.add(REACTION_SCRIPT_GETTER_PATH),
                (view::characters(this.add(REACTION_SCRIPT_GETTER_PATH)).len())
                    .wrapping_sub(2i32 as u64),
            );
        } else {
            *this.add(REACTION_SCRIPT_GETTER_MIRROR).cast::<bool>() = false;
        }
        {
            let range1: Ptr = this.add(REACTION_SCRIPT_GETTER_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let item: Ptr = view::cursor(begin1);
                    {
                        if ffi::item_has_reaction_override(
                            ffi::asset_ref_get(item),
                            this.add(REACTION_SCRIPT_GETTER_PATH),
                        ) {
                            ffi::basic_string_assign(
                                this.add(REACTION_SCRIPT_GETTER_PATH),
                                ffi::item_get_reaction_override(
                                    ffi::asset_ref_get(item),
                                    this.add(REACTION_SCRIPT_GETTER_PATH),
                                ),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(REACTION_SCRIPT_GETTER_REACTION_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(REACTION_SCRIPT_GETTER_PATH),
                    );
                }),
            );
        }
    }
}

// ReactionScriptGetter::GetAnimPath
pub(crate) unsafe extern "C" fn reaction_script_getter_get_anim_path(
    output: Ptr,
    this: Ptr,
    severity: f32,
) -> Ptr {
    unsafe {
        ffi::init_basic_string(
            output,
            ffi::reaction_get_anim_path(
                ffi::asset_ref_get_2(this.add(REACTION_SCRIPT_GETTER_REACTION_REF)),
                severity,
            ),
        );
        output
    }
}

// ReactionScriptGetter::ItemsChanged
pub(crate) unsafe extern "C" fn reaction_script_getter_items_changed(this: Ptr, items: Ptr) {
    unsafe {
        ffi::vector_assign(this.add(REACTION_SCRIPT_GETTER_ITEMS), items);
    }
}

// ReactionScriptGetter::AttachToScript
pub(crate) unsafe extern "C" fn reaction_script_getter_attach_to_script(
    this: Ptr,
    as_context: Ptr,
    as_name: Ptr,
) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"ReactionScriptGetter"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::Method(crate::game::reactionscript::reaction_script_getter_load as *const ())
            .method(
                as_context,
                c"ReactionScriptGetter",
                c"void Load(string path)",
                None,
            );
        HostCall::Method(
            crate::game::reactionscript::reaction_script_getter_get_anim_path as *const (),
        )
        .method(
            as_context,
            c"ReactionScriptGetter",
            c"string GetAnimPath(float severity)",
            None,
        );
        HostCall::Method(
            crate::game::reactionscript::reaction_script_getter_get_mirrored as *const (),
        )
        .method(
            as_context,
            c"ReactionScriptGetter",
            c"int GetMirrored()",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_register_global_property(
                as_context,
                view::characters(tmp_4.create(|dst| {
                    ffi::std_add(dst, c_text(c"ReactionScriptGetter "), as_name);
                }))
                .first,
                this,
            );
        }
    }
}

// ReactionScriptGetter::GetMirrored
pub(crate) unsafe extern "C" fn reaction_script_getter_get_mirrored(this: Ptr) -> i32 {
    unsafe {
        if ffi::reaction_is_mirrored(ffi::asset_ref_get_2(
            this.add(REACTION_SCRIPT_GETTER_REACTION_REF),
        )) == 2i32
        {
            2i32
        } else {
            let mut mirrored: bool = *this.add(REACTION_SCRIPT_GETTER_MIRROR).cast::<bool>();
            if ffi::reaction_is_mirrored(ffi::asset_ref_get_2(
                this.add(REACTION_SCRIPT_GETTER_REACTION_REF),
            )) != 0i32
            {
                mirrored = !mirrored;
            }
            mirrored as i32
        }
    }
}
