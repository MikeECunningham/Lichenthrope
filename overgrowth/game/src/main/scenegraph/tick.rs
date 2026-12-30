//! SceneGraph update. Copyright 2022 Wolfire Games LLC, Apache-2.0.
//! A script may change the update list, remove a hotspot or replace a
//! skeleton. Never keep a borrowed element of those lists across a call.
use super::*;
use crate::graphics::frame_timers::zone;
#[cfg(test)]
use std::cell::Cell;

use std::{
    collections::HashSet,
    sync::atomic::{AtomicPtr, Ordering},
};

// A worker takes a rig out of the queue. Nothing on the worker can name
// another actor or a second copy of the same rig. Preserve empty entries:
// their indices determine random streams for all the following characters.
#[derive(Default)]
struct Rigs {
    slots: Vec<AtomicPtr<u8>>,
    seen: HashSet<Ptr>,
}
impl Rigs {
    fn push(&mut self, rig: Ptr) {
        self.slots.push(AtomicPtr::new(rig));
    }

    // Validate *before* detecting duplicates. Only a later, live owner may
    // be valid if a script recycled a rig during the actor pass.
    fn run(&mut self, process: impl Fn(Ptr) + Sync) {
        for slot in &mut self.slots {
            let rig = slot.get_mut();
            if !rig.is_null() && !self.seen.insert(*rig) {
                *rig = NULL;
            }
        }
        self.seen.clear();
        let slots = &self.slots;
        crate::job::simulation(slots.len(), 1, |index| {
            // The task scope publishes the queue and joins before clear.
            // The swap only transfers ownership, even on duplicate dispatch.
            let rig = slots[index].swap(NULL, Ordering::Relaxed);
            if !rig.is_null() {
                process(rig);
            }
        });
        self.slots.clear();
    }
}

struct Pose {
    actor: Ptr,
    id: i32,
}

/// Reusable work queues owned by a single Bevy simulation world. The
/// addresses are transient, never part of a checkpoint or a worker task
/// surviving its scope. The world keeps only the capacities between ticks.
#[derive(Default)]
pub struct SceneWork {
    // Reuse this list after the twist barrier. Worker threads see only
    // the rigs. Actor pointers and script ids remain on the game thread.
    rigs: Rigs,
    poses: Vec<Pose>,
    visited: Vec<Ptr>,
}

impl SceneWork {
    // A previous frame may have unwound during a callback. Clear borrowed
    // identities before each pass, including the first tick after a load.
    fn reset(&mut self) {
        self.poses.clear();
        self.rigs.slots.clear();
        self.rigs.seen.clear();
        self.visited.clear();
    }
}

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

/// Preserve the extra online plant step, including the order in which
/// retiring plants swap out of the update list. Only a legacy state-stream
/// client can also have transform packets queued on otherwise idle meshes.
pub(in crate::main) unsafe fn sync_meshes(
    work: &mut SceneWork,
    scene: Ptr,
    client: bool,
    mut update: impl FnMut(Ptr),
) {
    unsafe {
        let meshes = view::elements::<8>(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES));
        if client {
            for i in 0..meshes.len() {
                update(meshes.get(i).cast::<Ptr>().read());
            }
            return;
        }
        // Impacts register the plant with the scene. Checkpoint restoration
        // reinstates that same list. Snapshot before any updates unlink it.
        // Mesh sync follows the actors and hotspots barrier, including on
        // ticks paused in Controls. Reuse their work lists, never their data.
        let plants = &mut work.visited;
        plants.clear();
        let mut index = 0;
        while let Some(object) = next(scene, index) {
            if ffi::object_get_type(object) == ENV_OBJECT {
                plants.push(object);
            }
            index += 1;
        }
        match plants.as_slice() {
            [] => (),
            [one] => update(*one),
            _ if plants.len() <= 4 => {
                // Walk contiguous pointers only. Never touch each prop's
                // allocation or advance in hash-table or update-list order.
                for i in 0..meshes.len() {
                    let mesh = meshes.get(i).cast::<Ptr>().read();
                    if let Some(at) = plants.iter().position(|&p| p == mesh) {
                        update(plants.swap_remove(at));
                        if plants.is_empty() {
                            break;
                        }
                    }
                }
            }
            _ => {
                // A large collision can wake many plants at once. The set
                // answers membership queries only. Never traverse it for work.
                let awake = &mut work.rigs.seen;
                awake.clear();
                awake.extend(plants.drain(..));
                for i in 0..meshes.len() {
                    let mesh = meshes.get(i).cast::<Ptr>().read();
                    if awake.remove(&mesh) {
                        update(mesh);
                        if awake.is_empty() {
                            break;
                        }
                    }
                }
                awake.clear();
            }
        }
        plants.clear();
    }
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

unsafe fn actors(s: Ptr, dt: f32, jobs: &mut SceneWork, key: Option<(u32, u64)>) {
    unsafe {
        let claims = scavenge::Batch::begin(key);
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
                    jobs.rigs.push(rig);
                }
            }
            if !jobs.rigs.slots.is_empty() {
                let _zone = zone(c"Ragdoll twist bones");
                jobs.rigs
                    .run(|rig| ffi::rigged_object_update_ragdoll_twist_ahead(rig));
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
                crate::random::actor(ffi::object_get_id(actor), false, || {
                    if ffi::movement_object_update_before_pose(actor, dt) {
                        jobs.poses.push(Pose {
                            actor,
                            id: ffi::object_get_id(actor),
                        });
                        jobs.rigs.push(ffi::movement_object_rigged_object(actor));
                    }
                    *actor.add(OBJECT_WALLTIME_LAST_UPDATE).cast::<f32>() =
                        crate::internal::timer::GAME.wall_time.get();
                });
                false
            },
        );
        // Resolve the original ID against the current scene at delivery.
        // A previous grant can synchronously delete or replace a recipient.
        let live = |id, generation| {
            if generation == 0
                || crate::Removals::contains(id)
                || !ffi::scene_graph_does_object_with_id_exist(s, id)
            {
                return None;
            }
            super::actor_by_id(s, id).filter(|actor| actor.addr() == generation)
        };
        claims.finish(
            |id, generation| live(id, generation).is_some(),
            |id, generation| {
                if let Some(actor) = live(id, generation) {
                    crate::objects::movementobject::deliver_gear(actor);
                }
            },
        );

        if jobs.poses.is_empty() {
            return;
        }
        // A preceding actor or a gear grant may have removed another
        // character. Retain the index to keep worker RNG streams stable.
        debug_assert_eq!(jobs.poses.len(), jobs.rigs.slots.len());
        for (job, rig) in jobs.poses.iter().zip(&mut jobs.rigs.slots) {
            let rig = rig.get_mut();
            if !present(s, job.id, job.actor)
                || ffi::movement_object_rigged_object(job.actor) != *rig
            {
                *rig = NULL;
            }
        }
        {
            let _zone = zone(c"Character poses");
            jobs.rigs.run(|rig| ffi::rigged_object_compute_pose(rig));
        }
        // An after-pose script can replace the next actor as well.
        for job in jobs.poses.drain(..) {
            if present(s, job.id, job.actor) {
                crate::random::actor(job.id, true, || {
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

unsafe fn sanity(scene: Ptr, index: u32) {
    unsafe {
        let objects = view::elements::<8>(scene.add(SCENE_GRAPH_OBJECTS));
        let object = objects.get(index.into()).cast::<Ptr>().read();
        let state = crate::dispatch::values::sanity(object);
        (*warnings(scene)).update(state);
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
pub(in crate::main) unsafe fn update(
    buffers: &mut SceneWork,
    key: Option<(u32, u64)>,
    s: Ptr,
    dt: f32,
    time: f32,
) {
    unsafe {
        crate::objects::movementobject::reserve::pump(s);
        crate::objects::riggedobject::preload::pump(s);
        buffers.reset();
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
        actors(s, dt, buffers, key);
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
        crate::graphics::particles::update(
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
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_batch_can_only_write_each_live_rig_once() {
        let mut rigs = Rigs::default();
        let mut data = [0u8; 2];
        let [a, b] = data.each_mut().map(std::ptr::from_mut);
        for p in [a, b, a, NULL, b] {
            rigs.push(p);
        }
        *rigs.slots[0].get_mut() = NULL;
        // SAFETY: both slots belong to data, held exclusively until join.
        rigs.run(|p| unsafe { *p += 1 });
        assert_eq!(data, [1, 1]);
        rigs.push(b);
        rigs.run(|p| unsafe { *p += 1 });
        assert_eq!(data, [1, 2]);
    }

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
