//! Scene portion of a session card. Only IDs and owned values survive a
//! callback into the level. Script code can remove entities or grow a list.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::{
    calls::with_text,
    main::scenegraph,
    scripting::{angelscript::asmodule::variables::named, scriptparams::read_string},
    view::Components,
};
use std::{ffi::CStr, pin::pin};

const HEALTH: [&CStr; 3] = [c"temp_health", c"blood_health", c"permanent_health"];
const PRESSURE: &[u8] = b"Competitive Spawn Pressure";
const POPULATION: [(&[u8], &[u8]); 2] = [
    (b"humans", b"Competitive Spawn Humans"),
    (b"bots", b"Competitive Spawn Bots"),
];
const GOAL: &[u8] = b"string SessionCheckpointState()";

/// Read each actor's logical seat once. The snapshot has no player names,
/// engine strings or references into the session's resizable hash table.
pub(super) struct Seats(Option<Vec<(i32, u32)>>);

impl Seats {
    pub(super) unsafe fn read(net: Ptr) -> Self {
        // SAFETY: The active session owns its seat table. Collect copies both IDs during the
        // borrow and does not enter the VM.
        unsafe {
            if !ffi::online_is_active(net) {
                return Self(None);
            }
            let session = net
                .add(crate::online::online::ONLINE_ONLINE_SESSION)
                .cast::<Ptr>()
                .read();
            Self(Some(crate::online::roster::collect(
                session,
                |seat, row| {
                    (
                        seat.actor,
                        row.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read(),
                    )
                },
            )))
        }
    }

    pub(super) unsafe fn key(&self, net: Ptr, actor: Ptr) -> Option<String> {
        // SAFETY: The caller resolved a live actor. Reads are synchronous and all script
        // field bytes are consumed before any callback.
        unsafe {
            let id = ffi::object_get_id(actor);
            if let Some(rows) = &self.0 {
                if let Some((_, player)) = rows.iter().find(|(obj, _)| *obj == id) {
                    return Some(format!("seat{player}"));
                }
            } else if actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>().read() {
                let controller = actor
                    .add(MOVEMENT_OBJECT_CONTROLLER_ID)
                    .cast::<i32>()
                    .read();
                return Some(format!("solo{controller}"));
            }
            let params = ffi::object_get_script_params(actor);
            if let Some(Some(spawn)) = read_string(params, b"Session Actor", |name| {
                if !spawn_field(name, false) {
                    return None;
                }
                let valid =
                    read_string(params, b"Session Spawn", |script| spawn_field(script, true))?;
                let name = std::str::from_utf8(name).ok()?;
                valid.then(|| format!("spawn:{name}"))
            }) {
                return Some(spawn);
            }
            if actor.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>().read()
                || actor.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>().read()
            {
                return None;
            }
            let id = if self.0.is_some() {
                ffi::online_get_original_id(net, id)
            } else {
                id
            };
            Some(format!("actor{id}"))
        }
    }

    pub(super) unsafe fn row<'a>(
        &self,
        actors: &'a Value,
        net: Ptr,
        actor: Ptr,
    ) -> Option<&'a Value> {
        // SAFETY: Both handles are live for this lookup. The returned reference belongs to
        // the save document alone.
        unsafe {
            if let Some(key) = self.key(net, actor)
                && let Some(row) = actors.lookup(key.as_bytes())
            {
                return Some(row);
            }
            if ffi::online_is_hosting(net)
                && ffi::object_get_id(actor) == ffi::online_campaign_main_avatar_id(net)
            {
                return actors.lookup(b"solo0");
            }
            None
        }
    }
}

fn component(n: f64) -> bool {
    n.is_finite() && n.abs() <= 1_000_000.
}

fn vector(v: Components<3>) -> Option<Value> {
    let mut array = Value::array();
    for n in v.0 {
        if !component(f64::from(n)) {
            return None;
        }
        array.push(Value::real(f64::from(n)));
    }
    Some(array)
}

fn read_vector(v: &Value) -> Option<Components<3>> {
    let values = v.elements()?;
    if v.size() != 3 || values.len() != 3 {
        return None;
    }
    let mut xyz = [0.; 3];
    for (target, value) in xyz.iter_mut().zip(values) {
        *target = value.number().filter(|n| component(*n))? as f32;
    }
    Some(Components(xyz))
}

unsafe fn ids(list: Ptr) -> Vec<i32> {
    // SAFETY: The scene owns this vector of object pointers. Only IDs are read, with no
    // script calls or vector mutations.
    unsafe {
        view::elements::<8>(list)
            .iter()
            .filter_map(|entry| {
                let obj = entry.cast::<Ptr>().read();
                (!obj.is_null()).then(|| ffi::object_get_id(obj))
            })
            .collect()
    }
}

unsafe fn goals(graph: Ptr, mut visit: impl FnMut(i32, Ptr, Ptr)) {
    // SAFETY: Copy IDs before calling scripts. Re-resolve and type-check each hotspot
    // immediately before visiting it.
    unsafe {
        let list = ids(graph.add(SCENE_GRAPH_HOTSPOTS));
        with_text(GOAL, |method| {
            for id in list {
                if let Some(h) = scenegraph::hotspot_by_id(graph, id)
                    && ffi::hotspot_has_script(h)
                    && ffi::hotspot_has_function(h, method)
                {
                    visit(id, h, method);
                }
            }
        });
    }
}

unsafe fn actor_state(graph: Ptr, net: Ptr, actor: Ptr, key: &str) -> Option<Value> {
    // SAFETY: The scene thread supplies a live actor. Variable and rig reads use the current
    // context and copy values into the result.
    unsafe {
        let ctx = actor.add(MOVEMENT_OBJECT_AS_CONTEXT).cast::<Ptr>().read();
        let ko = named(ctx, c"knocked_out");
        if !ko.present() {
            return None;
        }
        let ko = ko.int();
        let pos = Components::<3>::load(actor.add(MOVEMENT_OBJECT_POSITION));
        let mut row = Value::object();
        *row.member(b"pos") = vector(pos)?;
        *row.member(b"facing") = vector(ffi::movement_object_get_facing(actor))?;
        *row.member(b"enabled") = Value::boolean(actor.add(OBJECT_ENABLED).cast::<bool>().read());
        let params = ffi::object_get_script_params(actor);
        if key.starts_with("spawn:") {
            *row.member(b"spawn") = read_string(params, b"Session Spawn", Value::string)?;
        }
        if ffi::online_is_competitive(net) {
            with_text(PRESSURE, |pressure| {
                if ffi::script_params_has_param(params, pressure) {
                    let scale = row.member(b"spawn_scaling");
                    *scale.member(b"pressure") =
                        Value::real(f64::from(ffi::script_params_as_get_float(params, pressure)));
                    for (field, label) in POPULATION {
                        *scale.member(field) = Value::integer(with_text(label, |name| {
                            ffi::script_params_as_get_int(params, name)
                        }));
                    }
                }
            });
        }
        // A remote defeat can reach the director before its avatar updates.
        let defeated = ko == 0 && ffi::match_score_confirmed_defeat(ffi::object_get_id(actor));
        *row.member(b"ko") = Value::integer(if defeated { 2 } else { ko });
        let rig = ffi::movement_object_rigged_object(actor);
        if ko > 0 {
            crate::objects::riggedobject::checkpoint::capture(rig, pos.0, &mut row);
        }
        if !key.starts_with("actor")
            && !rig.is_null()
            && with_text(b"weapon_slots", |name| {
                ffi::movement_object_as_has_var(actor, name)
            })
        {
            let mut slots = [NULL; 4];
            ffi::init_weapon_inventory(slots.as_mut_ptr().cast(), graph, actor);
            *row.member(b"inventory") = ffi::weapon_inventory_save(&slots);
            let owed = ffi::online_pending_weapon_loadout(net, actor);
            if owed != 0 {
                *row.member(b"pending_sockets") = Value::integer(owed);
            }
        }
        for name in HEALTH {
            let var = named(ctx, name);
            if var.present() {
                *row.member(name.to_bytes()) = Value::real(f64::from(var.float()));
            }
        }
        Some(row)
    }
}

pub(super) unsafe fn capture(graph: Ptr, net: Ptr) -> Value {
    // SAFETY: The level stays loaded for this frame. Goal scripts finish before enumerating
    // actors and all engine-owned values are copied.
    unsafe {
        let mut world = Value::object();
        goals(graph, |id, h, method| {
            let storage = pin!(Storage::<32>::new(Some(text::destroy)));
            let answer = storage.create(|out| {
                ffi::hotspot_query_string_function(out, h, method);
            });
            *world.member(b"goals").member(id.to_string().as_bytes()) =
                Value::string(text::bytes(answer));
        });
        let seats = Seats::read(net);
        for id in ids(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS)) {
            if let Some(actor) = scenegraph::actor_by_id(graph, id)
                && let Some(key) = seats.key(net, actor)
                && let Some(row) = actor_state(graph, net, actor, &key)
            {
                *world.member(b"actors").member(key.as_bytes()) = row;
            }
        }
        if ffi::online_is_survival_mode(net) {
            *world.member(b"survival_floor") = ffi::weapon_inventory_save_survival_floor(graph);
        }
        let level = graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
        *world.member(b"cinematic") = Value::boolean(ffi::level_dialogue_camera_control(level));
        *world.member(b"round") = Value::integer(ARENA_ROUND.get());
        *world.member(b"points") = (*cards::arena_points().cast::<Value>()).clone();
        for (key, value) in [
            (b"arena".as_slice(), cards::arena_state()),
            (b"campaign_transition", cards::campaign_transition()),
        ] {
            let value = &*value.cast::<Value>();
            if !value.null() {
                *world.member(key) = value.clone();
            }
        }
        world
    }
}

#[repr(C)]
struct Vitals {
    ko: i32,
    health: [f32; 3],
}
const _: () = {
    assert!(size_of::<Vitals>() == 16);
    assert!(std::mem::offset_of!(Vitals, health) == 4);
};

struct ActorState {
    position: Components<3>,
    facing: Components<3>,
    enabled: bool,
    ko: i32,
    health: [Option<f32>; 3],
}

impl ActorState {
    fn read(row: &Value) -> Option<Self> {
        Some(Self {
            position: read_vector(row.field(b"pos"))?,
            facing: read_vector(row.field(b"facing"))?,
            enabled: row.field(b"enabled").boolean_value()?,
            ko: row.field(b"ko").int()?,
            health: HEALTH.map(|name| {
                row.field(name.to_bytes())
                    .number()
                    .map(|n| n as f32)
                    .filter(|n| n.is_finite())
            }),
        })
    }

    fn vitals(&self) -> Vitals {
        Vitals {
            ko: self.ko,
            health: self.health.map(|v| v.unwrap_or(1.)),
        }
    }
}

pub(super) unsafe fn restore_pose(actor: Ptr, row: &Value) {
    if row.field_int(b"ko") == 0 || row.field(b"pose").null() {
        return;
    }
    let Some(origin) = read_vector(row.field(b"pos")) else {
        return;
    };
    // SAFETY: The caller resolved the actor in the current scene. The pose loader validates
    // the rig and bone counts before writing.
    unsafe {
        if crate::objects::riggedobject::checkpoint::restore(
            ffi::movement_object_rigged_object(actor),
            origin.0,
            row,
        ) {
            origin.store(actor.add(MOVEMENT_OBJECT_POSITION));
        }
    }
}

unsafe fn execute(actor: Ptr, method: &[u8], call: &[u8]) {
    // SAFETY: The actor is live on entry. The call may delete it, so do not use it after
    // execution.
    unsafe {
        if with_text(method, |s| ffi::movement_object_has_function(actor, s)) {
            with_text(call, |s| ffi::movement_object_execute(actor, s));
        }
    }
}

unsafe fn apply(graph: Ptr, net: Ptr, actor: Ptr, row: &Value) -> Option<()> {
    let mut state = ActorState::read(row)?;
    // SAFETY: The actor was resolved for this scene. The live check reacquires it by ID and
    // identity across calls that may invalidate it.
    unsafe {
        let id = ffi::object_get_id(actor);
        // Do not dereference a pre-callback pointer if a script removed or
        // replaced its actor while the rest of the card was being applied.
        let live = || scenegraph::actor_by_id(graph, id).filter(|p| *p == actor);
        let context = |obj: Ptr| obj.add(MOVEMENT_OBJECT_AS_CONTEXT).cast::<Ptr>().read();
        if !named(context(actor), c"knocked_out").present() {
            return None;
        }
        if ffi::online_is_competitive(net)
            && let Some(scale) = row.lookup(b"spawn_scaling")
        {
            let params = ffi::object_get_script_params(actor);
            with_text(PRESSURE, |name| {
                let pressure = scale.field(b"pressure").number().unwrap_or_default() as f32;
                ffi::script_params_as_set_float(params, name, pressure);
            });
            for (field, label) in POPULATION {
                with_text(label, |name| {
                    ffi::script_params_as_set_int(params, name, scale.field_int(field))
                });
            }
        }
        let hosting = ffi::online_is_hosting(net);
        if hosting && state.enabled && ffi::online_is_player_character(net, id) {
            let mut vitals = state.vitals();
            ffi::online_place_avatar(
                net,
                id,
                (&raw mut state.position).cast(),
                (&raw mut state.facing).cast(),
                -1,
                (&raw mut vitals).cast(),
            );
        }
        let current = live()?;
        state.position.store(current.add(MOVEMENT_OBJECT_POSITION));
        Components::<3>::splat(0.).store(current.add(MOVEMENT_OBJECT_VELOCITY));
        if state.facing.length_squared() > 0.001 {
            ffi::movement_object_set_rotation_from_facing(current, state.facing);
        }
        execute(current, b"void FixDiscontinuity()", b"FixDiscontinuity();");
        ffi::object_set_enabled(live()?, state.enabled);
        if hosting {
            ffi::online_send(net, id, live()?.add(OBJECT_ENABLED).cast::<bool>().read());
        }
        if matches!(state.ko, 1 | 2) {
            execute(live()?, b"void Ragdoll(int)", b"Ragdoll(_RGDL_LIMP);");
        }
        let current = live()?;
        let ctx = context(current);
        named(ctx, c"knocked_out").set_int(state.ko);
        restore_pose(current, row);
        for (name, value) in HEALTH.into_iter().zip(state.health) {
            if let Some(value) = value {
                named(ctx, name).set_float(value);
            }
        }
        Some(())
    }
}

fn spawn_messages(actors: &Value) -> Vec<Vec<u8>> {
    actors
        .entries()
        .filter_map(|(key, row)| {
            let id = key.strip_prefix(b"spawn:")?;
            let data = row.field(b"spawn").bytes()?;
            (spawn_field(id, false) && spawn_field(data, true))
                .then(|| [b"session_spawn ".as_slice(), id, b" ", data].concat())
        })
        .collect()
}

fn restore_message(state: &Value) -> Option<Vec<u8>> {
    let data = state.bytes()?;
    data.iter()
        .all(|b| b.is_ascii_digit() || matches!(b, b' ' | b'-'))
        .then(|| [b"session_restore ".as_slice(), data].concat())
}

/// The pending card is owned by the load stage. Scene callbacks finish
/// spawning objects before the inventory and pose passes take their snapshots.
pub(super) unsafe fn restore(graph: Ptr, net: Ptr, world: &Value) {
    // SAFETY: The host retains the level through restoration. Spawn callbacks run before
    // taking actor IDs and each actor is resolved immediately before use.
    unsafe {
        let level = graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
        let actors = world.field(b"actors");
        if ffi::online_is_hosting(net) && !level.is_null() {
            for message in spawn_messages(actors) {
                with_text(&message, |msg| ffi::level_message(level, msg));
            }
        }
        goals(graph, |id, h, _| {
            let saved = world.field(b"goals").field(id.to_string().as_bytes());
            if let Some(message) = restore_message(saved) {
                with_text(&message, |msg| ffi::object_receive_script_message(h, msg));
            }
        });
        let seats = Seats::read(net);
        for id in ids(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS)) {
            if let Some(actor) = scenegraph::actor_by_id(graph, id)
                && let Some(row) = seats.row(actors, net, actor)
            {
                let _ = apply(graph, net, actor, row);
            }
        }
    }
}

/// Wait until all party members have a rig and any queued revives have
/// finished. A queued load never exposes a partially restored inventory.
pub(super) unsafe fn inventories(
    graph: Ptr,
    net: Ptr,
    world: &Value,
) -> Option<Vec<crate::online::weapon_inventory::equipment::Loadout>> {
    use crate::online::weapon_inventory::equipment::Loadout;
    // SAFETY: The scene thread owns the pending revive list and all identified actors. Only
    // owned loadouts leave the function.
    unsafe {
        if !world.field_bool(b"cinematic")
            && !view::elements::<64>(net.add(ONLINE_PENDING_REVIVES)).is_empty()
        {
            return None;
        }
        let seats = Seats::read(net);
        let actors = world.field(b"actors");
        let mut ready = Vec::new();
        for id in ids(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS)) {
            let Some(actor) = scenegraph::actor_by_id(graph, id) else {
                continue;
            };
            let Some(row) = seats.row(actors, net, actor) else {
                continue;
            };
            if row.field(b"inventory").elements().is_none() {
                continue;
            }
            if ffi::movement_object_rigged_object(actor).is_null()
                || actor
                    .add(MOVEMENT_OBJECT_AS_CONTEXT)
                    .cast::<Ptr>()
                    .read()
                    .is_null()
            {
                return None;
            }
            ready.push((id, row));
        }
        // Arena clears the starting weapons before arming an active round.
        let arena = world.field(b"arena");
        if !ready.is_empty()
            && arena.is_object()
            && arena.field_int(b"phase") <= 2
            && !ffi::ARENA_ARMED.get()
            && !ffi::friendly_progression_shop_open()
        {
            return None;
        }
        // Lobby placement can reset a player skeleton after the first restore.
        Some(
            ready
                .into_iter()
                .map(|(id, row)| {
                    if ffi::online_is_player_character(net, id)
                        && let Some(actor) = scenegraph::actor_by_id(graph, id)
                    {
                        restore_pose(actor, row);
                    }
                    Loadout::read(id, row)
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_actor_keeps_death_and_independent_health_values() {
        let mut actor = Value::object();
        *actor.member(b"pos") = vector(Components([-120., 15., 86.5])).unwrap();
        *actor.member(b"facing") = vector(Components([1., 0., 0.])).unwrap();
        *actor.member(b"enabled") = Value::boolean(true);
        *actor.member(b"ko") = Value::integer(2);
        *actor.member(b"blood_health") = Value::real(-0.5);
        *actor.member(b"permanent_health") = Value::real(0.3);
        let state = ActorState::read(&actor).unwrap();
        assert_eq!(state.ko, 2);
        assert_eq!(state.position.0, [-120., 15., 86.5]);
        assert_eq!(state.health, [None, Some(-0.5), Some(0.3)]);
        assert_eq!(state.vitals().health, [1., -0.5, 0.3]);
        assert_eq!(state.vitals().ko, 2);
        *actor.member(b"enabled") = Value::integer(1);
        assert!(ActorState::read(&actor).is_none());
    }

    #[test]
    fn reject_invalid_or_missing_coordinates_before_touching_the_actor() {
        for x in [f32::NAN, f32::INFINITY, -1000001.] {
            assert!(vector(Components([x, 0., 0.])).is_none());
        }
        let mut pos = Value::array();
        pos.push(Value::real(f64::INFINITY));
        pos.push(Value::integer(3));
        assert!(read_vector(&pos).is_none());
        pos.push(Value::integer(0));
        assert!(read_vector(&pos).is_none());
        let mut pos = vector(Components([1., -1e6, 0.])).unwrap();
        assert!(read_vector(&pos).is_some());
        pos.push(Value::integer(3));
        assert!(read_vector(&pos).is_none());
    }

    #[test]
    fn callbacks_only_receive_their_validated_fields() {
        let mut actors = Value::object();
        for key in [b"spawn:survival.1".as_slice(), b"actor3", b"spawn:bad id"] {
            *actors.member(key).member(b"spawn") = Value::string(b"rat -2 +3");
        }
        *actors.member(b"spawn:bad").member(b"spawn") = Value::string(b"rat\nnext");
        assert_eq!(
            spawn_messages(&actors),
            [b"session_spawn survival.1 rat -2 +3"]
        );
        assert_eq!(
            restore_message(&Value::string(b"2 -5")),
            Some(b"session_restore 2 -5".to_vec())
        );
        assert_eq!(restore_message(&Value::string(b"2 next")), None);
        assert_eq!(restore_message(&Value::string(b"1\0")), None);
    }
}
