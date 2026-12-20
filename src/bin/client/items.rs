//! Stock equipment drawn from the player's installation. Handles and grip
//! transforms never enter the simulation or the network stream.
use super::*;
use std::{collections::BTreeMap, f32::consts::FRAC_PI_2};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Prop {
    Knife,
    Staff,
    Sword,
    Spear,
    Blade,
    Banner(Team),
    Pole,
    Finish(&'static str),
    Armor((u8, usize)),
    Story(&'static str, [u8; 3]),
}
enum Placement {
    Held(Transform),
    Fallback(Vec3, Vec3),
    Loose(Vec3, Vec3),
}
#[derive(Default)]
pub struct Objects {
    ready: bool,
    library: BTreeMap<Prop, (Handle<Mesh>, Handle<StandardMaterial>)>,
    instances: Vec<(Entity, Prop, Transform)>,
    used: usize,
    painted: usize,
    finishes: Vec<Option<Prop>>,
    styled_hands: BTreeMap<(Id, u8), u32>,
}

pub fn carrying_blade(s: &Snapshot, id: Id) -> bool {
    matches!(s.mode, Mode::Blade | Mode::Assault)
        && s.game.flags.values().any(|f| f.carrier == Some(id))
}

impl Objects {
    pub fn begin(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) {
        self.used = 0;
        self.painted = 0;
        if self.ready {
            return;
        }
        self.ready = true;
        // Every material uses a common diffuse/normal pair across its
        // pieces. Reuse meshes for mirrored slots and grey variants.
        let mut shared = BTreeMap::<String, Handle<Mesh>>::new();
        for tier in [1, 2, 3, 4] {
            let mut surface = None;
            for slot in 0..9 {
                let dog = characters::METAL[slot];
                let (object, path) = match tier {
                    1 if slot < 3 => continue,
                    1 => (
                        "Gear/rabbit_gear/large_wood_plate".to_owned(),
                        "Gear/rabbit_gear/large_wood_plate".to_owned(),
                    ),
                    2 => (
                        format!("therium/chitinarmour/{}", characters::CHITIN[slot]),
                        format!("Objects/chitinarmour/{}", characters::CHITIN[slot]),
                    ),
                    3 => (
                        format!("Gear/dog_armor/dog_armor_{dog}"),
                        format!("Gear/dog_armor/dog_armor_{dog}"),
                    ),
                    _ => (
                        format!("therium/Gear/dog_armour_grey/dog_armor_{dog}"),
                        format!("Gear/dog_armor/dog_armor_{dog}"),
                    ),
                };
                let key = Prop::Armor((tier, slot));
                let (mesh, mat) = if let Some(mat) = &surface {
                    let mesh = if let Some(mesh) = shared.get(&path) {
                        mesh.clone()
                    } else {
                        let Some(mesh) =
                            lichenthrope::scenery::asset(&format!("Models/{path}.obj"))
                                .and_then(|path| scene::obj(&path, true))
                        else {
                            continue;
                        };
                        meshes.add(mesh)
                    };
                    (mesh, Handle::clone(mat))
                } else {
                    let Some((mesh, mat)) = scene::model(
                        meshes,
                        materials,
                        images,
                        &format!("Data/Objects/{object}.xml"),
                    ) else {
                        continue;
                    };
                    if tier >= 3
                        && let Some(mut surface) = materials.get_mut(&mat)
                    {
                        surface.metallic = 0.38;
                        surface.perceptual_roughness = 0.44;
                    }
                    surface = Some(mat.clone());
                    (mesh, mat)
                };
                shared.insert(path, mesh.clone());
                self.library.insert(key, (mesh, mat));
            }
        }
        for (key, file) in [
            (Prop::Knife, "Weapons/flint_knife"),
            (Prop::Staff, "Weapons/staff_basic"),
            (Prop::Sword, "Weapons/Bastard"),
            (Prop::Spear, "Weapons/DogWeapons/DogSpear"),
            (Prop::Pole, "world_map/flagpole"),
            (Prop::Banner(0), "world_map/flag"),
        ] {
            let object = format!("Data/Objects/{file}.xml");
            let Some((mesh, material)) = scene::model(meshes, materials, images, &object) else {
                warn!("Missing item model {object}");
                continue;
            };
            // The map icons ship with a black tint mask for engine-side tinting.
            match key {
                Prop::Banner(_) => {
                    for (team, color) in [0xc69e5a, 0x318da2, 0xc53822, 0x7855ae, 0x668338]
                        .into_iter()
                        .enumerate()
                    {
                        let mat = materials.add(StandardMaterial {
                            base_color: Color::srgb_u8(
                                (color >> 16) as u8,
                                (color >> 8) as u8,
                                color as u8,
                            ),
                            cull_mode: None,
                            ..default()
                        });
                        self.library
                            .insert(Prop::Banner(team as Team), (mesh.clone(), mat));
                    }
                }
                Prop::Pole => {
                    let mat = materials.add(StandardMaterial {
                        base_color: Color::srgb_u8(86, 61, 39),
                        ..default()
                    });
                    self.library.insert(key, (mesh, mat));
                }
                Prop::Sword => {
                    let mut blade = materials.get(&material).cloned().unwrap_or_default();
                    blade.emissive = LinearRgba::rgb(0.12, 0.68, 2.);
                    self.library
                        .insert(Prop::Blade, (mesh.clone(), materials.add(blade)));
                    self.library.insert(key, (mesh, material));
                }
                _ => {
                    self.library.insert(key, (mesh, material));
                }
            }
        }
        // These share the stock mesh and grip. A few retail materials only
        // ship as converted textures. Missing files retain the original finish.
        for (key, id, object) in [
            (Prop::Knife, "flint_knife_c2", "Weapons/flint_knife_c2"),
            (Prop::Knife, "flint_hand", "Weapons/flint_knife_c2_hand"),
            (
                Prop::Spear,
                "cinder_spear",
                "therium/Weapons/cinderbreathespear",
            ),
        ] {
            let Some((mesh, _)) = self.library.get(&key) else {
                continue;
            };
            let Some((_, material)) = scene::model(
                meshes,
                materials,
                images,
                &format!("Data/Objects/{object}.xml"),
            ) else {
                continue;
            };
            if materials
                .get(&material)
                .is_some_and(|m| m.base_color_texture.is_some())
            {
                self.library
                    .insert(Prop::Finish(id), (mesh.clone(), material));
            }
        }
        for (key, id, color, metal, roughness) in [
            (Prop::Staff, "redwood", [255, 149, 102], 0., 0.54),
            (Prop::Staff, "ebony", [86, 79, 98], 0., 0.32),
            (Prop::Sword, "blue_steel", [133, 180, 255], 0.55, 0.34),
            (Prop::Sword, "bronze", [255, 166, 72], 0.65, 0.29),
        ] {
            let Some((mesh, base)) = self.library.get(&key) else {
                continue;
            };
            let Some(mut material) = materials.get(base).cloned() else {
                continue;
            };
            material.base_color = Color::srgb_u8(color[0], color[1], color[2]);
            material.metallic = metal;
            material.perceptual_roughness = roughness;
            self.library
                .insert(Prop::Finish(id), (mesh.clone(), materials.add(material)));
        }
        let mut seen = std::collections::HashSet::new();
        for (_, mat) in self.library.values() {
            if let Some(handle) = materials
                .get(mat)
                .and_then(|m| m.base_color_texture.as_ref())
                && seen.insert(handle.id())
                && let Some(mut image) = images.get_mut(handle)
                && image.texture_descriptor.format
                    == bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb
                && let Some(bytes) = image.data.as_mut()
            {
                // Gear uses the same diffuse/gloss encoding as the skin.
                for pixel in bytes.as_chunks_mut::<4>().0 {
                    pixel[3] = 255;
                }
            }
        }
    }
    pub fn chapter(
        &mut self,
        cast: &characters::Cast,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        self.library.retain(|k, _| !matches!(k, Prop::Story(..)));
        let mut models = BTreeMap::new();
        for (name, rgb) in cast.models() {
            let key = Prop::Story(name, rgb);
            if self.library.contains_key(&key) {
                continue;
            }
            let wood = name == "large_wood_plate";
            let base = if wood { (1, 3) } else { (3, 0) };
            let Some((template, mat)) = self.library.get(&Prop::Armor(base)) else {
                continue;
            };
            let mesh = models.entry(name).or_insert_with(|| {
                if wood {
                    return Some(template.clone());
                }
                let key = format!("Models/Gear/dog_armor/dog_armor_{name}.obj");
                let path = lichenthrope::scenery::asset(&key)?;
                Some(meshes.add(scene::obj(&path, true)?))
            });
            let Some(mesh) = mesh else {
                continue;
            };
            let mat = if rgb == [255; 3] {
                mat.clone()
            } else {
                let mut surface = materials.get(mat).cloned().unwrap_or_default();
                surface.base_color = Color::srgb_u8(rgb[0], rgb[1], rgb[2]);
                materials.add(surface)
            };
            self.library.insert(key, (mesh.clone(), mat));
        }
    }
    pub fn finishes(&mut self, timeline: &Timeline) {
        // Rebuild on every presentation, even on a seek or a rollback that
        // replaces a purchase at the same serial.
        self.finishes.clear();
        self.finishes.push(None);
        self.styled_hands.clear();
        for (index, item) in timeline.state().progression.weapons.iter().enumerate() {
            let n = index as u32 + 1;
            let finish = timeline
                .finish(n)
                .map(Prop::Finish)
                .filter(|key| self.library.contains_key(key));
            if let Some(slot) = item.held
                && finish.is_some()
            {
                self.styled_hands.insert(slot, n);
            }
            self.finishes.push(finish);
        }
    }
    fn held(&self, id: Id, slot: u8) -> u32 {
        self.styled_hands
            .get(&(id, slot))
            .copied()
            .unwrap_or_default()
    }
    fn render(&mut self, commands: &mut Commands, key: Prop, t: Transform) {
        let Some((mesh, mat)) = self.library.get(&key) else {
            return;
        };
        if let Some((entity, last, pose)) = self.instances.get_mut(self.used) {
            if key != *last {
                commands.entity(*entity).insert(Mesh3d(mesh.clone()));
                // Left/right pieces can share a source surface and an
                // active camouflage material. Keep that override intact.
                if self.library.get(last).is_none_or(|(_, prior)| prior != mat) {
                    commands.entity(*entity).insert(MeshMaterial3d(mat.clone()));
                }
                *last = key;
            }
            if *pose != t {
                commands.entity(*entity).insert(t);
                *pose = t;
            }
        } else {
            let entity = commands
                .spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), t))
                .id();
            self.instances.push((entity, key, t));
        }
        self.used += 1;
    }
    fn weapon(
        &mut self,
        commands: &mut Commands,
        gear: Gear,
        pose: Placement,
        serial: Option<u32>,
    ) {
        // scene::model recenters the OBJ. Restore the original local grip
        // offset only while held, so loose items rotate about their centers.
        let objective = serial.is_none();
        let (key, axis, offset) = match gear {
            Gear::Empty => return,
            Gear::Dagger => (Prop::Knife, Vec3::Y, 0.115),
            Gear::Staff => (Prop::Staff, Vec3::Z, 0.097),
            Gear::Spear => (Prop::Spear, Vec3::Y, 0.094),
            Gear::Sword => (
                if objective { Prop::Blade } else { Prop::Sword },
                Vec3::Z,
                0.401,
            ),
        };
        let mut t = match pose {
            Placement::Held(t) => t,
            Placement::Loose(anchor, direction) | Placement::Fallback(anchor, direction) => {
                let dir = direction.try_normalize().unwrap_or(Vec3::Z);
                Transform::from_translation(anchor)
                    .with_rotation(Quat::from_rotation_arc(axis, dir))
            }
        };
        if !matches!(pose, Placement::Loose(..)) {
            t.translation += t.rotation * axis * offset;
        }
        let key = serial
            .and_then(|n| self.finishes.get(n as usize).copied().flatten())
            .unwrap_or(key);
        self.render(commands, key, t);
    }
    pub fn actor(
        &mut self,
        commands: &mut Commands,
        s: &Snapshot,
        id: Id,
        a: &Actor,
        root: Transform,
        grip: Option<&crate::characters::Grips>,
    ) {
        // Armor follows the simulated skeleton on fallen actors.
        if let Some(g) = grip {
            for &(name, color, pose) in &g.authored {
                self.render(commands, Prop::Story(name, color), pose);
            }
            for &(tier, slot, pose) in &g.armor {
                self.render(commands, Prop::Armor((tier, slot)), pose);
            }
        }
        if !a.alive() {
            return;
        }
        // Each occupied slot gets its own instance even when the active hand is empty.
        if let Some(g) = grip {
            self.weapon(
                commands,
                a.reserve[0],
                g.mounted[1].map(Placement::Held).unwrap_or_else(|| {
                    Placement::Fallback(g.offhand, root.rotation * vec3(0.25, 0.43, 0.8))
                }),
                Some(self.held(id, 1)),
            );
            for (i, side) in [-1., 1.].into_iter().enumerate() {
                let direction = g.pelvis * vec3(side * 0.11, -0.84, -0.54);
                self.weapon(
                    commands,
                    a.reserve[1 + i],
                    g.mounted[i + 2]
                        .map(Placement::Held)
                        .unwrap_or(Placement::Fallback(g.belt[i], direction)),
                    Some(self.held(id, 2 + i as u8)),
                );
            }
        }
        let objective = carrying_blade(s, id);
        if a.gear == Gear::Empty && !objective {
            return;
        }
        let origin = grip
            .map(|g| g.hand)
            .unwrap_or_else(|| root.transform_point(vec3(-0.36, 0.84, 0.33)));
        let axis = match a.action {
            Action::Strike | Action::Throw => vec3(-0.07, 0.18, 1.),
            Action::Guard => vec3(0.25, 0.95, 0.19),
            _ => vec3(-0.31, 0.58, 0.78),
        };
        // The long-item poses already animate both palms. Align the visible
        // shaft with those points when they form a usable grip.
        let axis = if !objective
            && matches!(a.gear, Gear::Staff | Gear::Spear)
            && let Some(g) = grip
            && g.hand.distance_squared(g.offhand) > 0.02
        {
            g.offhand - g.hand
        } else {
            root.rotation * axis
        };
        self.weapon(
            commands,
            if objective { Gear::Sword } else { a.gear },
            grip.and_then(|g| if objective { g.blade } else { g.mounted[0] })
                .map(Placement::Held)
                .unwrap_or(Placement::Fallback(origin, axis)),
            (!objective).then(|| self.held(id, 0)),
        );
    }
    // Called after each actor, then after world items. A recycled instance
    // can change from a worn item to a loose item without changing its mesh.
    pub fn camouflage(
        &mut self,
        cmd: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
        cache: &mut characters::Camouflage,
        level: u8,
    ) {
        for &(entity, key, _) in &self.instances[self.painted..self.used] {
            let (mesh, mat) = &self.library[&key];
            let objective = matches!(key, Prop::Blade | Prop::Pole | Prop::Banner(_));
            cache.apply(
                cmd,
                materials,
                (entity, mesh, mat),
                if objective { 0 } else { level },
                false,
            );
        }
        self.painted = self.used;
    }
    pub fn map(&mut self, commands: &mut Commands, s: &Snapshot) {
        for (i, (p, gear)) in s.items.iter().enumerate() {
            let center = world(*p) + Vec3::Y * 0.046;
            self.weapon(
                commands,
                *gear,
                Placement::Loose(center, Vec3::X),
                Some(s.progression.floor.get(&i).copied().unwrap_or_default()),
            );
        }
        for p in &s.projectiles {
            self.weapon(
                commands,
                p.gear,
                Placement::Loose(world(p.pos), world(p.vel)),
                Some(p.serial),
            );
        }
        for (&team, flag) in &s.game.flags {
            if matches!(s.mode, Mode::Assault | Mode::Blade) {
                if flag.carrier.is_none() {
                    self.weapon(
                        commands,
                        Gear::Sword,
                        Placement::Loose(world(flag.pos) + Vec3::Y * 0.48, Vec3::NEG_Y),
                        None,
                    );
                }
                continue;
            }
            let base = if let Some(a) = flag.carrier.and_then(|id| s.actors.get(&id)) {
                let f = world(a.facing);
                let mut t = Transform::from_translation(world(a.pos))
                    .with_rotation(Quat::from_rotation_y(f.x.atan2(f.z)));
                t.translation = t.transform_point(vec3(0.185, 0.67, -0.215));
                t.rotate_local_x(-0.16);
                t.scale = Vec3::splat(0.65);
                t
            } else {
                Transform::from_translation(world(flag.pos))
            };
            let mut pole = base.mul_transform(Transform::from_xyz(0., 1.475, 0.));
            let mut cloth = base.mul_transform(Transform::from_xyz(0.468, 2.568, -0.07));
            if flag.dropped && flag.carrier.is_none() {
                // A fallen standard lies along the ground.
                let q = Quat::from_rotation_x(FRAC_PI_2);
                for t in [&mut pole, &mut cloth] {
                    t.translation =
                        base.translation + q * (t.translation - base.translation) + Vec3::Y * 0.07;
                    t.rotation = q * t.rotation;
                }
            }
            self.render(commands, Prop::Pole, pole);
            self.render(
                commands,
                Prop::Banner(if team > 4 { 0 } else { team }),
                cloth,
            );
        }
    }
    pub fn finish(&mut self, commands: &mut Commands) {
        for (entity, _, _) in self.instances.drain(self.used..) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_styles_have_thumbnails_and_keep_the_original_gear_mesh() {
        let mut items = Objects::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut images = Assets::default();
        items.begin(&mut meshes, &mut materials, &mut images);
        for c in lichenthrope::cosmetics::COLLECTIONS {
            for l in c.looks {
                assert!(
                    scene::texture(
                        &mut images,
                        &format!("Data/UI/spawner/thumbs/{}.png", l.thumb)
                    )
                    .is_some(),
                    "Missing {}",
                    l.thumb
                );
            }
            if let lichenthrope::cosmetics::Category::Finish(gear) = c.category {
                let prop = match gear {
                    Gear::Empty => unreachable!(),
                    Gear::Dagger => Prop::Knife,
                    Gear::Staff => Prop::Staff,
                    Gear::Sword => Prop::Sword,
                    Gear::Spear => Prop::Spear,
                };
                let stock = &items.library[&prop];
                for l in &c.looks[1..] {
                    let alt = items
                        .library
                        .get(&Prop::Finish(l.id))
                        .unwrap_or_else(|| panic!("Missing {}", l.id));
                    assert_eq!(alt.0, stock.0);
                    assert_ne!(alt.1, stock.1);
                    assert!(materials.get(&alt.1).unwrap().base_color_texture.is_some());
                }
            }
        }
        // One player bought three copies. One changed hands, one was thrown
        // and one is beside an identical unowned item on the ground.
        let mut s = Snapshot::new(Mode::Deathmatch, 0, Arena::training());
        s.progression.weapons.resize(3, default());
        for item in &mut s.progression.weapons {
            item.buyer = 1;
            item.gear = Gear::Spear;
        }
        s.progression.weapons[0].held = Some((2, 0));
        s.actors.get_mut(&2).unwrap().gear = Gear::Spear;
        s.items = vec![(V::ZERO, Gear::Spear); 2];
        s.progression.floor.insert(1, 3);
        s.projectiles.push(lichenthrope::model::Projectile {
            owner: 2,
            gear: Gear::Spear,
            serial: 2,
            vel: V::ZERO,
            pos: V::ZERO,
            ttl: 20,
        });
        let mut t = Timeline::new(s);
        let style = serde_json::from_str(r#"{"spear":"cinder_spear"}"#).unwrap();
        t.annotate_styles([1; 16], BTreeMap::new(), BTreeMap::from([(1, style)]));
        items.finishes(&t);
        let s = t.state();
        let mut world = World::new();
        let mut commands = world.commands();
        items.actor(
            &mut commands,
            s,
            2,
            &s.actors[&2],
            Transform::IDENTITY,
            None,
        );
        items.map(&mut commands, s);
        let painted = Prop::Finish("cinder_spear");
        assert!(
            items
                .instances
                .iter()
                .map(|i| i.1)
                .eq([painted, Prop::Spear, painted, painted])
        );
    }
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_armor_materials_survive_articulation_without_losing_slots() {
        let mut world = World::new();
        let mut items = Objects::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut images = Assets::default();
        let mut cast = characters::Cast::default();
        let mut state = Snapshot::new(Mode::Deathmatch, 0, Arena::training());
        state.arena.rigs = lichenthrope::scenery::default_arena().unwrap().rigs;
        let root = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI));
        for race in [Race::Mouse, Race::Rabbit, Race::Cat, Race::Dog, Race::Wolf] {
            let mut actor = Actor::new(1, false, V::ZERO, race);
            actor.hp = 0;
            state.actors.insert(1, actor.clone());
            lichenthrope::ragdoll::advance(&mut state, true, false);
            for _ in 0..150 {
                lichenthrope::ragdoll::advance(&mut state, false, false);
            }
            for tier in [1, 2, 3, 4] {
                let mut armor = [tier; 9];
                if tier == 1 {
                    armor[..3].fill(0)
                }
                cast.begin(&mut meshes, &mut materials, &mut images);
                items.begin(&mut meshes, &mut materials, &mut images);
                let mut commands = world.commands();
                let context = characters::Context {
                    armor: Some(armor),
                    ragdoll: state.ragdolls.get(&1),
                    ..default()
                };
                assert!(cast.draw(&mut commands, &mut meshes, &actor, root, 1., context));
                items.actor(&mut commands, &state, 1, &actor, root, cast.grip());
                items.finish(&mut commands);
                cast.finish(&mut commands);
                world.flush();
                let grip = cast.grip().unwrap();
                let expected = if tier == 1 { 6 } else { 9 };
                assert_eq!(grip.armor.len(), expected, "{race:?} {tier}");
                assert_eq!(items.instances.len(), expected, "{race:?} {tier}");
                for (&(material, slot, pose), (_, asset, placed)) in
                    grip.armor.iter().zip(&items.instances)
                {
                    assert_eq!(material, tier);
                    assert!(matches!(asset,Prop::Armor((t,s)) if *t==tier && *s==slot));
                    assert_eq!(pose, *placed);
                    assert!(pose.rotation.is_normalized() && pose.translation.is_finite());
                    if matches!(slot, 3 | 4) {
                        let palm = if slot == 3 { grip.offhand } else { grip.hand };
                        assert!(
                            pose.translation.distance(palm) < 0.55,
                            "{race:?} tier {tier} slot {slot} wrist {pose:?} palm {palm:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_armor_follows_each_species_and_clears() {
        let mut world = World::new();
        let mut items = Objects::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut images = Assets::default();
        let mut cast = characters::Cast::default();
        let state = Snapshot::new(Mode::Deathmatch, 0, Arena::training());
        let root = Transform::from_xyz(14., 48., -92.).with_rotation(Quat::from_rotation_y(1.7));
        for race in [Race::Rabbit, Race::Mouse, Race::Cat, Race::Dog, Race::Wolf] {
            let mut actor = Actor::new(1, false, V::ZERO, race);
            actor.grounded = true;
            let mut last = None;
            for (level, action) in [
                (1, Action::Idle),
                (4, Action::Idle),
                (8, Action::Idle),
                (8, Action::Guard),
                (8, Action::Dodge),
                (8, Action::Strike),
                (8, Action::Idle),
                (0, Action::Idle),
            ] {
                actor.armor = level * 10;
                actor.action = action;
                actor.cooldown = 19;

                cast.begin(&mut meshes, &mut materials, &mut images);
                items.begin(&mut meshes, &mut materials, &mut images);
                let mut commands = world.commands();
                assert!(cast.draw(&mut commands, &mut meshes, &actor, root, 0.25, default()));
                items.actor(&mut commands, &state, 1, &actor, root, cast.grip());
                items.finish(&mut commands);
                cast.finish(&mut commands);
                world.flush();
                let grip = cast.grip().unwrap();
                if action == Action::Strike {
                    // The next idle frame uses the supine pose.
                    actor.hp = 0;
                    actor.bleed = 0;
                }
                assert_eq!(items.instances.len(), usize::from(level));
                for (i, &(_, key, pose)) in items.instances.iter().enumerate() {
                    assert!(matches!(key, Prop::Armor(_)));
                    assert!(pose.rotation.is_normalized());
                    assert!(pose.translation.distance(root.translation) < 3.);
                    if i < 2 {
                        let palm = if i == 0 { grip.hand } else { grip.offhand };
                        assert!(
                            pose.translation.distance(palm) < 0.42,
                            "{race:?} {action:?} wrist {i}"
                        );
                    }
                }
                if let Some(&(entity, _, pose)) = items.instances.first() {
                    if let Some((prev, old)) = last {
                        assert_eq!(entity, prev);
                        if action == Action::Guard {
                            assert_ne!(pose, old);
                        }
                    }
                    last = Some((entity, pose));
                } else {
                    assert!(world.get_entity(last.unwrap().0).is_err());
                }
            }
        }
    }
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_items_reuse_and_clear_animated_slots() {
        let mut world = World::new();
        let mut items = Objects::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut images = Assets::default();
        let mut cast = crate::characters::Cast::default();
        let state = Snapshot::new(Mode::Deathmatch, 0, Arena::training());
        let mut actor = Actor::new(1, false, V::ZERO, Race::Rabbit);
        actor.reserve = [Gear::Dagger; 3];
        actor.gear = Gear::Dagger;
        let mut previous = None;
        for (action, count) in [
            (Action::Idle, 4),
            (Action::Swap, 4),
            (Action::Drop, 3),
            (Action::Idle, 0),
        ] {
            actor.action = action;
            actor.cooldown = 12;
            if action == Action::Drop {
                actor.gear = Gear::Empty;
            }
            if count == 0 {
                actor.hp = 0;
                actor.bleed = 0;
            }
            cast.begin(&mut meshes, &mut materials, &mut images);
            items.begin(&mut meshes, &mut materials, &mut images);
            let mut commands = world.commands();
            let root = Transform::IDENTITY;
            assert!(cast.draw(&mut commands, &mut meshes, &actor, root, 0.5, default()));
            items.actor(&mut commands, &state, 1, &actor, root, cast.grip());
            items.finish(&mut commands);
            cast.finish(&mut commands);
            world.flush();
            assert_eq!(items.instances.len(), count);
            for (i, (_, _, pose)) in items.instances.iter().enumerate() {
                assert!(pose.translation.is_finite());
                assert!(
                    items.instances[..i]
                        .iter()
                        .all(|(_, _, other)| other.translation.distance(pose.translation) > 0.01)
                );
            }
            if count == 4 {
                let (e, _, tf) = items.instances[0];
                if let Some((old_entity, old_tf)) = previous {
                    assert_eq!(e, old_entity);
                    assert_ne!(tf, old_tf);
                }
                previous = Some((e, tf));
            }
        }
    }
}
