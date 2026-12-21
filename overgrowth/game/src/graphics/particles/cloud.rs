// SPDX-License-Identifier: Apache-2.0
//! Each scene owns its particles. Only ordinary values enter the Bevy world.
//! The decoder and asset handles stay with the owner, including during a
//! map load. A script uses creation IDs, never an Entity or a table index.
#![forbid(unsafe_code)]

use super::model::{self, Draw, Dynamics, Field, Hit, Sample, State};
use crate::movement::Vec3;
use bevy_ecs::prelude::*;
use smallvec::SmallVec;
use std::collections::HashMap;

#[derive(Component)]
struct Particle {
    id: u32,
    slot: usize,
    state: State,
    hit: Hit,
}

#[derive(Component, Default)]
#[component(storage = "SparseSet")]
struct Ribbon {
    to: SmallVec<[Entity; 1]>,
    from: SmallVec<[Entity; 1]>,
    // A decal can still need the final position after the link has died.
    last: Option<Vec3>,
}

#[derive(Component, Default)]
struct Projection {
    sample: Sample,
    distance: f32,
}

struct Slot<M> {
    entity: Entity,
    media: M,
}

pub(super) struct Impact<M> {
    pub media: M,
    pub hit: Hit,
    pub sample: Sample,
    pub velocity: Vec3,
    pub connected: Option<Vec3>,
}

pub(super) struct Sprite<M> {
    pub media: M,
    pub display: Sample,
    pub velocity: Vec3,
    pub connected: bool,
    pub lines: SmallVec<[Vec3; 1]>,
}

struct Ray {
    entity: Entity,
    from: Vec3,
    to: Vec3,
    characters: bool,
    destroy: bool,
    hit: Hit,
}

type Motion = QueryState<(Entity, &'static mut Particle)>;
type Interpolation = QueryState<(&'static Particle, &'static mut Projection)>;

type Sprites = QueryState<(
    Entity,
    &'static Particle,
    &'static Projection,
    Option<&'static Ribbon>,
)>;

pub(super) struct Cloud<M> {
    world: World,
    motion: Motion,
    interpolation: Interpolation,
    sprites: Sprites,
    next: u32,
    ids: HashMap<u32, Entity>,
    // The original reverse update and swap-remove order are observable when
    // a hit creates a new effect. Never derive this order from query iteration.
    slots: Vec<Slot<M>>,
    video: Option<Entity>,
    dynamics: Vec<Dynamics>,
    rays: Vec<Ray>,
    pending: Vec<Entity>,
    draw: Vec<Draw<Sprite<M>>>,
}

impl<M> Default for Cloud<M> {
    fn default() -> Self {
        let mut world = World::new();
        let motion = world.query();
        let interpolation = world.query();
        let sprites = world.query();
        Self {
            world,
            motion,
            interpolation,
            sprites,
            next: 0,
            ids: HashMap::new(),
            slots: Vec::new(),
            video: None,
            dynamics: Vec::new(),
            rays: Vec::new(),
            pending: Vec::new(),
            draw: Vec::new(),
        }
    }
}

impl<M: Clone> Cloud<M> {
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub fn spawn(&mut self, state: State, media: M, video: bool) -> u32 {
        self.next = self.next.wrapping_add(1);
        while self.ids.contains_key(&self.next) {
            self.next = self.next.wrapping_add(1);
        }
        let id = self.next;
        let entity = self
            .world
            .spawn((
                Particle {
                    id,
                    slot: self.slots.len(),
                    state,
                    hit: Hit::default(),
                },
                Projection::default(),
            ))
            .id();
        self.slots.push(Slot { entity, media });
        self.ids.insert(id, entity);
        if video && let Some(old) = self.video.replace(entity) {
            self.remove(old);
        }
        id
    }

    pub fn connect(&mut self, a: u32, b: u32) {
        if let (Some(&a), Some(&b)) = (self.ids.get(&a), self.ids.get(&b)) {
            self.world
                .entity_mut(a)
                .entry::<Ribbon>()
                .or_default()
                .get_mut()
                .to
                .push(b);
            self.world
                .entity_mut(b)
                .entry::<Ribbon>()
                .or_default()
                .get_mut()
                .from
                .push(a);
        }
    }

    pub fn tint(&mut self, id: u32, tint: Vec3) {
        if let Some(&entity) = self.ids.get(&id) {
            let mut particle = self.world.get_mut::<Particle>(entity).unwrap();
            let s = &mut particle.state;
            model::tint(&mut s.current.color, &tint);
            s.previous.color = s.current.color;
        }
    }

    fn remove(&mut self, entity: Entity) {
        let Some(p) = self.world.get::<Particle>(entity) else {
            return;
        };
        let index = p.slot;
        self.ids.remove(&p.id);
        if self.video == Some(entity) {
            self.video = None;
        }
        if let Some(mut ribbon) = self.world.get_mut::<Ribbon>(entity) {
            let links = std::mem::take(&mut *ribbon);
            for other in links.from {
                if let Some(mut r) = self.world.get_mut::<Ribbon>(other) {
                    r.to.retain(|e| *e != entity);
                }
            }
            for other in links.to {
                if let Some(mut r) = self.world.get_mut::<Ribbon>(other) {
                    r.from.retain(|e| *e != entity);
                }
            }
        }
        self.world.despawn(entity);
        let retired = self.slots.swap_remove(index);
        if let Some(moved) = self.slots.get(index) {
            self.world.get_mut::<Particle>(moved.entity).unwrap().slot = index;
        }
        drop(retired);
    }

    /// Advance ordinary particles together. Material properties are sampled
    /// on the owner every tick to keep live asset reloads visible. Video
    /// advances later in the effect pass, in its original position.
    pub fn step(
        &mut self,
        field: Field,
        mut properties: impl FnMut(&M) -> Dynamics,
        trace: impl Fn(bool, Vec3, Vec3) -> Option<(i32, Vec3, Vec3)> + Sync,
    ) -> Vec<Entity> {
        let count = self.slots.len();
        if count == 0 {
            return Vec::new();
        }
        self.world.clear_trackers();
        let video = self.video;
        self.dynamics.clear();
        self.dynamics
            .extend(self.slots.iter().map(|s| properties(&s.media)));
        // The old four-particle grains reserved a numbered submission even
        // though motion itself draws no randomness. Keep subsequent seeds.
        if count > 4 && !crate::job::inside() {
            let _ = crate::random::submission();
        }
        self.integrate(field, parallel(count, 128));
        let dynamics = &self.dynamics;
        self.rays.clear();
        if dynamics.iter().any(|d| d.collision) {
            for (entity, p) in self.motion.iter(&self.world) {
                let d = dynamics[p.slot];
                if d.collision && Some(entity) != video {
                    self.rays.push(Ray {
                        entity,
                        from: p.state.previous.position,
                        to: p.state.current.position,
                        characters: d.characters,
                        destroy: d.destroy,
                        hit: Hit::default(),
                    });
                }
            }
        }
        // Only collision queries use the Bullet-aware workers. The query
        // inputs and results are owned by disjoint chunks through the join.
        crate::job::chunks(&mut self.rays, 4, |rays| {
            for r in rays {
                r.hit = model::cast(r.from, r.to, r.characters, &trace);
            }
        });
        for r in &mut self.rays {
            let mut p = self.world.get_mut::<Particle>(r.entity).unwrap();
            model::resolve(&mut p.state, field.dt, r.destroy, &mut r.hit);
            p.hit = r.hit;
        }
        let mut pending = std::mem::take(&mut self.pending);
        pending.extend(self.slots.iter().rev().map(|s| s.entity));
        pending
    }

    fn integrate(&mut self, field: Field, multi: bool) {
        let video = self.video;
        let dynamics = &self.dynamics;
        let move_one = |(entity, mut p): (Entity, Mut<Particle>)| {
            if Some(entity) != video {
                let d = &dynamics[p.slot];
                model::integrate(&mut p.state, d, field, false);
            }
        };
        if multi {
            self.motion.par_iter_mut(&mut self.world).for_each(move_one);
        } else {
            self.motion.iter_mut(&mut self.world).for_each(move_one);
        }
    }

    pub fn recycle(&mut self, mut order: Vec<Entity>) {
        order.clear();
        self.pending = order;
    }

    pub fn video(&self, entity: Entity) -> Option<M> {
        if self.video != Some(entity) {
            return None;
        }
        let p = self.world.get::<Particle>(entity)?;
        Some(self.slots[p.slot].media.clone())
    }

    pub fn advance_video(
        &mut self,
        entity: Entity,
        end: bool,
        field: Field,
        d: Dynamics,
        trace: impl Fn(bool, Vec3, Vec3) -> Option<(i32, Vec3, Vec3)>,
    ) {
        if self.video != Some(entity) {
            return;
        }
        let mut p = self.world.get_mut::<Particle>(entity).unwrap();
        let s = &mut p.state;
        model::integrate(s, &d, field, end);
        if !end && d.collision {
            let mut hit = model::cast(s.previous.position, s.current.position, d.characters, trace);
            model::resolve(s, field.dt, d.destroy, &mut hit);
            p.hit = hit;
        }
    }

    /// Never hold a component borrow across sound, decal or script calls.
    /// A callback may spawn another particle or replace a playing video.
    pub fn impact(&mut self, entity: Entity) -> Option<Impact<M>> {
        let link = self
            .world
            .get::<Ribbon>(entity)
            .and_then(|r| r.to.first())
            .copied();
        if let Some(target) = link
            && let Some(p) = self.world.get::<Particle>(target)
        {
            let neighbor = p.state.current.position;
            self.world.get_mut::<Ribbon>(entity).unwrap().last = Some(neighbor);
        }
        let mut p = self.world.get_mut::<Particle>(entity)?;
        let hit = std::mem::take(&mut p.hit);
        if !hit.first {
            return None;
        }
        let media = self.slots[p.slot].media.clone();
        let sample = p.state.current;
        let velocity = p.state.velocity;
        let connected = self.world.get::<Ribbon>(entity).and_then(|r| r.last);
        Some(Impact {
            media,
            hit,
            sample,
            velocity,
            connected,
        })
    }

    pub fn expire(&mut self, entity: Entity) {
        if let Some(p) = self.world.get::<Particle>(entity) {
            let now = p.state.current;
            if model::expired(now.size, now.color[3]) {
                self.remove(entity);
            }
        }
    }

    pub fn extract(
        &mut self,
        t: f32,
        camera: Vec3,
        asset: impl Fn(&M) -> i32,
    ) -> Vec<Draw<Sprite<M>>> {
        self.project(t, camera, parallel(self.slots.len(), 1024));
        self.sprites(asset)
    }

    fn project(&mut self, t: f32, camera: Vec3, multi: bool) {
        let project = |(p, mut out): (&Particle, Mut<Projection>)| {
            out.distance = model::interpolate(
                &p.state.previous,
                &p.state.current,
                t,
                &camera,
                &mut out.sample,
            );
        };
        if multi {
            self.interpolation
                .par_iter_mut(&mut self.world)
                .for_each(project);
        } else {
            self.interpolation
                .iter_mut(&mut self.world)
                .for_each(project);
        }
    }

    fn sprites(&mut self, asset: impl Fn(&M) -> i32) -> Vec<Draw<Sprite<M>>> {
        let mut queue = std::mem::take(&mut self.draw);
        queue.reserve(self.slots.len());
        // Material, distance and unique creation ID form a total draw order.
        // Stream the primary data in Bevy's storage order and only perform
        // random lookups for actual links. Most effects are unconnected.
        let sprites = self.sprites.query(&self.world);
        for (entity, p, out, ribbon) in &sprites {
            let slot = &self.slots[p.slot];
            let links = ribbon.map_or(&[][..], |r| r.to.as_slice());
            let mut lines = SmallVec::new();
            for &other in links {
                let Ok((_, end, projection, inverse)) = sprites.get(other) else {
                    continue;
                };
                if p.id < end.id || !inverse.is_some_and(|r| r.to.contains(&entity)) {
                    lines.push(projection.sample.position);
                }
            }
            queue.push(Draw {
                asset: asset(&slot.media),
                id: p.id,
                distance: out.distance,
                particle: Sprite {
                    media: slot.media.clone(),
                    display: out.sample,
                    velocity: p.state.velocity,
                    connected: !links.is_empty(),
                    lines,
                },
            });
        }
        model::sort(&mut queue);
        queue
    }

    pub fn retire_view(&mut self, mut list: Vec<Draw<Sprite<M>>>) {
        list.clear();
        self.draw = list;
    }
}

fn parallel(count: usize, threshold: usize) -> bool {
    count >= threshold
        && crate::job::workers() != 0
        && !crate::job::inside()
        && bevy_tasks::ComputeTaskPool::try_get().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(x: f32) -> State {
        let current = Sample {
            size: 1.,
            color: [1.; 4],
            position: Vec3(x, 0., 0.),
            rotation: 0.,
        };
        State {
            current,
            previous: current,
            initial_size: 1.,
            initial_opacity: 1.,
            velocity: Vec3(1., 0., 0.),
            ..Default::default()
        }
    }

    fn field() -> Field {
        Field {
            dt: 0.125,
            gravity: Vec3(0., -9.81, 0.),
            time: 2.6,
        }
    }

    #[test]
    fn worker_particles_match_serial_projection_after_link_and_slot_reuse() {
        bevy_tasks::ComputeTaskPool::get_or_init(|| {
            bevy_tasks::TaskPoolBuilder::new()
                .num_threads(4)
                .on_thread_spawn(crate::rounding)
                .build()
        });
        let simulate = |multi: bool| {
            let mut cloud = Cloud::default();
            for i in 0..2048 {
                let mut state = sample((i % 37) as f32);
                state.spin = (i % 11) as f32;
                let id = cloud.spawn(state, i % 5, false);
                if i % 19 == 1 {
                    cloud.connect(id - 1, id);
                    cloud.connect(id, id - 1);
                }
            }
            for id in (1..2048).step_by(7) {
                cloud.remove(cloud.ids[&id]);
                cloud.spawn(sample(-3.), 4, false);
            }
            assert!(cloud.world.query::<&Ribbon>().iter(&cloud.world).count() < 256);
            cloud
                .dynamics
                .extend(cloud.slots.iter().map(|slot| Dynamics {
                    inertia: 0.98,
                    gravity: 0.9,
                    wind: slot.media as f32 / 5.,
                    ..Default::default()
                }));
            for _ in 0..4 {
                cloud.integrate(field(), multi);
            }
            cloud.project(0.35, Vec3(2., 1., 3.), multi);
            cloud
                .sprites(|id| *id)
                .into_iter()
                .map(|row| {
                    let s = row.particle;
                    (
                        row.id,
                        row.asset,
                        row.distance.to_bits(),
                        s.display,
                        s.velocity,
                        s.connected,
                        s.lines,
                    )
                })
                .collect::<Vec<_>>()
        };
        let serial = simulate(false);
        assert_eq!(serial.len(), 2048);
        assert_eq!(serial, simulate(true));
    }

    #[test]
    fn reverse_effects_can_replace_movies_without_advancing_any_newborns() {
        let mut cloud = Cloud::default();
        let old = cloud.spawn(sample(0.), "old", true);
        let a = cloud.spawn(sample(1.), "a", false);
        let b = cloud.spawn(sample(2.), "b", false);
        let order = cloud.step(field(), |_| Dynamics::default(), |_, _, _| unreachable!());
        assert_eq!(order, [cloud.ids[&b], cloud.ids[&a], cloud.ids[&old]]);
        let new = cloud.spawn(sample(3.), "new", true);
        assert_eq!(cloud.video(order[2]), None);
        assert!(!cloud.ids.contains_key(&old));
        cloud.expire(order[2]);
        cloud.recycle(order);
        let id = cloud.ids[&new];
        assert_eq!(cloud.video(id), Some("new"));
        assert_eq!(cloud.world.get::<Particle>(id).unwrap().state.age, 0.);
        assert!(
            cloud.slots.iter().enumerate().all(|(i, s)| cloud
                .world
                .get::<Particle>(s.entity)
                .unwrap()
                .slot
                == i)
        );
    }

    #[test]
    fn movie_expiry_cannot_revive_a_sprite_or_emit_a_final_contact() {
        let mut cloud = Cloud::default();
        let movie = cloud.spawn(sample(1.), "movie", true);
        let id = cloud.ids[&movie];
        let d = Dynamics {
            expand: true,
            expansion: 8.,
            collision: true,
            characters: true,
            ..Default::default()
        };
        let order = cloud.step(field(), |_| d, |_, _, _| unreachable!());
        cloud.advance_video(id, true, field(), d, |_, _, _| panic!("expired movie ray"));
        let end = cloud.world.get::<Particle>(id).unwrap().state.current;
        assert_eq!((end.size, end.color[3]), (0., 0.));
        assert!(end.rotation.is_finite());
        assert!(cloud.impact(id).is_none());
        cloud.expire(id);
        cloud.recycle(order);
        assert!(cloud.video.is_none() && cloud.slots.is_empty());
        assert!(cloud.world.get::<Particle>(id).is_none());
    }

    #[test]
    fn ribbons_use_creation_order_and_cleanup_both_directions_on_reuse() {
        let mut cloud = Cloud::default();
        let a = cloud.spawn(sample(1.), 3, false);
        let b = cloud.spawn(sample(2.), 3, false);
        let c = cloud.spawn(sample(3.), 3, false);
        for (x, y) in [(a, b), (b, a), (c, b), (b, b), (999, b)] {
            cloud.connect(x, y);
        }
        cloud.tint(a, Vec3(0.125, 0.25, 0.5));
        let view = cloud.extract(0.8, Vec3::ZERO, |m| *m);
        assert_eq!(view.iter().map(|d| d.id).collect::<Vec<_>>(), [c, b, a]);
        assert_eq!(
            view.iter()
                .map(|d| d.particle.lines.len())
                .collect::<Vec<_>>(),
            [1, 0, 1]
        );
        assert_eq!(view[2].particle.display.color, [0.125, 0.25, 0.5, 1.]);
        cloud.retire_view(view);
        let first = cloud.ids[&a];
        assert!(cloud.impact(first).is_none());
        cloud.remove(cloud.ids[&b]);
        cloud.spawn(sample(5.), 3, false);
        assert_eq!(
            cloud.world.get::<Ribbon>(first).unwrap().last,
            Some(Vec3(2., 0., 0.))
        );
        assert!(
            cloud
                .extract(0., Vec3::ZERO, |m| *m)
                .iter()
                .all(|d| !d.particle.connected)
        );
    }

    #[test]
    fn rays_are_clipped_before_game_thread_effects_and_expiration() {
        let mut cloud = Cloud::default();
        for i in 0..11 {
            cloud.spawn(sample(i as f32), i, false);
        }
        let order = cloud.step(
            field(),
            |_| Dynamics {
                inertia: 1.,
                collision: true,
                characters: true,
                destroy: true,
                ..Default::default()
            },
            |character, from, to| {
                if character {
                    assert_eq!(to.0 - from.0, 0.0625);
                }
                Some((if character { 23 } else { 0 }, (from + to) * 0.5, Vec3::UP))
            },
        );
        for (index, entity) in order.iter().copied().enumerate() {
            let impact = cloud.impact(entity).unwrap();
            assert_eq!(impact.media, 10 - index);
            assert_eq!(impact.hit.character, 23);
            assert!(cloud.impact(entity).is_none());
            cloud.expire(entity);
        }
        assert!(cloud.is_empty() && cloud.ids.is_empty());
    }

    #[test]
    fn one_submission_is_reserved_only_when_the_old_batch_would_split() {
        fn after(count: usize, old: bool) -> i32 {
            crate::random::enter_step(123, 45);
            if old {
                if count > 4 {
                    let _ = crate::random::submission();
                }
            } else {
                let mut cloud = Cloud::default();
                for i in 0..count {
                    cloud.spawn(sample(i as f32), (), false);
                }
                let _ = cloud.step(field(), |_| Dynamics::default(), |_, _, _| unreachable!());
            }
            let next = crate::random::in_range(crate::random::submission(), 1, crate::random::draw);
            crate::random::leave_step();
            next
        }
        for count in [0, 1, 4, 5, 64, 1024] {
            assert_eq!(after(count, false), after(count, true));
        }
    }

    #[test]
    fn shader_layout_must_fit_every_instance() {
        use model::uniform_field;
        assert_eq!(uniform_field(-1, 4, 4096), None);
        assert_eq!(uniform_field(2, 4, 4096), None);
        assert_eq!(uniform_field(1600, 16, 2000), Some(400));
        assert_eq!(uniform_field(1604, 16, 2000), None);
        assert_eq!(uniform_field(0, usize::MAX, 4096), None);
    }
}
