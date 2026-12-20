//! Presentation uses the local installation. No mesh, pose or camera feeds the simulation.
use super::*;
use bevy::light::CascadeShadowConfigBuilder;

const SKY: u32 = 0xbacbde;
const SUN: u32 = 0xfff1d9;

fn rgb(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub fn setup(mut commands: Commands) {
    commands.insert_resource(ClearColor(rgb(SKY)));
    commands.insert_resource(GlobalAmbientLight {
        color: rgb(0xc7dcea),
        brightness: 750.,
        ..default()
    });
    for slot in 0..2 {
        let mut view = commands.spawn((
            Lens(slot),
            Camera {
                order: slot as isize,
                is_active: slot == 0,
                ..default()
            },
            Camera3d::default(),
            Msaa::Sample4,
            DistanceFog {
                color: rgb(SKY),
                falloff: FogFalloff::Linear {
                    start: 28.,
                    end: 190.,
                },
                ..default()
            },
        ));
        if slot == 0 {
            view.insert(IsDefaultUiCamera);
        }
    }
    commands.spawn((
        scene::Sun,
        DirectionalLight {
            illuminance: 19000.,
            shadow_depth_bias: 0.008,
            shadow_normal_bias: 0.65,
            color: rgb(SUN),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(5., 21., 8.).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 6.,
            maximum_distance: 45.,
            ..default()
        }
        .build(),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 5100.,
            shadow_maps_enabled: true,
            color: rgb(0xffd190),
            ..default()
        },
        Transform::from_xyz(-12., 17., -7.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[derive(Component)]
pub struct Still;
#[derive(Component)]
pub struct Lens(pub u32);

fn menu_origin(c: &Client) -> Transform {
    let a = c.home.spawn(1);
    let b = c.home.spawn(2);
    let mut stage = a + (b - a).scale(1, 4);
    stage.y = c.home.floor(stage + V::new(0, M, 0)).unwrap_or(a.y);
    let direction = world(a - b);
    Transform::from_translation(world(stage))
        .with_rotation(Quat::from_rotation_y(direction.x.atan2(direction.z) + 0.32))
}

fn focus(s: &Snapshot, id: Id) -> Vec3 {
    if let Some(body) = s.ragdolls.get(&id) {
        let focus = world(body.joints[lichenthrope::ragdoll::SPINE]);
        let normal = world(s.actors[&id].pos) + Vec3::Y * 1.27;
        let weight = if body.prone.is_some() {
            f32::from(s.actors[&id].stunned) / f32::from(lichenthrope::ragdoll::STAND)
        } else {
            (body.age as f32 / 35.).min(1.)
        };
        return normal.lerp(focus + Vec3::Y * 0.32, weight);
    }
    s.actors
        .get(&id)
        .or_else(|| s.actors.values().next())
        .map(|a| world(a.pos))
        .unwrap_or_default()
        + Vec3::Y * 1.27
}

fn camera(s: &Snapshot, c: &Client, hero: bool, secondary: bool) -> Transform {
    let (id, yaw, pitch) = if secondary {
        (c.partner.unwrap_or(1), c.partner_yaw, c.partner_pitch)
    } else {
        (c.actor, c.orbit, c.pitch)
    };
    if hero {
        let origin = menu_origin(c);
        let aim = origin.transform_point(vec3(-1.02, 0.87, 0.));
        return Transform::from_translation(origin.transform_point(vec3(-1.02, 0.95, 3.05)))
            .looking_at(aim, Vec3::Y);
    }
    if let Some(shot) = story::camera(s) {
        return shot;
    }
    let target = focus(s, id);
    let forward = vec3(yaw.sin(), 0., -yaw.cos());
    let ray = Vec3::Y * pitch.sin() - forward * pitch.cos();
    let mut distance = c.range;
    for b in &s.arena.blocks {
        let min = world(b.min) - Vec3::splat(0.13);
        let max = world(b.max) + Vec3::splat(0.13);
        let enter = (min - target) / ray;
        let exit = (max - target) / ray;
        let near = enter.min(exit).max_element();
        let far = enter.max(exit).min_element();
        if near >= 0. && near <= far && near < distance {
            distance = near.max(0.3);
        }
    }
    Transform::from_translation(target + ray * distance).looking_at(target, Vec3::Y)
}

// Moving between menu, play and replay should not decode the same installed
// scenery again. Check disk metadata only on a map or session transition.
#[derive(Default)]
pub struct SceneCache {
    revision: (u32, Option<usize>),
    source: String,
    stamp: Option<std::time::SystemTime>,
    spawn: V,
    placements: Vec<lichenthrope::model::Placement>,
}
impl SceneCache {
    fn refresh(&mut self, arena: &Arena, revision: (u32, Option<usize>)) -> bool {
        if self.revision == revision && self.placements.len() == arena.placements.len() {
            return false;
        }
        self.revision = revision;
        let stamp = lichenthrope::scenery::asset(&arena.source)
            .and_then(|file| file.metadata().ok()?.modified().ok());
        if self.source == arena.source
            && self.spawn == arena.spawn(1)
            && self.stamp == stamp
            && self.placements == arena.placements
        {
            return false;
        }
        self.source.clone_from(&arena.source);
        self.spawn = arena.spawn(1);
        self.stamp = stamp;
        self.placements.clone_from(&arena.placements);
        true
    }
}
// Absorb short rollback corrections in render space. Compare with the
// expected motion through this frame so ordinary running has no extra delay.
// A death, a teleport or a map transition always snaps to the new pose.
#[derive(Default)]
pub struct Corrections {
    sample: std::collections::BTreeMap<Id, Sample>,
    revisions: (u32, u16, Option<usize>),
    tick: u64,
    rollbacks: u64,
}
struct Sample {
    pos: Vec3,
    vel: Vec3,
    residual: Vec3,
    deaths: u32,
    live: bool,
}
impl Corrections {
    fn update(&mut self, c: &Client, dt: f32) {
        let Match::Peer(link) = &c.session else {
            self.sample.clear();
            return;
        };
        let state = c.state();
        let revisions = (
            c.revision,
            state.game.round,
            state.game.campaign.as_ref().map(|c| c.index),
        );
        let steps = state.tick.saturating_sub(self.tick);
        let rolls = link.rollback().rollbacks;
        if self.revisions != revisions || steps > 16 {
            self.sample.clear();
        }
        self.sample.retain(|id, _| state.actors.contains_key(id));
        for (&id, a) in &state.actors {
            let pos = world(a.pos);
            let mut residual = Vec3::ZERO;
            if let Some(old) = self.sample.get(&id)
                && old.live
                && a.alive()
                && old.deaths == a.deaths
            {
                residual = old.residual;
                if rolls != self.rollbacks {
                    residual += old.pos + old.vel * steps as f32 - pos;
                }
                if residual.length_squared() > 4.0 {
                    residual = Vec3::ZERO;
                }
                residual *= (-dt * 22.).exp();
            }
            self.sample.insert(
                id,
                Sample {
                    pos,
                    vel: world(a.vel),
                    residual,
                    deaths: a.deaths,
                    live: a.alive(),
                },
            );
        }
        self.revisions = revisions;
        self.tick = state.tick;
        self.rollbacks = rolls;
    }
    fn offset(&self, id: Id) -> Vec3 {
        self.sample.get(&id).map_or(Vec3::ZERO, |s| s.residual)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paint(
    mut commands: Commands,
    c: Res<Client>,
    time: Res<Time>,
    mut cache: Local<SceneCache>,
    mut smoothing: Local<Corrections>,
    mut native: Local<crate::characters::Cast>,
    mut objects: Local<crate::items::Objects>,
    mut camo: Local<crate::characters::Camouflage>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    window: Single<&Window>,
    mut lenses: Query<(&Lens, &mut Transform, &mut Camera, &mut Projection)>,
    terrain: Query<Entity, With<Still>>,
) {
    let s = c.state();
    smoothing.update(&c, time.delta_secs());
    let hero = c.screen == Screen::Menu;
    let split = !hero && c.partner.is_some() && c.setup.browser.is_none() && !story::active(s);
    let size = window.physical_size();
    for (lens, mut transform, mut camera_data, mut projection) in &mut lenses {
        let bottom = lens.0 == 1;
        if camera_data.is_active != (split || !bottom) {
            camera_data.is_active = split || !bottom;
        }
        if !camera_data.is_active {
            continue;
        }
        let viewport = split.then(|| bevy::camera::Viewport {
            physical_position: UVec2::new(0, lens.0 * (size.y / 2)),
            physical_size: UVec2::new(size.x, (size.y / 2).max(1)),
            ..default()
        });
        if camera_data
            .viewport
            .as_ref()
            .map(|v| (v.physical_size, v.physical_position))
            != viewport
                .as_ref()
                .map(|v| (v.physical_size, v.physical_position))
        {
            camera_data.viewport = viewport;
        }
        if let Projection::Perspective(lens) = &mut *projection {
            let fov = (!hero)
                .then(|| story::field_of_view(s, size.x as f32 / size.y.max(1) as f32))
                .flatten();
            lens.fov = fov.unwrap_or_else(|| PerspectiveProjection::default().fov);
        }
        *transform = camera(s, &c, hero, bottom);
        let actor = if bottom {
            c.partner.unwrap_or(c.actor)
        } else {
            c.actor
        };
        if !story::active(s) {
            transform.translation += smoothing.offset(actor);
        }
    }

    let scene = (c.revision, s.game.campaign.as_ref().map(|p| p.index));
    let arena = if hero { &c.home } else { &s.arena };
    if cache.refresh(arena, scene) {
        for entity in &terrain {
            commands.entity(entity).despawn();
        }
        if !crate::scene::spawn(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut images,
            arena,
        ) {
            error!("Cannot load environment for {}", arena.name);
        }
    }
    camo.begin(&materials);
    native.begin(&mut meshes, &mut materials, &mut images);
    objects.begin(&mut meshes, &mut materials, &mut images);
    if hero {
        let seat = &c.setup.preset.seats[0];
        let preview = c.setup.profiles.preview(seat);
        let race = if preview.is_some() {
            seat.race
        } else {
            Race::Rabbit
        };
        let mut actor = Actor::new(0, false, c.home.spawn(1), race);
        let color = preview.and_then(|(_, tint)| tint);
        let costume = preview
            .map(|(key, _)| native.dress(&actor, Some(key), color, &mut materials, &mut images));
        actor.grounded = true;
        actor.action = Action::Interact;
        let mut root = menu_origin(&c);
        root.rotate_local_y(-0.64);
        if native.draw(
            &mut commands,
            &mut meshes,
            &actor,
            root,
            time.elapsed_secs(),
            characters::Context {
                costume,
                color,
                ..default()
            },
        ) {
            native.camouflage(&mut commands, &mut materials, &mut camo, 0);
        }
    } else {
        if native.campaign(s, c.revision) {
            objects.chapter(&native, &mut meshes, &mut materials);
        }
        objects.finishes(c.timeline());
        let phase = s.tick as f32 / HZ as f32;
        let speaker = s.game.campaign.as_ref().and_then(|campaign| {
            let line = campaign.progress.line.as_ref()?;
            let script = campaign.chapters.get(campaign.index)?.story.as_ref()?;
            script.actor_id(campaign.index, line.actor)
        });
        for (&id, a) in &s.actors {
            let color = c.timeline().tint(id);
            let outfit = c.timeline().costume(id, a.race);
            let scripted = if outfit.is_none() && color.is_none() {
                native.campaign_outfit(id, a, &mut materials, &mut images)
            } else {
                None
            };
            let costume =
                Some(scripted.map(|p| p.0).unwrap_or_else(|| {
                    native.dress(a, outfit, color, &mut materials, &mut images)
                }));
            let dir = world(a.facing);
            let yaw = dir.x.atan2(dir.z);
            let root = story::placement(s, id).unwrap_or_else(|| {
                Transform::from_translation(world(a.pos) + smoothing.offset(id))
                    .with_rotation(Quat::from_rotation_y(yaw))
            });
            if native.draw(
                &mut commands,
                &mut meshes,
                a,
                root,
                phase + id as f32 * 0.356,
                characters::Context {
                    costume,
                    actor: Some(id),
                    blade: items::carrying_blade(s, id),
                    authored: scripted.map(|p| p.1),
                    speaking: speaker == Some(id),
                    arena: Some(&s.arena),
                    color,
                    armor: s.progression.builds.get(&id).map(|b| b.armor),
                    ragdoll: s.ragdolls.get(&id),
                    story: story::pose(s, id),
                },
            ) {
                let level = lichenthrope::traits::resolve(s, id).appearance.camo;
                native.camouflage(&mut commands, &mut materials, &mut camo, level);
                objects.actor(&mut commands, s, id, a, root, native.grip());
                objects.camouflage(&mut commands, &mut materials, &mut camo, level);
            }
        }
        objects.map(&mut commands, s);
        objects.camouflage(&mut commands, &mut materials, &mut camo, 0);
    }
    native.finish(&mut commands);
    objects.finish(&mut commands);
}

// Static art can extend beyond the rounded collision columns used by the
// simulation. Test the boom against the installed scenery as a final step.
// Global terrain and sky are excluded by size. The terrain is already in the
// deterministic floor query above, and tracing its entire mesh is wasteful.
pub fn clip(
    c: Res<Client>,
    mut cameras: Query<(&Lens, &mut Transform, &Camera)>,
    scenery: Query<&bevy::camera::primitives::Aabb, With<Still>>,
    mut raycast: MeshRayCast,
) {
    use bevy::picking::mesh_picking::ray_cast::RayCastVisibility;
    if c.screen == Screen::Menu || story::camera(c.state()).is_some() {
        return;
    }
    let test = |entity| {
        scenery
            .get(entity)
            .is_ok_and(|aabb| aabb.half_extents.max_element() < 400.)
    };
    let settings = MeshRayCastSettings::default()
        .with_visibility(RayCastVisibility::Any)
        .with_filter(&test);
    for (lens, mut camera, view) in &mut cameras {
        if !view.is_active {
            continue;
        }
        let actor = if lens.0 == 0 {
            c.actor
        } else {
            c.partner.unwrap_or(c.actor)
        };
        let origin = focus(c.state(), actor);
        let ray = Ray3d::new(origin, camera.back());
        if let Some((_, hit)) = raycast.cast_ray(ray, &settings).first()
            && hit.distance < camera.translation.distance(origin) + 0.16
        {
            camera.translation = origin + ray.direction.as_vec3() * (hit.distance - 0.16).max(0.22);
        }
    }
}
