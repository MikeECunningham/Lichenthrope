//! Online/weapon_inventory from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/weapon_inventory.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const OBJECT_OBJ_FILE: usize = 144;
const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const WEAPON_INVENTORY_SLOTS: usize = 0;
const RIGGED_OBJECT_ATTACHED_ITEMS: usize = 2512;
const ATTACHED_ITEMS_ITEMS: usize = 0;
const ATTACHED_ITEM_ITEM: usize = 8;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE: usize = 96;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR: usize = 120;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const PAIR_SECOND: usize = 8;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const PAIR_SECOND_2: usize = 8;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const PAIR_FIRST: usize = 0;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_3: usize = 8;
const PAIR_SECOND_4: usize = 8;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const BUILD_WEAPONS: usize = 80;
const ASSIGNED_WEAPON_CATEGORY: usize = 0;
const CATEGORY_OFFHAND: usize = 101;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const ITEM_OBJECT: u32 = 32u32;
const ARRAY_VALUE: u32 = 6u32;
const WEAPON: u32 = 1u32;
const K_ANY_PATH: u32 = 31u32;
const MOVEMENT_OBJECT: u32 = 21u32;

// (anonymous namespace)::AuthoredWeapon
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_weapon(item: Ptr) -> bool {
    unsafe {
        !(*item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>())
            && !(*item.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>())
    }
}

// (anonymous namespace)::SaveItem
pub(crate) unsafe extern "C" fn anonymous_namespace_save_item(output: Ptr, item: Ptr) -> Ptr {
    unsafe {
        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let row = row_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(row, c_text(c"path")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, item.add(OBJECT_OBJ_FILE));
                }),
            );
        }
        if ffi::anonymous_namespace_authored_weapon(item) {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"map_item")),
                    tmp_2.create(|dst| {
                        ffi::init_value_3(
                            dst,
                            ffi::online_get_original_id(
                                ffi::online_instance(),
                                ffi::object_get_id(item),
                            ),
                        );
                    }),
                );
            }
        }
        let params: Ptr = ffi::object_get_script_params(item);
        if {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued To Slot"));
                }),
            )
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"purchase")),
                    tmp_5.create(|dst| {
                        ffi::init_value_3(
                            dst,
                            ffi::script_params_as_get_int(
                                params,
                                tmp_4.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Progression Issued To Slot"),
                                    );
                                }),
                            ),
                        );
                    }),
                );
            }
        }
        if {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Party Loot"));
                }),
            ) || ffi::script_params_has_param(
                params,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Recall Slot"));
                }),
            )
        } {
            {
                let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"party_loot")),
                    tmp_8.create(|dst| {
                        ffi::init_value_4(dst, true);
                    }),
                );
            }
        }
        if {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"No Save"));
                }),
            )
        } {
            {
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"round_item")),
                    tmp_10.create(|dst| {
                        ffi::init_value_4(dst, true);
                    }),
                );
            }
        }
        if {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Weapon"));
                }),
            )
        } {
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"wave_weapon")),
                    tmp_13.create(|dst| {
                        ffi::init_value_3(
                            dst,
                            ffi::script_params_as_get_int(
                                params,
                                tmp_12.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Survival Weapon"));
                                }),
                            ),
                        );
                    }),
                );
            }
        }
        if {
            let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp_14.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Ground Battery"));
                }),
            )
        } {
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"ground_battery")),
                    tmp_16.create(|dst| {
                        ffi::init_value_3(
                            dst,
                            ffi::script_params_as_get_int(
                                params,
                                tmp_15.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Survival Ground Battery"));
                                }),
                            ),
                        );
                    }),
                );
            }
        }
        ffi::init_value_5(output, row);
        output
    }
}

// (anonymous namespace)::RestoreTags
pub(crate) unsafe extern "C" fn anonymous_namespace_restore_tags(item: Ptr, row: Ptr) {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(item);
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_is_member(row, c_text(c"recall"))
                || ffi::value_as_bool(tmp_2.create(|dst| {
                    ffi::value_get(
                        dst,
                        row,
                        c_text(c"party_loot"),
                        tmp.create(|dst| {
                            ffi::init_value_4(dst, false);
                        }),
                    );
                }))
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_set_int(
                    params,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Party Loot"));
                    }),
                    1i32,
                );
            }
        }
        if ffi::value_is_member(row, c_text(c"wave_weapon")) {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_set_int(
                    params,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Weapon"));
                    }),
                    ffi::value_as_int(ffi::value_at_2(row, c_text(c"wave_weapon"))),
                );
            }
        }
        if ffi::value_is_member(row, c_text(c"ground_battery")) {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_set_int(
                    params,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Ground Battery"));
                    }),
                    ffi::value_as_int(ffi::value_at_2(row, c_text(c"ground_battery"))),
                );
            }
        }
        if {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_as_bool(tmp_7.create(|dst| {
                ffi::value_get(
                    dst,
                    row,
                    c_text(c"round_item"),
                    tmp_6.create(|dst| {
                        ffi::init_value_4(dst, false);
                    }),
                );
            }))
        } {
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_add_int_checkbox(
                    params,
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"No Save"));
                    }),
                    true,
                );
            }
        }
        if ffi::value_is_member(row, c_text(c"purchase")) {
            ffi::online_track_restored_purchase(
                ffi::online_instance(),
                ffi::value_as_u_int(ffi::value_at_2(row, c_text(c"purchase"))),
                item,
            );
        }
    }
}

// ItemSlotCost
pub(crate) unsafe extern "C" fn item_slot_cost(item: Ptr) -> i32 {
    unsafe { ffi::item_get_num_hands(ffi::asset_ref_get(ffi::item_object_item_ref(item))) }
}

// RequestedSlotCost
pub(crate) unsafe extern "C" fn requested_slot_cost(ref_value: Ptr) -> i32 {
    unsafe { ffi::item_get_num_hands(ffi::asset_ref_get(ref_value)) }
}

pub(crate) unsafe extern "C" fn initialize_weapon_inventory_weapon_inventory(
    this: Ptr,
    scene: Ptr,
    mut actor: Ptr,
) {
    unsafe {
        // Value-initialized slots are significant even for missing or unarmed actors.
        this.write_bytes(0, 4 * size_of::<Ptr>());
        if scene.is_null() || actor.is_null() {
            return;
        }
        let owned_storage = std::pin::pin!(Storage::<8>::new(None));
        let owned = owned_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = (&raw mut actor).cast::<u8>();
            };
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT))
                && ffi::movement_object_as_has_var(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"weapon_slots"));
                    }),
                )
        } {
            {
                let mut i: i32 = 0i32;
                while i < 4i32 {
                    'body_1: {
                        let id: i32 = {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_get_array_int_var(
                                actor,
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"weapon_slots"));
                                }),
                                i,
                            )
                        };
                        if (id < 0i32) || !ffi::scene_graph_does_object_with_id_exist(scene, id) {
                            break 'body_1;
                        }
                        let object: Ptr = ffi::scene_graph_get_object_from_id(scene, id);
                        if object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (ITEM_OBJECT as i32))
                        {
                            break 'body_1;
                        }
                        let item: Ptr = object;
                        if weapon_inventory_weapon_inventory_owned(owned, item) {
                            ffi::lich_inventory_record(
                                this.add(WEAPON_INVENTORY_SLOTS),
                                item,
                                i,
                                0i32,
                                false,
                            );
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        if ffi::movement_object_rigged_object(actor).is_null() {
            return;
        }
        {
            let range1: Ptr = ffi::movement_object_rigged_object(actor)
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let attached: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let reader: Ptr = attached.add(ATTACHED_ITEM_ITEM);
                        let item_2: Ptr = ffi::item_object_script_reader_get_attached(reader);
                        if weapon_inventory_weapon_inventory_owned(owned, item_2) {
                            ffi::lich_inventory_record(
                                this.add(WEAPON_INVENTORY_SLOTS),
                                item_2,
                                1i32.wrapping_neg(),
                                *reader
                                    .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
                                    .cast::<u32>() as i32,
                                *reader
                                    .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
                                    .cast::<bool>(),
                            );
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn weapon_inventory_weapon_inventory_owned(
    environment: Ptr,
    item: Ptr,
) -> bool {
    unsafe {
        let actor = *environment.add(0).cast::<Ptr>();
        {
            ((!item.is_null() && *item.add(OBJECT_ENABLED).cast::<bool>())
                && ffi::asset_ref_valid(ffi::item_object_item_ref(item)))
                && (ffi::item_object_held_by_whom(item) == ffi::object_get_id(*actor.cast::<Ptr>()))
        }
    }
}

// WeaponInventory::FreeHands
pub(crate) unsafe extern "C" fn weapon_inventory_free_hands(this: Ptr) -> i32 {
    unsafe {
        ffi::lich_inventory_free(
            this.add(WEAPON_INVENTORY_SLOTS),
            crate::online::weapon_inventory::item_slot_cost as *const () as Ptr,
        )
    }
}

// WeaponInventory::SupportingGrip
pub(crate) unsafe extern "C" fn weapon_inventory_supporting_grip(this: Ptr, slot_2: i32) -> Ptr {
    unsafe {
        let other: i32 = ffi::lich_inventory_support(
            this.add(WEAPON_INVENTORY_SLOTS),
            slot_2,
            crate::online::weapon_inventory::item_slot_cost as *const () as Ptr,
        );
        if other < 0i32 {
            NULL
        } else {
            *(this
                .add(WEAPON_INVENTORY_SLOTS)
                .wrapping_add(((other as u64) as usize).wrapping_mul(8)))
            .cast::<Ptr>()
        }
    }
}

// WeaponInventory::CanPlace
pub(crate) unsafe extern "C" fn weapon_inventory_can_place(
    this: Ptr,
    index: i32,
    item: Ptr,
) -> bool {
    unsafe {
        ffi::lich_inventory_can_place(
            this.add(WEAPON_INVENTORY_SLOTS),
            index,
            item,
            crate::online::weapon_inventory::requested_slot_cost as *const () as Ptr,
            crate::online::weapon_inventory::item_slot_cost as *const () as Ptr,
        ) != 0i32
    }
}

// WeaponInventory::SocketFor
pub(crate) unsafe extern "C" fn weapon_inventory_socket_for(
    actor: Ptr,
    item: Ptr,
    index: i32,
    result_2: Ptr,
) -> bool {
    unsafe {
        let available_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let available = available_storage.create(|dst| {
            ffi::init_list(dst);
        });
        ffi::rigged_object_available_item_slots(
            ffi::movement_object_rigged_object(actor),
            item,
            available,
        );
        {
            let range1: Ptr = available;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let slot_2: Ptr = ffi::list_iterator_star_2(begin1);
                    {
                        if (index >= 0i32)
                            && (ffi::lich_inventory_socket(
                                *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>() as i32,
                                *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>(),
                            ) == index)
                        {
                            ffi::attachment_slot_assign(result_2, slot_2);
                            return true;
                        }
                    }
                }
                ffi::list_iterator_next_2(begin1);
            }
        }
        false
    }
}

// WeaponInventory::FindSlot
pub(crate) unsafe extern "C" fn weapon_inventory_find_slot(
    this: Ptr,
    actor: Ptr,
    item: Ptr,
    prefer_mirrored: bool,
    result_2: Ptr,
) -> bool {
    unsafe {
        let available_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let available = available_storage.create(|dst| {
            ffi::init_list(dst);
        });
        ffi::rigged_object_available_item_slots(
            ffi::movement_object_rigged_object(actor),
            item,
            available,
        );
        let choices_storage = std::pin::pin!(Storage::<32>::new(None));
        let choices = choices_storage.create(|dst| {
            zero_bytes(dst, 32);
        });
        let mut mask: u32 = 0i32 as u32;
        {
            let range1: Ptr = available;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let slot_2: Ptr = ffi::list_iterator_star_2(begin1);
                    {
                        let index: i32 = ffi::lich_inventory_socket(
                            *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>() as i32,
                            *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>(),
                        );
                        if (index >= 0i32)
                            && (*(array_element::<8>(choices, index as isize)).cast::<Ptr>())
                                .is_null()
                        {
                            *(array_element::<8>(choices, index as isize)).cast::<Ptr>() = slot_2;
                            mask = mask | 1u32.wrapping_shl(index as u32);
                        }
                    }
                }
                ffi::list_iterator_next_2(begin1);
            }
        }
        let selected: i32 = ffi::lich_inventory_choose(
            this.add(WEAPON_INVENTORY_SLOTS),
            mask,
            prefer_mirrored,
            ffi::item_get_num_hands(ffi::asset_ref_get(item)),
            crate::online::weapon_inventory::item_slot_cost as *const () as Ptr,
        );
        if selected < 0i32 {
            return false;
        }
        ffi::attachment_slot_assign(
            result_2,
            *(array_element::<8>(choices, selected as isize)).cast::<Ptr>(),
        );
        true
    }
}

// WeaponInventory::Save
pub(crate) unsafe extern "C" fn weapon_inventory_save(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let saved_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let saved = saved_storage.create(|dst| {
            ffi::init_value_6(dst, ARRAY_VALUE);
        });
        {
            let range1: Ptr = this.add(WEAPON_INVENTORY_SLOTS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = ffi::array_end(range1);
            while begin1 != end1 {
                {
                    let item: Ptr = *begin1.cast::<Ptr>();
                    {
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        if !item.is_null()
                            && ((ffi::item_get_item_type(ffi::asset_ref_get(
                                ffi::item_object_item_ref(item),
                            )) as i32)
                                == (WEAPON as i32))
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    row,
                                    tmp.create(|dst| {
                                        anonymous_namespace_save_item(dst, item);
                                    }),
                                );
                            }
                        }
                        ffi::value_append(saved, row);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        ffi::init_value_5(output, saved);
        output
    }
}

// (anonymous namespace)::ValidItem
pub(crate) unsafe extern "C" fn anonymous_namespace_valid_item(
    row: Ptr,
    checked_paths: Ptr,
) -> bool {
    unsafe {
        if !ffi::value_is_object(row)
            || !(ffi::value_is_string(ffi::value_at_2(row, c_text(c"path"))))
        {
            return false;
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::value_as_string(dst, ffi::value_at_2(row, c_text(c"path")));
        });
        if (!ffi::online_utility_is_safe_asset_path(path)
            || (view::characters(path).len() < (5i32 as u64)))
            || (ffi::basic_string_compare(
                path,
                view::characters(path).len().wrapping_sub(4i32 as u64),
                4i32 as u64,
                c_text(c".xml"),
            ) != 0i32)
        {
            return false;
        }
        if {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            *((tmp.create(|dst| {
                ffi::set_insert(dst, checked_paths, path);
            }))
            .add(PAIR_SECOND))
            .cast::<bool>()
        } {
            let file_storage = std::pin::pin!(Storage::<4108>::new(None));
            let file = file_storage.create(|dst| {
                ffi::find_file_path(dst, path, K_ANY_PATH as i32, false);
            });
            let xml_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
            let xml = xml_storage.create(|dst| {
                ffi::init_ti_xml_document(dst);
            });
            if !ffi::path_is_valid(file)
                || !(ffi::ti_xml_document_load_file(xml, ffi::path_get_full_path(file)))
            {
                return false;
            }
            let root: Ptr = ffi::ti_xml_node_first_child_element(xml, c_text(c"item"));
            let type_value: Ptr = if !root.is_null() {
                ffi::ti_xml_node_first_child_element(root, c_text(c"type"))
            } else {
                NULL
            };
            if {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (type_value.is_null() || ffi::ti_xml_element_get_text(type_value).is_null())
                    || ffi::std_different_3(
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, ffi::ti_xml_element_get_text(type_value));
                        }),
                        c_text(c"weapon"),
                    )
            } {
                return false;
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<40>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            let range1: Ptr = tmp_4.create(|dst| {
                {
                    let items = tmp_3.create(|dst| {
                        {
                            zero_bytes(dst, 40);
                            *dst.add(0).cast::<Ptr>() = c_text(c"map_item");
                            *dst.add(8).cast::<Ptr>() = c_text(c"purchase");
                            *dst.add(16).cast::<Ptr>() = c_text(c"recall");
                            *dst.add(24).cast::<Ptr>() = c_text(c"wave_weapon");
                            *dst.add(32).cast::<Ptr>() = c_text(c"ground_battery");
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 5;
                };
            });
            let mut begin1: Ptr = ffi::initializer_list_begin(range1);
            let end1: Ptr = ffi::initializer_list_end(range1);
            while begin1 != end1 {
                {
                    let key_value: Ptr = *begin1.cast::<Ptr>();
                    {
                        if ffi::value_is_member(row, key_value)
                            && (!(ffi::value_is_int(ffi::value_at_2(row, key_value)))
                                || (ffi::value_as_int(ffi::value_at_2(row, key_value)) < 0i32))
                        {
                            return false;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        if ffi::value_is_member(row, c_text(c"round_item"))
            && !(ffi::value_is_bool(ffi::value_at_2(row, c_text(c"round_item"))))
        {
            return false;
        }
        if ffi::value_is_member(row, c_text(c"party_loot"))
            && !(ffi::value_is_bool(ffi::value_at_2(row, c_text(c"party_loot"))))
        {
            return false;
        }
        true
    }
}

// WeaponInventory::ValidSave
pub(crate) unsafe extern "C" fn weapon_inventory_valid_save(
    slots: Ptr,
    checked_paths: Ptr,
) -> bool {
    unsafe {
        if !ffi::value_is_array(slots) || (ffi::value_size(slots) != (4i32 as u32)) {
            return false;
        }
        {
            let range1: Ptr = slots;
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let row: Ptr = ffi::value_const_iterator_star(begin1);
                    {
                        if !ffi::value_is_null(row)
                            && !ffi::anonymous_namespace_valid_item(row, checked_paths)
                        {
                            return false;
                        }
                    }
                }
                ffi::value_const_iterator_next(begin1);
            }
        }
        true
    }
}

// WeaponInventory::SaveSurvivalFloor
pub(crate) unsafe extern "C" fn weapon_inventory_save_survival_floor(
    output: Ptr,
    scene: Ptr,
) -> Ptr {
    unsafe {
        let rows_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let rows = rows_storage.create(|dst| {
            ffi::init_value_6(dst, ARRAY_VALUE);
        });
        {
            let range1: Ptr = scene.add(SCENE_GRAPH_ITEM_OBJECTS);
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
                    let object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let item: Ptr = object;
                        let params: Ptr = ffi::object_get_script_params(item);
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((((!(*item.add(OBJECT_ENABLED).cast::<bool>())
                                || !(ffi::asset_ref_valid(ffi::item_object_item_ref(item))))
                                || ((ffi::item_get_item_type(ffi::asset_ref_get(
                                    ffi::item_object_item_ref(item),
                                )) as i32)
                                    != (WEAPON as i32)))
                                || (ffi::item_object_held_by_whom(item) >= 0i32))
                                || (ffi::item_object_stuck_in_whom(item) >= 0i32))
                                || ((!(ffi::script_params_has_param(
                                    params,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Survival Party Loot"));
                                    }),
                                )) && !(ffi::script_params_has_param(
                                    params,
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Survival Recall Slot"),
                                        );
                                    }),
                                ))) && !(ffi::script_params_has_param(
                                    params,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Progression Issued To Slot"),
                                        );
                                    }),
                                )))
                        } {
                            break 'body_1;
                        }
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            anonymous_namespace_save_item(dst, item);
                        });
                        let transform_storage = std::pin::pin!(Storage::<64>::new(None));
                        let transform = transform_storage.create(|dst| {
                            ffi::item_object_get_physics_transform_include_offset(dst, item);
                        });
                        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let pos = pos_storage.create(|dst| {
                            ffi::mat4_get_translation_part(transform).store(dst);
                        });
                        let rotation_storage = std::pin::pin!(Storage::<16>::new(None));
                        let rotation = rotation_storage.create(|dst| {
                            ffi::quaternion_from_mat4(dst, transform);
                        });
                        {
                            let mut i: i32 = 0i32;
                            while i < 3i32 {
                                {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(
                                            ffi::drop_value
                                        )));
                                        ffi::value_append(
                                            ffi::value_at(row, c_text(c"position")),
                                            tmp_4.create(|dst| {
                                                ffi::init_value_7(
                                                    dst,
                                                    *(pos.wrapping_offset(
                                                        (i as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        as f64,
                                                );
                                            }),
                                        );
                                    }
                                }
                                i = i.wrapping_add(1i32);
                            }
                        }
                        {
                            let mut i_2: i32 = 0i32;
                            while i_2 < 4i32 {
                                {
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(
                                            ffi::drop_value
                                        )));
                                        ffi::value_append(
                                            ffi::value_at(row, c_text(c"rotation")),
                                            tmp_5.create(|dst| {
                                                ffi::init_value_7(
                                                    dst,
                                                    *ffi::quaternion_at(rotation, i_2).cast::<f32>()
                                                        as f64,
                                                );
                                            }),
                                        );
                                    }
                                }
                                i_2 = i_2.wrapping_add(1i32);
                            }
                        }
                        ffi::value_append(rows, row);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_value_5(output, rows);
        output
    }
}

// WeaponInventory::ValidFloor
pub(crate) unsafe extern "C" fn weapon_inventory_valid_floor(
    rows: Ptr,
    checked_paths: Ptr,
    map_items: Ptr,
) -> bool {
    unsafe {
        if ffi::value_is_null(rows) {
            return true;
        }
        if !ffi::value_is_array(rows) || (ffi::value_size(rows) > (8192i32 as u32)) {
            return false;
        }
        {
            let range1: Ptr = rows;
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let row: Ptr = ffi::value_const_iterator_star(begin1);
                    {
                        if {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            !ffi::anonymous_namespace_valid_item(row, checked_paths)
                                || (ffi::value_is_member(row, c_text(c"map_item"))
                                    && !(*((tmp_2.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            map_items,
                                            tmp.put(ffi::value_as_int(ffi::value_at_2(
                                                row,
                                                c_text(c"map_item"),
                                            ))),
                                        );
                                    }))
                                    .add(PAIR_SECOND_2))
                                    .cast::<bool>()))
                        } {
                            return false;
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            let range2: Ptr = tmp_4.create(|dst| {
                                {
                                    let items = tmp_3.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(0).cast::<Ptr>() = c_text(c"position");
                                            *dst.add(8).cast::<Ptr>() = c_text(c"rotation");
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 2;
                                };
                            });
                            let mut begin2: Ptr = ffi::initializer_list_begin(range2);
                            let end2: Ptr = ffi::initializer_list_end(range2);
                            while begin2 != end2 {
                                {
                                    let key_value: Ptr = *begin2.cast::<Ptr>();
                                    {
                                        let rotation: bool = {
                                            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::std_equal(
                                                tmp_5.create(|dst| {
                                                    ffi::init_basic_string(dst, key_value);
                                                }),
                                                c_text(c"rotation"),
                                            )
                                        };
                                        let vector: Ptr = ffi::value_at_2(row, key_value);
                                        if !ffi::value_is_array(vector)
                                            || (ffi::value_size(vector)
                                                != (if rotation { 4u32 } else { 3u32 }))
                                        {
                                            return false;
                                        }
                                        let values_storage =
                                            std::pin::pin!(Storage::<32>::new(None));
                                        let values = values_storage.create(|dst| {
                                            zero_bytes(dst, 32);
                                        });
                                        let mut index: i32 = 0i32;
                                        {
                                            let range3: Ptr = vector;
                                            let begin3_storage =
                                                std::pin::pin!(Storage::<16>::new(None));
                                            let begin3 = begin3_storage.create(|dst| {
                                                ffi::value_begin(dst, range3);
                                            });
                                            let end3_storage =
                                                std::pin::pin!(Storage::<16>::new(None));
                                            let end3 = end3_storage.create(|dst| {
                                                ffi::value_end(dst, range3);
                                            });
                                            while ffi::value_iterator_base_different(begin3, end3) {
                                                {
                                                    let v: Ptr =
                                                        ffi::value_const_iterator_star(begin3);
                                                    {
                                                        if !ffi::value_is_numeric(v) {
                                                            return false;
                                                        }
                                                        *(array_element::<8>(values, {
                                                            let previous = index;
                                                            index = index.wrapping_add(1i32);
                                                            previous
                                                        }
                                                            as isize))
                                                        .cast::<f64>() = ffi::value_as_double(v);
                                                    }
                                                }
                                                ffi::value_const_iterator_next(begin3);
                                            }
                                        }
                                        if !(ffi::lich_inventory_transform(values, rotation)
                                            != 0i32)
                                        {
                                            return false;
                                        }
                                    }
                                }
                                begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                    }
                }
                ffi::value_const_iterator_next(begin1);
            }
        }
        true
    }
}

// WeaponInventory::RestoreSurvivalFloor
pub(crate) unsafe extern "C" fn weapon_inventory_restore_survival_floor(scene: Ptr, rows: Ptr) {
    unsafe {
        let net: Ptr = ffi::online_instance();
        {
            let range1: Ptr = rows;
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                'body_1: {
                    let row: Ptr = ffi::value_const_iterator_star(begin1);
                    {
                        let path_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let path = path_storage.create(|dst| {
                            ffi::value_as_string(dst, ffi::value_at_2(row, c_text(c"path")));
                        });
                        let p: Ptr = ffi::value_at_2(row, c_text(c"position"));
                        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let pos = pos_storage.create(|dst| {
                            (view::Components::<3>([
                                ffi::value_as_float(ffi::value_at_3(p, 0i32)),
                                ffi::value_as_float(ffi::value_at_3(p, 1i32)),
                                ffi::value_as_float(ffi::value_at_3(p, 2i32)),
                            ]))
                            .store(dst);
                        });
                        let mut item: Ptr = NULL;
                        if ffi::value_is_member(row, c_text(c"map_item")) {
                            let id: i32 = ffi::online_get_object_id(
                                net,
                                ffi::value_as_int(ffi::value_at_2(row, c_text(c"map_item"))),
                            );
                            let obj: Ptr = if ffi::scene_graph_does_object_with_id_exist(scene, id)
                            {
                                ffi::scene_graph_get_object_from_id(scene, id)
                            } else {
                                NULL
                            };
                            if (!obj.is_null()
                                && ((ffi::object_get_type(obj) as i32) == (ITEM_OBJECT as i32)))
                                && ffi::std_equal_2(obj.add(OBJECT_OBJ_FILE), path)
                            {
                                item = obj;
                            }
                        }
                        if item.is_null() {
                            let id_2: i32 = ffi::map_editor_create_object(
                                *scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                path,
                            );
                            let obj_2: Ptr = if id_2 >= 0i32 {
                                ffi::scene_graph_get_object_from_id(scene, id_2)
                            } else {
                                NULL
                            };
                            if obj_2.is_null()
                                || ((ffi::object_get_type(obj_2) as i32) != (ITEM_OBJECT as i32))
                            {
                                break 'body_1;
                            }
                            item = obj_2;
                            *item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = {
                                let place = item.add(OBJECT_EXCLUDE_FROM_UNDO);
                                *place.cast::<bool>() = true;
                                *place.cast::<bool>()
                            };
                            {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::online_send(
                                    net,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string_2(dst, path);
                                    }),
                                    tmp_2.create(|dst| {
                                        copy_bytes(pos, dst, 12);
                                    }),
                                    id_2,
                                );
                            }
                        }
                        let holder: i32 = ffi::item_object_held_by_whom(item);
                        if (holder >= 0i32)
                            && ffi::scene_graph_does_object_with_id_exist(scene, holder)
                        {
                            let actor: Ptr = ffi::scene_graph_get_object_from_id(scene, holder);
                            if (ffi::object_get_type(actor) as i32) == (MOVEMENT_OBJECT as i32) {
                                ffi::object_disconnect(actor, item, true, false);
                                ffi::online_send_2(
                                    net,
                                    holder,
                                    ffi::object_get_id(item),
                                    0i32,
                                    false,
                                    false,
                                );
                            }
                        }
                        ffi::anonymous_namespace_restore_tags(item, row);
                        let r: Ptr = ffi::value_at_2(row, c_text(c"rotation"));
                        let rot_storage = std::pin::pin!(Storage::<16>::new(None));
                        let rot = rot_storage.create(|dst| {
                            ffi::init_quaternion(dst);
                        });
                        {
                            let mut i: i32 = 0i32;
                            while i < 4i32 {
                                {
                                    *ffi::quaternion_at_2(rot, i).cast::<f32>() =
                                        ffi::value_as_float(ffi::value_at_3(r, i));
                                }
                                i = i.wrapping_add(1i32);
                            }
                        }
                        ffi::object_set_translation(item, pos);
                        ffi::object_set_rotation(item, rot);
                        {
                            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::item_object_set_physics_transform(
                                item,
                                tmp_3.create(|dst| {
                                    ffi::item_object_get_transform(dst, item);
                                }),
                            );
                        }
                        ffi::item_object_activate_physics(item);
                    }
                }
                ffi::value_const_iterator_next(begin1);
            }
        }
    }
}

// WeaponInventory::Restore
pub(crate) unsafe extern "C" fn weapon_inventory_restore(scene: Ptr, inventories: Ptr) {
    unsafe {
        let mut online: Ptr = ffi::online_instance();
        let starters_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let starters = starters_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let reserved_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let reserved = reserved_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let used_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let used = used_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let detach_storage = std::pin::pin!(Storage::<8>::new(None));
        let detach = detach_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = (&raw mut online).cast::<u8>();
            };
        });
        // Release all starting hands first. An authored blade can belong to a
        // different seat on the card, even when two seats carry identical skins.
        {
            let range1: Ptr = inventories;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let entry: Ptr = view::cursor(begin1);
                    {
                        let actor: Ptr = *entry.add(PAIR_FIRST).cast::<Ptr>();
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                        let initial: Ptr = (ffi::rb_tree_iterator_get(
                            (tmp_3.create(|dst| {
                                ffi::map_emplace(
                                    dst,
                                    starters,
                                    tmp.put(actor),
                                    tmp_2.create(|dst| {
                                        ffi::init_weapon_inventory(dst, scene, actor);
                                    }),
                                );
                            }))
                            .add(PAIR_FIRST_2),
                        ))
                        .add(PAIR_SECOND_3);
                        {
                            let range2: Ptr = initial.add(WEAPON_INVENTORY_SLOTS);
                            let mut begin2: Ptr = range2;
                            let end2: Ptr = ffi::array_end_2(range2);
                            while begin2 != end2 {
                                {
                                    let item: Ptr = *begin2.cast::<Ptr>();
                                    {
                                        if !item.is_null()
                                            && ((ffi::item_get_item_type(ffi::asset_ref_get(
                                                ffi::item_object_item_ref(item),
                                            ))
                                                as i32)
                                                == (WEAPON as i32))
                                        {
                                            weapon_inventory_restore_detach(detach, actor, item);
                                        }
                                    }
                                }
                                begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                        {
                            let range2_2: Ptr =
                                ffi::value_at_2(entry.add(PAIR_SECOND_4), c_text(c"inventory"));
                            let begin2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                ffi::value_begin(dst, range2_2);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                ffi::value_end(dst, range2_2);
                            });
                            while ffi::value_iterator_base_different(begin2_2, end2_2) {
                                {
                                    let row: Ptr = ffi::value_const_iterator_star(begin2_2);
                                    {
                                        if ffi::value_is_member(row, c_text(c"map_item")) {
                                            {
                                                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                                let tmp_5 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                tmp_5.create(|dst| {
                                                    ffi::set_insert_2(
                                                        dst,
                                                        reserved,
                                                        tmp_4.put(ffi::value_as_int(
                                                            ffi::value_at_2(
                                                                row,
                                                                c_text(c"map_item"),
                                                            ),
                                                        )),
                                                    );
                                                });
                                            }
                                        }
                                    }
                                }
                                ffi::value_const_iterator_next(begin2_2);
                            }
                        }
                        let mut pending: i32 = {
                            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_as_int(tmp_7.create(|dst| {
                                ffi::value_get(
                                    dst,
                                    entry.add(PAIR_SECOND_4),
                                    c_text(c"pending_sockets"),
                                    tmp_6.create(|dst| {
                                        ffi::init_value_3(dst, 0i32);
                                    }),
                                );
                            }))
                        };
                        let member_storage =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        let member = member_storage.create(|dst| {
                            ffi::init_player_state(dst);
                        });
                        if (ffi::value_is_member(
                            entry.add(PAIR_SECOND_4),
                            c_text(c"pending_weapons"),
                        ) && !(ffi::value_is_member(
                            entry.add(PAIR_SECOND_4),
                            c_text(c"pending_sockets"),
                        ))) && ffi::online_try_get_player_state(
                            online,
                            member,
                            ffi::object_get_id(actor),
                        ) {
                            let legacy: i32 = ffi::value_as_int(ffi::value_at_2(
                                entry.add(PAIR_SECOND_4),
                                c_text(c"pending_weapons"),
                            ));
                            let build_storage =
                                std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                            let build = build_storage.create(|dst| {
                                ffi::friendly_progression_get_build(
                                    dst,
                                    *member.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                );
                            });
                            let categories_storage = std::pin::pin!(Storage::<16>::new(None));
                            let categories = categories_storage.create(|dst| {
                                zero_bytes(dst, 16);
                            });
                            {
                                let mut slot_2: i32 = 0i32;
                                while slot_2 < 4i32 {
                                    {
                                        let category: Ptr = ffi::weapon_categories_find(
                                            (build.add(BUILD_WEAPONS).wrapping_add(
                                                ((slot_2 as u64) as usize).wrapping_mul(40),
                                            ))
                                            .add(ASSIGNED_WEAPON_CATEGORY),
                                        );
                                        if !category.is_null() {
                                            *(array_element::<4>(categories, slot_2 as isize))
                                                .cast::<i32>() =
                                                if *category.add(CATEGORY_OFFHAND).cast::<bool>() {
                                                    2i32
                                                } else {
                                                    1i32
                                                };
                                        }
                                    }
                                    slot_2 = slot_2.wrapping_add(1i32);
                                }
                            }
                            pending = ffi::lich_inventory_pending(pending, legacy, categories);
                        }
                        ffi::online_restored_weapon_loadout(online, actor, pending);
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        {
            let range1_2: Ptr = inventories;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let entry_2: Ptr = view::cursor(begin1_2);
                    {
                        let actor_2: Ptr = *entry_2.add(PAIR_FIRST).cast::<Ptr>();
                        let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                        let initial_2: Ptr = ffi::map_at(starters, tmp_8.put(actor_2));
                        {
                            let mut slot_3: u32 = 0i32 as u32;
                            while slot_3 < (4i32 as u32) {
                                'body_6: {
                                    let row_2: Ptr = ffi::value_at_4(
                                        ffi::value_at_2(
                                            entry_2.add(PAIR_SECOND_4),
                                            c_text(c"inventory"),
                                        ),
                                        slot_3,
                                    );
                                    if ffi::value_is_null(row_2) {
                                        break 'body_6;
                                    }
                                    let path_storage = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let path = path_storage.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at_2(row_2, c_text(c"path")),
                                        );
                                    });
                                    let mut item_2: Ptr = NULL;
                                    if ffi::value_is_member(row_2, c_text(c"map_item")) {
                                        let id: i32 = ffi::online_get_object_id(
                                            online,
                                            ffi::value_as_int(ffi::value_at_2(
                                                row_2,
                                                c_text(c"map_item"),
                                            )),
                                        );
                                        let obj: Ptr = if ffi::scene_graph_does_object_with_id_exist(
                                            scene, id,
                                        ) {
                                            ffi::scene_graph_get_object_from_id(scene, id)
                                        } else {
                                            NULL
                                        };
                                        if ((!obj.is_null()
                                            && ((ffi::object_get_type(obj) as i32)
                                                == (ITEM_OBJECT as i32)))
                                            && ffi::std_equal_2(obj.add(OBJECT_OBJ_FILE), path))
                                            && ffi::anonymous_namespace_authored_weapon(obj)
                                        {
                                            item_2 = obj;
                                        }
                                    } else {
                                        let mut eligible: u32 = 0i32 as u32;
                                        {
                                            let mut i: u32 = 0i32 as u32;
                                            while i < (4i32 as u32) {
                                                {
                                                    let candidate: Ptr = *(initial_2
                                                        .add(WEAPON_INVENTORY_SLOTS)
                                                        .wrapping_add(
                                                            ((i as u64) as usize).wrapping_mul(8),
                                                        ))
                                                    .cast::<Ptr>();
                                                    if {
                                                        let tmp_9 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        let tmp_10 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        ((!candidate.is_null()
                                                            && ffi::std_equal_2(
                                                                candidate.add(OBJECT_OBJ_FILE),
                                                                path,
                                                            ))
                                                            && !(ffi::set_count(
                                                                used,
                                                                tmp_9.put(ffi::object_get_id(
                                                                    candidate,
                                                                )),
                                                            ) != 0u64))
                                                            && !(ffi::set_count(
                                                                reserved,
                                                                tmp_10.put(
                                                                    ffi::online_get_original_id(
                                                                        online,
                                                                        ffi::object_get_id(
                                                                            candidate,
                                                                        ),
                                                                    ),
                                                                ),
                                                            ) != 0u64)
                                                    } {
                                                        eligible = eligible | 1u32.wrapping_shl(i);
                                                    }
                                                }
                                                i = i.wrapping_add(1u32);
                                            }
                                        }
                                        let selected: i32 =
                                            ffi::lich_inventory_reuse(slot_3, eligible);
                                        if selected >= 0i32 {
                                            item_2 = *(initial_2
                                                .add(WEAPON_INVENTORY_SLOTS)
                                                .wrapping_add(
                                                    ((selected as u64) as usize).wrapping_mul(8),
                                                ))
                                            .cast::<Ptr>();
                                        }
                                    }
                                    if item_2.is_null() {
                                        if {
                                            let tmp_11 = std::pin::pin!(Storage::<4108>::new(None));
                                            !(ffi::path_is_valid(tmp_11.create(|dst| {
                                                ffi::find_file_path(
                                                    dst,
                                                    path,
                                                    K_ANY_PATH as i32,
                                                    false,
                                                );
                                            })))
                                        } {
                                            break 'body_6;
                                        }
                                        let id_2: i32 = ffi::map_editor_create_object(
                                            *scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                            path,
                                        );
                                        let obj_2: Ptr = if id_2 >= 0i32 {
                                            ffi::scene_graph_get_object_from_id(scene, id_2)
                                        } else {
                                            NULL
                                        };
                                        if obj_2.is_null()
                                            || ((ffi::object_get_type(obj_2) as i32)
                                                != (ITEM_OBJECT as i32))
                                        {
                                            if !obj_2.is_null() {
                                                ffi::map_editor_delete_id(
                                                    *scene
                                                        .add(SCENE_GRAPH_MAP_EDITOR)
                                                        .cast::<Ptr>(),
                                                    id_2,
                                                );
                                            }
                                            break 'body_6;
                                        }
                                        item_2 = obj_2;
                                        *item_2.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = {
                                            let place = item_2.add(OBJECT_EXCLUDE_FROM_UNDO);
                                            *place.cast::<bool>() = true;
                                            *place.cast::<bool>()
                                        };
                                        if ffi::online_is_hosting(online) {
                                            {
                                                let tmp_12 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_13 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::online_send(
                                                    online,
                                                    tmp_12.create(|dst| {
                                                        ffi::init_basic_string_2(dst, path);
                                                    }),
                                                    tmp_13.create(|dst| {
                                                        copy_bytes(
                                                            actor_2.add(MOVEMENT_OBJECT_POSITION),
                                                            dst,
                                                            12,
                                                        );
                                                    }),
                                                    id_2,
                                                );
                                            }
                                        }
                                    }
                                    if {
                                        let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                        let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                                        !(*((tmp_15.create(|dst| {
                                            ffi::set_insert_2(
                                                dst,
                                                used,
                                                tmp_14.put(ffi::object_get_id(item_2)),
                                            );
                                        }))
                                        .add(PAIR_SECOND_2))
                                        .cast::<bool>())
                                    } {
                                        break 'body_6;
                                    }
                                    let holder: i32 = ffi::item_object_held_by_whom(item_2);
                                    if (holder >= 0i32)
                                        && ffi::scene_graph_does_object_with_id_exist(scene, holder)
                                    {
                                        let body: Ptr =
                                            ffi::scene_graph_get_object_from_id(scene, holder);
                                        if (ffi::object_get_type(body) as i32)
                                            == (MOVEMENT_OBJECT as i32)
                                        {
                                            weapon_inventory_restore_detach(detach, body, item_2);
                                        }
                                    }
                                    ffi::anonymous_namespace_restore_tags(item_2, row_2);
                                    ffi::object_set_translation(
                                        item_2,
                                        actor_2.add(MOVEMENT_OBJECT_POSITION),
                                    );
                                    if !(*item_2.add(OBJECT_ENABLED).cast::<bool>()) {
                                        ffi::object_set_enabled(item_2, true);
                                        if ffi::online_is_hosting(online) {
                                            ffi::online_send_4(
                                                online,
                                                ffi::object_get_id(item_2),
                                                true,
                                            );
                                        }
                                    }
                                    // An edited lobby slot can load with a body that lacks the saved socket.
                                    let socket_storage = std::pin::pin!(Storage::<40>::new(Some(
                                        ffi::drop_attachment_slot
                                    )));
                                    let socket = socket_storage.create(|dst| {
                                        ffi::init_attachment_slot(dst);
                                    });
                                    if {
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(None));
                                        !(ffi::weapon_inventory_socket_for(
                                            actor_2,
                                            ffi::item_object_item_ref(item_2),
                                            slot_3 as i32,
                                            socket,
                                        )) && !(ffi::weapon_inventory_find_slot(
                                            tmp_16.create(|dst| {
                                                ffi::init_weapon_inventory(dst, scene, actor_2);
                                            }),
                                            actor_2,
                                            ffi::item_object_item_ref(item_2),
                                            ffi::lich_inventory_mirrored(slot_3 as i32) != 0i32,
                                            socket,
                                        ))
                                    } {
                                        break 'body_6;
                                    }
                                    let type_value: u32 =
                                        *socket.add(ATTACHMENT_SLOT_TYPE).cast::<u32>();
                                    let mirror: bool =
                                        *socket.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>();
                                    ffi::object_set_parent(item_2, actor_2);
                                    ffi::movement_object_attach_item_to_slot(
                                        actor_2,
                                        ffi::object_get_id(item_2),
                                        type_value,
                                        mirror,
                                    );
                                    {
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::movement_object_execute(
                                            actor_2,
                                             tmp_24.create(|dst|{
                                                ffi::std_add_2(
                                                    dst,
                                                     tmp_23.create(|dst|{
                                                        ffi::std_add_2(
                                                            dst,
                                                             tmp_22.create(|dst|{
                                                                ffi::std_add_2(
                                                                    dst,
                                                                     tmp_21.create(|dst|{
                                                                        ffi::std_add_3(
                                                                            dst,
                                                                             tmp_19.create(|dst|{
                                                                                ffi::std_add_2(
                                                                                    dst,
                                                                                     tmp_18.create(|dst|{
                                                                                        ffi::std_add(
                                                                                            dst,
                                                                                             c_text(c"HandleEditorAttachment("),
                                                                                             tmp_17.create(|dst|{ffi::std_to_string(dst, ffi::object_get_id(item_2));})
                                                                                        );
                                                                                    }),
                                                                                     c_text(c",")
                                                                                );
                                                                            }),
                                                                             tmp_20.create(|dst|{ffi::std_to_string(dst, type_value as i32);})
                                                                        );
                                                                    }),
                                                                     c_text(c",")
                                                                );
                                                            }),
                                                             if mirror {c_text(c"true")} else {c_text(c"false")}
                                                        );
                                                    }),
                                                     c_text(c");")
                                                );
                                            })
                                        );
                                    }
                                    if ffi::online_is_hosting(online) {
                                        {
                                            let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::online_send_5(
                                                online,
                                                ffi::object_get_id(actor_2),
                                                ffi::object_get_id(item_2),
                                                type_value,
                                                true,
                                                mirror,
                                                NULL,
                                                tmp_25.create(|dst| {
                                                    (view::Components::<3>::splat(1_f32))
                                                        .store(dst);
                                                }),
                                                0i32,
                                                true,
                                            );
                                        }
                                    }
                                }
                                slot_3 = slot_3.wrapping_add(1u32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 32);
            }
        }
        {
            let range1_3: Ptr = starters;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end(dst, range1_3);
            });
            while ffi::std_different_4(begin1_3, end1_3) {
                {
                    let seat: Ptr = ffi::rb_tree_iterator_star(begin1_3);
                    {
                        {
                            let range2_3: Ptr = seat.add(PAIR_SECOND_3).add(WEAPON_INVENTORY_SLOTS);
                            let mut begin2_3: Ptr = range2_3;
                            let end2_3: Ptr = ffi::array_end(range2_3);
                            while begin2_3 != end2_3 {
                                {
                                    let item_3: Ptr = *begin2_3.cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                                            let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ((!item_3.is_null()
                                                && !(ffi::set_count(
                                                    used,
                                                    tmp_26.put(ffi::object_get_id(item_3)),
                                                ) != 0u64))
                                                && !ffi::anonymous_namespace_authored_weapon(
                                                    item_3,
                                                ))
                                                && ffi::script_params_has_param(
                                                    ffi::object_get_script_params(item_3),
                                                    tmp_27.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"No Save"),
                                                        );
                                                    }),
                                                )
                                        } {
                                            ffi::map_editor_delete_id(
                                                *scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                                ffi::object_get_id(item_3),
                                            );
                                        }
                                    }
                                }
                                begin2_3 = begin2_3.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_3);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn weapon_inventory_restore_detach(
    environment: Ptr,
    actor: Ptr,
    item: Ptr,
) {
    unsafe {
        let online = *environment.add(0).cast::<Ptr>();
        detach(*online.cast::<Ptr>(), actor, item);
    }
}

pub(super) unsafe fn detach(online: Ptr, actor: Ptr, item: Ptr) {
    unsafe {
        {
            ffi::movement_object_network_detach_item(actor, ffi::object_get_id(item));
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    actor,
                    tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"NotifyItemDetach("),
                                    tmp.create(|dst| {
                                        ffi::std_to_string(dst, ffi::object_get_id(item));
                                    }),
                                );
                            }),
                            c_text(c");"),
                        );
                    }),
                );
            }
            ffi::object_set_parent(item, NULL);
            if ffi::online_is_hosting(online) {
                {
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::online_send_3(
                        online,
                        ffi::object_get_id(actor),
                        ffi::object_get_id(item),
                        0i32,
                        false,
                        false,
                        NULL,
                        tmp_4.create(|dst| {
                            (view::Components::<3>::splat(1_f32)).store(dst);
                        }),
                        0i32,
                        true,
                    );
                }
            }
        }
    }
}
