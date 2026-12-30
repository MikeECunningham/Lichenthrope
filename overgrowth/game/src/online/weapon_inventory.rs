//! Online/weapon_inventory from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/weapon_inventory.rs"]
mod ffi;
use crate::{json::jsoncpp::Value, scripting::scriptparams, text};
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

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
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const BUILD_WEAPONS: usize = 80;
const ASSIGNED_WEAPON_CATEGORY: usize = 0;
const CATEGORY_OFFHAND: usize = 101;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const ITEM_OBJECT: u32 = 32u32;
const WEAPON: u32 = 1u32;
const K_ANY_PATH: u32 = 31u32;

// (anonymous namespace)::AuthoredWeapon
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_weapon(item: Ptr) -> bool {
    unsafe {
        !(*item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>())
            && !(*item.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>())
    }
}

mod record;

/// Capture a held or loose item without retaining a scene reference.
/// Ownership tags are presence flags. An explicitly stored zero still counts.
unsafe fn save_item(item: Ptr) -> Value {
    // SAFETY: the caller resolved a live weapon. This only reads its path,
    // original ID and parameters, copying each field before the next read.
    unsafe {
        let mut row = Value::object();
        *row.member(b"path") = Value::string(text::bytes(item.add(OBJECT_OBJ_FILE)));
        if anonymous_namespace_authored_weapon(item) {
            let original =
                ffi::online_get_original_id(ffi::online_instance(), ffi::object_get_id(item));
            *row.member(b"map_item") = Value::integer(original);
        }
        let params = ffi::object_get_script_params(item);
        if let Some(id) = scriptparams::read_int(params, b"Progression Issued To Slot") {
            *row.member(b"purchase") = Value::integer(id);
        }
        for (name, field) in record::FIELDS {
            if let Some(value) = scriptparams::read_int(params, name) {
                *row.member(field) = Value::integer(value);
            }
        }
        if scriptparams::contains(params, b"Survival Party Loot")
            || scriptparams::contains(params, b"Survival Recall Slot")
        {
            *row.member(b"party_loot") = Value::boolean(true);
        }
        if scriptparams::contains(params, b"No Save") {
            *row.member(b"round_item") = Value::boolean(true);
        }
        row
    }
}

unsafe fn restore_tags(item: Ptr, tags: &record::Tags) {
    use crate::calls::with_text;
    // SAFETY: the caller resolved a live item. The parameter setters copy
    // their keys synchronously. Tracking the purchase is the last access.
    unsafe {
        let params = ffi::object_get_script_params(item);
        let set = |key: &[u8], n| {
            with_text(key, |name| ffi::script_params_as_set_int(params, name, n));
        };
        for ((key, _), value) in record::FIELDS.into_iter().zip(tags.fields) {
            if let Some(n) = value {
                set(key, n);
            }
        }
        if tags.party {
            set(b"Survival Party Loot", 1);
        }
        if tags.round {
            with_text(b"No Save", |key| {
                ffi::script_params_as_add_int_checkbox(params, key, true)
            });
        }
        if let Some(slot) = tags.purchase {
            ffi::online_track_restored_purchase(ffi::online_instance(), slot, item);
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
                                &mut *this.add(WEAPON_INVENTORY_SLOTS).cast(),
                                item.cast(),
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
                                &mut *this.add(WEAPON_INVENTORY_SLOTS).cast(),
                                item_2.cast(),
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
            &*this.add(WEAPON_INVENTORY_SLOTS).cast(),
            |p| item_slot_cost(p.cast_mut().cast()),
        )
    }
}

// WeaponInventory::SupportingGrip
pub(crate) unsafe extern "C" fn weapon_inventory_supporting_grip(this: Ptr, slot_2: i32) -> Ptr {
    unsafe {
        let other: i32 = ffi::lich_inventory_support(
            &*this.add(WEAPON_INVENTORY_SLOTS).cast(),
            slot_2,
            |p| item_slot_cost(p.cast_mut().cast()),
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
            &*this.add(WEAPON_INVENTORY_SLOTS).cast(),
            index,
            item.cast(),
            |p| requested_slot_cost(p.cast_mut().cast()),
            |p| item_slot_cost(p.cast_mut().cast()),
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
            &*this.add(WEAPON_INVENTORY_SLOTS).cast(),
            mask,
            prefer_mirrored,
            ffi::item_get_num_hands(ffi::asset_ref_get(item)),
            |p| item_slot_cost(p.cast_mut().cast()),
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
pub(crate) unsafe fn weapon_inventory_save(slots: &[Ptr; 4]) -> Value {
    let mut inventory = Value::array();
    for &item in slots {
        // SAFETY: init_weapon_inventory supplies live item references or
        // empty slots. No script runs between gathering and saving the slots.
        let row = unsafe {
            if !item.is_null()
                && ffi::asset_ref_valid(ffi::item_object_item_ref(item))
                && ffi::item_get_item_type(ffi::asset_ref_get(ffi::item_object_item_ref(item)))
                    == WEAPON
            {
                save_item(item)
            } else {
                // Preserve slot indices even for an unarmed actor.
                Value::default()
            }
        };
        inventory.push(row);
    }
    inventory
}

/// The XML must describe a weapon in the mounted game. Do not trigger the
/// asset loader's interactive retry dialogue when a mod has gone missing.
pub(super) unsafe fn valid_card(world: &Value) -> bool {
    use std::{ffi::CStr, pin::pin};
    record::valid(world, |name| {
        // SAFETY: card validation runs on the owning thread with a stable
        // search path. XML text is borrowed only while the document is pinned.
        unsafe {
            crate::calls::with_text(name, |path| {
                let info = pin!(Storage::<4108>::new(None));
                let file = info.create(|dst| {
                    ffi::find_file_path(dst, path, K_ANY_PATH as i32, false);
                });
                if !ffi::path_is_valid(file) {
                    return false;
                }
                let doc = pin!(Storage::<{ size_of::<crate::xml::Document>() }>::new(Some(
                    ffi::drop_ti_xml_document,
                )));
                let xml = doc.create(|dst| {
                    ffi::init_ti_xml_document(dst);
                });
                if !ffi::ti_xml_document_load_file(xml, ffi::path_get_full_path(file)) {
                    return false;
                }
                let root = ffi::ti_xml_node_first_child_element(xml, c_text(c"item"));
                if root.is_null() {
                    return false;
                }
                let tag = ffi::ti_xml_node_first_child_element(root, c_text(c"type"));
                if tag.is_null() {
                    return false;
                }
                let kind = ffi::ti_xml_element_get_text(tag);
                !kind.is_null() && CStr::from_ptr(kind.cast()) == c"weapon"
            })
        }
    })
}

// WeaponInventory::SaveSurvivalFloor
pub(crate) unsafe fn weapon_inventory_save_survival_floor(scene: Ptr) -> Value {
    use crate::objects::itemobject as physics;

    fn components(values: &[f32]) -> Value {
        let mut data = Value::array();
        for &n in values {
            data.push(Value::real(n.into()));
        }
        data
    }

    let mut rows = Value::array();
    // SAFETY: capture owns the scene thread. All getters here are synchronous,
    // with no calls to scripts that could detach an item or resize the list.
    unsafe {
        for slot in view::elements::<8>(scene.add(SCENE_GRAPH_ITEM_OBJECTS)).iter() {
            let item = slot.cast::<Ptr>().read();
            if item.is_null()
                || !item.add(OBJECT_ENABLED).cast::<bool>().read()
                || !ffi::asset_ref_valid(ffi::item_object_item_ref(item))
                || ffi::item_get_item_type(ffi::asset_ref_get(ffi::item_object_item_ref(item)))
                    != WEAPON
                || ffi::item_object_held_by_whom(item) >= 0
                || ffi::item_object_stuck_in_whom(item) >= 0
            {
                continue;
            }
            // A freshly dropped blade need not have its ground tag yet.
            // An item prepared for a future spawn has no place on this floor.
            let body = item
                .add(physics::ITEM_OBJECT_BULLET_OBJECT)
                .cast::<Ptr>()
                .read();
            if body.is_null()
                || scriptparams::read_int(ffi::object_get_script_params(item), b"Survival Staged")
                    .unwrap_or_default()
                    != 0
            {
                continue;
            }

            let mut row = save_item(item);
            let mut transform = [0.0f32; 16];
            let matrix = transform.as_mut_ptr().cast();
            ffi::item_object_get_physics_transform_include_offset(matrix, item);
            let pos = ffi::mat4_get_translation_part(matrix);
            let mut rotation = [0.0f32; 4];
            ffi::quaternion_from_mat4(rotation.as_mut_ptr().cast(), matrix);
            *row.member(b"position") = components(&pos.0);
            *row.member(b"rotation") = components(&rotation);
            *row.member(b"velocity") =
                components(&physics::item_object_get_linear_velocity(item).0);
            *row.member(b"spin") = components(&physics::item_object_get_angular_velocity(item).0);
            rows.push(row);
        }
    }
    rows
}

/// Finish building the restore plan before calling any script or editor hook.
/// Hooks can replace the pending card, so retain no reference to its JSON.
pub(super) fn floor_plan(world: &Value) -> FloorPlan {
    FloorPlan(record::drops(world))
}

pub(super) struct FloorPlan(Vec<record::DropItem>);

impl FloorPlan {
    pub(super) unsafe fn restore(self, scene: Ptr, net: Ptr) {
        // SAFETY: the host owns the live scene across this loop. Each row
        // resolves its items independently after the preceding callbacks.
        for drop in self.0 {
            unsafe { equipment::restore_drop(scene, net, drop) };
        }
    }
}

pub(crate) mod equipment;

pub(super) unsafe fn detach(scene: Ptr, online: Ptr, actor: Ptr, item: Ptr) -> bool {
    use crate::main::scenegraph::{actor_by_id, item_by_id};
    unsafe {
        let owner = ffi::object_get_id(actor);
        let id = ffi::object_get_id(item);
        ffi::movement_object_network_detach_item(actor, id);
        if actor_by_id(scene, owner) != Some(actor) {
            return false;
        }
        let message = format!("NotifyItemDetach({id});");
        crate::calls::with_text(message.as_bytes(), |s| {
            ffi::movement_object_execute(actor, s)
        });
        // A script can delete the item or replace the object for this ID.
        // Do not reparent a replacement or publish a stale detach.
        if item_by_id(scene, id) != Some(item) {
            return false;
        }
        ffi::object_set_parent(item, NULL);
        if ffi::online_is_hosting(online) {
            let mut scale = [1f32; 3];
            ffi::online_send_3(
                online,
                owner,
                id,
                0,
                false,
                false,
                NULL,
                scale.as_mut_ptr().cast(),
                0,
                true,
            );
        }
        true
    }
}
