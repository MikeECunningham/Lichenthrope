// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! ItemObject::Update. On an ordinary network guest only the loose-item
//! buffer drives the body. Command Link peers each simulate the full path.
use super::*;

type Read = unsafe extern "C" fn(Ptr, Ptr) -> Ptr;

unsafe fn matrix(obj: Ptr, read: Read) -> Matrix {
    unsafe {
        let mut value = [0.; 16];
        read((&raw mut value).cast(), obj);
        value
    }
}

unsafe fn body(item: Ptr) -> Ptr {
    unsafe { item.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>().read() }
}

unsafe fn model(item: Ptr) -> Ptr {
    unsafe {
        let id = item.add(ITEM_OBJECT_MODEL_ID).cast::<i32>().read();
        ffi::models_get_model(ffi::models_instance(), id)
    }
}

unsafe fn bounds(item: Ptr) -> motion::Bounds {
    unsafe {
        let mesh = model(item);
        motion::Bounds {
            lo: mesh.add(MODEL_MIN_COORDS).cast::<Vec3>().read(),
            hi: mesh.add(MODEL_MAX_COORDS).cast::<Vec3>().read(),
            offset: item
                .add(ITEM_OBJECT_DISPLAY_PHYS_OFFSET)
                .cast::<Vec3>()
                .read(),
        }
    }
}

pub(super) unsafe fn glint(item: Ptr, dt: f32) {
    unsafe {
        let flare = item.add(ITEM_OBJECT_FLARE).cast::<Ptr>().read();
        if flare.is_null() {
            return;
        }
        let visibility = flare.add(FLARE_VISIBLE_MULT).cast::<f32>();
        if !item.add(OBJECT_ENABLED).cast::<bool>().read() {
            visibility.write(0.);
            return;
        }
        let physics = body(item);
        if physics.is_null() {
            visibility.write(0.);
            return;
        }
        let held = item_object_is_held(item);
        let position = Vec3::from(ffi::bullet_object_get_position(physics));
        let camera = Vec3::from(ffi::camera_get_pos(ffi::active_cameras_get()));
        let progress = item.add(ITEM_OBJECT_FLASH_PROGRESS).cast::<f32>();
        let delay = item.add(ITEM_OBJECT_FLASH_DELAY).cast::<f32>();
        let flashing = item.add(ITEM_OBJECT_FLASHING).cast::<bool>();
        let mut state = motion::Flash {
            delay: delay.read(),
            progress: progress.read(),
            flashing: flashing.read(),
        };
        let visible = state.advance(dt, held, position, camera, || crate::random::draw());
        delay.write(state.delay);
        progress.write(state.progress);
        flashing.write(state.flashing);
        if !visible {
            visibility.write(0.);
            return;
        }
        let (location, brightness) = motion::glint(
            &bounds(item),
            &matrix(physics, ffi::bullet_object_get_transform),
            camera,
            state.progress,
        );
        flare.add(FLARE_POSITION).cast::<Vec3>().write(location);
        visibility.write(brightness);
        flare.add(FLARE_SIZE_MULT).cast::<f32>().write(0.1);
        flare.add(FLARE_DISTANT).cast::<bool>().write(false);
        flare
            .add(FLARE_COLOR)
            .cast::<Vec3>()
            .write(Vec3(0.8, 0.8, 1.));
    }
}

unsafe fn align(item: Ptr, physics: Ptr, velocity: Vec3) {
    unsafe {
        let asset = ffi::asset_ref_get(item.add(ITEM_OBJECT_ITEM_REF));
        if ffi::item_get_num_lines(asset) == 0 {
            return;
        }
        let mut orientation = [0.; 16];
        if motion::align(
            &matrix(physics, ffi::bullet_object_get_rotation),
            &velocity,
            &*ffi::item_get_line_start(asset, 0).cast(),
            &*ffi::item_get_line_end(asset, 0).cast(),
            &mut orientation,
        ) {
            ffi::bullet_object_set_rotation(physics, orientation.as_mut_ptr().cast());
            let mut zero = Vec3::ZERO;
            ffi::bullet_object_set_angular_velocity(physics, (&raw mut zero).cast());
        }
    }
}

/// Read velocity again after spin limiting and alignment. The sound's
/// speed is measured at the tip, taking both linear and angular motion.
unsafe fn whoosh(item: Ptr, physics: Ptr, sound: Ptr, handle: Ptr) {
    unsafe {
        let bounds = bounds(item);
        let pitch = item.add(ITEM_OBJECT_WHOOSH_PITCH).cast::<f32>();
        let volume = item.add(ITEM_OBJECT_WHOOSH_VOLUME).cast::<f32>();
        let rotation = matrix(physics, ffi::bullet_object_get_rotation);
        let transform = matrix(physics, ffi::bullet_object_get_transform);
        let linear = Vec3::from(ffi::bullet_object_get_linear_velocity(physics));
        let angular = Vec3::from(ffi::bullet_object_get_angular_velocity(physics));
        let state = motion::Motion {
            linear,
            angular,
            active: ffi::bullet_object_is_active(physics),
        };
        let motion::Wind {
            mut position,
            velocity: mut tip_velocity,
            mix,
        } = motion::wind(
            &bounds,
            &rotation,
            &transform,
            state,
            ffi::camera_get_velocity(ffi::active_cameras_get())
                .cast::<Vec3>()
                .read(),
            ffi::bullet_object_get_mass(physics),
            motion::Mix {
                pitch: pitch.read(),
                volume: volume.read(),
            },
        );
        pitch.write(mix.pitch);
        volume.write(mix.volume);
        ffi::threaded_sound_set_position(sound, handle, (&raw mut position).cast());
        ffi::threaded_sound_set_occlusion_position(sound, handle, (&raw mut position).cast());
        ffi::threaded_sound_set_velocity(sound, handle, (&raw mut tip_velocity).cast());
        ffi::threaded_sound_set_pitch(sound, handle, pitch.read());
        ffi::threaded_sound_set_volume(sound, handle, volume.read());
        item.add(ITEM_OBJECT_OLD_LIN_VEL)
            .cast::<Vec3>()
            .write(linear);
        item.add(ITEM_OBJECT_OLD_ANG_VEL)
            .cast::<Vec3>()
            .write(angular);
    }
}

unsafe fn sync_abstract(item: Ptr) {
    unsafe {
        let other = item
            .add(ITEM_OBJECT_ABSTRACT_BULLET_OBJECT)
            .cast::<Ptr>()
            .read();
        if other.is_null() {
            return;
        }
        // A sweep can trigger a script that attaches or detaches the object.
        // Reacquire the current transform, keeping the pre-sweep value as history.
        let physics = body(item);
        if physics.is_null() {
            return;
        }
        let mut transform = matrix(physics, ffi::bullet_object_get_transform);
        ffi::bullet_object_set_transform_2(other, transform.as_mut_ptr().cast());
        let rigid = other.add(BULLET_OBJECT_BODY).cast::<Ptr>().read();
        ffi::bt_collision_object_set_interpolation_world_transform(
            rigid,
            ffi::bt_collision_object_get_world_transform(rigid),
        );
        ffi::bullet_object_update_transform(other);
    }
}

// Sweep only the missing segment (including the last hand pose on release).
// Use the static scene, not a terrain height query that could lift a weapon
// through a bridge. A real sticking impact still owns the weapon.
pub(super) unsafe fn guard_floor(item: Ptr, physics: Ptr, release: bool) {
    unsafe {
        if !item.add(ITEM_OBJECT_USING_PHYSICS).cast::<bool>().read()
            || item
                .add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT)
                .cast::<bool>()
                .read()
            || item
                .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
                .cast::<bool>()
                .read()
            || (!release && item_object_is_held(item))
            || item_object_stuck_in_whom(item) != -1
        {
            return;
        }
        let asset = ffi::asset_ref_get(item.add(ITEM_OBJECT_ITEM_REF));
        if asset.is_null() || ffi::item_get_item_type(asset) != WEAPON {
            return;
        }
        let mut end = Vec3::from(ffi::bullet_object_get_position(physics));
        let mut start = if release {
            end + Vec3(0., 0.18, 0.)
        } else {
            motion::origin(&item.add(ITEM_OBJECT_OLD_TRANSFORM).cast::<Matrix>().read())
        };
        if start.1 - end.1 < 0.001 || (end - start).dot(end - start) > 4. {
            return;
        }
        let world = item
            .add(OBJECT_SCENEGRAPH)
            .cast::<Ptr>()
            .read()
            .add(SCENE_GRAPH_BULLET_WORLD)
            .cast::<Ptr>()
            .read();
        let mut hit = Vec3(0., 0., 0.);
        let mut normal = hit;
        if crate::physics::bulletworld::bullet_world_check_ray_collision(
            world,
            (&raw mut start).cast(),
            (&raw mut end).cast(),
            (&raw mut hit).cast(),
            (&raw mut normal).cast(),
            true,
        )
        .is_null()
            || normal.1 < 0.55
        {
            return;
        }
        let mut position = hit + normal * 0.025;
        let mut velocity = Vec3::from(ffi::bullet_object_get_linear_velocity(physics));
        let inward = velocity.dot(normal);
        ffi::bullet_object_set_position(physics, (&raw mut position).cast());
        if inward < 0. {
            velocity = velocity - normal * inward;
            ffi::bullet_object_set_linear_velocity(physics, (&raw mut velocity).cast());
        }
        ffi::bullet_object_update_transform(physics);
    }
}

pub(super) unsafe fn local(item: Ptr, dt: f32) {
    unsafe {
        let physics = body(item);
        if physics.is_null() {
            return;
        }
        let active = ffi::bullet_object_is_active(physics);
        if active {
            guard_floor(item, physics, false);
        }
        let velocity = Vec3::from(ffi::bullet_object_get_linear_velocity(physics));
        let attached = active && item_object_stuck_in_whom(item) != -1;
        let thrown = item.add(ITEM_OBJECT_THROWN).cast::<u32>().read();
        let angular = Vec3::from(ffi::bullet_object_get_angular_velocity(physics));
        let impact = item.add(ITEM_OBJECT_IMPACT_SOUND_DELAY).cast::<f32>();
        let wind = item.add(ITEM_OBJECT_WHOOSH_SOUND_DELAY).cast::<f32>();
        let age = item.add(ITEM_OBJECT_ACTIVE_TIME).cast::<f32>();
        let mut timers = motion::Timers {
            impact: impact.read(),
            wind: wind.read(),
            age: age.read(),
        };
        let state = motion::Motion {
            active,
            linear: velocity,
            angular,
        };
        let adjustment = motion::tick(
            dt,
            state,
            attached,
            matches!(thrown, K_THROWN | K_THROWN_STRAIGHT),
            &mut timers,
        );
        impact.write(timers.impact);
        wind.write(timers.wind);
        age.write(timers.age);
        let sound = ffi::engine_get_sound(ffi::engine_instance());
        let handle = item.add(ITEM_OBJECT_WHOOSH_SOUND_HANDLE);
        if let Some(update) = adjustment {
            ffi::bullet_object_set_margin(physics, update.margin);
            if let Some(mut spin) = update.spin {
                ffi::bullet_object_set_angular_velocity(physics, (&raw mut spin).cast());
            }
            if thrown == K_THROWN_STRAIGHT {
                align(item, physics, velocity);
            }
        } else if ffi::threaded_sound_is_handle_valid(sound, handle) {
            ffi::threaded_sound_stop(sound, handle);
        }
        whoosh(item, physics, sound, handle);
        if item
            .add(ITEM_OBJECT_STICKING_COLLISION_OCCURED)
            .cast::<bool>()
            .read()
        {
            item_object_stick_to_environment(
                item,
                item.add(ITEM_OBJECT_STUCK_POS),
                item.add(ITEM_OBJECT_STUCK_VERT).cast::<i32>().read(),
                item.add(ITEM_OBJECT_STUCK_COLLIDE_INFO),
            );
        }
        glint(item, dt);
        let physics = body(item);
        if physics.is_null() {
            return;
        }
        if item
            .add(ITEM_OBJECT_STUCK_IN_ENVIRONMENT)
            .cast::<bool>()
            .read()
        {
            ffi::bullet_object_update_transform(physics);
        }
        let current = matrix(physics, ffi::bullet_object_get_transform);
        sweep::sample(item, dt, current);
        item.add(ITEM_OBJECT_OLD_TRANSFORM)
            .cast::<Matrix>()
            .write(current);
        sync_abstract(item);
    }
}
