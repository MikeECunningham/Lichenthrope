//! Trait-defined loadouts. Keep the script's hand order and honour a
//! two-handed grip, an objective and items claimed by another character.
use super::equipment::Loadout;
use super::scene::named;
use super::*;

const SLOTS: [&std::ffi::CStr; 4] = [c"weapon0", c"weapon1", c"weapon2", c"weapon3"];
const MARKER: &std::ffi::CStr = c"PvP Loadout";

fn needs_reissue(timer: &mut f32, now: f32, retained: bool) -> bool {
    if retained {
        *timer = 0.0;
        return false;
    }
    if *timer == 0.0 {
        *timer = now + 1.5;
    }
    now >= *timer
}

unsafe fn objective(item: Ptr) -> bool {
    unsafe {
        !item.is_null()
            && crate::text::bytes(item.add(OBJECT_OBJ_FILE)) == b"Data/Items/heavenly_blade.xml"
    }
}

unsafe fn issued(item: Ptr) -> bool {
    unsafe {
        named(MARKER, |key| {
            ffi::script_params_has_param(ffi::object_get_script_params(item), key)
        })
    }
}

unsafe fn inventory(scene: Ptr, owner: Ptr) -> [Ptr; 4] {
    let mut items = [NULL; 4];
    unsafe {
        ffi::init_weapon_inventory(items.as_mut_ptr().cast(), scene, owner);
    }
    items
}

pub(super) unsafe fn execute(owner: Ptr, code: &str) {
    unsafe {
        let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        ffi::movement_object_execute(
            owner,
            text.create(|dst| {
                crate::text::from_bytes(dst, code.as_ptr().cast_mut(), code.len() as u64)
            }),
        );
    }
}

unsafe fn retire(graph: Ptr, owner: Ptr, item: Ptr) {
    unsafe {
        if item.is_null() || objective(item) {
            return;
        }
        let id = ffi::object_get_id(item);
        ffi::movement_object_network_detach_item(owner, id);
        execute(owner, &format!("NotifyItemDetach({id});"));
        if ffi::scene_graph_get_object_from_id(graph, id) != item {
            return;
        }
        ffi::object_set_parent(item, NULL);
        let mut scale = [1.0_f32; 3];
        ffi::online_send(
            ffi::online_instance(),
            ffi::object_get_id(owner),
            id,
            0,
            false,
            false,
            NULL,
            scale.as_mut_ptr().cast(),
            0,
            true,
        );
        ffi::map_editor_delete_id(graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(), id);
    }
}

unsafe fn clear_dropped(graph: Ptr, previous: i32) {
    unsafe {
        if previous < 0 || !ffi::scene_graph_does_object_with_id_exist(graph, previous) {
            return;
        }
        let old = ffi::scene_graph_get_object_from_id(graph, previous);
        if !old.is_null()
            && ffi::object_get_type(old) == ITEM_OBJECT
            && issued(old)
            && ffi::item_object_held_by_whom(old) < 0
            && ffi::item_object_stuck_in_whom(old) < 0
        {
            ffi::map_editor_delete_id(
                graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(),
                previous,
            );
        }
    }
}

unsafe fn create(graph: Ptr, owner: Ptr, actor: i32, path: Ptr, slot: Ptr) -> Option<i32> {
    unsafe {
        let id = ffi::map_editor_create_object(
            graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(),
            path,
        );
        if id < 0 || !ffi::scene_graph_does_object_with_id_exist(graph, id) {
            return None;
        }
        let item = ffi::scene_graph_get_object_from_id(graph, id);
        if item.is_null() {
            return None;
        }
        item.add(OBJECT_EXCLUDE_FROM_UNDO).write(1);
        item.add(OBJECT_EXCLUDE_FROM_SAVE).write(1);
        let params = ffi::object_get_script_params(item);
        named(MARKER, |k| {
            ffi::script_params_as_set_int(params, k, actor);
        });
        named(c"No Save", |k| {
            ffi::script_params_as_add_int_checkbox(params, k, true);
        });
        ffi::object_set_translation(item, owner.add(MOVEMENT_OBJECT_POSITION));
        ffi::object_set_parent(item, owner);
        let mut position = owner
            .add(MOVEMENT_OBJECT_POSITION)
            .cast::<[f32; 3]>()
            .read();
        ffi::online_send_2(
            ffi::online_instance(),
            path,
            position.as_mut_ptr().cast(),
            id,
        );
        let kind = slot.add(ATTACHMENT_SLOT_TYPE).cast::<u32>().read();
        let mirrored = slot.add(ATTACHMENT_SLOT_MIRRORED).read() != 0;
        ffi::movement_object_attach_item_to_slot(owner, id, kind, mirrored);
        execute(
            owner,
            &format!("HandleEditorAttachment({id},{kind},{mirrored});"),
        );
        let mut scale = [1.0_f32; 3];
        ffi::online_send_3(
            ffi::online_instance(),
            actor,
            id,
            kind,
            true,
            mirrored,
            NULL,
            scale.as_mut_ptr().cast(),
            0,
            true,
        );
        Some(id)
    }
}

pub(super) unsafe fn update(graph: Ptr, owner: Ptr, now: f32, loadout: &mut Loadout) {
    unsafe {
        let actor = ffi::object_get_id(owner);
        let world = scene::Scene::current();
        let replenish = world.rule(actor, c"regenerate") != 0;
        // Both the pending trait and the current rig must allow weapons.
        let wolf = world.rule(actor, c"race") == WOLF as i32
            || named(c"species", |key| {
                crate::text::bytes(ffi::character_script_getter_get_tag(
                    owner.add(MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER),
                    key,
                )) == b"wolf"
            });
        for i in [1, 0, 2, 3] {
            let choice = if wolf { 0 } else { world.rule(actor, SLOTS[i]) };
            let changed = loadout.assigned[i] != choice;
            if !changed && (choice == 0 || !replenish) {
                continue;
            }
            let previous = loadout.issued[i];
            let mut slots = inventory(graph, owner);
            let owned = slots.iter().copied().find(|&item| {
                !item.is_null() && ffi::object_get_id(item) == previous && issued(item)
            });
            if !changed
                && !needs_reissue(
                    &mut loadout.replace_at[i],
                    now,
                    owned.is_some() || !slots[i].is_null(),
                )
            {
                continue;
            }
            if i < 2 && (objective(slots[0]) || objective(slots[1])) {
                continue;
            }
            if changed && i == 1 && loadout.offhand_blocked {
                loadout.assigned[0] = 0;
                loadout.offhand_blocked = false;
            }
            if changed && let Some(owned) = owned {
                retire(graph, owner, owned);
                slots = inventory(graph, owner);
            }
            loadout.assigned[i] = choice;
            loadout.issued[i] = -1;
            loadout.replace_at[i] = 0.0;
            if choice == 0 {
                continue;
            }
            let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path = path.create(|dst| {
                ffi::pv_p_rules_weapon(dst, choice);
            });
            if view::characters(path).is_empty() {
                continue;
            }
            let weapon = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let weapon = weapon.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    path,
                );
            });
            let slot = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_attachment_slot)));
            let slot = slot.create(|dst| {
                ffi::init_attachment_slot(dst);
            });
            if !ffi::asset_ref_valid(weapon)
                || !ffi::weapon_inventory_socket_for(owner, weapon, i as i32, slot)
            {
                continue;
            }
            if i < 2
                && !slots[1 - i].is_null()
                && (ffi::item_get_num_hands(ffi::asset_ref_get(weapon)) == 2
                    || !ffi::weapon_inventory_supporting_grip(slots.as_mut_ptr().cast(), i as i32)
                        .is_null())
            {
                if i == 0 && loadout.assigned[1] != 0 {
                    loadout.offhand_blocked = true;
                    continue;
                }
                if !changed {
                    continue;
                }
                if i == 1 && loadout.assigned[0] != 0 {
                    loadout.offhand_blocked = true;
                }
                retire(graph, owner, slots[1 - i]);
            }
            retire(graph, owner, slots[i]);
            if let Some(id) = create(graph, owner, actor, path, slot) {
                loadout.issued[i] = id;
                if !changed {
                    clear_dropped(graph, previous);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sheathing_or_reclaiming_cancels_the_replacement_deadline() {
        let mut when = 0.0;
        assert!(!super::needs_reissue(&mut when, 2.0, false));
        assert!(!super::needs_reissue(&mut when, 3.0, true));
        assert_eq!(when, 0.0);
        assert!(!super::needs_reissue(&mut when, 3.5, false));
        assert!(super::needs_reissue(&mut when, 5.0, false));
    }
}
