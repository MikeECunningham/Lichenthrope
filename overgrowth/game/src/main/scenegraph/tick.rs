//! SceneGraph update. Copyright 2022 Wolfire Games LLC, Apache-2.0.
//! A script may change the update list, remove a hotspot or replace a
//! skeleton. Never keep a borrowed element of those lists across a call.
use super::*;
use crate::graphics::frame_timers::zone;
use std::cell::Cell;

/// Host services for the active scene. All work must finish in the scope
/// where it was requested.
///
/// # Safety
/// Invoke actors and actor scripts exactly once on the game thread. Only
/// call present on that thread while the scene is live. Process each batch
/// element exactly once and join before returning. An implementation may
/// partition the batch but may not change its random stream assignments.
pub unsafe trait SceneDriver {
    fn actors(update: impl FnOnce(), present: impl Fn(i32, *mut u8) -> bool);
    fn actor<T>(id: i32, after_pose: bool, run: impl FnOnce() -> T) -> T;
    fn batch<T: Sync>(rows: &[T], grain: i32, run: impl Fn(&T) + Sync);
}

// Private, not Clone. Only collected between barriers. A movement object
// owns a distinct rig. The host gets a shared slice for the duration of a
// single submission, with exclusive access to each element's target.
struct Rig(Ptr);
// SAFETY: The only operations dispatched are twist or pose, never both.
// A rig is either live at the barrier or null. The driver visits it once.
unsafe impl Sync for Rig {}

struct Pose {
    actor: Ptr,
    id: i32,
}

#[derive(Default)]
struct Scratch {
    // Reuse this list after the twist barrier. Worker threads see only
    // the rigs. Actor pointers and script ids remain on the game thread.
    rigs: Vec<Rig>,
    poses: Vec<Pose>,
    visited: Vec<Ptr>,
}
thread_local! { static BUFFERS: Cell<Scratch> = Cell::default(); }

unsafe fn present(s: Ptr, id: i32, actor: Ptr) -> bool {
    unsafe {
        !actor.is_null()
            && !crate::Removals::contains(id)
            && ffi::scene_graph_does_object_with_id_exist(s, id)
            && ffi::scene_graph_get_object_from_id(s, id) == actor
    }
}

unsafe fn next(s: Ptr, index: usize) -> Option<Ptr> {
    unsafe {
        if index >= (*s.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS).cast::<i32>()).max(0) as usize {
            return None;
        }
        let ptr = *s.add(SCENE_GRAPH_UPDATE_OBJECTS).cast::<Ptr>().add(index);
        (!ptr.is_null()).then_some(ptr)
    }
}

unsafe fn movement(actor: Ptr) -> bool {
    unsafe { ffi::object_get_type(actor) as i32 == MOVEMENT_OBJECT as i32 }
}

// Removing a sleeping plant swaps in the last entry. Visit that replacement
// now, before advancing the cursor. Other updates (including a script that
// spawns more objects) retain the original iteration rules.
fn walk<T: Copy + Eq>(mut get: impl FnMut(usize) -> Option<T>, mut visit: impl FnMut(T) -> bool) {
    let mut i = 0;
    while let Some(value) = get(i) {
        if !visit(value) || get(i) == Some(value) {
            i += 1;
        }
    }
}

unsafe fn actors<S: SceneDriver>(s: Ptr, dt: f32, jobs: &mut Scratch) {
    unsafe {
        S::actors(
            || {
                let split = pose_jobs();
                if split {
                    let mut i = 0;
                    while let Some(actor) = next(s, i) {
                        i += 1;
                        if !movement(actor) {
                            continue;
                        }
                        let rig = ffi::movement_object_rigged_object(actor);
                        if !rig.is_null()
                            && !*actor.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>()
                            && !*rig.add(RIGGED_OBJECT_ANIMATED).cast::<bool>()
                            && !*rig.add(RIGGED_OBJECT_FIRST_RAGDOLL_FRAME).cast::<bool>()
                        {
                            jobs.rigs.push(Rig(rig));
                        }
                    }
                    if !jobs.rigs.is_empty() {
                        let _zone = zone(c"Ragdoll twist bones");
                        S::batch(&jobs.rigs, 1, |rig| {
                            ffi::rigged_object_update_ragdoll_twist_ahead(rig.0)
                        });
                        jobs.rigs.clear();
                    }
                }
                let stable = placements::fixed_updates();
                walk(
                    |i| next(s, i),
                    |actor| {
                        if !split || !movement(actor) {
                            let may_retire = stable && ffi::object_get_type(actor) == ENV_OBJECT;
                            ffi::object_receive_object_message_2(actor, UPDATE, dt as f64);
                            return may_retire;
                        }
                        S::actor(ffi::object_get_id(actor), false, || {
                            if ffi::movement_object_update_before_pose(actor, dt) {
                                jobs.poses.push(Pose {
                                    actor,
                                    id: ffi::object_get_id(actor),
                                });
                                jobs.rigs
                                    .push(Rig(ffi::movement_object_rigged_object(actor)));
                            }
                            *actor.add(OBJECT_WALLTIME_LAST_UPDATE).cast::<f32>() =
                                ffi::timer_get_wall_time(ffi::global_game_timer());
                        });
                        false
                    },
                );
            },
            |id, actor| present(s, id, actor),
        );

        if jobs.poses.is_empty() {
            return;
        }
        // A preceding actor or a gear grant may have removed another
        // character. Retain the index to keep worker RNG streams stable.
        debug_assert_eq!(jobs.poses.len(), jobs.rigs.len());
        for (job, rig) in jobs.poses.iter().zip(&mut jobs.rigs) {
            if !present(s, job.id, job.actor)
                || ffi::movement_object_rigged_object(job.actor) != rig.0
            {
                *rig = Rig(NULL);
            }
        }
        {
            let _zone = zone(c"Character poses");
            S::batch(&jobs.rigs, 1, |rig| {
                if !rig.0.is_null() {
                    ffi::rigged_object_compute_pose(rig.0);
                }
            });
        }
        jobs.rigs.clear();
        // An after-pose script can replace the next actor as well.
        for job in jobs.poses.drain(..) {
            if present(s, job.id, job.actor) {
                S::actor(job.id, true, || {
                    ffi::movement_object_update_after_pose(job.actor, dt)
                });
            }
        }
    }
}
fn partial_pass(
    mut current: u32,
    budget: usize,
    mut count: impl FnMut() -> usize,
    mut tick: impl FnMut(u32),
) -> u32 {
    for _ in 0..budget {
        let len = count();
        if len == 0 {
            break;
        }
        if current as usize >= len {
            current = 0;
        }
        tick(current);
        current += 1;
    }
    current
}

// A hotspot can remove itself, a prior hotspot or the entire list. When it
// changes, resume just after the last visited object that still exists.
// Compare identities only. Previously visited pointers may no longer be live.
fn resume<T: Copy + Eq>(visited: &[T], mut get: impl FnMut(usize) -> Option<T>) -> usize {
    for &prev in visited.iter().rev() {
        let mut i = 0;
        while let Some(obj) = get(i) {
            if obj == prev {
                return i + 1;
            }
            i += 1;
        }
    }
    0
}

unsafe fn reset(s: Ptr) {
    unsafe {
        crate::game::level::overlap::handle(
            s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read(),
            s,
            Default::default(),
        );
        ffi::scene_graph_send_message_to_all_objects(s, RESET);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"post_reset"));
                }),
            );
        }
    }
}

unsafe fn pose_jobs() -> bool {
    unsafe {
        static ONCE_ENABLED: OnceValue<1> = OnceValue::new(None);
        let enabled = ONCE_ENABLED.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *dst.cast::<bool>() =
                    !(ffi::config_has_key(ffi::global_config(), c_text(c"pose_jobs")))
                        || ffi::string_variant_to_bool(ffi::config_at(
                            ffi::global_config(),
                            tmp.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"pose_jobs"));
                            }),
                        ))
            };
        });
        crate::timeline::active() || (*enabled.cast::<bool>() && (crate::job::workers() > 0i32))
    }
}

unsafe fn sanity(s: Ptr, index: u32) {
    unsafe {
        let state_storage = std::pin::pin!(Storage::<12>::new(None));
        let state = state_storage.create(|dst| {
            ffi::object_get_sanity(
                dst,
                *(view::elements::<8>(s.add(SCENE_GRAPH_OBJECTS)).get(index as u64)).cast::<Ptr>(),
            );
        });
        let mut empty: Ptr = NULL;
        {
            let range1: Ptr = s.add(SCENE_GRAPH_SANITY_LIST);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((64i64 as isize) * 12);
            while begin1 != end1 {
                {
                    let slot_2: Ptr = begin1;
                    {
                        if ffi::object_sanity_state_get_id(slot_2)
                            == ffi::object_sanity_state_get_id(state)
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::object_sanity_state_assign(
                                    slot_2,
                                    if ffi::object_sanity_state_ok(state) {
                                        tmp.create(|dst| {
                                            ffi::init_object_sanity_state(dst);
                                        })
                                    } else {
                                        tmp_2.create(|dst| {
                                            copy_bytes(state, dst, 12);
                                        })
                                    },
                                );
                            }
                            return;
                        }
                        if empty.is_null()
                            && (ffi::object_sanity_state_get_id(slot_2) == 1i32.wrapping_neg())
                        {
                            empty = slot_2;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 12);
            }
        }
        if !empty.is_null() && !ffi::object_sanity_state_ok(state) {
            ffi::object_sanity_state_assign_2(empty, state);
        }
    }
}

unsafe fn hotspot(s: Ptr, i: usize) -> Option<Ptr> {
    unsafe {
        let list = view::elements::<8>(s.add(SCENE_GRAPH_HOTSPOTS));
        if i as u64 >= list.len() {
            return None;
        }
        let ptr = *list.get(i as u64).cast::<Ptr>();
        (!ptr.is_null()).then_some(ptr)
    }
}
// Control changes may be triggered inside another scene callback. Do not
// consume the outer loop's dirty bit, and never dereference an old iterator.
pub(crate) unsafe fn notify(s: Ptr, actor: Ptr, mut send: impl FnMut(Ptr)) -> bool {
    unsafe {
        let id = ffi::object_get_id(actor);
        let mut visited = Vec::new();
        let mut i = 0;
        while let Some(spot) = hotspot(s, i) {
            visited.push(spot);
            send(spot);
            if !present(s, id, actor) {
                return false;
            }
            i = if hotspot(s, i) == Some(spot) {
                i + 1
            } else {
                resume(&visited, |n| hotspot(s, n))
            };
        }
        true
    }
}

unsafe fn changed(s: Ptr) -> bool {
    unsafe {
        s.add(SCENE_GRAPH_HOTSPOTS_MODIFIED)
            .cast::<bool>()
            .replace(false)
    }
}

/// # Safety
/// The scene is the game's live scene for this step. All callbacks
/// are synchronous. No other thread may advance or unload it.
pub(in crate::main) unsafe fn update<S: SceneDriver>(s: Ptr, dt: f32, time: f32) {
    unsafe {
        let mut buffers = BUFFERS.with(Cell::take);
        if s.add(SCENE_GRAPH_QUEUED_LEVEL_RESET)
            .cast::<bool>()
            .replace(false)
        {
            reset(s);
        }
        ffi::online_coop_cutscene_update(ffi::online_instance(), s);
        {
            let _zone = zone(c"Bullet world update");
            ffi::bullet_world_update(*s.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(), dt);
        }
        {
            let _zone = zone(c"Plant world update");
            ffi::bullet_world_update(*s.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>(), dt);
        }
        let abstract_world = s
            .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD)
            .cast::<Ptr>()
            .read();
        let overlaps = crate::physics::bulletworld::step::overlaps(abstract_world);
        crate::game::level::overlap::handle(
            s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read(),
            s,
            overlaps,
        );
        actors::<S>(s, dt, &mut buffers);
        let count = || view::elements::<8>(s.add(SCENE_GRAPH_OBJECTS)).len() as usize;
        let cursor = s.add(SCENE_GRAPH_PARTIAL_OBJECT_LOOP_COUNTER).cast::<u32>();
        let next = partial_pass(*cursor, 10, count, |i| sanity(s, i));
        *cursor = next;

        let nav = *s.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>();
        let renderer = s.add(SCENE_GRAPH_NAV_MESH_RENDERER);
        if !nav.is_null()
            && (ffi::nav_mesh_renderer_is_nav_mesh_visible(renderer)
                || ffi::nav_mesh_renderer_is_collision_mesh_visible(renderer))
        {
            ffi::nav_mesh_update(nav);
        }

        changed(s);
        let mut i = 0;
        while let Some(obj) = hotspot(s, i) {
            buffers.visited.push(obj);
            ffi::object_receive_object_message_2(obj, UPDATE, dt as f64);
            i = if changed(s) {
                resume(&buffers.visited, |n| hotspot(s, n))
            } else {
                i + 1
            };
        }
        buffers.visited.clear();
        crate::graphics::particles::update::<S>(
            *s.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>(),
            s,
            dt,
            time,
        );
        let cursor = s.add(SCENE_GRAPH_INFREQ_UPDATE_INDEX).cast::<u32>();
        let next = partial_pass(*cursor, 64, count, |i| {
            let obj = *view::elements::<8>(s.add(SCENE_GRAPH_OBJECTS))
                .get(i as u64)
                .cast::<Ptr>();
            ffi::object_receive_object_message(obj, INFREQUENT_UPDATE);
        });
        *cursor = next;
        BUFFERS.with(|cell| cell.set(buffers));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleeping_scenery_cannot_skip_a_weapon_or_another_sleeping_plant() {
        use std::cell::RefCell;
        let list = RefCell::new(vec![70, 1601, 76, 1818, 1322]);
        let mut visited = Vec::new();
        walk(
            |index| list.borrow().get(index).copied(),
            |id| {
                visited.push(id);
                if matches!(id, 1601 | 1322) {
                    list.borrow_mut().swap_remove(1);
                    return true;
                }
                false
            },
        );
        assert_eq!(visited, [70, 1601, 1322, 1818, 76]);
    }
    #[test]
    fn mutable_hotspots_resume_after_last_survivor() {
        let seen = [12, 66, 38];
        assert_eq!(resume(&seen, |i| [12, 66, 92].get(i).copied()), 2);
        assert_eq!(resume(&seen, |i| [92].get(i).copied()), 0);
        assert_eq!(resume(&seen, |_| None), 0);
    }
    #[test]
    fn partial_updates_keep_the_original_budgets_on_small_maps() {
        let mut updates = vec![];
        let next = partial_pass(1, 10, || 3, |i| updates.push(i));
        assert_eq!(updates, [1, 2, 0, 1, 2, 0, 1, 2, 0, 1]);
        assert_eq!(next, 2);
        let left = Cell::new(2);
        assert_eq!(
            partial_pass(0, 64, || left.get(), |_| left.set(left.get() - 1)),
            1
        );
    }
}
