//! Game/characterscript from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: characterscript.cpp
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
#[path = "bindings/characterscript.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{OnceValue, Ptr, Storage, c_text, view};

const CHARACTER_SCRIPT_GETTER_CHARACTER_REF: usize = 0;
const CHARACTER_SCRIPT_GETTER_ITEMS: usize = 16;
const CHARACTER_SCRIPT_GETTER_CHAR_ANIM_OVERRIDES: usize = 40;
const PAIR_SECOND: usize = 32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;

// CharacterScriptGetter::Load
pub(crate) unsafe extern "C" fn character_script_getter_load(this: Ptr, path: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                }),
            );
        }
        ffi::asset_ref_valid(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF))
    }
}

// CharacterScriptGetter::GetObjPath
pub(crate) unsafe extern "C" fn character_script_getter_get_obj_path(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        ffi::init_basic_string(
            output,
            ffi::character_get_obj_path(ffi::asset_ref_get(
                this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
            )),
        );
        output
    }
}

// CharacterScriptGetter::GetSkeletonPath
pub(crate) unsafe extern "C" fn character_script_getter_get_skeleton_path(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        ffi::init_basic_string(
            output,
            ffi::character_get_skeleton_path(ffi::asset_ref_get(
                this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
            )),
        );
        output
    }
}

// CharacterScriptGetter::GetAnimPath
pub(crate) unsafe extern "C" fn character_script_getter_get_anim_path(
    output: Ptr,
    this: Ptr,
    action: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(CHARACTER_SCRIPT_GETTER_ITEMS);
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
                        if ffi::item_has_anim_override(ffi::asset_ref_get_2(item), action) {
                            ffi::init_basic_string(
                                output,
                                ffi::item_get_anim_override(ffi::asset_ref_get_2(item), action),
                            );
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(CHARACTER_SCRIPT_GETTER_CHAR_ANIM_OVERRIDES),
                action,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(CHARACTER_SCRIPT_GETTER_CHAR_ANIM_OVERRIDES));
                }),
            )
        } {
            ffi::init_basic_string(
                output,
                ffi::character_get_anim_path(
                    ffi::asset_ref_get(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF)),
                    action,
                ),
            );
            output
        } else {
            ffi::init_basic_string(output, ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND));
            output
        }
    }
}

// CharacterScriptGetter::GetTag
pub(crate) unsafe extern "C" fn character_script_getter_get_tag(this: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        static ONCE_EMPTY: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
        let empty = ONCE_EMPTY.get(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if ffi::asset_ref_valid(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF)) {
            ffi::character_get_tag(
                ffi::asset_ref_get(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF)),
                key_value,
            )
        } else {
            empty
        }
    }
}

// CharacterScriptGetter::GetAnimFlags
pub(crate) unsafe extern "C" fn character_script_getter_get_anim_flags(
    this: Ptr,
    action: Ptr,
) -> i8 {
    unsafe {
        {
            let range1: Ptr = this.add(CHARACTER_SCRIPT_GETTER_ITEMS);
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
                        if ffi::item_has_anim_override(ffi::asset_ref_get_2(item), action) {
                            return ffi::item_get_anim_override_flags(
                                ffi::asset_ref_get_2(item),
                                action,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        0i32 as i8
    }
}

// CharacterScriptGetter::GetAttackPath
pub(crate) unsafe extern "C" fn character_script_getter_get_attack_path(
    output: Ptr,
    this: Ptr,
    action: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(CHARACTER_SCRIPT_GETTER_ITEMS);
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
                        if ffi::item_has_attack_override(ffi::asset_ref_get_2(item), action) {
                            ffi::init_basic_string(
                                output,
                                ffi::item_get_attack_override(ffi::asset_ref_get_2(item), action),
                            );
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        ffi::init_basic_string(
            output,
            ffi::character_get_attack_path(
                ffi::asset_ref_get(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF)),
                action,
            ),
        );
        output
    }
}

// CharacterScriptGetter::GetTeamString
pub(crate) unsafe extern "C" fn character_script_getter_get_team_string(this: Ptr, str_value: Ptr) {
    unsafe {
        ffi::basic_string_clear(str_value);
        let team_set: Ptr = ffi::character_get_team_set(ffi::asset_ref_get(
            this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
        ));
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::set_begin(dst, team_set);
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp.create(|dst| {
                        ffi::set_end(dst, team_set);
                    }),
                )
            } {
                {
                    if {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different(
                            iter,
                            tmp_2.create(|dst| {
                                ffi::set_begin(dst, team_set);
                            }),
                        )
                    } {
                        ffi::basic_string_add_assign(str_value, c_text(c", "));
                    }
                    ffi::basic_string_add_assign_2(
                        str_value,
                        ffi::rb_tree_const_iterator_star(iter),
                    );
                }
                ffi::rb_tree_const_iterator_next(iter);
            }
        }
    }
}

// CharacterScriptGetter::AttachToScript
pub(crate) unsafe extern "C" fn character_script_getter_attach_to_script(
    this: Ptr,
    as_context: Ptr,
    as_name: Ptr,
) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"CharacterScriptGetter"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
            c_text(c"Can load a character xml and provide access to its data"),
        );
        HostCall::Method(crate::game::characterscript::character_script_getter_load as *const ())
            .method(
                as_context,
                c"CharacterScriptGetter",
                c"bool Load(const string &in)",
                Some(c"Load a character xml file (e.g. \x22Data/Characters/guard.xml\x22)"),
            );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_obj_path as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"string GetObjPath()",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_skeleton_path as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"string GetSkeletonPath()",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_anim_path as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"string GetAnimPath(const string &in anim_label)",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_tag as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"const string& GetTag(const string &in key)",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_attack_path as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"string GetAttackPath(const string &in attack_label)",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_team_string as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"void GetTeamString(string &out team_string)",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_hearing as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"float GetHearing()",
            None,
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_channel as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"const string& GetChannel(int which_channel)",
            Some(c"Get type of given color channel (e.g. \x22fur\x22, \x22cloth\x22)"),
        );
        HostCall::Method(
            crate::game::characterscript::character_script_getter_get_morph_meta_points
                as *const (),
        )
        .method(
            as_context,
            c"CharacterScriptGetter",
            c"bool GetMorphMetaPoints(const string &in label, vec3 &out start, vec3 &out end)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_register_global_property(
                as_context,
                view::characters(tmp_11.create(|dst| {
                    ffi::std_add(dst, c_text(c"CharacterScriptGetter "), as_name);
                }))
                .first,
                this,
            );
        }
    }
}

// CharacterScriptGetter::GetChannel
pub(crate) unsafe extern "C" fn character_script_getter_get_channel(this: Ptr, which: i32) -> Ptr {
    unsafe {
        ffi::character_get_channel(
            ffi::asset_ref_get(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF)),
            which,
        )
    }
}

// CharacterScriptGetter::ItemsChanged
pub(crate) unsafe extern "C" fn character_script_getter_items_changed(this: Ptr, items: Ptr) {
    unsafe {
        ffi::vector_assign(this.add(CHARACTER_SCRIPT_GETTER_ITEMS), items);
    }
}

// CharacterScriptGetter::GetClothingPath
pub(crate) unsafe extern "C" fn character_script_getter_get_clothing_path(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        ffi::init_basic_string(
            output,
            ffi::character_get_clothing_path(ffi::asset_ref_get(
                this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
            )),
        );
        output
    }
}

// CharacterScriptGetter::GetSoundMod
pub(crate) unsafe extern "C" fn character_script_getter_get_sound_mod(this: Ptr) -> Ptr {
    unsafe {
        ffi::character_get_sound_mod(ffi::asset_ref_get(
            this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
        ))
    }
}

// CharacterScriptGetter::GetHearing
pub(crate) unsafe extern "C" fn character_script_getter_get_hearing(this: Ptr) -> f32 {
    unsafe {
        ffi::character_get_hearing(ffi::asset_ref_get(
            this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
        ))
    }
}

// CharacterScriptGetter::OverrideCharAnim
pub(crate) unsafe extern "C" fn character_script_getter_override_char_anim(
    this: Ptr,
    label: Ptr,
    new_path: Ptr,
) {
    unsafe {
        ffi::basic_string_assign(
            ffi::map_at(this.add(CHARACTER_SCRIPT_GETTER_CHAR_ANIM_OVERRIDES), label),
            new_path,
        );
    }
}

// CharacterScriptGetter::GetDefaultScale
pub(crate) unsafe extern "C" fn character_script_getter_get_default_scale(this: Ptr) -> f32 {
    unsafe {
        ffi::character_get_default_scale(ffi::asset_ref_get(
            this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
        ))
    }
}

// CharacterScriptGetter::GetModelScale
pub(crate) unsafe extern "C" fn character_script_getter_get_model_scale(this: Ptr) -> f32 {
    unsafe {
        ffi::character_get_model_scale(ffi::asset_ref_get(
            this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF),
        ))
    }
}

// CharacterScriptGetter::GetMorphMetaPoints
pub(crate) unsafe extern "C" fn character_script_getter_get_morph_meta_points(
    this: Ptr,
    label: Ptr,
    start: Ptr,
    end: Ptr,
) -> bool {
    unsafe {
        ffi::character_get_morph_meta(
            ffi::asset_ref_get(this.add(CHARACTER_SCRIPT_GETTER_CHARACTER_REF)),
            label,
            start,
            end,
        )
    }
}
