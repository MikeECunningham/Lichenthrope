//! Resolve a saved loadout in two passes. Every starter weapon must first be
//! released, since an authored weapon can now belong to a different seat.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::{
    calls::with_text,
    json::jsoncpp::Value,
    main::scenegraph::{actor_by_id, item_by_id},
    text,
};
use std::{collections::BTreeSet, pin::pin};

/// Restore jobs own only the four sockets and their pending purchases. They
/// outlive calls to scripts that can change the scene or the pending card.
pub(crate) struct Loadout {
    pub(crate) actor: i32,
    slots: [Option<record::Weapon>; 4],
    pending: Option<i32>,
    legacy: Option<i32>,
    initial: [Option<i32>; 4],
}

impl Loadout {
    pub(crate) fn read(actor: i32, row: &Value) -> Self {
        Self {
            actor,
            slots: std::array::from_fn(|slot| {
                record::Weapon::read(row.field(b"inventory").at(slot as u32)?)
            }),
            pending: row.field(b"pending_sockets").int(),
            legacy: row.field(b"pending_weapons").int(),
            initial: [None; 4],
        }
    }

    unsafe fn pending(&self, net: Ptr) -> i32 {
        if let Some(mask) = self.pending {
            return mask;
        }
        let Some(legacy) = self.legacy else {
            return 0;
        };
        // SAFETY: The seat and build are pinned local copies. Category lookup reads only the
        // four saved weapon descriptors.
        unsafe {
            let member = pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let seat = member.create(|out| ffi::init_player_state(out));
            if !ffi::online_try_get_player_state(net, seat, self.actor) {
                return 0;
            }
            let build = pin!(Storage::<256>::new(Some(ffi::drop_build)));
            let gear = build.create(|out| {
                ffi::friendly_progression_get_build(
                    out,
                    seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read(),
                );
            });
            let categories = std::array::from_fn(|i| {
                let category = ffi::weapon_categories_find(
                    gear.add(BUILD_WEAPONS + 40 * i + ASSIGNED_WEAPON_CATEGORY),
                );
                if category.is_null() {
                    0
                } else if category.add(CATEGORY_OFFHAND).cast::<bool>().read() {
                    2
                } else {
                    1
                }
            });
            ffi::lich_inventory_pending(0, legacy, &categories)
        }
    }
}

#[derive(Default)]
struct Claims {
    // Original map IDs and local scene IDs are separate namespaces.
    reserved: BTreeSet<i32>,
    used: BTreeSet<i32>,
}

impl Claims {
    /// Reserve the IDs of both loose and carried map items before looking
    /// for a matching starter. A held purchase can share the model of a
    /// dropped map item, but must never take its ID.
    fn prepare(loadouts: &[Loadout], floor: Option<&FloorPlan>) -> Self {
        let carried = loadouts.iter().flat_map(|gear| gear.slots.iter().flatten());
        let loose = floor
            .into_iter()
            .flat_map(|plan| plan.0.iter().map(|row| &row.weapon));
        Self {
            reserved: carried
                .chain(loose)
                .filter_map(|weapon| weapon.original)
                .collect(),
            used: BTreeSet::new(),
        }
    }

    unsafe fn reuse(
        &self,
        scene: Ptr,
        net: Ptr,
        gear: &Loadout,
        index: u32,
        row: &record::Weapon,
    ) -> Option<i32> {
        let path = row.file.as_ref();
        // SAFETY: each ID resolves to a live item in this scene. Reading its
        // path and original ID does not call scripts or mutate the item list.
        unsafe {
            if let Some(original) = row.original {
                let id = ffi::online_get_object_id(net, original);
                let item = item_by_id(scene, id)?;
                return (text::bytes(item.add(OBJECT_OBJ_FILE)) == path
                    && anonymous_namespace_authored_weapon(item))
                .then_some(id);
            }
            let mut eligible = 0;
            for (i, id) in gear.initial.iter().enumerate() {
                if let Some(id) = *id
                    && !self.used.contains(&id)
                    && let Some(item) = item_by_id(scene, id)
                    && text::bytes(item.add(OBJECT_OBJ_FILE)) == path
                    && !self
                        .reserved
                        .contains(&ffi::online_get_original_id(net, id))
                {
                    eligible |= 1 << i;
                }
            }
            let i = usize::try_from(ffi::lich_inventory_reuse(index, eligible)).ok()?;
            gear.initial.get(i).copied().flatten()
        }
    }
}

unsafe fn starting_items(scene: Ptr, actor: Ptr) -> [Option<i32>; 4] {
    let mut items = [NULL; 4];
    // SAFETY: The actor is live in scene. Initialization fills exactly four pointer slots
    // which are converted to IDs before any detach.
    unsafe {
        ffi::init_weapon_inventory(items.as_mut_ptr().cast(), scene, actor);
        items.map(|item| (!item.is_null()).then(|| ffi::object_get_id(item)))
    }
}

unsafe fn create(scene: Ptr, net: Ptr, actor: i32, path: &[u8]) -> Option<i32> {
    // SAFETY: The editor and owner are resolved in the active scene. Copy the position
    // before creating the item, which can call scripts.
    unsafe {
        with_text(path, |file| {
            let info = pin!(Storage::<4108>::new(None));
            let resolved = info.create(|p| {
                ffi::find_file_path(p, file, K_ANY_PATH as i32, false);
            });
            if !ffi::path_is_valid(resolved) {
                return None;
            }
            let owner = actor_by_id(scene, actor)?;
            let mut pos = view::Components::<3>::load(owner.add(MOVEMENT_OBJECT_POSITION));
            spawn(scene, net, file, &mut pos.0)
        })
    }
}

/// The editor may run scripts while creating an object. Publish a spawn
/// only after verifying the returned scene ID really belongs to an item.
unsafe fn spawn(scene: Ptr, net: Ptr, file: Ptr, pos: &mut [f32; 3]) -> Option<i32> {
    // SAFETY: scene, net and the file string are owned by this synchronous
    // load. The packet builder copies the position and name before returning.
    unsafe {
        let editor = scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read();
        let id = ffi::map_editor_create_object(editor, file);
        if id < 0 {
            return None;
        }
        let Some(item) = item_by_id(scene, id) else {
            if ffi::scene_graph_does_object_with_id_exist(scene, id) {
                ffi::map_editor_delete_id(editor, id);
            }
            return None;
        };
        item.add(OBJECT_EXCLUDE_FROM_UNDO)
            .cast::<bool>()
            .write(true);
        item.add(OBJECT_EXCLUDE_FROM_SAVE)
            .cast::<bool>()
            .write(true);
        if ffi::online_is_hosting(net) {
            ffi::online_send(net, file, pos.as_mut_ptr().cast(), id);
        }
        Some(id)
    }
}

/// A dropped weapon may be part of another actor's default equipment.
/// Resolve after each callback so a script cannot redirect a restore to a
/// replacement object or leave a stale physics target behind.
pub(super) unsafe fn restore_drop(scene: Ptr, net: Ptr, mut drop: record::DropItem) -> Option<()> {
    // SAFETY: scene is the current scene on the host thread. The transform
    // arrays are owned, validated before the load, and borrowed synchronously.
    unsafe {
        let existing = drop.weapon.original.and_then(|original| {
            let id = ffi::online_get_object_id(net, original);
            let item = item_by_id(scene, id)?;
            (text::bytes(item.add(OBJECT_OBJ_FILE)) == &*drop.weapon.file).then_some(id)
        });
        let id = match existing {
            Some(id) => id,
            None => with_text(&drop.weapon.file, |file| {
                spawn(scene, net, file, &mut drop.pose.position)
            })?,
        };
        let item = item_by_id(scene, id)?;
        let live = || item_by_id(scene, id).filter(|p| *p == item);
        let holder = ffi::item_object_held_by_whom(item);
        if holder >= 0
            && let Some(actor) = actor_by_id(scene, holder)
        {
            ffi::object_disconnect(actor, item, true, false);
            live()?;
            ffi::online_send_2(net, holder, id, 0, false, false);
        }
        restore_tags(live()?, &drop.weapon.tags);
        let pos = drop.pose.position.as_mut_ptr().cast();
        let rot = drop.pose.rotation.as_mut_ptr().cast();
        ffi::object_set_translation(live()?, pos);
        ffi::object_set_rotation(live()?, rot);
        crate::objects::itemobject::restore_floor_pose(
            live()?,
            pos,
            rot,
            drop.pose.velocity,
            drop.pose.spin,
        );
    }
    Some(())
}

/// Edited seats can lack the socket from the save. In that case retry with
/// the current body and the original handedness. An incompatible item stays
/// by the actor's feet.
unsafe fn socket(scene: Ptr, actor: Ptr, item: Ptr, slot: i32) -> Option<(u32, bool)> {
    // SAFETY: Both objects are live and the output slot is pinned for these read-only socket
    // queries.
    unsafe {
        let socket = pin!(Storage::<40>::new(Some(ffi::drop_attachment_slot)));
        let out = socket.create(|p| ffi::init_attachment_slot(p));
        let asset = ffi::item_object_item_ref(item);
        if !weapon_inventory_socket_for(actor, asset, slot, out) {
            let mut items = [NULL; 4];
            let inventory = items.as_mut_ptr().cast();
            ffi::init_weapon_inventory(inventory, scene, actor);
            if !weapon_inventory_find_slot(
                inventory,
                actor,
                asset,
                ffi::lich_inventory_mirrored(slot) != 0,
                out,
            ) {
                return None;
            }
        }
        Some((
            out.add(ATTACHMENT_SLOT_TYPE).cast::<u32>().read(),
            out.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>().read(),
        ))
    }
}

unsafe fn attach(
    scene: Ptr,
    net: Ptr,
    actor: i32,
    id: i32,
    index: i32,
    row: &record::Weapon,
) -> Option<()> {
    // SAFETY: Resolve both objects in this scene. Reacquire them across detachment and
    // enabling, and check their identities again after script calls.
    unsafe {
        let item = item_by_id(scene, id)?;
        let holder = ffi::item_object_held_by_whom(item);
        if holder >= 0
            && let Some(body) = actor_by_id(scene, holder)
        {
            if !detach(scene, net, body, item) {
                return None;
            }
        }
        let item = item_by_id(scene, id)?;
        restore_tags(item, &row.tags);
        let item = item_by_id(scene, id)?;
        let owner = actor_by_id(scene, actor)?;
        ffi::object_set_translation(item, owner.add(MOVEMENT_OBJECT_POSITION));
        if !item.add(OBJECT_ENABLED).cast::<bool>().read() {
            ffi::object_set_enabled(item, true);
            if ffi::online_is_hosting(net) {
                ffi::online_send_4(net, id, true);
            }
        }
        let item = item_by_id(scene, id)?;
        let owner = actor_by_id(scene, actor)?;
        let (kind, mirror) = socket(scene, owner, item, index)?;
        ffi::object_set_parent(item, owner);
        ffi::movement_object_attach_item_to_slot(owner, id, kind, mirror);
        if actor_by_id(scene, actor) != Some(owner) || item_by_id(scene, id) != Some(item) {
            return None;
        }
        let message = format!("HandleEditorAttachment({id},{},{mirror});", kind as i32);
        with_text(message.as_bytes(), |script| {
            ffi::movement_object_execute(owner, script)
        });
        if actor_by_id(scene, actor) != Some(owner) || item_by_id(scene, id) != Some(item) {
            return None;
        }
        if ffi::online_is_hosting(net) {
            let mut scale = [1f32; 3];
            ffi::online_send_5(
                net,
                actor,
                id,
                kind,
                true,
                mirror,
                NULL,
                scale.as_mut_ptr().cast(),
                0,
                true,
            );
        }
        Some(())
    }
}

pub(in crate::online) unsafe fn restore(
    scene: Ptr,
    net: Ptr,
    loadouts: &mut [Loadout],
    floor: Option<&FloorPlan>,
) {
    let mut claims = Claims::prepare(loadouts, floor);
    // SAFETY: loadouts and claims own their data. The scene thread is
    // exclusive and each phase resolves objects anew after callbacks.
    unsafe {
        for gear in &mut *loadouts {
            let Some(actor) = actor_by_id(scene, gear.actor) else {
                continue;
            };
            gear.initial = starting_items(scene, actor);
            for id in gear.initial.into_iter().flatten() {
                let Some(item) = item_by_id(scene, id) else {
                    continue;
                };
                if ffi::item_get_item_type(ffi::asset_ref_get(ffi::item_object_item_ref(item)))
                    == WEAPON
                    && let Some(current) = actor_by_id(scene, gear.actor)
                {
                    detach(scene, net, current, item);
                }
            }
            if let Some(current) = actor_by_id(scene, gear.actor) {
                ffi::online_restored_weapon_loadout(net, current, gear.pending(net));
            }
        }
        for gear in &*loadouts {
            if actor_by_id(scene, gear.actor).is_none() {
                continue;
            }
            for (index, slot) in gear.slots.iter().enumerate() {
                let Some(row) = slot else { continue };
                let id = claims
                    .reuse(scene, net, gear, index as u32, row)
                    .or_else(|| create(scene, net, gear.actor, &row.file));
                if let Some(id) = id
                    && claims.used.insert(id)
                {
                    let _ = attach(scene, net, gear.actor, id, index as i32, row);
                }
            }
        }
        // Dispose in scene order, independently of allocator addresses.
        for id in loadouts.iter().flat_map(|gear| gear.initial).flatten() {
            if !claims.used.contains(&id)
                && let Some(item) = item_by_id(scene, id)
                && !anonymous_namespace_authored_weapon(item)
                && scriptparams::contains(ffi::object_get_script_params(item), b"No Save")
            {
                ffi::map_editor_delete_id(
                    scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(),
                    id,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_weapon_on_another_seat_reserves_its_map_id_across_the_whole_restore() {
        let mut row = Value::object();
        let mut slots = Value::array();
        slots.push(Value::default());
        let mut dagger = Value::object();
        *dagger.member(b"path") = Value::string(b"Data/Items/test.xml");
        *dagger.member(b"map_item") = Value::integer(43);
        slots.push(dagger);
        *row.member(b"inventory") = slots;
        *row.member(b"pending_sockets") = Value::integer(0);
        *row.member(b"pending_weapons") = Value::integer(8);
        *row.member(b"pose") = Value::string(b"skeleton is not part of the inventory");
        let loadout = Loadout::read(18, &row);
        drop(row);
        let loose = Value::from_serde(&serde_json::json!({"survival_floor": [
            {"path":"Data/Items/test.xml","map_item":22,"position":[1,1,2],"rotation":[0,0,0,1]}
        ]}));
        let floor = floor_plan(&loose);
        drop(loose);
        let claims = Claims::prepare(std::slice::from_ref(&loadout), Some(&floor));
        assert_eq!(claims.reserved, BTreeSet::from([22, 43]));
        assert!(claims.used.is_empty());
        assert_eq!(loadout.pending, Some(0));
        assert_eq!(
            loadout.slots.map(|slot| slot.is_some()),
            [false, true, false, false]
        );
    }
}
