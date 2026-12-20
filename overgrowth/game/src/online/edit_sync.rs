//! Online/edit_sync from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/edit_sync.rs"]
mod ffi;
mod fields;
mod ids;
mod wire;
use crate::game::connection_records::Layout;
use crate::view::{
    nodes::{Byte, Field, Int, Ordered, Pair, Text},
    records::online::{self, Edit as EditStep},
};
pub(crate) use fields::{
    edit_sync_describe_one, edit_sync_pack, edit_sync_pack_desc, edit_sync_unpack,
    edit_sync_unpack_desc,
};

// Replay can append new actions to the other stack. Its strings must remain
// independent of storage released when the source stack is popped.
pub(super) unsafe fn init_history(p: Ptr) {
    unsafe {
        p.write_bytes(0, 424);
        view::owners::chain(p.add(EDIT_SYNC_KNOWN));
        for at in [EDIT_SYNC_KNOWN_SKY, EDIT_SYNC_KNOWN_PARAMS] {
            crate::text::empty(p.add(at));
        }
        for at in [
            EDIT_SYNC_SELECTED_BEFORE,
            EDIT_SYNC_DYNAMIC,
            EDIT_SYNC_PREVIEWED,
            EDIT_SYNC_EDITED,
        ] {
            view::owners::tree(p.add(at));
        }
    }
}

pub(super) unsafe fn release_history(p: Ptr) {
    unsafe {
        online::HISTORY.free(p.add(EDIT_SYNC_REDO));
        online::HISTORY.free(p.add(EDIT_SYNC_UNDO));
        Ordered::<Int, Byte>::release(p.add(EDIT_SYNC_EDITED));
        for at in [
            EDIT_SYNC_PREVIEWED,
            EDIT_SYNC_DYNAMIC,
            EDIT_SYNC_SELECTED_BEFORE,
        ] {
            Ordered::<Int>::release(p.add(at));
        }
        for at in [EDIT_SYNC_KNOWN_PARAMS, EDIT_SYNC_KNOWN_SKY] {
            crate::text::destroy(p.add(at));
        }
        Pair::<Int, Text>::HASH_COPY.release(p.add(EDIT_SYNC_KNOWN));
        online::INBOX.free(p.add(EDIT_SYNC_PENDING));
    }
}

use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const ENTRY_KIND: usize = 0;
const ENTRY_ID: usize = 4;
const ENTRY_BYTES: usize = 8;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const OBJECT_PARENT: usize = 240;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_SKY_EDITOR: usize = 176;
const SAVED_CHUNK_DESC: usize = 16;
const SCENE_GRAPH_LEVEL: usize = 40;
const EDIT_SYNC_PENDING: usize = 24;
const EDIT_SYNC_UNDO: usize = 368;
const EDIT_SYNC_REDO: usize = 392;
const EDIT_SYNC_EDITED: usize = 320;
const EDIT_SYNC_PARAMS_EDITED: usize = 417;
const EDIT_SYNC_SKY_EDITED: usize = 416;
const EDIT_SYNC_HAVE_KNOWN: usize = 48;
const EDIT_SYNC_KNOWN: usize = 56;
const EDIT_SYNC_KNOWN_SKY: usize = 112;
const EDIT_SYNC_KNOWN_PARAMS: usize = 144;
const EDIT_SYNC_SELECTED_BEFORE: usize = 176;
const EDIT_SYNC_DYNAMIC: usize = 224;
const EDIT_SYNC_PREVIEWED: usize = 272;
const PAIR_SECOND: usize = 4;
const EDIT_SYNC_SCANS: usize = 4;
const PAIR_SECOND_2: usize = 8;
const PAIR_FIRST: usize = 0;
const STEP_BACK: usize = 0;
const STEP_FORTH: usize = 24;
const STEP_PENDING_NEW: usize = 48;
const EDIT_SYNC_APPLYING: usize = 0;
const EDIT_SYNC_BATCHES_SENT: usize = 8;
const PAIR_FIRST_2: usize = 0;
const PENDING_ORIGIN: usize = 0;
const PENDING_FROM_PEER: usize = 4;
const PENDING_BLOB: usize = 8;
const EDIT_SYNC_BATCHES_APPLIED: usize = 12;
const SAVED_CHUNK_TYPE: usize = 8;
const SCENE_GRAPH_SKY: usize = 48;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const EDIT_SYNC_REFUSED: usize = 16;
const PAIR_FIRST_3: usize = 0;
const PAIR_SECOND_3: usize = 4;
const EDF_ID: u32 = 8u32;
const EDF_CONNECTIONS: u32 = 12u32;
const EDF_CONNECTIONS_FROM: u32 = 40u32;
const EDF_HOTSPOT_CONNECTED_TO: u32 = 36u32;
const EDF_HOTSPOT_CONNECTED_FROM: u32 = 37u32;
const EDF_ITEM_CONNECTIONS: u32 = 13u32;
const EDF_NAV_MESH_CONNECTIONS: u32 = 30u32;
const EDF_ENTITY_TYPE: u32 = 0u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const EDF_GI_COEFFICIENTS: u32 = 29u32;
const K_CHANGED: u8 = 1u8;
const K_RESTORE: u8 = 6u8;
const EDF_SCRIPT_PARAMS: u32 = 21u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const ITEM_OBJECT: u32 = 32u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const K_NEW: u8 = 2u8;
const K_REMOVED: u8 = 3u8;
const K_SKY: u8 = 4u8;
const K_LEVEL_PARAMS: u8 = 5u8;
const INFO: u32 = 4u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const SKY_EDITOR: u32 = 1u32;
const FINALIZE_LOADED_CONNECTIONS: u32 = 6u32;

// The visitor may modify fields, never a child list. Preserve the
// original parent-first order, even for deep groups loaded from disk.
unsafe fn descriptions(root: Ptr, mut visit: impl FnMut(Ptr)) {
    unsafe {
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            visit(node);
            pending.extend(
                view::elements::<48>(node.add(ENTITY_DESCRIPTION_CHILDREN))
                    .iter()
                    .rev(),
            );
        }
    }
}

unsafe fn collect_ids(desc: Ptr, mut visit: impl FnMut(i32)) {
    unsafe { descriptions(desc, |node| visit(ffi::anonymous_namespace_desc_id(node))) }
}

unsafe fn map_ids(root: Ptr, map: impl Fn(i32) -> i32) {
    unsafe {
        descriptions(root, |desc| {
            for f in view::elements::<32>(desc.add(ENTITY_DESCRIPTION_FIELDS)).iter() {
                let tag = f.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<u32>().read();
                if let Some(layout) = reference_layout(tag) {
                    let bytes = view::elements::<1>(f.add(ENTITY_DESCRIPTION_FIELD_DATA))
                        .write_slice::<u8>();
                    layout.remap(bytes, &map);
                }
            }
        });
    }
}

fn reference_layout(tag: u32) -> Option<Layout> {
    match tag {
        EDF_ID => Some(Layout::One),
        EDF_CONNECTIONS
        | EDF_CONNECTIONS_FROM
        | EDF_HOTSPOT_CONNECTED_TO
        | EDF_HOTSPOT_CONNECTED_FROM => Some(Layout::Ids),
        EDF_ITEM_CONNECTIONS => Some(Layout::Items),
        EDF_NAV_MESH_CONNECTIONS => Some(Layout::Nav),
        _ => None,
    }
}

// (anonymous namespace)::DescID
pub(crate) unsafe extern "C" fn anonymous_namespace_desc_id(desc: Ptr) -> i32 {
    unsafe {
        let mut id: i32 = 1i32.wrapping_neg();
        {
            let f: Ptr = ffi::entity_description_get_field_2(desc, EDF_ID);
            if !f.is_null() {
                ffi::entity_description_field_read_int(f, (&raw mut id).cast::<u8>());
            }
        }
        id
    }
}

// EditSync::Describe
pub(crate) unsafe extern "C" fn edit_sync_describe(
    this: Ptr,
    sg: Ptr,
    objects: Ptr,
    sky: Ptr,
    params: Ptr,
) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        ffi::unordered_map_clear(objects);
        {
            let range1: Ptr = sg.add(SCENE_GRAPH_OBJECTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if (!(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                            || *obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>())
                            || ffi::online_is_player_character(online, ffi::object_get_id(obj))
                        {
                            break 'body_1;
                        }
                        {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_2(
                                ffi::unordered_map_at(objects, tmp.put(ffi::object_get_id(obj))),
                                tmp_2.create(|dst| {
                                    ffi::edit_sync_describe_one(dst, this, obj);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::edit_sync_describe_level(this, sg, sky, params);
    }
}

// EditSync::DescribeLevel
pub(crate) unsafe extern "C" fn edit_sync_describe_level(
    _this: Ptr,
    sg: Ptr,
    sky: Ptr,
    params: Ptr,
) {
    unsafe {
        ffi::basic_string_clear(sky);
        if !(*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null()
            && !(*((*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_SKY_EDITOR))
                .cast::<Ptr>())
            .is_null()
        {
            let chunks_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
            let chunks = chunks_storage.create(|dst| {
                ffi::init_list(dst);
            });
            ffi::sky_editor_save_history_state(
                *((*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_SKY_EDITOR))
                    .cast::<Ptr>(),
                chunks,
                0i32,
            );
            if !ffi::list_empty(chunks) {
                ffi::edit_sync_pack_desc(ffi::list_back(chunks).add(SAVED_CHUNK_DESC), sky);
            }
        }
        ffi::basic_string_clear(params);
        if !(*sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null() {
            let desc_storage =
                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
            let desc = desc_storage.create(|dst| {
                ffi::init_entity_description(dst);
            });
            ffi::entity_description_add_script_params(
                desc,
                EDF_SCRIPT_PARAMS,
                ffi::script_params_get_parameter_map(ffi::level_script_params(
                    *sg.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                )),
            );
            ffi::edit_sync_pack_desc(desc, params);
        }
    }
}

// EditSync::Reset
pub(crate) unsafe extern "C" fn edit_sync_reset(this: Ptr, sg: Ptr) {
    unsafe {
        ffi::vector_clear_3(this.add(EDIT_SYNC_PENDING));
        ffi::vector_clear_4(this.add(EDIT_SYNC_UNDO));
        ffi::vector_clear_4(this.add(EDIT_SYNC_REDO));
        ffi::map_clear(this.add(EDIT_SYNC_EDITED));
        *this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>() = {
            let place = this.add(EDIT_SYNC_PARAMS_EDITED);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
        *this.add(EDIT_SYNC_HAVE_KNOWN).cast::<bool>() = false;
        if sg != NULL {
            ffi::edit_sync_rebaseline(this, sg);
        }
    }
}

// ChangesByItself

// What changes by itself while the game runs: characters, items, hotspots (their scripts' params).
// An edit to one counts only while a builder holds it
pub(crate) unsafe extern "C" fn changes_by_itself(obj: Ptr) -> bool {
    unsafe {
        let type_value: u32 = ffi::object_get_type(obj);
        (((type_value as i32) == (MOVEMENT_OBJECT as i32))
            || ((type_value as i32) == (ITEM_OBJECT as i32)))
            || ((type_value as i32) == (HOTSPOT_OBJECT as i32))
    }
}

// EditSync::Rebaseline
pub(crate) unsafe extern "C" fn edit_sync_rebaseline(this: Ptr, sg: Ptr) {
    unsafe {
        ffi::edit_sync_describe(
            this,
            sg,
            this.add(EDIT_SYNC_KNOWN),
            this.add(EDIT_SYNC_KNOWN_SKY),
            this.add(EDIT_SYNC_KNOWN_PARAMS),
        );
        ffi::set_clear(this.add(EDIT_SYNC_SELECTED_BEFORE));
        ffi::set_clear(this.add(EDIT_SYNC_DYNAMIC));
        ffi::set_clear(this.add(EDIT_SYNC_PREVIEWED));
        {
            let range1: Ptr = sg.add(SCENE_GRAPH_OBJECTS);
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
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if ffi::changes_by_itself(obj) {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_2.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        this.add(EDIT_SYNC_DYNAMIC),
                                        tmp.put(ffi::object_get_id(obj)),
                                    );
                                });
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        *this.add(EDIT_SYNC_HAVE_KNOWN).cast::<bool>() = true;
    }
}

// EditSync::MarkSaved
pub(crate) unsafe extern "C" fn edit_sync_mark_saved(this: Ptr) {
    unsafe {
        ffi::map_clear(this.add(EDIT_SYNC_EDITED));
        *this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>() = {
            let place = this.add(EDIT_SYNC_PARAMS_EDITED);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
    }
}

// EditSync::NoteEdited
pub(crate) unsafe extern "C" fn edit_sync_note_edited(this: Ptr, e: Ptr) {
    unsafe {
        'choice_1: {
            match *e.add(ENTRY_KIND).cast::<u8>() as i32 {
                key if key == (K_NEW as i32) => {
                    *(ffi::map_at(this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID))).cast::<u8>() =
                        K_NEW;
                }
                key if key == (K_CHANGED as i32) => {
                    {
                        let found_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found = found_storage.create(|dst| {
                            ffi::map_find(dst, this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID));
                        });
                        if {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal(
                                found,
                                tmp.create(|dst| {
                                    ffi::map_end(dst, this.add(EDIT_SYNC_EDITED));
                                }),
                            ) || ((*ffi::rb_tree_iterator_get(found)
                                .add(PAIR_SECOND)
                                .cast::<u8>() as i32)
                                != (K_NEW as i32))
                        } {
                            *(ffi::map_at(this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID)))
                                .cast::<u8>() = K_CHANGED;
                        }
                        break 'choice_1;
                    }
                    {
                        let found_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found_2 = found_2_storage.create(|dst| {
                            ffi::map_find(dst, this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID));
                        });
                        if {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different(
                                found_2,
                                tmp_2.create(|dst| {
                                    ffi::map_end(dst, this.add(EDIT_SYNC_EDITED));
                                }),
                            ) && ((*ffi::rb_tree_iterator_get(found_2)
                                .add(PAIR_SECOND)
                                .cast::<u8>() as i32)
                                == (K_NEW as i32))
                        } {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_4.create(|dst| {
                                    ffi::map_erase(
                                        dst,
                                        this.add(EDIT_SYNC_EDITED),
                                        tmp_3.create(|dst| {
                                            copy_bytes(found_2, dst, 8);
                                        }),
                                    );
                                });
                            }
                        } else {
                            *(ffi::map_at(this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID)))
                                .cast::<u8>() = K_REMOVED;
                        }
                        break 'choice_1;
                    }
                    *this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>() = true;
                }
                key if key == (K_REMOVED as i32) => {
                    {
                        let found_2_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                        let found_2 = found_2_storage_2.create(|dst| {
                            ffi::map_find(dst, this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID));
                        });
                        if {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different(
                                found_2,
                                tmp_5.create(|dst| {
                                    ffi::map_end(dst, this.add(EDIT_SYNC_EDITED));
                                }),
                            ) && ((*ffi::rb_tree_iterator_get(found_2)
                                .add(PAIR_SECOND)
                                .cast::<u8>() as i32)
                                == (K_NEW as i32))
                        } {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_7.create(|dst| {
                                    ffi::map_erase(
                                        dst,
                                        this.add(EDIT_SYNC_EDITED),
                                        tmp_6.create(|dst| {
                                            copy_bytes(found_2, dst, 8);
                                        }),
                                    );
                                });
                            }
                        } else {
                            *(ffi::map_at(this.add(EDIT_SYNC_EDITED), e.add(ENTRY_ID)))
                                .cast::<u8>() = K_REMOVED;
                        }
                        break 'choice_1;
                    }
                    *this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>() = true;
                }
                key if key == (K_SKY as i32) => {
                    *this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>() = true;
                }
                key if key == (K_LEVEL_PARAMS as i32) => {
                    *this.add(EDIT_SYNC_PARAMS_EDITED).cast::<bool>() = true;
                }
                _ => {}
            }
        }
    }
}

// EditSync::Scan
pub(crate) unsafe extern "C" fn edit_sync_scan(this: Ptr, sg: Ptr, after_edit: bool) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ((sg == NULL) || !ffi::online_is_active(online)) || !ffi::online_may_use_editor(online) {
            return;
        }
        // Only in a build session; not just after the level restarted, while the reset settles
        if !ffi::online_build_session(online) || ffi::online_edit_rebaseline_pending(online) {
            return;
        }
        if !(*this.add(EDIT_SYNC_HAVE_KNOWN).cast::<bool>()) {
            ffi::edit_sync_rebaseline(this, sg);
            return;
        }
        {
            let place = this.add(EDIT_SYNC_SCANS);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        // operations what's held is kept current unsent (an AI walking the selected character isn't an
        // edit). One made or removed counts on an operation or while held; otherwise the game made or
        // removed it, and it's known or forgotten quietly. The sky and the level's settings (scripts and
        // weather change them) count on an operation, or with time frozen
        let selected_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let selected = selected_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let present = present_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let now_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_unordered_map)));
        let now = now_storage.create(|dst| {
            ffi::init_unordered_map(dst);
        });
        {
            let range1: Ptr = sg.add(SCENE_GRAPH_OBJECTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if (!(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                            || *obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>())
                            || ffi::online_is_player_character(online, ffi::object_get_id(obj))
                        {
                            break 'body_1;
                        }
                        let mut id: i32 = ffi::object_get_id(obj);
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            tmp.create(|dst| {
                                ffi::set_insert_2(dst, present, (&raw mut id).cast::<u8>());
                            });
                        }
                        if ffi::object_selected(obj) != 0u32 {
                            {
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_2.create(|dst| {
                                    ffi::set_insert_2(dst, selected, (&raw mut id).cast::<u8>());
                                });
                            }
                        }
                        if !ffi::changes_by_itself(obj) {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                    tmp_3.create(|dst| {
                                        ffi::edit_sync_describe_one(dst, this, obj);
                                    }),
                                );
                            }
                            // host's per-second scan sent a guest's drag as the host's own edit, and the guest's
                            // undo lost the move)
                            let known_storage = std::pin::pin!(Storage::<8>::new(None));
                            let known = known_storage.create(|dst| {
                                ffi::unordered_map_find(
                                    dst,
                                    this.add(EDIT_SYNC_KNOWN),
                                    (&raw mut id).cast::<u8>(),
                                );
                            });
                            if {
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                (ffi::set_count(
                                    this.add(EDIT_SYNC_PREVIEWED),
                                    (&raw mut id).cast::<u8>(),
                                ) != (0i32 as u64))
                                    && ffi::std_detail_different(
                                        known,
                                        tmp_4.create(|dst| {
                                            ffi::unordered_map_end(dst, this.add(EDIT_SYNC_KNOWN));
                                        }),
                                    )
                            } {
                                if ffi::std_equal_2(
                                    ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                    ffi::node_iterator_get(known).add(PAIR_SECOND_2),
                                ) {
                                    ffi::set_erase(
                                        this.add(EDIT_SYNC_PREVIEWED),
                                        (&raw mut id).cast::<u8>(),
                                    );
                                } else {
                                    if !(ffi::object_selected(obj) != 0u32) {
                                        ffi::basic_string_assign_3(
                                            ffi::unordered_map_at_2(
                                                now,
                                                (&raw mut id).cast::<u8>(),
                                            ),
                                            ffi::node_iterator_get(known).add(PAIR_SECOND_2),
                                        );
                                    }
                                }
                            }
                            break 'body_1;
                        }
                        {
                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_5.create(|dst| {
                                ffi::set_insert_2(
                                    dst,
                                    this.add(EDIT_SYNC_DYNAMIC),
                                    (&raw mut id).cast::<u8>(),
                                );
                            });
                        }
                        let held: bool = (ffi::object_selected(obj) != 0u32)
                            || (ffi::set_count(
                                this.add(EDIT_SYNC_SELECTED_BEFORE),
                                (&raw mut id).cast::<u8>(),
                            ) != (0i32 as u64));
                        let known_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let known_2 = known_2_storage.create(|dst| {
                            ffi::unordered_map_find(
                                dst,
                                this.add(EDIT_SYNC_KNOWN),
                                (&raw mut id).cast::<u8>(),
                            );
                        });
                        if {
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_equal(
                                known_2,
                                tmp_6.create(|dst| {
                                    ffi::unordered_map_end(dst, this.add(EDIT_SYNC_KNOWN));
                                }),
                            )
                        } {
                            {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                    tmp_7.create(|dst| {
                                        ffi::edit_sync_describe_one(dst, this, obj);
                                    }),
                                );
                            }
                            if !(ffi::object_selected(obj) != 0u32) && !after_edit {
                                ffi::basic_string_assign_3(
                                    ffi::unordered_map_at_2(
                                        this.add(EDIT_SYNC_KNOWN),
                                        (&raw mut id).cast::<u8>(),
                                    ),
                                    ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                );
                            }
                        } else {
                            if held && after_edit {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign_2(
                                        ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                        tmp_8.create(|dst| {
                                            ffi::edit_sync_describe_one(dst, this, obj);
                                        }),
                                    );
                                }
                            } else {
                                if held {
                                    {
                                        let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_2(
                                            ffi::node_iterator_get(known_2).add(PAIR_SECOND_2),
                                            tmp_9.create(|dst| {
                                                ffi::edit_sync_describe_one(dst, this, obj);
                                            }),
                                        );
                                    }
                                    ffi::basic_string_assign_3(
                                        ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                        ffi::node_iterator_get(known_2).add(PAIR_SECOND_2),
                                    );
                                } else {
                                    ffi::basic_string_assign_3(
                                        ffi::unordered_map_at_2(now, (&raw mut id).cast::<u8>()),
                                        ffi::node_iterator_get(known_2).add(PAIR_SECOND_2),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::unordered_map_begin(dst, this.add(EDIT_SYNC_KNOWN));
            });
            while {
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different(
                    it,
                    tmp_10.create(|dst| {
                        ffi::unordered_map_end(dst, this.add(EDIT_SYNC_KNOWN));
                    }),
                )
            } {
                let gone: bool =
                    ffi::set_count(present, ffi::node_iterator_get(it).add(PAIR_FIRST))
                        == (0i32 as u64);
                if ((gone
                    && (ffi::set_count(
                        this.add(EDIT_SYNC_DYNAMIC),
                        ffi::node_iterator_get(it).add(PAIR_FIRST),
                    ) != (0i32 as u64)))
                    && (ffi::set_count(
                        this.add(EDIT_SYNC_SELECTED_BEFORE),
                        ffi::node_iterator_get(it).add(PAIR_FIRST),
                    ) == (0i32 as u64)))
                    && !after_edit
                {
                    ffi::set_erase(
                        this.add(EDIT_SYNC_DYNAMIC),
                        ffi::node_iterator_get(it).add(PAIR_FIRST),
                    );
                    {
                        let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::node_iterator_assign(
                            it,
                            tmp_12.create(|dst| {
                                ffi::unordered_map_erase(
                                    dst,
                                    this.add(EDIT_SYNC_KNOWN),
                                    tmp_11.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::node_iterator_next(it);
                }
            }
        }
        ffi::set_assign(this.add(EDIT_SYNC_SELECTED_BEFORE), selected);
        {
            let it_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let it_2 = it_2_storage.create(|dst| {
                ffi::set_begin(dst, this.add(EDIT_SYNC_PREVIEWED));
            });
            while {
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    it_2,
                    tmp_13.create(|dst| {
                        ffi::set_end(dst, this.add(EDIT_SYNC_PREVIEWED));
                    }),
                )
            } {
                {
                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_const_iterator_assign(
                        it_2,
                        if ffi::set_count(present, ffi::rb_tree_const_iterator_star(it_2))
                            != (0i32 as u64)
                        {
                            tmp_15.create(|dst| {
                                ffi::std_next_2(
                                    dst,
                                    tmp_14.create(|dst| {
                                        copy_bytes(it_2, dst, 8);
                                    }),
                                );
                            })
                        } else {
                            tmp_17.create(|dst| {
                                ffi::set_erase_2(
                                    dst,
                                    this.add(EDIT_SYNC_PREVIEWED),
                                    tmp_16.create(|dst| {
                                        copy_bytes(it_2, dst, 8);
                                    }),
                                );
                            })
                        },
                    );
                }
            }
        }
        let sky_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let sky = sky_storage.create(|dst| {
            ffi::init_basic_string_3(dst, this.add(EDIT_SYNC_KNOWN_SKY));
        });
        let params_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let params = params_storage.create(|dst| {
            ffi::init_basic_string_3(dst, this.add(EDIT_SYNC_KNOWN_PARAMS));
        });
        if after_edit || ffi::online_time_frozen(online) {
            ffi::edit_sync_describe_level(this, sg, sky, params);
        }
        let entries_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let entries = entries_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        let new_ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let new_ids = new_ids_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range1_2: Ptr = now;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::unordered_map_end(dst, range1_2);
            });
            while ffi::std_detail_different(begin1_2, end1_2) {
                {
                    let obj_2: Ptr = ffi::node_iterator_star(begin1_2);
                    {
                        let found_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found = found_storage.create(|dst| {
                            ffi::unordered_map_find(
                                dst,
                                this.add(EDIT_SYNC_KNOWN),
                                obj_2.add(PAIR_FIRST),
                            );
                        });
                        if {
                            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_equal(
                                found,
                                tmp_18.create(|dst| {
                                    ffi::unordered_map_end(dst, this.add(EDIT_SYNC_KNOWN));
                                }),
                            )
                        } {
                            {
                                let tmp_19 =
                                    std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                ffi::vector_push_back_2(
                                    entries,
                                    tmp_19.create(|dst| {
                                        {
                                            zero_bytes(dst, 40);
                                            *dst.add(ENTRY_KIND).cast::<u8>() = K_NEW;
                                            *dst.add(ENTRY_ID).cast::<i32>() =
                                                *obj_2.add(PAIR_FIRST).cast::<i32>();
                                            ffi::init_basic_string_3(
                                                dst.add(ENTRY_BYTES),
                                                obj_2.add(PAIR_SECOND_2),
                                            );
                                        };
                                    }),
                                );
                            }
                            ffi::vector_push_back_3(new_ids, obj_2.add(PAIR_FIRST));
                        } else {
                            if ffi::std_different_3(
                                ffi::node_iterator_get(found).add(PAIR_SECOND_2),
                                obj_2.add(PAIR_SECOND_2),
                            ) {
                                {
                                    let tmp_20 =
                                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                    ffi::vector_push_back_2(
                                        entries,
                                        tmp_20.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                *dst.add(ENTRY_KIND).cast::<u8>() = K_CHANGED;
                                                *dst.add(ENTRY_ID).cast::<i32>() =
                                                    *obj_2.add(PAIR_FIRST).cast::<i32>();
                                                ffi::init_basic_string_3(
                                                    dst.add(ENTRY_BYTES),
                                                    obj_2.add(PAIR_SECOND_2),
                                                );
                                            };
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1_2);
            }
        }
        {
            let range1_3: Ptr = this.add(EDIT_SYNC_KNOWN);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::unordered_map_end(dst, range1_3);
            });
            while ffi::std_detail_different(begin1_3, end1_3) {
                {
                    let obj_3: Ptr = ffi::node_iterator_star(begin1_3);
                    {
                        if {
                            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_detail_equal(
                                tmp_21.create(|dst| {
                                    ffi::unordered_map_find(dst, now, obj_3.add(PAIR_FIRST));
                                }),
                                tmp_22.create(|dst| {
                                    ffi::unordered_map_end(dst, now);
                                }),
                            )
                        } {
                            {
                                let tmp_23 =
                                    std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                ffi::vector_push_back_2(
                                    entries,
                                    tmp_23.create(|dst| {
                                        {
                                            zero_bytes(dst, 40);
                                            *dst.add(ENTRY_KIND).cast::<u8>() = K_REMOVED;
                                            *dst.add(ENTRY_ID).cast::<i32>() =
                                                *obj_3.add(PAIR_FIRST).cast::<i32>();
                                            ffi::init_basic_string(dst.add(ENTRY_BYTES));
                                        };
                                    }),
                                );
                            }
                            ffi::set_erase(this.add(EDIT_SYNC_DYNAMIC), obj_3.add(PAIR_FIRST));
                        }
                    }
                }
                ffi::node_iterator_next(begin1_3);
            }
        }
        if ffi::std_different_3(sky, this.add(EDIT_SYNC_KNOWN_SKY)) {
            {
                let tmp_24 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                ffi::vector_push_back_2(
                    entries,
                    tmp_24.create(|dst| {
                        {
                            zero_bytes(dst, 40);
                            *dst.add(ENTRY_KIND).cast::<u8>() = K_SKY;
                            *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                            ffi::init_basic_string_3(dst.add(ENTRY_BYTES), sky);
                        };
                    }),
                );
            }
        }
        if ffi::std_different_3(params, this.add(EDIT_SYNC_KNOWN_PARAMS)) {
            {
                let tmp_25 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                ffi::vector_push_back_2(
                    entries,
                    tmp_25.create(|dst| {
                        {
                            zero_bytes(dst, 40);
                            *dst.add(ENTRY_KIND).cast::<u8>() = K_LEVEL_PARAMS;
                            *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                            ffi::init_basic_string_3(dst.add(ENTRY_BYTES), params);
                        };
                    }),
                );
            }
        }
        if view::elements::<40>(entries).is_empty() {
            return;
        }
        // The step to undo this (and redo it), in the host's ids
        {
            let step_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_step)));
            let step = step_storage.create(|dst| {
                ffi::init_step(dst);
            });
            {
                let range1_4: Ptr = entries;
                let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_4 = begin1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_4).first);
                });
                let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_4 = end1_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_4).last);
                });
                while view::cursor(begin1_4) != view::cursor(end1_4) {
                    {
                        let e: Ptr = view::cursor(begin1_4);
                        {
                            let host_id: i32 =
                                ffi::online_get_original_id(online, *e.add(ENTRY_ID).cast::<i32>());
                            let old_storage = std::pin::pin!(Storage::<8>::new(None));
                            let old = old_storage.create(|dst| {
                                ffi::unordered_map_find(
                                    dst,
                                    this.add(EDIT_SYNC_KNOWN),
                                    e.add(ENTRY_ID),
                                );
                            });
                            {
                                match *e.add(ENTRY_KIND).cast::<u8>() as i32 {
                                    key if key == (K_CHANGED as i32) => {
                                        {
                                            let tmp_26 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_BACK),
                                                tmp_26.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() =
                                                            K_CHANGED;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = host_id;
                                                        ffi::edit_sync_host_desc(
                                                            dst.add(ENTRY_BYTES),
                                                            this,
                                                            ffi::node_iterator_get(old)
                                                                .add(PAIR_SECOND_2),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_27 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_FORTH),
                                                tmp_27.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() =
                                                            K_CHANGED;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = host_id;
                                                        ffi::edit_sync_host_desc(
                                                            dst.add(ENTRY_BYTES),
                                                            this,
                                                            e.add(ENTRY_BYTES),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                    }
                                    key if key == (K_REMOVED as i32) => {
                                        {
                                            let tmp_28 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_BACK),
                                                tmp_28.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() =
                                                            K_RESTORE;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = host_id;
                                                        ffi::edit_sync_host_desc(
                                                            dst.add(ENTRY_BYTES),
                                                            this,
                                                            ffi::node_iterator_get(old)
                                                                .add(PAIR_SECOND_2),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_29 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_FORTH),
                                                tmp_29.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() =
                                                            K_REMOVED;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = host_id;
                                                        ffi::init_basic_string(
                                                            dst.add(ENTRY_BYTES),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                    }
                                    key if key == (K_NEW as i32) => {
                                        if ffi::online_is_hosting(online) {
                                            {
                                                let tmp_30 = std::pin::pin!(Storage::<40>::new(
                                                    Some(ffi::drop_entry)
                                                ));
                                                ffi::vector_push_back_2(
                                                    step.add(STEP_BACK),
                                                    tmp_30.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 40);
                                                            *dst.add(ENTRY_KIND).cast::<u8>() =
                                                                K_REMOVED;
                                                            *dst.add(ENTRY_ID).cast::<i32>() =
                                                                *e.add(ENTRY_ID).cast::<i32>();
                                                            ffi::init_basic_string(
                                                                dst.add(ENTRY_BYTES),
                                                            );
                                                        };
                                                    }),
                                                );
                                            }
                                            {
                                                let tmp_31 = std::pin::pin!(Storage::<40>::new(
                                                    Some(ffi::drop_entry)
                                                ));
                                                ffi::vector_push_back_2(
                                                    step.add(STEP_FORTH),
                                                    tmp_31.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 40);
                                                            *dst.add(ENTRY_KIND).cast::<u8>() =
                                                                K_RESTORE;
                                                            *dst.add(ENTRY_ID).cast::<i32>() =
                                                                *e.add(ENTRY_ID).cast::<i32>();
                                                            ffi::init_basic_string_3(
                                                                dst.add(ENTRY_BYTES),
                                                                e.add(ENTRY_BYTES),
                                                            );
                                                        };
                                                    }),
                                                );
                                            }
                                        } else {
                                            {
                                                let place = step.add(STEP_PENDING_NEW);
                                                *place.cast::<i32>() =
                                                    (*place.cast::<i32>()).wrapping_add(1i32);
                                            };
                                        }
                                    }
                                    key if key == (K_SKY as i32) => {
                                        {
                                            let tmp_32 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_BACK),
                                                tmp_32.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() = K_SKY;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                                                        ffi::init_basic_string_3(
                                                            dst.add(ENTRY_BYTES),
                                                            this.add(EDIT_SYNC_KNOWN_SKY),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_33 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_FORTH),
                                                tmp_33.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() = K_SKY;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                                                        ffi::init_basic_string_3(
                                                            dst.add(ENTRY_BYTES),
                                                            e.add(ENTRY_BYTES),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                    }
                                    key if key == (K_LEVEL_PARAMS as i32) => {
                                        {
                                            let tmp_34 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_BACK),
                                                tmp_34.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() =
                                                            K_LEVEL_PARAMS;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                                                        ffi::init_basic_string_3(
                                                            dst.add(ENTRY_BYTES),
                                                            this.add(EDIT_SYNC_KNOWN_PARAMS),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_35 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_entry
                                            )));
                                            ffi::vector_push_back_2(
                                                step.add(STEP_FORTH),
                                                tmp_35.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        *dst.add(ENTRY_KIND).cast::<u8>() =
                                                            K_LEVEL_PARAMS;
                                                        *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                                                        ffi::init_basic_string_3(
                                                            dst.add(ENTRY_BYTES),
                                                            e.add(ENTRY_BYTES),
                                                        );
                                                    };
                                                }),
                                            );
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin1_4, 40);
                }
            }
            ffi::vector_push_back_4(this.add(EDIT_SYNC_UNDO), step);
            if view::elements::<56>(this.add(EDIT_SYNC_UNDO)).len() > (100i32 as u64) {
                {
                    let tmp_36 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_38 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_38.create(|dst| {
                        ffi::vector_erase_2(
                            dst,
                            this.add(EDIT_SYNC_UNDO),
                            tmp_37.create(|dst| {
                                ffi::init_normal_iterator_2(
                                    dst,
                                    tmp_36.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<56>(this.add(EDIT_SYNC_UNDO)).first,
                                        );
                                    }),
                                );
                            }),
                        );
                    });
                }
            }
            ffi::vector_clear_4(this.add(EDIT_SYNC_REDO));
        }
        if ffi::online_is_hosting(online) {
            ffi::unordered_map_swap(this.add(EDIT_SYNC_KNOWN), now);
            ffi::basic_string_assign_3(this.add(EDIT_SYNC_KNOWN_SKY), sky);
            ffi::basic_string_assign_3(this.add(EDIT_SYNC_KNOWN_PARAMS), params);
            {
                let range2: Ptr = entries;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let e_2: Ptr = view::cursor(begin2);
                        {
                            ffi::edit_sync_note_edited(this, e_2);
                        }
                    }
                    view::advance_cursor(begin2, 40);
                }
            }
            ffi::online_tally_edits(online, 0i32, entries);
            {
                let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_edit_batch(
                    online,
                    0i32,
                    tmp_39.create(|dst| {
                        ffi::edit_sync_pack(dst, entries);
                    }),
                    1i32.wrapping_neg(),
                );
            }
        } else {
            // What we sent is what we have now; our new objects come back from the host, with its
            // ids (removed here until then: no two objects ever share an id)
            ffi::unordered_map_assign(this.add(EDIT_SYNC_KNOWN), now);
            ffi::basic_string_assign_3(this.add(EDIT_SYNC_KNOWN_SKY), sky);
            ffi::basic_string_assign_3(this.add(EDIT_SYNC_KNOWN_PARAMS), params);
            {
                let range2_2: Ptr = new_ids;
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
                        let mut id_2: i32 = *view::cursor(begin2_2).cast::<i32>();
                        {
                            ffi::unordered_map_erase_2(
                                this.add(EDIT_SYNC_KNOWN),
                                (&raw mut id_2).cast::<u8>(),
                            );
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
            {
                let range2_3: Ptr = entries;
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let e_3: Ptr = view::cursor(begin2_3);
                        {
                            if ((*e_3.add(ENTRY_KIND).cast::<u8>() as i32) == (K_CHANGED as i32))
                                || ((*e_3.add(ENTRY_KIND).cast::<u8>() as i32) == (K_NEW as i32))
                            {
                                let desc_storage = std::pin::pin!(Storage::<48>::new(Some(
                                    ffi::drop_entity_description
                                )));
                                let desc = desc_storage.create(|dst| {
                                    ffi::init_entity_description(dst);
                                });
                                ffi::edit_sync_unpack_desc(e_3.add(ENTRY_BYTES), desc);
                                map_ids(desc, |id| ffi::online_get_original_id(online, id));
                                ffi::edit_sync_pack_desc(desc, e_3.add(ENTRY_BYTES));
                            }
                            if ((*e_3.add(ENTRY_KIND).cast::<u8>() as i32) == (K_CHANGED as i32))
                                || ((*e_3.add(ENTRY_KIND).cast::<u8>() as i32)
                                    == (K_REMOVED as i32))
                            {
                                *e_3.add(ENTRY_ID).cast::<i32>() = ffi::online_get_original_id(
                                    online,
                                    *e_3.add(ENTRY_ID).cast::<i32>(),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 40);
                }
            }
            {
                let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_edit_batch(
                    online,
                    ffi::online_own_api_player_id(online),
                    tmp_42.create(|dst| {
                        ffi::edit_sync_pack(dst, entries);
                    }),
                    0i32,
                );
            }
            *this.add(EDIT_SYNC_APPLYING).cast::<bool>() = true;
            {
                let range2_4: Ptr = new_ids;
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let id_3: i32 = *view::cursor(begin2_4).cast::<i32>();
                        {
                            ffi::edit_sync_remove(this, sg, id_3);
                            ffi::online_unlink_edited_object(online, id_3);
                        }
                    }
                    view::advance_cursor(begin2_4, 4);
                }
            }
            *this.add(EDIT_SYNC_APPLYING).cast::<bool>() = false;
        }
        {
            let place = this.add(EDIT_SYNC_BATCHES_SENT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        {
            static ONCE_K_KINDS: OnceValue<56> = OnceValue::new(None);
            let k_kinds = ONCE_K_KINDS.get(|dst| {
                {
                    zero_bytes(dst, 56);
                    *dst.add(0).cast::<Ptr>() = c_text(c"?");
                    *dst.add(8).cast::<Ptr>() = c_text(c"changed");
                    *dst.add(16).cast::<Ptr>() = c_text(c"new");
                    *dst.add(24).cast::<Ptr>() = c_text(c"removed");
                    *dst.add(32).cast::<Ptr>() = c_text(c"sky");
                    *dst.add(40).cast::<Ptr>() = c_text(c"level settings");
                    *dst.add(48).cast::<Ptr>() = c_text(c"restored");
                };
            });
            let what_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let what = what_storage.create(|dst| {
                ffi::init_basic_string(dst);
            });
            {
                let range1_5: Ptr = entries;
                let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_5 = begin1_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_5).first);
                });
                let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_5 = end1_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range1_5).last);
                });
                while view::cursor(begin1_5) != view::cursor(end1_5) {
                    {
                        let e_4: Ptr = view::cursor(begin1_5);
                        {
                            {
                                let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_add_assign(
                                    what,
                                    tmp_47.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_45.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    tmp_44.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            tmp_43.create(|dst| {
                                                                ffi::init_basic_string_4(
                                                                    dst,
                                                                    if view::characters(what)
                                                                        .is_empty()
                                                                    {
                                                                        c_text(c"")
                                                                    } else {
                                                                        c_text(c", ")
                                                                    },
                                                                );
                                                            }),
                                                            *(array_element::<8>(
                                                                k_kinds,
                                                                (if (*e_4
                                                                    .add(ENTRY_KIND)
                                                                    .cast::<u8>()
                                                                    as i32)
                                                                    <= (K_RESTORE as i32)
                                                                {
                                                                    *e_4.add(ENTRY_KIND)
                                                                        .cast::<u8>()
                                                                        as i32
                                                                } else {
                                                                    0i32
                                                                })
                                                                    as isize,
                                                            ))
                                                            .cast::<Ptr>(),
                                                        );
                                                    }),
                                                    c_text(c" "),
                                                );
                                            }),
                                            tmp_46.create(|dst| {
                                                ffi::std_to_string(
                                                    dst,
                                                    *e_4.add(ENTRY_ID).cast::<i32>(),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin1_5, 40);
                }
            }
            {
                crate::logging::Line::new(INFO, b"__", b"edit_sync.cpp", 519)
                    .bytes(b"Overgrowth Online editing: sent ")
                    .number((view::elements::<40>(entries).len()) as u64)
                    .bytes(b" change(s) (")
                    .text(what)
                    .c_string(if after_edit {
                        c_text(c"")
                    } else {
                        c_text(c"; between operations")
                    })
                    .bytes(b")")
                    .newline();
            }
        }
    }
}
// EditSync::CatchUpBlob
pub(crate) unsafe extern "C" fn edit_sync_catch_up_blob(output: Ptr, this: Ptr, sg: Ptr) -> Ptr {
    unsafe {
        let entries_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let entries = entries_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let range1: Ptr = this.add(EDIT_SYNC_EDITED);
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
                    let edit: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        if (*edit.add(PAIR_SECOND).cast::<u8>() as i32) == (K_REMOVED as i32) {
                            if !(ffi::scene_graph_does_object_with_id_exist(
                                sg,
                                *edit.add(PAIR_FIRST_2).cast::<i32>(),
                            )) {
                                {
                                    let tmp =
                                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                    ffi::vector_push_back_2(
                                        entries,
                                        tmp.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                *dst.add(ENTRY_KIND).cast::<u8>() = K_REMOVED;
                                                *dst.add(ENTRY_ID).cast::<i32>() =
                                                    *edit.add(PAIR_FIRST_2).cast::<i32>();
                                                ffi::init_basic_string(dst.add(ENTRY_BYTES));
                                            };
                                        }),
                                    );
                                }
                            }
                        } else {
                            if ffi::scene_graph_does_object_with_id_exist(
                                sg,
                                *edit.add(PAIR_FIRST_2).cast::<i32>(),
                            ) {
                                {
                                    let tmp_2 =
                                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                    ffi::vector_push_back_2(
                                        entries,
                                        tmp_2.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                *dst.add(ENTRY_KIND).cast::<u8>() =
                                                    *edit.add(PAIR_SECOND).cast::<u8>();
                                                *dst.add(ENTRY_ID).cast::<i32>() =
                                                    *edit.add(PAIR_FIRST_2).cast::<i32>();
                                                ffi::edit_sync_describe_one(
                                                    dst.add(ENTRY_BYTES),
                                                    this,
                                                    ffi::scene_graph_get_object_from_id(
                                                        sg,
                                                        *edit.add(PAIR_FIRST_2).cast::<i32>(),
                                                    ),
                                                );
                                            };
                                        }),
                                    );
                                }
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        if *this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>() {
            {
                let tmp_3 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                ffi::vector_push_back_2(
                    entries,
                    tmp_3.create(|dst| {
                        {
                            zero_bytes(dst, 40);
                            *dst.add(ENTRY_KIND).cast::<u8>() = K_SKY;
                            *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                            ffi::init_basic_string_3(
                                dst.add(ENTRY_BYTES),
                                this.add(EDIT_SYNC_KNOWN_SKY),
                            );
                        };
                    }),
                );
            }
        }
        if *this.add(EDIT_SYNC_PARAMS_EDITED).cast::<bool>() {
            {
                let tmp_4 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                ffi::vector_push_back_2(
                    entries,
                    tmp_4.create(|dst| {
                        {
                            zero_bytes(dst, 40);
                            *dst.add(ENTRY_KIND).cast::<u8>() = K_LEVEL_PARAMS;
                            *dst.add(ENTRY_ID).cast::<i32>() = 0i32;
                            ffi::init_basic_string_3(
                                dst.add(ENTRY_BYTES),
                                this.add(EDIT_SYNC_KNOWN_PARAMS),
                            );
                        };
                    }),
                );
            }
        }
        (if view::elements::<40>(entries).is_empty() {
            ffi::init_basic_string(output)
        } else {
            {
                ffi::edit_sync_pack(output, entries);
            }
        });
        output
    }
}

// EditSync::Queue
pub(crate) unsafe extern "C" fn edit_sync_queue(this: Ptr, origin: i32, from_peer: i32, blob: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pending)));
            ffi::vector_push_back_5(
                this.add(EDIT_SYNC_PENDING),
                tmp.create(|dst| {
                    {
                        zero_bytes(dst, 40);
                        *dst.add(PENDING_ORIGIN).cast::<i32>() = origin;
                        *dst.add(PENDING_FROM_PEER).cast::<i32>() = from_peer;
                        ffi::init_basic_string_3(dst.add(PENDING_BLOB), blob);
                    };
                }),
            );
        }
    }
}

// EditSync::ApplyQueued
pub(crate) unsafe extern "C" fn edit_sync_apply_queued(this: Ptr, sg: Ptr) {
    unsafe {
        if view::elements::<40>(this.add(EDIT_SYNC_PENDING)).is_empty() || (sg == NULL) {
            return;
        }
        let batches_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let batches = batches_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        ffi::vector_swap(batches, this.add(EDIT_SYNC_PENDING));
        {
            let range1: Ptr = batches;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let batch: Ptr = view::cursor(begin1);
                    {
                        let entries_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                        let entries = entries_storage.create(|dst| {
                            ffi::init_vector_4(dst);
                        });
                        if !(ffi::edit_sync_unpack(batch.add(PENDING_BLOB), entries)) {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"edit_sync.cpp", 558)
                                    .bytes(
                                        b"Overgrowth Online editing: a batch that doesn't read (",
                                    )
                                    .number(
                                        (view::characters(batch.add(PENDING_BLOB)).len()) as u64,
                                    )
                                    .bytes(b" bytes), dropped")
                                    .newline();
                            }
                            break 'body_1;
                        }
                        if ffi::online_is_hosting(ffi::online_instance()) {
                            ffi::edit_sync_apply_as_host(
                                this,
                                sg,
                                *batch.add(PENDING_FROM_PEER).cast::<i32>(),
                                entries,
                            );
                        } else {
                            ffi::edit_sync_apply_as_guest(
                                this,
                                sg,
                                *batch.add(PENDING_ORIGIN).cast::<i32>(),
                                entries,
                            );
                        }
                        {
                            let place = this.add(EDIT_SYNC_BATCHES_APPLIED);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        };
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
    }
}

// EditSync::Remove
pub(crate) unsafe extern "C" fn edit_sync_remove(_this: Ptr, sg: Ptr, local_id: i32) {
    unsafe {
        if ffi::scene_graph_does_object_with_id_exist(sg, local_id) {
            ffi::map_editor_remove_object(
                *sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                ffi::scene_graph_get_object_from_id(sg, local_id),
                sg,
                true,
            );
        }
    }
}

// EditSync::Create
pub(crate) unsafe extern "C" fn edit_sync_create(
    _this: Ptr,
    sg: Ptr,
    desc: Ptr,
    select: bool,
) -> Ptr {
    unsafe {
        let obj: Ptr = ffi::create_object_from_desc(desc);
        if obj == NULL {
            {
                crate::logging::Line::new(ERROR, b"__", b"edit_sync.cpp", 579)
                    .bytes(b"Overgrowth Online editing: an object that couldn't be made from its description")
                    .newline();
            }
            return NULL;
        }
        if !(ffi::actors_editor_add_entity(sg, obj, NULL, false, true)) {
            {
                crate::logging::Line::new(ERROR, b"__", b"edit_sync.cpp", 583)
                    .bytes(b"Overgrowth Online editing: an object that couldn't be added")
                    .newline();
            }
            return NULL;
        }
        if select {
            ffi::object_select(obj, true);
        }
        obj
    }
}

// EditSync::ApplySky
pub(crate) unsafe extern "C" fn edit_sync_apply_sky(_this: Ptr, sg: Ptr, bytes: Ptr) {
    unsafe {
        if (*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null()
            || (*((*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_SKY_EDITOR))
                .cast::<Ptr>())
            .is_null()
        {
            return;
        }
        let chunk_storage = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_saved_chunk)));
        let chunk = chunk_storage.create(|dst| {
            ffi::init_saved_chunk(dst);
        });
        *chunk.add(SAVED_CHUNK_TYPE).cast::<u32>() = SKY_EDITOR;
        if (ffi::edit_sync_unpack_desc(bytes, chunk.add(SAVED_CHUNK_DESC))
            && ffi::sky_editor_read_chunk(
                *((*sg.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_SKY_EDITOR))
                    .cast::<Ptr>(),
                chunk,
            ))
            && !(*sg.add(SCENE_GRAPH_SKY).cast::<Ptr>()).is_null()
        {
            ffi::sky_lighting_changed(
                *sg.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                *sg.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() != NULL,
            );
        }
    }
}

// EditSync::ApplyParams
pub(crate) unsafe extern "C" fn edit_sync_apply_params(_this: Ptr, sg: Ptr, bytes: Ptr) {
    unsafe {
        let desc_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
        let desc = desc_storage.create(|dst| {
            ffi::init_entity_description(dst);
        });
        if !ffi::edit_sync_unpack_desc(bytes, desc) {
            return;
        }
        {
            let f: Ptr = ffi::entity_description_get_field(desc, EDF_SCRIPT_PARAMS);
            if !f.is_null() {
                let spm_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                let spm = spm_storage.create(|dst| {
                    ffi::init_map(dst);
                });
                ffi::read_script_parameters_from_ram(spm, f.add(ENTITY_DESCRIPTION_FIELD_DATA));
                ffi::scene_graph_apply_script_params(sg, spm);
            }
        }
    }
}

// EditSync::ApplyAsHost

// A builder's batch: checked, applied in order (removals, changes, the sky and the level's
// parameters, new objects), and the result sent to everyone, the builder too. New objects get
// fresh ids, except ids this batch removed (a group taking objects in keeps their ids)
pub(crate) unsafe extern "C" fn edit_sync_apply_as_host(
    this: Ptr,
    sg: Ptr,
    from_peer: i32,
    entries: Ptr,
) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let builder: i32 = if from_peer < 0i32 {
            0i32
        } else {
            ffi::online_api_player_id(online, from_peer as u8)
        };
        if (builder != 0i32)
            && (!ffi::online_is_builder(online, builder) || !ffi::online_build_session(online))
        {
            {
                let place = this.add(EDIT_SYNC_REFUSED);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            let fix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let fix = fix_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let range2: Ptr = entries;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let e: Ptr = view::cursor(begin2);
                        {
                            if ((*e.add(ENTRY_KIND).cast::<u8>() as i32) == (K_CHANGED as i32))
                                || ((*e.add(ENTRY_KIND).cast::<u8>() as i32) == (K_REMOVED as i32))
                            {
                                if ffi::scene_graph_does_object_with_id_exist(
                                    sg,
                                    *e.add(ENTRY_ID).cast::<i32>(),
                                ) {
                                    {
                                        let tmp = std::pin::pin!(Storage::<40>::new(Some(
                                            ffi::drop_entry
                                        )));
                                        ffi::vector_push_back_2(
                                            fix,
                                            tmp.create(|dst| {
                                                {
                                                    zero_bytes(dst, 40);
                                                    *dst.add(ENTRY_KIND).cast::<u8>() = K_CHANGED;
                                                    *dst.add(ENTRY_ID).cast::<i32>() =
                                                        *e.add(ENTRY_ID).cast::<i32>();
                                                    ffi::edit_sync_describe_one(
                                                        dst.add(ENTRY_BYTES),
                                                        this,
                                                        ffi::scene_graph_get_object_from_id(
                                                            sg,
                                                            *e.add(ENTRY_ID).cast::<i32>(),
                                                        ),
                                                    );
                                                };
                                            }),
                                        );
                                    }
                                } else {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<40>::new(Some(
                                            ffi::drop_entry
                                        )));
                                        ffi::vector_push_back_2(
                                            fix,
                                            tmp_2.create(|dst| {
                                                {
                                                    zero_bytes(dst, 40);
                                                    *dst.add(ENTRY_KIND).cast::<u8>() = K_REMOVED;
                                                    *dst.add(ENTRY_ID).cast::<i32>() =
                                                        *e.add(ENTRY_ID).cast::<i32>();
                                                    ffi::init_basic_string(dst.add(ENTRY_BYTES));
                                                };
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 40);
                }
            }
            if !(view::elements::<40>(fix).is_empty()) {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_edit_batch(
                        online,
                        1i32.wrapping_neg(),
                        tmp_3.create(|dst| {
                            ffi::edit_sync_pack(dst, fix);
                        }),
                        builder,
                    );
                }
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_tell_player(
                    online,
                    builder,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_4(
                            dst,
                            if ffi::online_build_session(online) {
                                c_text(c"The host hasn't let you build: your change was put back")
                            } else {
                                c_text(c"Building is off in this session: your change was put back")
                            },
                        );
                    }),
                );
            }
            {
                crate::logging::Line::new(WARNING, b"__", b"edit_sync.cpp", 637)
                    .bytes(b"Overgrowth Online editing: player ")
                    .number((builder) as i32)
                    .bytes(b" isn't building now; ")
                    .number((view::elements::<40>(entries).len()) as u64)
                    .bytes(b" change(s) refused")
                    .newline();
            }
            return;
        }
        // removal of it is refused, and its copy snaps back
        let fix_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let fix_2 = fix_2_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        let held_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let held = held_storage.create(|dst| {
            ffi::init_map_2(dst);
        });
        {
            let range1: Ptr = entries;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let e_2: Ptr = view::cursor(begin1);
                    {
                        if (((*e_2.add(ENTRY_KIND).cast::<u8>() as i32) == (K_CHANGED as i32))
                            || ((*e_2.add(ENTRY_KIND).cast::<u8>() as i32) == (K_REMOVED as i32)))
                            && ffi::online_claimed_by_other(
                                online,
                                *e_2.add(ENTRY_ID).cast::<i32>(),
                                builder,
                            )
                        {
                            if ffi::scene_graph_does_object_with_id_exist(
                                sg,
                                *e_2.add(ENTRY_ID).cast::<i32>(),
                            ) {
                                {
                                    let tmp_7 =
                                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                    ffi::vector_push_back_2(
                                        fix_2,
                                        tmp_7.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                *dst.add(ENTRY_KIND).cast::<u8>() = K_CHANGED;
                                                *dst.add(ENTRY_ID).cast::<i32>() =
                                                    *e_2.add(ENTRY_ID).cast::<i32>();
                                                ffi::edit_sync_describe_one(
                                                    dst.add(ENTRY_BYTES),
                                                    this,
                                                    ffi::scene_graph_get_object_from_id(
                                                        sg,
                                                        *e_2.add(ENTRY_ID).cast::<i32>(),
                                                    ),
                                                );
                                            };
                                        }),
                                    );
                                }
                            }
                            {
                                let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                                {
                                    let place = ffi::map_at_2(
                                        held,
                                        tmp_8.put(ffi::online_claim_holder(
                                            online,
                                            *e_2.add(ENTRY_ID).cast::<i32>(),
                                        )),
                                    );
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                            }
                            *e_2.add(ENTRY_KIND).cast::<u8>() = 0i32 as u8;
                            {
                                let place = this.add(EDIT_SYNC_REFUSED);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        if !(view::elements::<40>(fix_2).is_empty()) {
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_edit_batch(
                    online,
                    1i32.wrapping_neg(),
                    tmp_9.create(|dst| {
                        ffi::edit_sync_pack(dst, fix_2);
                    }),
                    builder,
                );
            }
        }
        {
            let range1_2: Ptr = held;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_2(dst, range1_2);
            });
            while ffi::std_different_4(begin1_2, end1_2) {
                {
                    let h: Ptr = ffi::rb_tree_iterator_star_2(begin1_2);
                    {
                        let who_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let who = who_storage.create(|dst| {
                            ffi::online_api_player_name(
                                dst,
                                online,
                                *h.add(PAIR_FIRST_3).cast::<i32>(),
                            );
                        });
                        if view::characters(who).is_empty() {
                            ffi::basic_string_assign_4(who, c_text(c"Another builder"));
                        }
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_12 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_tell_player(
                                online,
                                builder,
                                if *h.add(PAIR_SECOND_3).cast::<i32>() == 1i32 {
                                    tmp_10.create(|dst|{
                                        ffi::std_add_3(
                                            dst,
                                             who,
                                             c_text(c" has the object you changed selected: your change was put back")
                                        );
                                    })
                                } else {
                                    tmp_14.create(|dst|{
                                        ffi::std_add(
                                            dst,
                                             tmp_13.create(|dst|{
                                                ffi::std_add_2(
                                                    dst,
                                                     tmp_11.create(|dst|{ffi::std_add_3(dst, who, c_text(c" has "));}),
                                                     tmp_12.create(|dst|{
                                                        ffi::std_to_string(dst, *h.add(PAIR_SECOND_3).cast::<i32>());
                                                    })
                                                );
                                            }),
                                             c_text(c" of the objects you changed selected: those changes were put back")
                                        );
                                    })
                                },
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_2);
            }
        }
        *this.add(EDIT_SYNC_APPLYING).cast::<bool>() = true;
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        let mut removed = std::collections::BTreeSet::new();
        let mut made: bool = false;
        {
            let range1_3: Ptr = entries;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let e_3: Ptr = view::cursor(begin1_3);
                    {
                        if ((*e_3.add(ENTRY_KIND).cast::<u8>() as i32) == (K_REMOVED as i32))
                            && ffi::scene_graph_does_object_with_id_exist(
                                sg,
                                *e_3.add(ENTRY_ID).cast::<i32>(),
                            )
                        {
                            ffi::edit_sync_remove(this, sg, *e_3.add(ENTRY_ID).cast::<i32>());
                            ffi::unordered_map_erase_2(
                                this.add(EDIT_SYNC_KNOWN),
                                e_3.add(ENTRY_ID),
                            );
                            removed.insert(*e_3.add(ENTRY_ID).cast::<i32>());
                            {
                                let tmp_16 =
                                    std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                ffi::vector_push_back_2(
                                    result_2,
                                    tmp_16.create(|dst| {
                                        {
                                            zero_bytes(dst, 40);
                                            *dst.add(ENTRY_KIND).cast::<u8>() = K_REMOVED;
                                            *dst.add(ENTRY_ID).cast::<i32>() =
                                                *e_3.add(ENTRY_ID).cast::<i32>();
                                            ffi::init_basic_string(dst.add(ENTRY_BYTES));
                                        };
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_3, 40);
            }
        }
        {
            let range1_4: Ptr = entries;
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                'body_5: {
                    let e_4: Ptr = view::cursor(begin1_4);
                    {
                        if (*e_4.add(ENTRY_KIND).cast::<u8>() as i32) != (K_CHANGED as i32) {
                            break 'body_5;
                        }
                        let desc_storage =
                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
                        let desc = desc_storage.create(|dst| {
                            ffi::init_entity_description(dst);
                        });
                        if (!(ffi::edit_sync_unpack_desc(e_4.add(ENTRY_BYTES), desc))
                            || !(ffi::scene_graph_does_object_with_id_exist(
                                sg,
                                *e_4.add(ENTRY_ID).cast::<i32>(),
                            )))
                            || (ffi::anonymous_namespace_desc_id(desc)
                                != *e_4.add(ENTRY_ID).cast::<i32>())
                        {
                            if !(ffi::scene_graph_does_object_with_id_exist(
                                sg,
                                *e_4.add(ENTRY_ID).cast::<i32>(),
                            )) {
                                {
                                    let tmp_17 =
                                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                    ffi::vector_push_back_2(
                                        result_2,
                                        tmp_17.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                *dst.add(ENTRY_KIND).cast::<u8>() = K_REMOVED;
                                                *dst.add(ENTRY_ID).cast::<i32>() =
                                                    *e_4.add(ENTRY_ID).cast::<i32>();
                                                ffi::init_basic_string(dst.add(ENTRY_BYTES));
                                            };
                                        }),
                                    );
                                }
                            }
                            break 'body_5;
                        }
                        let selected: bool =
                            ffi::object_selected(ffi::scene_graph_get_object_from_id(
                                sg,
                                *e_4.add(ENTRY_ID).cast::<i32>(),
                            )) != 0u32;
                        ffi::edit_sync_remove(this, sg, *e_4.add(ENTRY_ID).cast::<i32>());
                        {
                            let obj: Ptr = ffi::edit_sync_create(this, sg, desc, selected);
                            if !obj.is_null() {
                                {
                                    let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign_2(
                                        ffi::unordered_map_at(
                                            this.add(EDIT_SYNC_KNOWN),
                                            tmp_18.put(ffi::object_get_id(obj)),
                                        ),
                                        tmp_19.create(|dst| {
                                            ffi::edit_sync_describe_one(dst, this, obj);
                                        }),
                                    );
                                }
                                {
                                    let tmp_20 =
                                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                                    let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        result_2,
                                        tmp_20.create(|dst| {
                                            {
                                                zero_bytes(dst, 40);
                                                *dst.add(ENTRY_KIND).cast::<u8>() = K_CHANGED;
                                                *dst.add(ENTRY_ID).cast::<i32>() =
                                                    ffi::object_get_id(obj);
                                                ffi::init_basic_string_3(
                                                    dst.add(ENTRY_BYTES),
                                                    ffi::unordered_map_at(
                                                        this.add(EDIT_SYNC_KNOWN),
                                                        tmp_21.put(ffi::object_get_id(obj)),
                                                    ),
                                                );
                                            };
                                        }),
                                    );
                                }
                                made = true;
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_4, 40);
            }
        }
        {
            let range1_5: Ptr = entries;
            let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_5 = begin1_5_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_5).first);
            });
            let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_5 = end1_5_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_5).last);
            });
            while view::cursor(begin1_5) != view::cursor(end1_5) {
                {
                    let e_5: Ptr = view::cursor(begin1_5);
                    {
                        if (*e_5.add(ENTRY_KIND).cast::<u8>() as i32) == (K_SKY as i32) {
                            ffi::edit_sync_apply_sky(this, sg, e_5.add(ENTRY_BYTES));
                            ffi::vector_push_back_6(result_2, e_5);
                        } else {
                            if (*e_5.add(ENTRY_KIND).cast::<u8>() as i32) == (K_LEVEL_PARAMS as i32)
                            {
                                ffi::edit_sync_apply_params(this, sg, e_5.add(ENTRY_BYTES));
                                ffi::vector_push_back_6(result_2, e_5);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_5, 40);
            }
        }
        let fresh_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let fresh = fresh_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        {
            let range1_6: Ptr = entries;
            let begin1_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_6 = begin1_6_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_6).first);
            });
            let end1_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_6 = end1_6_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_6).last);
            });
            while view::cursor(begin1_6) != view::cursor(end1_6) {
                {
                    let e_6: Ptr = view::cursor(begin1_6);
                    {
                        if ((*e_6.add(ENTRY_KIND).cast::<u8>() as i32) == (K_NEW as i32))
                            || ((*e_6.add(ENTRY_KIND).cast::<u8>() as i32) == (K_RESTORE as i32))
                        {
                            ffi::vector_emplace_back(fresh);
                            if !(ffi::edit_sync_unpack_desc(
                                e_6.add(ENTRY_BYTES),
                                view::elements::<48>(fresh).back(),
                            )) {
                                ffi::vector_pop_back(fresh);
                            } else {
                                if (*e_6.add(ENTRY_KIND).cast::<u8>() as i32) == (K_RESTORE as i32)
                                {
                                    collect_ids(view::elements::<48>(fresh).back(), |id| {
                                        removed.insert(id);
                                    });
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_6, 40);
            }
        }
        if !(view::elements::<48>(fresh).is_empty()) {
            // (the kept ids first, then fresh ones around them and each other)
            let mut originals = Vec::new();
            for desc in view::elements::<48>(fresh).iter() {
                collect_ids(desc, |id| originals.push(id));
            }
            let remap = ids::host(&originals, &removed, |id| {
                ffi::scene_graph_does_object_with_id_exist(sg, id)
            });
            {
                let range2_5: Ptr = fresh;
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2_5).first);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2_5).last);
                });
                while view::cursor(begin2_5) != view::cursor(end2_5) {
                    {
                        let desc_3: Ptr = view::cursor(begin2_5);
                        {
                            map_ids(desc_3, |id| remap.get(&id).copied().unwrap_or(id));
                            {
                                let obj_2: Ptr = ffi::edit_sync_create(this, sg, desc_3, false);
                                if !obj_2.is_null() {
                                    {
                                        let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                                        let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_2(
                                            ffi::unordered_map_at(
                                                this.add(EDIT_SYNC_KNOWN),
                                                tmp_30.put(ffi::object_get_id(obj_2)),
                                            ),
                                            tmp_31.create(|dst| {
                                                ffi::edit_sync_describe_one(dst, this, obj_2);
                                            }),
                                        );
                                    }
                                    {
                                        let tmp_32 = std::pin::pin!(Storage::<40>::new(Some(
                                            ffi::drop_entry
                                        )));
                                        let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            result_2,
                                            tmp_32.create(|dst| {
                                                {
                                                    zero_bytes(dst, 40);
                                                    *dst.add(ENTRY_KIND).cast::<u8>() = K_NEW;
                                                    *dst.add(ENTRY_ID).cast::<i32>() =
                                                        ffi::object_get_id(obj_2);
                                                    ffi::init_basic_string_3(
                                                        dst.add(ENTRY_BYTES),
                                                        ffi::unordered_map_at(
                                                            this.add(EDIT_SYNC_KNOWN),
                                                            tmp_33.put(ffi::object_get_id(obj_2)),
                                                        ),
                                                    );
                                                };
                                            }),
                                        );
                                    }
                                    made = true;
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_5, 48);
                }
            }
        }
        ffi::edit_sync_describe_level(
            this,
            sg,
            this.add(EDIT_SYNC_KNOWN_SKY),
            this.add(EDIT_SYNC_KNOWN_PARAMS),
        );
        *this.add(EDIT_SYNC_APPLYING).cast::<bool>() = false;
        if made {
            ffi::scene_graph_send_message_to_all_objects(sg, FINALIZE_LOADED_CONNECTIONS);
        }
        {
            let range1_7: Ptr = result_2;
            let begin1_7_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_7 = begin1_7_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_7).first);
            });
            let end1_7_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_7 = end1_7_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_7).last);
            });
            while view::cursor(begin1_7) != view::cursor(end1_7) {
                {
                    let e_7: Ptr = view::cursor(begin1_7);
                    {
                        ffi::edit_sync_note_edited(this, e_7);
                    }
                }
                view::advance_cursor(begin1_7, 40);
            }
        }
        ffi::online_tally_edits(online, builder, result_2);
        if !(view::elements::<40>(result_2).is_empty()) {
            {
                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_edit_batch(
                    online,
                    builder,
                    tmp_34.create(|dst| {
                        ffi::edit_sync_pack(dst, result_2);
                    }),
                    1i32.wrapping_neg(),
                );
            }
        }
    }
}
// EditSync::ApplyAsGuest

// The host's word: applied unless it is already so (our own change coming back). Ids are the
// host's: an id free here is used as it is, a taken one gets a new id and a translation
pub(crate) unsafe extern "C" fn edit_sync_apply_as_guest(
    this: Ptr,
    sg: Ptr,
    origin: i32,
    entries: Ptr,
) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let ours: bool = origin == ffi::online_own_api_player_id(online);
        let to_local = |id| ffi::online_get_object_id(online, id);
        *this.add(EDIT_SYNC_APPLYING).cast::<bool>() = true;
        let mut made: bool = false;
        {
            let range1: Ptr = entries;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let e: Ptr = view::cursor(begin1);
                    {
                        if (*e.add(ENTRY_KIND).cast::<u8>() as i32) == (K_REMOVED as i32) {
                            let mut local = to_local(*e.add(ENTRY_ID).cast::<i32>());
                            ffi::edit_sync_remove(this, sg, local);
                            ffi::unordered_map_erase_2(
                                this.add(EDIT_SYNC_KNOWN),
                                (&raw mut local).cast::<u8>(),
                            );
                            ffi::online_unlink_edited_object(online, local);
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        {
            let range1_2: Ptr = entries;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                'body_2: {
                    let e_2: Ptr = view::cursor(begin1_2);
                    {
                        if (*e_2.add(ENTRY_KIND).cast::<u8>() as i32) != (K_CHANGED as i32) {
                            break 'body_2;
                        }
                        let desc_storage =
                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
                        let desc = desc_storage.create(|dst| {
                            ffi::init_entity_description(dst);
                        });
                        if !(ffi::edit_sync_unpack_desc(e_2.add(ENTRY_BYTES), desc)) {
                            break 'body_2;
                        }
                        map_ids(desc, to_local);
                        let mut local_2: i32 = ffi::anonymous_namespace_desc_id(desc);
                        let bytes_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let bytes = bytes_storage.create(|dst| {
                            ffi::init_basic_string(dst);
                        });
                        ffi::edit_sync_pack_desc(desc, bytes);
                        let exists: bool = ffi::scene_graph_does_object_with_id_exist(sg, local_2);
                        let found_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found = found_storage.create(|dst| {
                            ffi::unordered_map_find(
                                dst,
                                this.add(EDIT_SYNC_KNOWN),
                                (&raw mut local_2).cast::<u8>(),
                            );
                        });
                        if {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            (exists
                                && ffi::std_detail_different(
                                    found,
                                    tmp_2.create(|dst| {
                                        ffi::unordered_map_end(dst, this.add(EDIT_SYNC_KNOWN));
                                    }),
                                ))
                                && ffi::std_equal_2(
                                    ffi::node_iterator_get(found).add(PAIR_SECOND_2),
                                    bytes,
                                )
                        } {
                            break 'body_2;
                        }
                        let selected: bool = exists
                            && (ffi::object_selected(ffi::scene_graph_get_object_from_id(
                                sg, local_2,
                            )) != 0u32);
                        ffi::edit_sync_remove(this, sg, local_2);
                        {
                            let obj: Ptr = ffi::edit_sync_create(this, sg, desc, selected);
                            if !obj.is_null() {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign_2(
                                        ffi::unordered_map_at(
                                            this.add(EDIT_SYNC_KNOWN),
                                            tmp_3.put(ffi::object_get_id(obj)),
                                        ),
                                        tmp_4.create(|dst| {
                                            ffi::edit_sync_describe_one(dst, this, obj);
                                        }),
                                    );
                                }
                                made = true;
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 40);
            }
        }
        {
            let range1_3: Ptr = entries;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let e_3: Ptr = view::cursor(begin1_3);
                    {
                        if (*e_3.add(ENTRY_KIND).cast::<u8>() as i32) == (K_SKY as i32) {
                            ffi::edit_sync_apply_sky(this, sg, e_3.add(ENTRY_BYTES));
                            ffi::basic_string_assign_3(
                                this.add(EDIT_SYNC_KNOWN_SKY),
                                e_3.add(ENTRY_BYTES),
                            );
                        } else {
                            if (*e_3.add(ENTRY_KIND).cast::<u8>() as i32) == (K_LEVEL_PARAMS as i32)
                            {
                                ffi::edit_sync_apply_params(this, sg, e_3.add(ENTRY_BYTES));
                                ffi::basic_string_assign_3(
                                    this.add(EDIT_SYNC_KNOWN_PARAMS),
                                    e_3.add(ENTRY_BYTES),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_3, 40);
            }
        }
        {
            let range1_4: Ptr = entries;
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                'body_4: {
                    let e_4: Ptr = view::cursor(begin1_4);
                    {
                        if (*e_4.add(ENTRY_KIND).cast::<u8>() as i32) != (K_NEW as i32) {
                            break 'body_4;
                        }
                        let desc_2_storage =
                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
                        let desc_2 = desc_2_storage.create(|dst| {
                            ffi::init_entity_description(dst);
                        });
                        if !(ffi::edit_sync_unpack_desc(e_4.add(ENTRY_BYTES), desc_2)) {
                            break 'body_4;
                        }
                        // A new object's ids: the host's where free here, else new ones; either way linked, so
                        // the translation is never an old pair's
                        let mut originals = Vec::new();
                        collect_ids(desc_2, |id| originals.push(id));
                        let remap = ids::guest(&originals, |id| {
                            ffi::scene_graph_does_object_with_id_exist(sg, id)
                        });
                        for id in originals {
                            ffi::online_link_edited_object(online, id, remap[&id]);
                        }
                        map_ids(desc_2, |id| {
                            remap.get(&id).copied().unwrap_or_else(|| to_local(id))
                        });
                        {
                            let obj_2: Ptr = ffi::edit_sync_create(this, sg, desc_2, ours);
                            if !obj_2.is_null() {
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_assign_2(
                                        ffi::unordered_map_at(
                                            this.add(EDIT_SYNC_KNOWN),
                                            tmp_10.put(ffi::object_get_id(obj_2)),
                                        ),
                                        tmp_11.create(|dst| {
                                            ffi::edit_sync_describe_one(dst, this, obj_2);
                                        }),
                                    );
                                }
                                made = true;
                                if ours {
                                    ffi::edit_sync_note_new_for_undo(
                                        this,
                                        *e_4.add(ENTRY_ID).cast::<i32>(),
                                        e_4.add(ENTRY_BYTES),
                                    );
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_4, 40);
            }
        }
        *this.add(EDIT_SYNC_APPLYING).cast::<bool>() = false;
        if made {
            ffi::scene_graph_send_message_to_all_objects(sg, FINALIZE_LOADED_CONNECTIONS);
        }
    }
}
// EditSync::HostDesc
pub(crate) unsafe extern "C" fn edit_sync_host_desc(
    output: Ptr,
    _this: Ptr,
    local_bytes: Ptr,
) -> Ptr {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_hosting(online) {
            ffi::init_basic_string_3(output, local_bytes);
            return output;
        }
        let desc_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
        let desc = desc_storage.create(|dst| {
            ffi::init_entity_description(dst);
        });
        if !ffi::edit_sync_unpack_desc(local_bytes, desc) {
            ffi::init_basic_string_3(output, local_bytes);
            return output;
        }
        map_ids(desc, |id| ffi::online_get_original_id(online, id));
        let out_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        ffi::edit_sync_pack_desc(desc, out_value);
        ffi::init_basic_string_2(output, out_value);
        output
    }
}
// EditSync::NoteNewForUndo
pub(crate) unsafe extern "C" fn edit_sync_note_new_for_undo(
    this: Ptr,
    host_id: i32,
    host_desc: Ptr,
) {
    unsafe {
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::vector_rbegin(dst, this.add(EDIT_SYNC_UNDO));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_5(
                    it,
                    tmp.create(|dst| {
                        ffi::vector_rend(dst, this.add(EDIT_SYNC_UNDO));
                    }),
                )
            } {
                {
                    if *crate::view::iter::behind::<56>(it)
                        .add(STEP_PENDING_NEW)
                        .cast::<i32>()
                        > 0i32
                    {
                        {
                            let place = crate::view::iter::behind::<56>(it).add(STEP_PENDING_NEW);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                        };
                        {
                            let tmp_2 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                            ffi::vector_push_back_2(
                                crate::view::iter::behind::<56>(it).add(STEP_BACK),
                                tmp_2.create(|dst| {
                                    {
                                        zero_bytes(dst, 40);
                                        *dst.add(ENTRY_KIND).cast::<u8>() = K_REMOVED;
                                        *dst.add(ENTRY_ID).cast::<i32>() = host_id;
                                        ffi::init_basic_string(dst.add(ENTRY_BYTES));
                                    };
                                }),
                            );
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_entry)));
                            ffi::vector_push_back_2(
                                crate::view::iter::behind::<56>(it).add(STEP_FORTH),
                                tmp_3.create(|dst| {
                                    {
                                        zero_bytes(dst, 40);
                                        *dst.add(ENTRY_KIND).cast::<u8>() = K_RESTORE;
                                        *dst.add(ENTRY_ID).cast::<i32>() = host_id;
                                        ffi::init_basic_string_3(dst.add(ENTRY_BYTES), host_desc);
                                    };
                                }),
                            );
                        }
                        return;
                    }
                }
                crate::view::iter::back::<56>(it);
            }
        }
    }
}

// EditSync::Replay

// An undo or redo goes as an edit of its own: the host applies it (and refuses what another
// builder holds); everyone gets the result, so do we
pub(crate) unsafe extern "C" fn edit_sync_replay(this: Ptr, sg: Ptr, entries: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if view::elements::<40>(entries).is_empty() || !ffi::online_is_active(online) {
            return;
        }
        if ffi::online_is_hosting(online) {
            let copy_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let copy = copy_storage.create(|dst| {
                ffi::init_vector_7(dst, entries);
            });
            ffi::edit_sync_apply_as_host(this, sg, 1i32.wrapping_neg(), copy);
        } else {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_edit_batch(
                    online,
                    ffi::online_own_api_player_id(online),
                    tmp.create(|dst| {
                        ffi::edit_sync_pack(dst, entries);
                    }),
                    0i32,
                );
            }
        }
    }
}

// EditSync::Undo
pub(crate) unsafe extern "C" fn edit_sync_undo(this: Ptr, sg: Ptr) {
    unsafe {
        if view::elements::<56>(this.add(EDIT_SYNC_UNDO)).is_empty()
            || (*((view::elements::<56>(this.add(EDIT_SYNC_UNDO)).back()).add(STEP_PENDING_NEW))
                .cast::<i32>()
                > 0i32)
        {
            return;
        }
        let step_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_step)));
        let step = step_storage.create(|dst| {
            EditStep::copy(dst, view::elements::<56>(this.add(EDIT_SYNC_UNDO)).back());
        });
        ffi::vector_pop_back_2(this.add(EDIT_SYNC_UNDO));
        ffi::edit_sync_replay(this, sg, step.add(STEP_BACK));
        ffi::vector_push_back_4(this.add(EDIT_SYNC_REDO), step);
    }
}

// EditSync::Redo
pub(crate) unsafe extern "C" fn edit_sync_redo(this: Ptr, sg: Ptr) {
    unsafe {
        if view::elements::<56>(this.add(EDIT_SYNC_REDO)).is_empty() {
            return;
        }
        let step_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_step)));
        let step = step_storage.create(|dst| {
            EditStep::copy(dst, view::elements::<56>(this.add(EDIT_SYNC_REDO)).back());
        });
        ffi::vector_pop_back_2(this.add(EDIT_SYNC_REDO));
        ffi::edit_sync_replay(this, sg, step.add(STEP_FORTH));
        ffi::vector_push_back_4(this.add(EDIT_SYNC_UNDO), step);
    }
}

pub(crate) unsafe fn note_preview(sync: Ptr, mut id: i32) {
    unsafe {
        let result = std::pin::pin!(Storage::<16>::new(None));
        result.create(|dst| {
            ffi::set_insert(dst, sync.add(EDIT_SYNC_PREVIEWED), (&raw mut id).cast());
        });
    }
}

pub(crate) unsafe extern "C" fn edited_count(this: Ptr) -> i32 {
    unsafe { view::tree::size(this.add(EDIT_SYNC_EDITED)) as i32 }
}

pub(crate) unsafe extern "C" fn unsaved_count(this: Ptr) -> i32 {
    unsafe {
        edited_count(this)
            .wrapping_add(i32::from(
                this.add(EDIT_SYNC_SKY_EDITED).cast::<bool>().read(),
            ))
            .wrapping_add(i32::from(
                this.add(EDIT_SYNC_PARAMS_EDITED).cast::<bool>().read(),
            ))
    }
}
