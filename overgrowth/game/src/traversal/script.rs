// SPDX-License-Identifier: Apache-2.0
//! AngelScript entry points for character movement. Several authored scripts
//! reuse an input vector as their output. Read it first and issue writes
//! only after the calculation, without creating aliased references.
use super::{flight, stride, *};
use crate::{Ptr, view};

/// The active collision query owns this vector. No script or collision
/// callback runs while flight::support or flight::resolve holds the slice.
unsafe fn contacts<'a>(sphere: Ptr) -> &'a [flight::Contact] {
    const CONTACTS: usize = 32;
    const _: () = assert!(size_of::<flight::Contact>() == 44);
    unsafe {
        let v = view::elements::<44>(sphere.add(CONTACTS));
        flight::borrow_contacts(v.first.cast(), v.len() as usize)
    }
}

unsafe extern "C" fn character_shape(
    grounded: bool,
    duck: f32,
    tuck: f32,
    bumper: f32,
    leg: f32,
    offset: Ptr,
    scale: Ptr,
    radius: Ptr,
) {
    unsafe {
        let mut shape = flight::Shape::default();
        flight::lich_collision_shape(grounded, duck, tuck, bumper, leg, &mut shape);
        *offset.cast() = shape.offset;
        *scale.cast() = shape.scale;
        *radius.cast() = shape.radius;
    }
}

unsafe extern "C" fn air_impact(
    sphere: Ptr,
    correction: Ptr,
    step: f32,
    velocity: Ptr,
    fuel: Ptr,
    ragdoll: Ptr,
    death: Ptr,
) {
    unsafe {
        let mut impact = flight::Impact {
            velocity: *velocity.cast(),
            fuel: *fuel.cast(),
            ragdoll: false,
            death: false,
        };
        flight::resolve(&mut impact, contacts(sphere), *correction.cast(), step);
        *velocity.cast() = impact.velocity;
        *fuel.cast() = impact.fuel;
        *ragdoll.cast() = impact.ragdoll;
        *death.cast() = impact.death;
    }
}

unsafe extern "C" fn air_support(
    sphere: Ptr,
    position: Ptr,
    threshold: f32,
    vertical: f32,
    air_time: f32,
    landed: Ptr,
    normal: Ptr,
    point: Ptr,
) -> bool {
    unsafe {
        let hit = flight::support(
            contacts(sphere),
            *position.cast(),
            threshold,
            vertical,
            air_time,
        );
        *point.cast() = hit.point;
        if !*landed.cast::<bool>() && hit.landing {
            *landed.cast::<bool>() = true;
            *normal.cast() = hit.landing_normal;
        }
        hit.wall_run
    }
}

unsafe extern "C" fn air_pose(
    velocity: Ptr,
    lift: f32,
    launch: f32,
    time: f32,
    up: Ptr,
    flail: Ptr,
) {
    unsafe {
        let Pair(lifted, flailing) = flight::lich_air_pose(&*velocity.cast(), lift, launch, time);
        *up.cast() = lifted;
        *flail.cast() = flailing;
    }
}

unsafe extern "C" fn ground_steer(
    target: Ptr,
    position: Ptr,
    feet: Ptr,
    normal: Ptr,
    velocity: Ptr,
    controlled: bool,
    sliding: bool,
    step: f32,
) {
    unsafe {
        let mut state = stride::Steering {
            target: *target.cast(),
            position: *position.cast(),
            feet_moving: *feet.cast(),
        };
        stride::lich_ground_steer(
            &mut state,
            &*normal.cast(),
            &*velocity.cast(),
            controlled,
            sliding,
            step,
        );
        *target.cast() = state.target;
        *position.cast() = state.position;
        *feet.cast() = state.feet_moving;
    }
}

unsafe extern "C" fn ground_stride(
    velocity: Ptr,
    tangent: Ptr,
    speed: f32,
    limit: f32,
    cost: f32,
    acceleration: f32,
    phase: f32,
    crouch: f32,
    duck: f32,
    plant: f32,
    step: f32,
    controlled: bool,
    wolf: bool,
    cat: bool,
) -> f32 {
    unsafe {
        let input = stride::Stride {
            max_speed: speed,
            limit,
            slope_cost: cost,
            acceleration,
            phase,
            crouch_multiplier: crouch,
            duck,
            plant,
            step,
            controlled,
            wolf,
            cat,
        };
        let mut value = *velocity.cast::<Vec3>();
        let next = stride::lich_ground_stride(&mut value, &*tangent.cast(), &input);
        *velocity.cast() = value;
        next
    }
}

unsafe extern "C" fn takeoff(input: Ptr, velocity: Ptr, limit: f32, out_value: Ptr) {
    unsafe {
        let mut result = Vec3::ZERO;
        lich_takeoff(&*input.cast(), &*velocity.cast(), limit, &mut result);
        *out_value.cast() = result;
    }
}

unsafe extern "C" fn jump_thrust(
    vertical: Ptr,
    fuel: Ptr,
    down: Ptr,
    held: bool,
    burn: f32,
    dt: f32,
) {
    unsafe {
        let thrust = lich_jump_thrust(*vertical.cast(), *fuel.cast(), *down.cast(), held, burn, dt);
        *vertical.cast() = thrust.vertical;
        *fuel.cast() = thrust.fuel;
        *down.cast() = thrust.down;
    }
}

unsafe extern "C" fn jump_velocity(
    target: Ptr,
    normal: Ptr,
    speed: f32,
    lift: f32,
    out_value: Ptr,
) {
    unsafe {
        *out_value.cast() = super::jump_velocity(*target.cast(), *normal.cast(), speed, lift);
    }
}

unsafe extern "C" fn ground_space(world: Ptr, normal: Ptr, controlled: bool, out_value: Ptr) {
    unsafe {
        *out_value.cast() = super::ground_space(*world.cast(), *normal.cast(), controlled);
    }
}

unsafe extern "C" fn add_acceleration(velocity: Ptr, direction: Ptr, first: f32, second: f32) {
    unsafe {
        let mut value = *velocity.cast::<Vec3>();
        lich_add_acceleration(&mut value, &*direction.cast(), first, second);
        *velocity.cast() = value;
    }
}

unsafe extern "C" fn flip_progress(
    progress: Ptr,
    active: Ptr,
    flipped: Ptr,
    roll: bool,
    speed: f32,
    dt: f32,
) {
    unsafe {
        let phase = lich_flip_progress(
            *progress.cast(),
            *active.cast(),
            *flipped.cast(),
            roll,
            speed,
            dt,
        );
        *progress.cast() = phase.progress;
        *active.cast() = phase.active;
        *flipped.cast() = phase.flipped;
    }
}

unsafe extern "C" fn flip_tuck(
    velocity: f32,
    progress: f32,
    active: bool,
    tuck: Ptr,
    target: Ptr,
    inertia: f32,
) {
    unsafe {
        let Pair(goal, value) = lich_flip_tuck(velocity, progress, active, *tuck.cast(), inertia);
        *target.cast() = goal;
        *tuck.cast() = value;
    }
}

unsafe extern "C" fn flip_angle(
    angle: Ptr,
    velocity: Ptr,
    target: f32,
    dt: f32,
    frames: i32,
    accel: f32,
    inertia: f32,
) {
    unsafe {
        let Pair(next, speed) = lich_flip_angle(
            *angle.cast(),
            *velocity.cast(),
            target,
            dt,
            frames,
            accel,
            inertia,
        );
        *angle.cast() = next;
        *velocity.cast() = speed;
    }
}

unsafe extern "C" fn roll_angle(angle: Ptr, velocity: Ptr, target: f32, dt: f32, frames: i32) {
    unsafe {
        let Pair(next, speed) = lich_roll_angle(*angle.cast(), target, dt, frames);
        *angle.cast() = next;
        *velocity.cast() = speed;
    }
}

unsafe extern "C" fn roll_motion(velocity: Ptr, direction: Ptr, speed: f32, frames: i32) {
    unsafe {
        let mut value = *velocity.cast::<Vec3>();
        lich_roll_motion(&mut value, &*direction.cast(), speed, frames);
        *velocity.cast() = value;
    }
}

unsafe extern "C" fn update_roll_duck(progress: f32, target: Ptr, velocity: Ptr, amount: Ptr) {
    unsafe {
        let result = lich_roll_duck(progress, *target.cast(), *velocity.cast(), *amount.cast());
        *target.cast() = result.target;
        *velocity.cast() = result.velocity;
        *amount.cast() = result.amount;
    }
}

// Order matters because the script engine assigns IDs at registration.
pub(crate) unsafe fn attach(context: Ptr) {
    use crate::scripting::angelscript::registration;
    unsafe {
        registration::c_functions(context,&[
            (c"void LichShape(bool, float, float, float, float, vec3 &out, vec3 &out, float &out)", character_shape as *const ()),
            (c"void LichAirImpact(SphereCollision &inout, const vec3 &in, float, vec3 &inout, float &inout, bool &out, bool &out)", air_impact as *const ()),
            (c"bool LichAirSupport(SphereCollision &inout, const vec3 &in, float, float, float, bool &inout, vec3 &inout, vec3 &out)", air_support as *const ()),
            (c"float LichAirFlail(const vec3 &in)", flight::lich_air_flail as *const ()),
            (c"void LichAirPose(const vec3 &in, float, float, float, float &out, float &out)", air_pose as *const ()),
            (c"void LichSteer(vec3 &inout, vec3 &inout, bool &inout, const vec3 &in, const vec3 &in, bool, bool, float)", ground_steer as *const ()),
            (c"float LichStride(vec3 &inout, const vec3 &in, float, float, float, float, float, float, float, float, float, bool, bool, bool)", ground_stride as *const ()),
            (c"void LichTakeoff(const vec3 &in, const vec3 &in, float, vec3 &out)", takeoff as *const ()),
            (c"void LichJumpThrust(float &inout, float &inout, float &inout, bool, float, float)", jump_thrust as *const ()),
            (c"void LichJumpVelocity(const vec3 &in, const vec3 &in, float, float, vec3 &out)", jump_velocity as *const ()),
            (c"void LichGroundSpace(const vec3 &in, const vec3 &in, bool, vec3 &out)", ground_space as *const ()),
            (c"void LichAcceleration(vec3 &inout, const vec3 &in, float, float)", add_acceleration as *const ()),
            (c"float LichFriction(vec3 &inout, bool, float, float, float, float, int)", lich_ground_friction as *const ()),
            (c"float LichFlipStart(float)", lich_flip_start as *const ()),
            (c"void LichFlipProgress(float &inout, bool &inout, bool &inout, bool, float, float)", flip_progress as *const ()),
            (c"void LichFlipTuck(float, float, bool, float &inout, float &out, float)", flip_tuck as *const ()),
            (c"void LichFlipAngle(float &inout, float &inout, float, float, int, float, float)", flip_angle as *const ()),
            (c"void LichRollAngle(float &inout, float &out, float, float, int)", roll_angle as *const ()),
            (c"void LichRollMotion(vec3 &inout, const vec3 &in, float, int)", roll_motion as *const ()),
            (c"void LichRollDuck(float, float &inout, float &inout, float &inout)", update_roll_duck as *const ()),
            (c"bool LichBadLanding(float)", lich_flip_landing as *const ()),
        ]);
    }
}
