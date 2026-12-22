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

// The dispatcher uses swap-remove. A callback may destroy the current pair,
// so take at most the original number of visits and retry the vacated slot.
fn visit_pairs<K: Copy + Eq>(
    count: impl Fn() -> i32,
    pair: impl Fn(i32) -> K,
    mut visit: impl FnMut(K, &dyn Fn() -> bool),
) {
    let mut i = 0;
    for _ in 0..count() {
        if i >= count() {
            break;
        }
        let key = pair(i);
        let present = || i < count() && pair(i) == key;
        visit(key, &present);
        if present() {
            i += 1;
        }
    }
}

pub(super) unsafe fn effects(world: Ptr) {
    unsafe {
        let dispatcher = world
            .add(BULLET_WORLD_COLLISION_DISPATCHER)
            .cast::<Ptr>()
            .read();
        visit_pairs(
            || body::manifold_count(dispatcher),
            |i| {
                let m = body::manifold(dispatcher, i);
                (m, body::body_a(m), body::body_b(m))
            },
            |(m, a, b), present| {
                if body::count(m) == 0 || (!active(a) && !active(b)) {
                    return;
                }
                let mut j = 0;
                for _ in 0..body::count(m) {
                    let before = body::count(m);
                    if j >= before {
                        break;
                    }
                    // Read the complete effect before entering either callback.
                    let pt = body::contact(m, j);
                    let impulse = body::impulse(pt);
                    let (mut position, true_impact) = contacts::effect(
                        xyz(body::contact_a(pt)),
                        xyz(body::contact_b(pt)),
                        body::distance(pt),
                        body::life(pt),
                        impulse,
                    );
                    let mut info = Impact {
                        normal: xyz(pt.add(BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B)),
                        true_impact,
                    };
                    for object in [a, b] {
                        let item = body::user(object);
                        if !item.is_null()
                            && !item.add(BULLET_OBJECT_BODY).cast::<Ptr>().read().is_null()
                        {
                            ffi::bullet_object_collided(
                                item,
                                (&raw mut position).cast(),
                                impulse,
                                (&raw mut info).cast(),
                            );
                            if !present() {
                                return;
                            }
                        }
                    }
                    if body::count(m) >= before {
                        j += 1;
                    }
                }
            },
        );
    }
}

#[test]
fn collision_callbacks_revisit_replacements_and_skip_dead_partners() {
    let pairs = std::cell::RefCell::new(vec![1, 2, 3]);
    let mut calls = Vec::new();
    visit_pairs(
        || pairs.borrow().len() as i32,
        |i| pairs.borrow()[i as usize],
        |pair, present| {
            calls.push(pair);
            if pair != 2 {
                pairs.borrow_mut().swap_remove(0);
            }
            if present() {
                calls.push(-pair);
            }
        },
    );
    assert_eq!(calls, [1, 3, 2, -2]);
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
