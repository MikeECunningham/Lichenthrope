//! Online/survival_equipment from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/survival_equipment.rs"]
mod ffi;
use crate::{Ptr, Storage, copy_bytes};

const WEAPON_INVENTORY_SLOTS: usize = 0;
const MOVEMENT_OBJECT_VELOCITY: usize = 1504;
const MOVEMENT_OBJECT: u32 = 21u32;
const WEAPON: u32 = 1u32;

// SurvivalEquipment::DropWeapons
pub(crate) unsafe extern "C" fn survival_equipment_drop_weapons(character: i32) {
    unsafe {
        let net: Ptr = ffi::online_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if ((!ffi::online_is_survival_mode(net) || graph.is_null())
            || !ffi::online_is_local_avatar(net, character))
            || !ffi::scene_graph_does_object_with_id_exist(graph, character)
        {
            return;
        }
        let object: Ptr = ffi::scene_graph_get_object_from_id(graph, character);
        if (ffi::object_get_type(object) as i32) != (MOVEMENT_OBJECT as i32) {
            return;
        }
        let actor: Ptr = object;
        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
        let inventory = inventory_storage.create(|dst| {
            ffi::init_weapon_inventory(dst, graph, actor);
        });
        {
            let range1: Ptr = inventory.add(WEAPON_INVENTORY_SLOTS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = ffi::array_end(range1);
            while begin1 != end1 {
                'body_1: {
                    let item: Ptr = *begin1.cast::<Ptr>();
                    {
                        if item.is_null()
                            || ((ffi::item_get_item_type(ffi::asset_ref_get(
                                ffi::item_object_item_ref(item),
                            )) as i32)
                                != (WEAPON as i32))
                        {
                            break 'body_1;
                        }
                        let id: i32 = ffi::object_get_id(item);
                        ffi::movement_object_disconnect(actor, item, true, false);
                        ffi::item_object_activate_physics(item);
                        {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            ffi::item_object_set_linear_velocity(
                                item,
                                crate::view::Components::<3>::load(tmp.create(|dst| {
                                    copy_bytes(actor.add(MOVEMENT_OBJECT_VELOCITY), dst, 12);
                                })),
                            );
                        }
                        ffi::online_send(net, character, id, 0i32, false, false);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
    }
}

// SurvivalEquipment::RecallDroppedWeapons
pub(crate) unsafe extern "C" fn survival_equipment_recall_dropped_weapons() {
    unsafe {
        ffi::online_recall_purchased_weapons(ffi::online_instance());
    }
}
