//! World ticks and trigger-world reports. Adapted from Wolfire Games'
//! Physics/bulletworld.cpp, Apache-2.0. A frame advances at most one
//! substep, even though the original engine passes 1 as elapsed time.
//! Preserve this unusual accumulator input for the abstract world too.
use super::*;
use crate::{contacts::Overlaps, graphics::frame_timers::zone, physics::body};
use lichenthrope_physics::physics::Floating;

unsafe fn step(world: Ptr, dt: f32) {
    unsafe {
        let _zone = zone(c"stepSimulation");
        let dynamics = world.add(BULLET_WORLD_DYNAMICS_WORLD).cast::<Ptr>().read();
        body::step(dynamics, 1., 1, dt);
    }
}

pub(super) unsafe fn update(world: Ptr, dt: f32) {
    let _env = Floating::canonical();
    unsafe {
        if world
            .add(BULLET_WORLD_DYNAMICS_WORLD)
            .cast::<Ptr>()
            .read()
            .is_null()
        {
            return;
        }
        step(world, dt);
        // The physics workers have joined. Script contact callbacks must see
        // this step's impulse but the previous display transforms.
        {
            let _zone = zone(c"Collision effects");
            effects(world);
        }
        {
            let _zone = zone(c"Object transforms");
            bullet_world_update_bullet_object_transforms(world);
        }
        bullet_world_remove_temp_constraints(world);
    }
}

unsafe fn active(body: Ptr) -> bool {
    unsafe {
        let item = body::user(body);
        !item.is_null() && ffi::bullet_object_is_active(item)
    }
}

pub(super) unsafe fn effects(world: Ptr) {
    unsafe {
        let dispatcher = world
            .add(BULLET_WORLD_COLLISION_DISPATCHER)
            .cast::<Ptr>()
            .read();
        let count = body::manifold_count(dispatcher);
        for i in 0..count {
            if i >= body::manifold_count(dispatcher) {
                break;
            }
            let m = body::manifold(dispatcher, i);
            let points = body::count(m);
            if points <= 0 {
                continue;
            }
            let a = body::body_a(m);
            let b = body::body_b(m);
            if !active(a) && !active(b) {
                continue;
            }
            for j in 0..points {
                // A collision handler can remove a constraint or body and
                // replace this slot. Don't send stale effects to a new pair.
                if j > 0
                    && (i >= body::manifold_count(dispatcher)
                        || body::manifold(dispatcher, i) != m
                        || body::body_a(m) != a
                        || body::body_b(m) != b
                        || body::count(m) <= j)
                {
                    break;
                }
                bullet_world_handle_contact_effect(world, a, b, body::contact(m, j));
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Owner {
    object: Ptr,
    id: i32,
}

unsafe fn owner(body: Ptr) -> Option<Owner> {
    unsafe {
        let ptr = body::user(body);
        if ptr.is_null() {
            return None;
        }
        let object = ptr.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>().read();
        (!object.is_null()).then(|| Owner {
            object,
            id: ffi::object_get_id(object),
        })
    }
}

/// No user code runs while sampling the abstract world. The observer may
/// only copy the pair into a report. Owner pointers never order a contact.
unsafe fn report(world: Ptr, mut record: impl FnMut(Owner, Owner)) {
    let _env = Floating::canonical();
    let _zone = zone(c"BulletWorld::GetCollisions()");
    unsafe {
        step(world, 0.000001);
        let dispatcher = world
            .add(BULLET_WORLD_COLLISION_DISPATCHER)
            .cast::<Ptr>()
            .read();
        for i in 0..body::manifold_count(dispatcher) {
            let m = body::manifold(dispatcher, i);
            if body::count(m) == 0 {
                continue;
            }
            if let (Some(a), Some(b)) = (owner(body::body_a(m)), owner(body::body_b(m))) {
                record(a, b);
            }
        }
    }
}

pub(crate) unsafe fn overlaps(world: Ptr) -> Overlaps {
    let mut result = Vec::new();
    unsafe {
        report(world, |a, b| result.push((a.id, b.id)));
    }
    result.into_iter().collect()
}
