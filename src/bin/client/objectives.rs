//! Presentation-only objective signs. Project both edges of each ribbon
//! onto the installed art once. Claims can change colors without re-tracing.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    camera::primitives::{Aabb, MeshAabb},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
};
use std::{collections::BTreeMap, f32::consts::TAU};

#[derive(Component)]
pub struct Beacon;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Base(Team),
    Zone(usize),
    Loose(Team),
    Pad(usize),
}
#[derive(Clone, Copy, PartialEq)]
struct Site {
    pos: V,
    radius: f32,
    pillar: u8,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
struct Paint {
    owner: Team,
    claimant: Team,
    progress: u8,
    contested: bool,
    danger: bool,
    nearby: bool,
}
fn portion(n: u32, d: u32) -> u8 {
    ((n as u64 * 100) / d.max(1) as u64).min(100) as u8
}
fn sites(s: &Snapshot) -> BTreeMap<Key, (Site, Paint)> {
    let g = &s.game;
    let o = &g.options;
    let mut list = BTreeMap::new();
    let site = |pos, radius| Site {
        pos,
        radius,
        pillar: o.pillar_height,
    };
    match s.mode {
        Mode::Territories | Mode::Hill | Mode::Vip | Mode::Juggernaut => {
            for (i, z) in g.zones.iter().enumerate() {
                if s.mode != Mode::Territories && g.hill != i {
                    continue;
                }
                list.insert(
                    Key::Zone(i),
                    (
                        site(z.pos, 3.),
                        Paint {
                            owner: z.owner,
                            claimant: z.claimant,
                            contested: z.contested,
                            progress: portion(z.ticks, o.capture_ticks),
                            ..default()
                        },
                    ),
                );
            }
        }
        Mode::Ctf | Mode::Assault | Mode::Blade => {
            let flag_radius = if s.mode == Mode::Ctf {
                o.flag_radius.max(1) as f32
            } else {
                1.5
            };
            if s.mode != Mode::Blade {
                for (&owner, &p) in &g.bases {
                    let radius = if s.mode == Mode::Assault {
                        3.
                    } else if g.assignments.get(&owner) == Some(&modes::FlagRole::Defender) {
                        flag_radius
                    } else {
                        o.capture_radius.max(1) as f32
                    };
                    list.insert(
                        Key::Base(owner),
                        (site(p, radius), Paint { owner, ..default() }),
                    );
                }
            }
            for (&side, f) in &g.flags {
                if s.mode == Mode::Assault
                    && let Some(target) = f.armed_at.or(f.arming_at)
                    && let Some((_, ink)) = list.get_mut(&Key::Base(target))
                {
                    if f.armed_at.is_some() {
                        ink.danger = true;
                        ink.claimant = if f.disarming > 0 { target } else { side };
                        ink.progress = if f.disarming > 0 {
                            portion(f.disarming, o.disarm_ticks)
                        } else {
                            portion(f.fuse, o.fuse_ticks)
                        };
                    } else if !ink.danger {
                        ink.claimant = side;
                        ink.progress = portion(f.arming, o.arm_ticks);
                    }
                } else if f.carrier.is_none()
                    && f.momentum.is_none()
                    && (f.dropped || s.mode == Mode::Blade || side == 0)
                {
                    list.insert(
                        Key::Loose(side),
                        (
                            site(f.pos, flag_radius),
                            Paint {
                                owner: side,
                                claimant: side,
                                progress: portion(f.returning, o.flag_return.saturating_mul(256)),
                                ..default()
                            },
                        ),
                    );
                }
            }
        }
        _ => {}
    }
    if !s.rules.traits.powerups.is_empty() {
        let marks = modes::markers(s);
        for (i, p) in s.rules.traits.powerups.iter().enumerate() {
            let owner = p.team.unwrap_or_default();
            if marks
                .iter()
                .any(|(pos, team, name)| *pos == p.pos && *team == owner && name == "Powerup")
            {
                list.insert(
                    Key::Pad(i),
                    (
                        site(p.pos, p.radius.max(1) as f32),
                        Paint { owner, ..default() },
                    ),
                );
            }
        }
    }
    list
}

struct Ray {
    p: Vec3,
    hit: Option<f32>,
    fallback: bool,
}
impl Ray {
    fn new(arena: &Arena, p: Vec3) -> Self {
        // Choose the collision layer nearest this objective, not the roof
        // of a bridge over it or a distant floor at the foot of a cliff.
        let v = (p * M as f32).round().as_ivec3();
        let floor = arena
            .floor(V::new(v.x, v.y.saturating_add(M / 2), v.z))
            .filter(|&y| y > arena.void_y && y.abs_diff(v.y) < (M * 2) as u32);
        let y = floor.map_or(p.y, |f| f as f32 / M as f32);
        Self {
            p: p.with_y(y),
            hit: None,
            fallback: floor.is_some(),
        }
    }
    fn point(&self) -> Option<Vec3> {
        let y = self.hit.or_else(|| self.fallback.then_some(self.p.y))?;
        Some(self.p.with_y(y + 0.043))
    }
}
// Batch the vertical ray tests. Each visible triangle is transformed once,
// even if a dozen control points share a single large terrain patch.
struct Rays {
    rays: Vec<Ray>,
    order: Vec<usize>,
    low: Vec3,
    high: Vec3,
}
impl Rays {
    fn new(rays: Vec<Ray>) -> Self {
        let mut order: Vec<_> = (0..rays.len()).collect();
        order.sort_unstable_by(|&i, &j| rays[i].p.x.total_cmp(&rays[j].p.x));
        let (low, high) = rays
            .iter()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), r| {
                (lo.min(r.p), hi.max(r.p))
            });
        Self {
            rays,
            order,
            low: low - Vec3::Y,
            high: high + Vec3::Y,
        }
    }
    fn overlaps(&self, lo: Vec3, hi: Vec3) -> bool {
        lo.cmple(self.high).all() && hi.cmpge(self.low).all()
    }
    fn test(&mut self, [a, b, c]: [Vec3; 3]) {
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        if !self.overlaps(lo, hi) {
            return;
        }
        let u = b - a;
        let v = c - a;
        let normal = u.cross(v);
        let det = -normal.y;
        if det.abs() < 0.000001 || det * det < 0.20 * normal.length_squared() {
            return;
        }
        let start = self.order.partition_point(|&i| self.rays[i].p.x < lo.x);
        for &i in &self.order[start..] {
            let ray = &mut self.rays[i];
            let p = ray.p;
            if p.x > hi.x {
                break;
            }
            if p.z < lo.z || p.z > hi.z {
                continue;
            }
            let d = (p - a).xz();
            let r = d.perp_dot(v.xz()) / det;
            let t = u.xz().perp_dot(d) / det;
            if r < -0.0001 || t < -0.0001 || r + t > 1.0001 {
                continue;
            }
            let y = a.y + u.y * r + v.y * t;
            let distance = (p.y - y).abs();
            if distance <= 0.95 && ray.hit.is_none_or(|old| distance < (old - p.y).abs()) {
                ray.hit = Some(y);
            }
        }
    }
    fn project(&mut self, mesh: &Mesh, transform: &Transform, bounds: Option<&Aabb>) {
        let matrix = transform.compute_affine();
        if let Some(bb) = bounds.copied().or_else(|| mesh.get_aabb()) {
            let center = matrix.transform_point3(bb.center.into());
            let extent: Vec3 = (matrix.matrix3.abs() * bb.half_extents).into();
            if !self.overlaps(center - extent, center + extent) {
                return;
            }
        }
        if let Ok(tris) = mesh.triangles() {
            for tri in tris {
                self.test(tri.vertices.map(|v| matrix.transform_point3(v)));
            }
        }
    }
}

fn direction(i: usize, n: usize) -> Vec3 {
    let (x, z) = (TAU * i as f32 / n as f32).sin_cos();
    vec3(x, 0., -z)
}
const EDGES: [f32; 6] = [0., 0.036, 0.14, 0.18, 0.30, 0.334];
impl Site {
    fn samples(&self, arena: &Arena, rays: &mut Vec<Ray>) -> usize {
        let start = rays.len();
        let center = world(self.pos);
        rays.push(Ray::new(arena, center));
        let n = (self.radius * 36.).clamp(72., 360.) as usize;
        for i in 0..n {
            let dir = direction(i, n);
            for inset in EDGES {
                rays.push(Ray::new(arena, center + dir * (self.radius - inset)));
            }
        }
        start
    }
}

#[derive(Clone, Copy)]
enum Band {
    Trim,
    Rim(usize),
    Fill(u8),
    Light(f32),
}
#[derive(Default)]
struct Ribbon {
    vertices: Vec<[f32; 3]>,
    indices: Vec<u32>,
    inks: Vec<Band>,
}
impl Ribbon {
    fn strip(&mut self, points: [Vec3; 4], lo: Band, hi: Band) {
        let i = self.vertices.len() as u32;
        self.vertices.extend(points.map(|p| p.to_array()));
        self.inks.extend([lo, lo, hi, hi]);
        self.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
    }
    fn trace(site: Site, samples: &[Ray]) -> Self {
        let mut ribbon = Self::default();
        let origin = world(site.pos);
        let n = (samples.len() - 1) / EDGES.len();
        let point = |i: usize, j: usize| {
            samples[1 + (i % n) * EDGES.len() + j]
                .point()
                .map(|v| v - origin)
        };
        for i in 0..n {
            for (k, ink) in [
                Band::Trim,
                Band::Rim(i),
                Band::Trim,
                Band::Fill((i * 100 / n) as u8),
                Band::Trim,
            ]
            .into_iter()
            .enumerate()
            {
                let (Some(a), Some(b), Some(c), Some(d)) = (
                    point(i, k),
                    point(i + 1, k),
                    point(i, k + 1),
                    point(i + 1, k + 1),
                ) else {
                    continue;
                };
                // Terminate at a step or missing floor. Avoid vertical
                // polygons jumping between the edge of a ledge and the pit.
                if (a.y - b.y).abs().max((c.y - d.y).abs()) > 0.46
                    || (a.y - c.y).abs().max((b.y - d.y).abs()) > 0.25
                {
                    continue;
                }
                ribbon.strip([a, b, c, d], ink, ink);
            }
        }
        if site.pillar > 0 {
            let base = samples[0].point().unwrap_or(origin) - origin;
            let top = Vec3::Y * site.pillar as f32;
            for (width, strength) in [(0.24, 0.09), (0.085, 0.23), (0.025, 0.47)] {
                for i in 0..16 {
                    let a = direction(i, 16) * width;
                    let b = direction(i + 1, 16) * width;
                    ribbon.strip(
                        [
                            base + a,
                            base + b,
                            base + top + 0.45 * a,
                            base + top + 0.45 * b,
                        ],
                        Band::Light(strength),
                        Band::Light(0.),
                    );
                }
            }
        }
        ribbon
    }
    fn make(self, paint: Paint) -> (Mesh, Vec<Band>) {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vec![[0., 1., 0.]; self.vertices.len()],
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.vertices);
        mesh.insert_indices(Indices::U32(self.indices));
        paint.apply(&mut mesh, &self.inks);
        (mesh, self.inks)
    }
}
fn color(team: Team) -> [f32; 3] {
    match team {
        0 => [1., 0.73, 0.26],
        1 => [0.045, 0.66, 1.],
        2 => [1., 0.085, 0.035],
        3 => [0.6, 0.24, 1.],
        4 => [0.27, 1., 0.11],
        _ => {
            let c = Color::hsl((team as f32 * 137.51) % 360., 0.83, 0.62).to_linear();
            [c.red, c.green, c.blue]
        }
    }
}
impl Paint {
    fn apply(self, mesh: &mut Mesh, bands: &[Band]) {
        let base = color(self.owner);
        let fill = color(self.claimant);
        let hot = [1., 0.23, 0.02];
        let colors: Vec<[f32; 4]> = bands
            .iter()
            .map(|&band| {
                let ([r, g, b], a) = match band {
                    Band::Trim => ([0.015, 0.021, 0.026], 0.62),
                    Band::Rim(i) if self.contested && i / 4 % 2 == 0 => (hot, 1.),
                    Band::Rim(i) => (base, if i % 9 == 0 { 0.57 } else { 0.98 }),
                    Band::Fill(i) if self.progress > 0 && i.abs_diff(self.progress) <= 1 => {
                        ([1., 1., 1.], 1.)
                    }
                    Band::Fill(i) if i < self.progress => (fill, 0.98),
                    Band::Fill(_) => (base, 0.15),
                    Band::Light(a) => (
                        if self.danger || self.contested {
                            hot
                        } else {
                            base
                        },
                        if self.nearby { a * 0.18 } else { a },
                    ),
                };
                [r, g, b, a]
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    }
}

struct Sign {
    site: Site,
    paint: Paint,
    mesh: Handle<Mesh>,
    entity: Entity,
    inks: Vec<Band>,
}
#[derive(Default)]
pub struct Cache {
    revision: u32,
    material: Option<Handle<StandardMaterial>>,
    signs: BTreeMap<Key, Sign>,
}

#[allow(clippy::type_complexity)]
pub fn paint(
    mut commands: Commands,
    c: Res<Client>,
    mut cache: Local<Cache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    scene: Query<
        (
            &Mesh3d,
            &Transform,
            &MeshMaterial3d<StandardMaterial>,
            Option<&Aabb>,
        ),
        (With<art::Still>, Without<NotShadowCaster>),
    >,
) {
    let s = c.state();
    let mut desired = if c.screen == Screen::Menu {
        BTreeMap::new()
    } else {
        sites(s)
    };
    // A close pillar can get between the player and the third-person
    // camera. Keep the edge visible but soften the shaft for either seat.
    for (site, paint) in desired.values_mut() {
        paint.nearby = [Some(c.actor), c.partner].into_iter().flatten().any(|id| {
            s.actors
                .get(&id)
                .is_some_and(|a| (world(a.pos) - world(site.pos)).length_squared() < 4.)
        });
    }
    let changed = cache.revision != c.revision;
    cache.revision = c.revision;
    cache.signs.retain(|key, sign| {
        if !changed
            && let Some(&(site, paint)) = desired.get(key)
            && site == sign.site
        {
            desired.remove(key);
            if sign.paint != paint
                && let Some(mut mesh) = meshes.get_mut(&sign.mesh)
            {
                paint.apply(&mut mesh, &sign.inks);
                sign.paint = paint;
            }
            true
        } else {
            commands.entity(sign.entity).despawn();
            false
        }
    });
    if desired.is_empty() {
        return;
    }
    let mut samples = vec![];
    let mut pending = vec![];
    for (k, (site, paint)) in desired {
        let start = site.samples(&s.arena, &mut samples);
        pending.push((k, site, paint, start..samples.len()));
    }
    let mut batch = Rays::new(samples);
    for (shape, tf, mat, bb) in scene.iter() {
        if let Some(mesh) = meshes.get(&shape.0)
            && materials
                .get(&mat.0)
                .is_some_and(|m| m.alpha_mode == AlphaMode::Opaque)
        {
            batch.project(mesh, tf, bb);
        }
    }
    let material = cache
        .material
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                cull_mode: None,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                fog_enabled: false,
                ..default()
            })
        })
        .clone();
    for (key, site, paint, range) in pending {
        let (mesh, inks) = Ribbon::trace(site, &batch.rays[range]).make(paint);
        let mesh = meshes.add(mesh);
        let entity = commands
            .spawn((
                Beacon,
                NotShadowCaster,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(world(site.pos)),
            ))
            .id();
        cache.signs.insert(
            key,
            Sign {
                site,
                paint,
                mesh,
                entity,
                inks,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_tracks_rotated_slope_at_both_edges_and_ignores_overhead_walkway() {
        let arena = Arena::training();
        let site = Site {
            pos: V::ZERO,
            radius: 3.,
            pillar: 0,
        };
        let mut rays = vec![];
        site.samples(&arena, &mut rays);
        let mut batch = Rays::new(rays);
        let mut shape = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        shape.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[-5., 0., -5.], [-5., 0., 5.], [5., 0., -5.], [5., 0., 5.]],
        );
        shape.insert_indices(Indices::U32(vec![0, 1, 2, 1, 3, 2]));
        let angle = 0.15f32;
        let slope = Transform::from_rotation(Quat::from_rotation_z(angle));
        batch.project(&shape, &slope, None);
        batch.project(&shape, &Transform::from_xyz(0., 1.5, 0.), None);
        let ribbon = Ribbon::trace(site, &batch.rays);
        assert_eq!(ribbon.vertices.len(), 108 * 20);
        for [x, y, _] in ribbon.vertices {
            assert!((y - x * angle.tan() - 0.043).abs() < 0.00001);
        }
    }
    #[test]
    fn ribbon_breaks_at_ledges_and_clears_pillar_at_zero() {
        let mut site = Site {
            pos: V::ZERO,
            radius: 3.,
            pillar: 0,
        };
        let mut rays = vec![];
        site.samples(&Arena::training(), &mut rays);
        for ray in &mut rays {
            if ray.p.x > 0. {
                ray.hit = Some(-1.);
            }
        }
        let ribbon = Ribbon::trace(site, &rays);
        assert!(ribbon.vertices.len() < 108 * 20 && ribbon.vertices.len() > 100 * 20);
        for quad in ribbon.vertices.as_chunks::<4>().0 {
            assert!(quad.iter().all(|v| v[1] == quad[0][1]));
        }
        site.pillar = 6;
        assert!(
            Ribbon::trace(site, &rays)
                .vertices
                .iter()
                .any(|v| v[1] >= 6.)
        );
    }
    #[test]
    fn ctf_radii_and_return_progress_follow_ground_state() {
        let mut s = Snapshot::new(Mode::Ctf, 1, Arena::training());
        s.game.options.capture_radius = 5;
        s.game.options.flag_radius = 2;
        s.game.options.flag_return = 120;
        assert_eq!(sites(&s)[&Key::Base(1)].0.radius, 5.);
        let f = s.game.flags.get_mut(&1).unwrap();
        f.dropped = true;
        f.returning = 60 * 256;
        f.momentum = Some(V::ZERO);
        assert!(!sites(&s).contains_key(&Key::Loose(1)));
        s.game.flags.get_mut(&1).unwrap().momentum = None;
        let (site, ink) = sites(&s)[&Key::Loose(1)];
        assert_eq!(site.radius, 2.);
        assert_eq!(ink.progress, 50);
        assert_eq!(ink.owner, 1);
        s.game.assignments.insert(1, modes::FlagRole::Defender);
        assert_eq!(sites(&s)[&Key::Base(1)].0.radius, 2.);
    }
    #[test]
    fn mode_signs_move_owners_and_show_current_capture_state() {
        let mut s = Snapshot::new(Mode::Territories, 1, Arena::training());
        s.game.options.capture_ticks = 200;
        s.game.zones[0].claimant = 2;
        s.game.zones[0].ticks = 74;
        s.game.zones[0].contested = true;
        let ink = sites(&s)[&Key::Zone(0)].1;
        assert!(ink.contested);
        assert_eq!((ink.claimant, ink.progress), (2, 37));
        s.mode = Mode::Hill;
        s.game.hill = 1;
        assert_eq!(sites(&s).len(), 1);
        assert!(sites(&s).contains_key(&Key::Zone(1)));
        let mut s = Snapshot::new(Mode::Assault, 1, Arena::training());
        s.game.options.fuse_ticks = 100;
        let f = s.game.flags.get_mut(&1).unwrap();
        f.armed_at = Some(2);
        f.fuse = 82;
        let ink = sites(&s)[&Key::Base(2)].1;
        assert_eq!((ink.claimant, ink.progress), (1, 82));
        assert!(ink.danger);
        s.game.flags.get_mut(&1).unwrap().disarming = 50;
        s.game.options.disarm_ticks = 200;
        let ink = sites(&s)[&Key::Base(2)].1;
        assert_eq!((ink.claimant, ink.progress), (2, 25));
    }

    #[test]
    fn signs_reuse_their_projection_and_clear_on_menu() {
        let mut app = App::new();
        let mut c = Client::launch(std::iter::empty()).unwrap();
        c.setup.select_mode(Mode::Ctf);
        c.start(Mode::Ctf).unwrap();
        let hash = c.state().hash();
        app.insert_resource(c)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, paint);
        fn instances(app: &mut App) -> Vec<(Entity, AssetId<Mesh>)> {
            let world = app.world_mut();
            world
                .query_filtered::<(Entity, &Mesh3d), With<Beacon>>()
                .iter(world)
                .map(|(e, m)| (e, m.0.id()))
                .collect()
        }
        app.update();
        let first = instances(&mut app);
        assert_eq!(first.len(), 2);
        app.update();
        assert_eq!(first, instances(&mut app));
        assert_eq!(app.world().resource::<Client>().state().hash(), hash);
        app.world_mut().resource_mut::<Client>().screen = Screen::Menu;
        app.update();
        assert!(instances(&mut app).is_empty());
    }
}
