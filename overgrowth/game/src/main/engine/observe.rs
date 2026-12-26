//! All reads happen on the scene thread at a tick boundary. No pointers,
//! object padding, SIMD lanes or interpolated render state go into a sample.
//! The order of these fields is part of the recorded checksum format.
use super::*;
use crate::{ActorMotion, ActorSample, BodySample, Measurements};
use std::ffi::CStr;
#[path = "observe/intent.rs"]
mod intent;
#[path = "observe/scalars.rs"]
mod scalars;
#[path = "observe/symbols.rs"]
mod symbols;
pub(crate) use symbols::forget_observers;
use symbols::{Symbol, Symbols};

const DECISIONS: [&CStr; 32] = [
    c"block_health",
    c"ko_shield",
    c"breath",
    c"breath_bars",
    c"time",
    c"updated",
    c"tethered",
    c"tether_id",
    c"primary_weapon_slot",
    c"secondary_weapon_slot",
    c"throw_weapon_time",
    c"trying_to_get_weapon",
    c"vision_check_time",
    c"waypoint_target_id",
    c"investigate_target_id",
    c"enemy_seen",
    c"startle_time",
    c"suspicious_amount",
    c"awake_time",
    c"hostile",
    c"ai_attacking",
    c"going_to_block",
    c"going_to_dodge",
    c"combat_allowed",
    c"chase_allowed",
    c"dont_attack_before",
    c"will_throw_counter",
    c"ground_punish_decision",
    c"target_attack_range",
    c"get_weapon_time",
    c"has_jump_target",
    c"dialogue_control",
];

unsafe fn objects(graph: Ptr, offset: usize) -> impl ExactSizeIterator<Item = Ptr> {
    // The caller does not mutate the scene or invoke script code while the
    // iterator is live. Empty vectors may carry a null start address.
    unsafe {
        let list = view::elements::<8>(graph.add(offset));
        (0..list.len() as usize).map(move |i| *list.get(i as u64).cast::<Ptr>())
    }
}
unsafe fn motion(object: Ptr) -> ActorMotion {
    unsafe {
        ActorMotion {
            id: ffi::object_get_id(object),
            generation: object.addr(),
            posture: None,
            position: object
                .add(MOVEMENT_OBJECT_POSITION)
                .cast::<[f32; 3]>()
                .read_unaligned(),
            velocity: object
                .add(MOVEMENT_OBJECT_VELOCITY)
                .cast::<[f32; 3]>()
                .read_unaligned(),
        }
    }
}
pub(super) unsafe fn read_actors(
    graph: Ptr,
    out: &mut Vec<ActorMotion>,
    posture: bool,
    mut reports: Option<&mut crate::Reports>,
) {
    if graph.is_null() {
        return;
    }
    unsafe {
        let list = objects(graph, SCENE_GRAPH_MOVEMENT_OBJECTS);
        out.reserve(list.len());
        for actor in list.filter(|p| !p.is_null()) {
            let mut row = motion(actor);
            let ctx = ffi::unique_ptr_get_2(actor.add(MOVEMENT_OBJECT_AS_CONTEXT));
            if posture && !ctx.is_null() {
                let module = ffi::as_module_get_internal_script_module(ctx.add(AS_CONTEXT_MODULE));
                let vars = Symbols::get(ctx, module);
                if let Some(out) = reports.as_deref_mut() {
                    squad(ctx, module, &vars, &row, out);
                }
                let int = |name, fallback| scalars::integer(ctx, module, name, fallback);
                row.posture = Some(crate::main::perception::Posture {
                    facing: triple(actor, ffi::movement_object_get_facing).map(f32::from_bits),
                    state: int(vars.state, 0),
                    knocked_out: int(vars.knocked_out, 0),
                    grounded: scalars::boolean(module, vars.on_ground),
                    target: int(vars.target_id, -1),
                    chase: int(vars.chase_target_id, -1),
                    goal: int(vars.goal, -1),
                });
            }
            out.push(row)
        }
    }
}

// Only look at the stock direct-sighting channel when all fields match
// the declared script types. Do not treat a mod's handle as an array.
unsafe fn squad(
    ctx: Ptr,
    module: Ptr,
    vars: &Symbols,
    motion: &ActorMotion,
    out: &mut crate::Reports,
) -> Option<()> {
    use crate::script_state::{lich_ck_count, lich_ck_slot};
    unsafe {
        if !scalars::boolean(module, vars.lobby_pvp_ai) {
            return None;
        }
        let scalar = |s: Symbol, ty: u32| {
            let (actual, ptr) = field(module, s)?;
            (actual == ty).then(|| ptr.cast::<i32>().read_unaligned())
        };
        let int = |s| scalar(s, AS_TYPEID_INT32);
        let float = |s| scalar(s, AS_TYPEID_FLOAT).map(|v| f32::from_bits(v as u32));
        let row = crate::main::reports::Report {
            id: motion.id,
            generation: motion.generation,
            focus: int(vars.pvp_focus)?,
            assignment: int(vars.pvp_assignment)?,
            escort: int(vars.lobby_escort_player_id)?,
            age: float(vars.time)? - float(vars.pvp_sight_time)?,
            ..Default::default()
        };
        let count = int(vars.pvp_seen_count)?.max(0) as u32;
        if count == 0 || !(0.0..0.75).contains(&row.age) {
            out.add(row, std::iter::empty());
            return Some(());
        }
        let (ty, ptr) = field(module, vars.pvp_seen_ids)?;
        if Some(ty) != vars.int_array(ctx) {
            return None;
        }
        let array = ptr.cast();
        let count = count.min(lich_ck_count(array));
        out.add(
            row,
            (0..count).filter_map(|i| {
                let ptr = lich_ck_slot(array, i);
                (!ptr.is_null()).then(|| ptr.cast::<i32>().read_unaligned())
            }),
        );
        Some(())
    }
}

// Each translated getter constructs a vec3 in caller-owned storage.
unsafe fn triple(
    object: Ptr,
    get: unsafe extern "C" fn(Ptr) -> crate::view::Components<3>,
) -> [u32; 3] {
    unsafe { get(object).0.map(f32::to_bits) }
}

#[inline]
unsafe fn field(module: Ptr, name: Symbol) -> Option<(u32, Ptr)> {
    unsafe { name.resolve(module) }
}
// Mods can change global types. Read a primitive only, never follow a
// script handle or read four bytes from a single-byte boolean.
unsafe fn decision(module: Ptr, name: Symbol) -> u32 {
    unsafe {
        match field(module, name) {
            Some((AS_TYPEID_BOOL, v)) => u32::from(*v),
            Some((AS_TYPEID_FLOAT | AS_TYPEID_INT32 | AS_TYPEID_UINT32, v)) => {
                v.cast::<u32>().read_unaligned()
            }
            _ => 0,
        }
    }
}

unsafe fn character(ch: Ptr, rows: &mut Measurements) {
    unsafe {
        let m = motion(ch);
        let action = rows.actions.start(m.id).map(|(motion, intent)| {
            crate::objects::riggedobject::witness::motion(
                motion,
                ffi::movement_object_rigged_object(ch),
            );
            intent
        });
        let mut sample = ActorSample {
            codes: [
                m.id,
                0,
                *ch.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() as i32,
                *ch.add(MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER).cast::<i32>(),
                *ch.add(MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD).cast::<i32>(),
                0,
                0,
                0,
                -1,
            ],
            ..Default::default()
        };
        sample.bits[..3].copy_from_slice(&m.position.map(f32::to_bits));
        sample.bits[3..6].copy_from_slice(&m.velocity.map(f32::to_bits));
        sample.bits[6..9].copy_from_slice(&triple(ch, ffi::movement_object_get_facing));
        let ctx = ffi::unique_ptr_get_2(ch.add(MOVEMENT_OBJECT_AS_CONTEXT));
        if !ctx.is_null() {
            let module = ffi::as_module_get_internal_script_module(ctx.add(AS_CONTEXT_MODULE));
            let vars = Symbols::get(ctx, module);
            if !module.is_null() {
                if let Some(intent) = action {
                    intent::collect(intent, ctx, module, &vars);
                }
                for (dst, name) in sample
                    .decisions
                    .iter_mut()
                    .zip(vars.decisions.iter().copied())
                {
                    *dst = decision(module, name)
                }
                if m.id == rows.inspect {
                    inspect(ctx, rows)
                }
            }
            let int = |name, fallback| scalars::integer(ctx, module, name, fallback);
            sample.codes[5] = int(vars.state, 0);
            sample.codes[6] = int(vars.knocked_out, 0);
            sample.codes[7] = i32::from(scalars::boolean(module, vars.on_ground));
            sample.codes[8] = int(vars.target_id, -1);
            for (dst, name) in sample.bits[9..].iter_mut().zip([
                vars.temp_health,
                vars.permanent_health,
                vars.blood_health,
            ]) {
                *dst = scalars::float_bits(module, name)
            }
        }
        rows.observed.push(sample);
    }
}
unsafe fn item(object: Ptr) -> ActorSample {
    unsafe {
        let mut sample = ActorSample {
            codes: [
                ffi::object_get_id(object),
                1,
                0,
                ffi::item_object_held_by_whom(object),
                ffi::item_object_stuck_in_whom(object),
                ffi::item_object_is_in_flight(object) as i32,
                ffi::item_object_is_thrown_straight(object) as i32,
                0,
                0,
            ],
            ..Default::default()
        };
        sample.bits[..3].copy_from_slice(&triple(object, ffi::item_object_get_physics_position));
        sample
    }
}

// Optional diagnostic values never contribute to the multiplayer digest.
unsafe fn inspect(ctx: Ptr, rows: &mut Measurements) {
    unsafe {
        use crate::script_state::{lich_ck_global, lich_ck_globals, lich_ck_id, lich_ck_type};
        let context = ctx.cast();
        let vec_id = lich_ck_id(context, c"vec3".as_ptr());
        let vectors = vec_id > 0 && lich_ck_type(context, vec_id).size == 12;
        for i in 0..lich_ck_globals(context) {
            let value = lich_ck_global(context, i);
            if value.cell.is_null() || value.name.is_null() {
                continue;
            }
            let ty = value.kind;
            if vectors && ty == vec_id {
                let key = CStr::from_ptr(value.name).to_string_lossy();
                let xyz = value.cell.cast::<[u32; 3]>().read_unaligned();
                for (axis, word) in ['x', 'y', 'z'].into_iter().zip(xyz) {
                    rows.fields.insert(
                        format!("{key}.{axis}"),
                        (AS_TYPEID_FLOAT as i32, u64::from(word)),
                    );
                }
            } else if (AS_TYPEID_BOOL..=AS_TYPEID_DOUBLE).contains(&(ty as u32)) {
                let n = lich_ck_type(context, ty).size as usize;
                if !(1..=8).contains(&n) {
                    continue;
                }
                let mut bytes = [0u8; 8];
                std::ptr::copy_nonoverlapping(value.cell.cast::<u8>(), bytes.as_mut_ptr(), n);
                let key = CStr::from_ptr(value.name).to_string_lossy().into_owned();
                rows.fields.insert(key, (ty, u64::from_le_bytes(bytes)));
            }
        }
        let camera = ffi::active_cameras_get();
        if !camera.is_null() {
            let eye = triple(camera, ffi::camera_get_pos);
            let look = ffi::camera_get_facing(camera)
                .cast::<[u32; 3]>()
                .read_unaligned();
            for (key, coords) in [("eye", eye), ("view", look)] {
                for (j, bits) in coords.into_iter().enumerate() {
                    rows.fields.insert(
                        format!("{key}{j}"),
                        (AS_TYPEID_FLOAT as i32, u64::from(bits)),
                    );
                }
            }
        }
    }
}

// Bullet vectors have an unused fourth lane. Only the first three scalar
// bits per row belong in the wire-independent, little-endian checksum.
unsafe fn xyz(vector: Ptr) -> [u32; 3] {
    unsafe {
        ffi::bt_vector3_as_const_float(vector)
            .cast::<[u32; 3]>()
            .read_unaligned()
    }
}
unsafe fn body(out: &mut Vec<BodySample>, domain: i32, index: i32, object: Ptr) {
    if object.is_null() {
        return;
    }
    unsafe {
        let body = *object.add(BULLET_OBJECT_BODY).cast::<Ptr>();
        if body.is_null() {
            return;
        }
        let mut words = [0u32; 21];
        words[0] = domain as u32;
        words[1] = index as u32;
        words[2] = ffi::bt_collision_object_get_activation_state(body) as u32;
        let pose = ffi::bt_collision_object_get_world_transform(body);
        words[3..6].copy_from_slice(&xyz(ffi::bt_transform_get_origin(pose)));
        let basis = ffi::bt_transform_get_basis(pose);
        for (i, row) in words[6..15].as_chunks_mut::<3>().0.iter_mut().enumerate() {
            row.copy_from_slice(&xyz(ffi::bt_matrix3x3_at(basis, i as i32)));
        }
        words[15..18].copy_from_slice(&xyz(ffi::bt_rigid_body_get_linear_velocity(body)));
        words[18..].copy_from_slice(&xyz(ffi::bt_rigid_body_get_angular_velocity(body)));
        out.push(words);
    }
}
unsafe fn world(out: &mut Vec<BodySample>, domain: i32, physics: Ptr) {
    if physics.is_null() {
        return;
    }
    unsafe {
        // The world owns this list and keeps it in insertion order. Index
        // every entry, even where a disabled object has no active body.
        let objects = physics.add(BULLET_WORLD_DYNAMIC_OBJECTS);
        let begin = std::pin::pin!(Storage::<8>::new(None));
        let end = std::pin::pin!(Storage::<8>::new(None));
        let it = begin.create(|dst| ffi::list_begin_3(dst, objects));
        let stop = end.create(|dst| ffi::list_end_3(dst, objects));
        let mut index = 0;
        while ffi::std_different_4(it, stop) {
            let object = *ffi::list_iterator_star_3(it).cast::<Ptr>();
            body(out, domain, index, object);
            index += 1;
            ffi::list_iterator_next_3(it);
        }
    }
}
// Spectator interpolation still needs consecutive centers on input-only
// ticks. Read just movement objects, with no script, item or rig inspection.
pub(super) unsafe fn track(graph: Ptr, frame: u64) {
    if graph.is_null() {
        crate::spectator::observe(frame, std::iter::empty());
        return;
    }
    unsafe {
        let actors = objects(graph, SCENE_GRAPH_MOVEMENT_OBJECTS)
            .filter(|p| !p.is_null())
            .map(|actor| {
                let m = motion(actor);
                (m.id, m.position)
            });
        crate::spectator::observe(frame, actors);
    }
}

pub(super) unsafe fn sample(graph: Ptr, out: &mut Measurements) {
    if graph.is_null() {
        out.placements.clear();
        return;
    }
    unsafe {
        out.placement_rows.observe(graph, &mut out.placements);
        let actors = objects(graph, SCENE_GRAPH_MOVEMENT_OBJECTS);
        let items = objects(graph, SCENE_GRAPH_ITEM_OBJECTS);
        out.observed.reserve(actors.len() + items.len());
        out.bodies.reserve(actors.len() * 36 + items.len());
        for actor in actors.filter(|p| !p.is_null()) {
            character(actor, out);
        }
        for object in items.filter(|p| !p.is_null()) {
            let row = item(object);
            if out.equipment {
                // An object ID remains stable when its body is removed from
                // and reinserted into the world during a drop or transfer.
                use crate::objects::itemobject::ITEM_OBJECT_BULLET_OBJECT;
                let target = object.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>().read();
                body(&mut out.bodies, -1, row.codes[0], target);
            }
            out.observed.push(row);
        }
        world(
            &mut out.bodies,
            0,
            *graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
        );
        world(
            &mut out.bodies,
            1,
            *graph.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>(),
        );
        for ch in objects(graph, SCENE_GRAPH_MOVEMENT_OBJECTS).filter(|p| !p.is_null()) {
            let rig = ffi::movement_object_rigged_object(ch);
            if rig.is_null() {
                continue;
            }
            let domain = ffi::object_get_id(ch).wrapping_add(2);
            let skeleton = ffi::rigged_object_skeleton(rig);
            let bones = view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES));
            for i in 0..bones.len() {
                let target = *bones.get(i).add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>();
                body(&mut out.bodies, domain, i as i32, target);
            }
        }
    }
}

/// A custom movement script may lack the stock teleport field or use its
/// name for another purpose. Only a boolean can schedule a controller reset.
pub(super) unsafe fn reset_queued(context: Ptr) -> bool {
    unsafe {
        let module = ffi::as_module_get_internal_script_module(context.add(AS_CONTEXT_MODULE));
        scalars::boolean(module, Symbol::find(module, c"queue_fix_discontinuity"))
    }
}
