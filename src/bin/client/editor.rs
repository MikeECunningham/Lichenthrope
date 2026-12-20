//! Sandbox authoring is outside simulation time. Applying a draft starts
//! a fresh timeline whose genesis contains the fully resolved map.
use super::*;
use lichenthrope::variant::{self, Preset, Variant};
use overlay::{Ink, WARM, WHITE, rect};
use std::{collections::BTreeMap, path::Path};
const OBJECTS: [(&str, &str); 5] = [
    ("Barrel", "Data/Objects/therium/barrel.xml"),
    (
        "Platform",
        "Data/Objects/Buildings/basics/soft_platform.xml",
    ),
    (
        "Column",
        "Data/Objects/Buildings/Ruins/mysterious/ruin_pillar.xml",
    ),
    (
        "Stone spire",
        "Data/Objects/Environment/Rocks/strata_rocks/strata_rock_pillar.xml",
    ),
    ("Bridge", "Data/Objects/bridge.xml"),
];
const NAMES: [&str; 6] = ["Spawn", "Objective", "Dagger", "Staff", "Sword", "Spear"];

pub struct Draft {
    variant: Variant,
    pick: usize,
    height: i32,
    dist: i32,
    turns: u8,
    size: i32,
    history: Vec<u32>,
    preview: V,
}
impl Draft {
    fn start(c: &Client) -> Result<Self, String> {
        let variant = Variant::reopen(
            &c.state().arena,
            c.state().seed,
            c.setup.preset.map.as_deref().map(Path::new),
        )?;
        Ok(Self {
            variant,
            pick: 0,
            height: 2,
            dist: 4,
            turns: 0,
            size: 4,
            history: Vec::new(),
            preview: V::ZERO,
        })
    }
    fn stamp(&mut self) {
        let id = self.variant.next_id();
        let p = self.preview;
        if let Some((_, key)) = OBJECTS.get(self.pick) {
            self.variant.objects.insert(
                id,
                variant::placement(key, p, self.turns, self.size * M / 4),
            );
        } else {
            match self.pick - OBJECTS.len() {
                0 => {
                    self.variant.spawns.insert(id, p);
                }
                1 => {
                    self.variant.goals.insert(id, p);
                }
                k => {
                    self.variant.pickups.insert(
                        id,
                        (
                            p,
                            [Gear::Dagger, Gear::Staff, Gear::Sword, Gear::Spear][k - 2],
                        ),
                    );
                }
            }
        }
        self.history.push(id)
    }
    fn undo(&mut self) {
        if let Some(id) = self.history.pop() {
            self.variant.objects.remove(&id);
            self.variant.spawns.remove(&id);
            self.variant.goals.remove(&id);
            self.variant.pickups.remove(&id);
        }
    }
    fn apply(&self, c: &mut Client) -> Result<String, String> {
        let mut v = self.variant.clone();
        let folder = Path::new("variants");
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let prefix = Path::new(&v.parent)
            .file_stem()
            .and_then(|p| p.to_str())
            .unwrap_or("sandbox")
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
            .take(32)
            .collect::<String>();
        let (n, file) = (1..)
            .map(|i| (i, folder.join(format!("{prefix}_{i:03}.variant.json"))))
            .find(|(_, p)| !p.exists())
            .unwrap();
        v.name = format!("{} {n:03}", prefix.replace('_', " "));
        let arena = v.build()?;
        let mut preset = c.setup.preset.clone();
        preset.map = None;
        preset.mode = Mode::Sandbox;
        preset.seats.truncate(1);
        let state = preset.build(arena)?;
        v.write(&file)?;
        let path = file.display().to_string();
        preset.map = Some(path.clone());
        c.setup.preset = preset;
        c.setup.maps.clear();
        c.setup.page = 0;
        c.session = Match::Local(Box::new(Timeline::with_seats(state, &c.setup.preset.seats)));
        c.reset_view();
        Ok(format!("Saved {path}"))
    }
    pub fn hud(&self, ink: &mut Ink) {
        let name = OBJECTS
            .get(self.pick)
            .map_or_else(|| NAMES[self.pick - OBJECTS.len()], |v| v.0);
        ink.panel(
            rect(30., 121., 381., 212.),
            Color::srgba(0.06, 0.045, 0.028, 0.93),
        );
        ink.text(47., 134., 26., WARM, "Map variant");
        ink.text(
            47.,
            173.,
            18.,
            WHITE,
            format!("Q / E    {name}      ×{:.2}", self.size as f32 / 4.),
        );
        ink.text(
            47.,
            201.,
            16.,
            WHITE,
            format!(
                "T   Pickups  {:?}       {} added",
                self.variant.preset,
                self.history.len()
            ),
        );
        ink.text(47., 231., 15., WHITE, "Wheel   Range      W / S   Height");
        ink.text(
            47.,
            252.,
            15.,
            WHITE,
            "R   Turn      A / D   Scale      Z   Undo",
        );
        ink.text(47., 273., 15., WHITE, "Click   Place      Esc   Cancel");
        ink.text(47., 298., 16., WARM, "Enter   Save copy and play");
    }
}
pub fn input(
    c: &mut Client,
    k: &ButtonInput<KeyCode>,
    m: &ButtonInput<MouseButton>,
    motion: Vec2,
    wheel: f32,
    time: &Time,
) -> bool {
    use KeyCode::*;
    if c.screen != Screen::Play || c.state().mode != Mode::Sandbox || c.setup.browser.is_some() {
        c.draft = None;
        return false;
    }
    if c.draft.is_none() && k.just_pressed(F4) {
        match Draft::start(c) {
            Ok(d) => c.draft = Some(d),
            Err(e) => c.notify(e, time),
        }
    }
    let Some(mut d) = c.draft.take() else {
        return false;
    };
    if k.just_pressed(Escape) {
        return true;
    }
    if k.just_pressed(Enter) {
        match d.apply(c) {
            Ok(msg) => {
                c.notify(msg, time);
                return true;
            }
            Err(e) => c.notify(e, time),
        }
    }
    c.orbit += motion.x * 0.003;
    c.pitch = (c.pitch + motion.y * 0.002).clamp(-0.2, 1.25);
    let key = |n| i32::from(k.just_pressed(n));
    d.dist = (d.dist + wheel.signum() as i32 * i32::from(wheel != 0.)).clamp(1, 22);
    d.height = (d.height + key(KeyW) - key(KeyS)).clamp(-20, 64);
    d.size = (d.size + key(KeyD) - key(KeyA)).clamp(1, 16);
    d.turns = (d.turns + key(KeyR) as u8) % 4;
    d.pick = (d.pick as i32 + key(KeyE) - key(KeyQ))
        .rem_euclid((OBJECTS.len() + NAMES.len()) as i32) as usize;
    if k.just_pressed(KeyT) {
        d.variant.preset = match d.variant.preset {
            Preset::Original => Preset::Clear,
            Preset::Clear => Preset::Sparse,
            Preset::Sparse => Preset::Original,
        };
    }
    let a = c.state().actors[&c.actor].pos;
    let mut p = a + V::new(
        (c.orbit.sin() * (d.dist * M) as f32) as i32,
        0,
        (-c.orbit.cos() * (d.dist * M) as f32) as i32,
    );
    let snap = |v: i32| (v + M / 4).div_euclid(M / 2) * (M / 2);
    p.x = snap(p.x);
    p.z = snap(p.z);
    p.y = c
        .state()
        .arena
        .floor(p + V::new(0, 2 * M, 0))
        .unwrap_or(a.y)
        + d.height * M / 4;
    d.preview = p;
    if k.just_pressed(KeyZ) || m.just_pressed(MouseButton::Right) {
        d.undo()
    } else if m.just_pressed(MouseButton::Left) {
        d.stamp()
    }
    c.draft = Some(d);
    true
}

#[derive(Default)]
pub struct Gallery {
    models: BTreeMap<String, (Handle<Mesh>, Handle<StandardMaterial>)>,
    entities: Vec<Entity>,
}
pub fn preview(
    c: Res<Client>,
    mut g: Local<Gallery>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut lines: Gizmos,
) {
    let Some(d) = &c.draft else {
        for e in g.entities.drain(..) {
            commands.entity(e).despawn();
        }
        return;
    };
    let mut used = 0usize;
    let current = OBJECTS
        .get(d.pick)
        .map(|&(_, key)| variant::placement(key, d.preview, d.turns, d.size * M / 4));
    for p in current
        .iter()
        .chain(d.history.iter().filter_map(|id| d.variant.objects.get(id)))
    {
        if !g.models.contains_key(&p.asset)
            && let Some(x) = scene::model(&mut meshes, &mut materials, &mut images, &p.asset)
        {
            g.models.insert(p.asset.clone(), x);
        }
        let Some((mesh, mat)) = g.models.get(&p.asset).cloned() else {
            continue;
        };
        let axes = p
            .basis
            .map(|row| Vec3::from_array(row.map(|v| v as f32 / M as f32)));
        let basis = Mat3::from_cols(axes[0], axes[1], axes[2]).transpose();
        let tf = Transform::from_matrix(Mat4::from_mat3_translation(basis, world(p.pos)));
        let bundle = (Mesh3d(mesh), MeshMaterial3d(mat), tf);
        if let Some(&e) = g.entities.get(used) {
            commands.entity(e).insert(bundle);
        } else {
            g.entities.push(commands.spawn(bundle).id())
        }
        used += 1;
    }
    for e in g.entities.drain(used..) {
        commands.entity(e).despawn();
    }
    for (&p, color) in d
        .variant
        .spawns
        .values()
        .map(|p| (p, Color::srgb(0.2, 0.9, 1.0)))
        .chain(
            d.variant
                .goals
                .values()
                .map(|p| (p, Color::srgb(1., 0.3, 0.15))),
        )
        .chain(d.variant.pickups.values().map(|(p, _)| (p, WHITE)))
        .chain([(&d.preview, WARM)])
    {
        let p = world(p);
        lines.circle(
            Isometry3d::new(p, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            0.65,
            color,
        );
        lines.line(p - Vec3::Y, p + Vec3::Y * 2., color);
    }
}
