// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Overdone character tick. The scene calls both halves on the main thread.
//! Only rig evaluation can run between them on a worker. Refetch script
//! globals and the rig after callbacks, which may replace either one.
use super::*;
use crate::graphics::frame_timers::zone;
use crate::movement::{self, Vec3};
use crate::view::Components;

#[path = "voice.rs"]
pub(super) mod voice;

struct ScriptOwner {
    previous: Ptr,
    depth: *mut i32,
}
impl ScriptOwner {
    unsafe fn enter(actor: Ptr, online: Ptr) -> Self {
        unsafe {
            let local = ffi::online_is_active(online) && !proxy(actor);
            let previous =
                ffi::global_owned_actor()
                    .cast::<Ptr>()
                    .replace(if local { actor } else { NULL });
            let depth = if local {
                let count = online.add(ONLINE_OWNED_SCRIPT_DEPTH).cast::<i32>();
                *count = count.read().wrapping_add(1);
                count
            } else {
                std::ptr::null_mut()
            };
            Self { previous, depth }
        }
    }
}
impl Drop for ScriptOwner {
    fn drop(&mut self) {
        unsafe {
            ffi::global_owned_actor().cast::<Ptr>().write(self.previous);
            if !self.depth.is_null() {
                *self.depth = self.depth.read().wrapping_sub(1);
            }
        }
    }
}

unsafe fn proxy(actor: Ptr) -> bool {
    unsafe {
        actor
            .add(MOVEMENT_OBJECT_NETWORK_PROXY)
            .cast::<bool>()
            .read()
    }
}
unsafe fn controlled(actor: Ptr) -> bool {
    unsafe { actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>().read() }
}
unsafe fn rig(actor: Ptr) -> Ptr {
    unsafe { ffi::unique_ptr_get_3(actor.add(MOVEMENT_OBJECT_RIGGED_OBJECT)) }
}
unsafe fn context(actor: Ptr) -> Ptr {
    unsafe { ffi::unique_ptr_get(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)) }
}
unsafe fn handle(actor: Ptr, slot: usize) -> i32 {
    unsafe {
        actor
            .add(MOVEMENT_OBJECT_AS_FUNCS + slot)
            .cast::<i32>()
            .read()
    }
}

unsafe fn messages(actor: Ptr) {
    unsafe {
        let queue = actor.add(MOVEMENT_OBJECT_MESSAGE_QUEUE);
        while !ffi::queue_empty(queue) {
            // Scripts receive a private, mutable copy of the front message.
            let msg = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            movement_object_receive_message(
                actor,
                msg.create(|s| ffi::init_basic_string_3(s, ffi::queue_front(queue))),
            );
            ffi::queue_pop(queue);
        }
    }
}

unsafe fn call_update(actor: Ptr, function: i32) {
    unsafe {
        let args = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let input = args.create(|p| ffi::init_as_arglist(p));
        ffi::as_arglist_add(input, actor.add(MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD));
        ffi::as_context_call_script_function_3(context(actor), function, input);
    }
}

unsafe fn script(actor: Ptr, online: Ptr, dt: f32) {
    unsafe {
        let player = controlled(actor);
        let local_controller = player && !actor.add(MOVEMENT_OBJECT_REMOTE).cast::<bool>().read();
        let remote = proxy(actor);
        let counter = actor
            .add(MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER)
            .cast::<i32>();
        let period = actor
            .add(MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD)
            .cast::<i32>();
        let tick = movement::control_tick(
            local_controller,
            remote,
            local_controller && ffi::engine_get_split_screen(ffi::engine_instance()),
            actor
                .add(MOVEMENT_OBJECT_CONTROLLER_ID)
                .cast::<i32>()
                .read(),
            counter.read(),
            period.read(),
            dt,
        );
        if tick.advance_camera {
            // A remote controller has no ActiveCamera on this machine.
            ffi::active_cameras_set(actor.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>().read());
            ffi::camera_increment_progress(ffi::active_cameras_get());
        }
        counter.write(tick.counter);
        if !(tick.run_script || tick.advance_clock) {
            return;
        }

        // These globals are optional. ASHasVar, ASGet and ASSet ultimately
        // perform the same module lookup. No address escapes this block.
        let field = |name| ffi::as_context_get_var_ptr(context(actor), c_text(name));
        let p = field(c"online_remote").cast::<bool>();
        if !p.is_null() && p.read() != remote {
            p.write(remote);
        }
        if player {
            let solo = field(c"online_solo_cinematics").cast::<i32>();
            if !solo.is_null() {
                solo.write(i32::from(ffi::online_allows_solo_cinematics(online)));
            }
        }
        if tick.advance_clock {
            let time = field(c"time").cast::<f32>();
            if !time.is_null() {
                time.write(time.read() + tick.clock_step);
            }
        } else {
            let _zone = zone(c"Angelscript Update()");
            call_update(actor, handle(actor, UPDATE));
            actor
                .add(MOVEMENT_OBJECT_ANGLE_SCRIPT_READY)
                .cast::<bool>()
                .write(true);
        }
        // Update may set a new period, zero the countdown or change module.
        counter.write(counter.read().wrapping_add(period.read()));
    }
}

unsafe fn multiplayer(actor: Ptr, online: Ptr) {
    unsafe {
        if proxy(actor) {
            use crate::snapshot::{Bone, MAX_BONES, buffer::Buffer};
            let buffer = actor.add(MOVEMENT_OBJECT_NET_BUFFER).cast::<Buffer>();
            let mut scratch = [Bone::default(); MAX_BONES];
            if let Some(pose) = (*buffer).sample(ffi::online_clock_ms(), &mut scratch) {
                pose::apply_view(actor, &pose);
                vitals::apply(actor, pose.root.vitals);
            }
        }
        if ffi::online_is_client(online) {
            let events = actor.add(MOVEMENT_OBJECT_ANGELSCRIPT_UPDATE);
            for item in view::elements::<32>(events).iter() {
                let code = item.add(PAIR_FIRST).cast::<u32>().read();
                ffi::as_context_call_mp_call_back(context(actor), code, item.add(PAIR_SECOND));
            }
            ffi::vector_clear(events);
        }

        let update = handle(actor, UPDATE_MULTIPLAYER);
        if ffi::as_context_has_function(context(actor), update) {
            call_update(actor, update);
        }
    }
}

unsafe fn client_events(actor: Ptr, dt: f32) {
    unsafe {
        // Consume at most one entry from each incoming queue on this tick.
        let cuts = actor.add(MOVEMENT_OBJECT_INCOMING_CUT_LINES);
        if !view::list::empty(cuts) {
            let cut = ffi::online_message_ref_get_data(view::list::front(cuts));
            {
                let hits = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                ffi::rigged_object_mp_cut_plane(
                    rig(actor),
                    cut.add(CUT_LINE_NORMAL),
                    cut.add(CUT_LINE_POS),
                    cut.add(CUT_LINE_DIR),
                    cut.add(CUT_LINE_TYPE).cast::<i32>().read(),
                    cut.add(CUT_LINE_DEPTH).cast::<i32>().read(),
                    hits.create(|p| ffi::init_vector_6(p, cut.add(CUT_LINE_HIT_LIST))),
                    cut.add(CUT_LINE_POINTS),
                );
            }
            ffi::blood_surface_update(
                movement_object_rigged_object(actor).add(RIGGED_OBJECT_BLOOD_SURFACE),
                actor.add(OBJECT_SCENEGRAPH).cast::<Ptr>().read(),
                dt,
            );
            ffi::list_pop_front(cuts);
        }
        if !crate::spectator::active()
            && controlled(actor)
            && !actor.add(MOVEMENT_OBJECT_REMOTE).cast::<bool>().read()
        {
            ffi::threaded_sound_update_listener(
                ffi::engine_get_sound(ffi::engine_instance()),
                Components::<3>::load(actor.add(MOVEMENT_OBJECT_POSITION)),
                Components::<3>::load(actor.add(MOVEMENT_OBJECT_VELOCITY)),
                Components::<3>::load(actor.add(MOVEMENT_OBJECT_FACING)),
                Components([0., 1., 0.]),
            );
        }
        let sounds = actor.add(MOVEMENT_OBJECT_INCOMING_MATERIAL_SOUND_EVENTS);
        if !view::list::empty(sounds) {
            let event = ffi::online_message_ref_get_data(view::list::front(sounds));
            {
                let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                movement_object_handle_movement_object_material_event(
                    actor,
                    name.create(|p| {
                        ffi::init_basic_string_3(p, event.add(MATERIAL_SOUND_EVENT_EVENT_NAME))
                    }),
                    Components::<3>::load(event.add(MATERIAL_SOUND_EVENT_POS)),
                    event.add(MATERIAL_SOUND_EVENT_GAIN).cast::<f32>().read(),
                );
            }
            ffi::list_pop_front(sounds);
        }
    }
}

unsafe fn integrate(actor: Ptr, dt: f32) {
    unsafe {
        let rig = rig(actor);
        let animated = rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>().read();
        let position = actor.add(MOVEMENT_OBJECT_POSITION);
        let velocity = actor.add(MOVEMENT_OBJECT_VELOCITY);
        if !animated {
            ffi::rigged_object_get_avg_position(rig).store(position);
            ffi::rigged_object_get_avg_velocity(rig).store(velocity);
        }
        let mut ground = Vec3::ZERO;
        movement::lich_movement_before_pose(
            &mut *position.cast::<Vec3>(),
            &*velocity.cast::<Vec3>(),
            animated,
            dt,
            LEG_SPHERE_SIZE,
            rig.add(RIGGED_OBJECT_FLOOR_HEIGHT).cast::<f32>().read(),
            &mut ground,
        );
        ffi::object_set_translation(rig, (&raw mut ground).cast());
        rig.add(RIGGED_OBJECT_STATIC_CHAR)
            .cast::<bool>()
            .write(actor.add(MOVEMENT_OBJECT_STATIC_CHAR).cast::<bool>().read());
        let _zone = zone(c"RiggedObject Update()");
        ffi::rigged_object_update_before_pose(rig, dt);
    }
}

pub(super) unsafe fn before(actor: Ptr, dt: f32) -> bool {
    unsafe {
        let sound = ffi::engine_get_sound(ffi::engine_instance());
        let online = ffi::online_instance();
        ffi::movement_object_set_network_proxy(
            actor,
            ffi::online_is_active(online)
                && !ffi::online_is_local_avatar(online, ffi::object_get_id(actor)),
        );
        let _owner = ScriptOwner::enter(actor, online);
        messages(actor);
        // Purchases and network commands must arrive even when a shop
        // holds an AI's pose part-way through an attack or pickup.
        if !proxy(actor)
            && !controlled(actor)
            && actor
                .add(MOVEMENT_OBJECT_ANGLE_SCRIPT_READY)
                .cast::<bool>()
                .read()
            && ffi::friendly_progression_shop_open()
        {
            actor
                .add(MOVEMENT_OBJECT_VELOCITY)
                .cast::<Vec3>()
                .write(Vec3::ZERO);
            return false;
        }
        voice::update(actor, sound, dt);
        script(actor, online, dt);
        multiplayer(actor, online);
        if ffi::online_is_client(online) {
            client_events(actor, dt);
        }
        ffi::active_cameras_set(0);
        if proxy(actor) {
            let blood = rig(actor).add(RIGGED_OBJECT_BLOOD_SURFACE);
            if crate::internal::timer::GAME.time.get()
                < blood.add(BLOOD_SURFACE_SLEEP_TIME).cast::<f32>().read()
            {
                ffi::blood_surface_update(
                    blood,
                    ffi::engine_get_scene_graph(ffi::engine_instance()),
                    dt,
                );
            }
            return false;
        }

        integrate(actor, dt);
        true
    }
}

// Any number of actors can have run since the first half. Always resolve
// the animation client again, then consume its root offset and yaw once.
unsafe fn apply_root(actor: Ptr) {
    unsafe {
        let position = actor.add(MOVEMENT_OBJECT_POSITION);
        let rig = rig(actor);
        let Components([x, y, z]) = ffi::rigged_object_fetch_center_offset(rig);
        let yaw = ffi::rigged_object_fetch_rotation(rig);
        let animation = rig.add(RIGGED_OBJECT_ANIM_CLIENT);
        let current = ffi::animation_client_get_rotation_matrix(animation);
        let mut result = [0.0f32; 16];
        if movement::lich_movement_after_pose(
            &mut *position.cast::<Vec3>(),
            &Vec3(x, y, z),
            yaw,
            &*current.add(MAT4_ENTRIES).cast::<[f32; 16]>(),
            &mut result,
        ) {
            ffi::animation_client_set_rotation_matrix(animation, result.as_mut_ptr().cast());
        }
        let sphere = actor.add(MOVEMENT_OBJECT_CHAR_SPHERE).cast::<Ptr>().read();
        ffi::bullet_object_set_position(sphere, position);
        let body = sphere.add(BULLET_OBJECT_BODY).cast::<Ptr>().read();
        ffi::bt_collision_object_set_interpolation_world_transform(
            body,
            ffi::bt_collision_object_get_world_transform(body),
        );
        ffi::bullet_object_update_transform(sphere);
        ffi::bullet_object_activate(sphere);
    }
}

unsafe fn control_event(actor: Ptr) {
    unsafe {
        let previous = actor.add(MOVEMENT_OBJECT_WAS_CONTROLLED).cast::<bool>();
        if previous.read() == controlled(actor) {
            return;
        }
        let scene = actor.add(OBJECT_SCENEGRAPH).cast::<Ptr>().read();
        if scene.is_null() {
            return;
        }
        // Hotspots can delete themselves, the actor or the entire list.
        // Re-read ownership after callbacks, just as during Update().
        if crate::main::scenegraph::tick::notify(scene, actor, |spot| {
            let name: &[u8] = if controlled(actor) {
                b"engaged_player_control"
            } else {
                b"disengaged_player_control"
            };
            crate::calls::with_text(name, |event| ffi::hotspot_handle_event(spot, event, actor));
        }) {
            previous.write(controlled(actor));
        }
    }
}
pub(super) unsafe fn after(actor: Ptr, dt: f32) {
    unsafe {
        let _owner = ScriptOwner::enter(actor, ffi::online_instance());
        ffi::active_cameras_set(0);
        {
            let _zone = zone(c"RiggedObject Update() after pose");
            ffi::rigged_object_update_after_pose(rig(actor), dt);
        }
        apply_root(actor);
        control_event(actor);
    }
}
