//! Appearance overrides affect only mesh instances. Source materials are also
//! used by ordinary actors, the profile preview and dropped equipment.
use super::*;
use bevy::light::NotShadowCaster;
use std::collections::HashMap;

type Key = (AssetId<StandardMaterial>, u8);

#[derive(Default)]
pub struct Camouflage {
    surfaces: HashMap<Key, Handle<StandardMaterial>>,
    prior: HashMap<Entity, Key>,
    active: HashMap<Entity, Key>,
}

impl Camouflage {
    pub fn begin(&mut self, materials: &Assets<StandardMaterial>) {
        std::mem::swap(&mut self.prior, &mut self.active);
        self.active.clear();
        self.surfaces.retain(|(id, _), _| materials.contains(*id));
    }
    pub fn apply(
        &mut self,
        cmd: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
        target: (Entity, &Handle<Mesh>, &Handle<StandardMaterial>),
        level: u8,
        fin: bool,
    ) {
        let (entity, mesh, original) = target;
        let key = (original.id(), level.min(2));
        let handle = if level == 0 {
            if !self.prior.contains_key(&entity) {
                return;
            }
            original.clone()
        } else {
            self.active.insert(entity, key);
            if self.prior.get(&entity) == Some(&key) {
                return;
            }
            self.surfaces
                .entry(key)
                .or_insert_with(|| {
                    let mut surface = materials.get(original).cloned().unwrap_or_default();
                    surface.alpha_mode = AlphaMode::Blend;
                    surface
                        .base_color
                        .set_alpha(if level == 1 { 0.64 } else { 0.18 });
                    materials.add(surface)
                })
                .clone()
        };
        // Keep translucent actors out of solid shadow maps and Solari's
        // opaque instance list. Its update filter watches Mesh3d changes.
        let mut row = cmd.entity(entity);
        row.insert((Mesh3d(mesh.clone()), MeshMaterial3d(handle)));
        if level != 0 || fin {
            row.insert(NotShadowCaster);
        } else {
            row.remove::<NotShadowCaster>();
        }
    }
}

impl Cast {
    pub fn camouflage(
        &self,
        cmd: &mut Commands,
        materials: &mut Assets<StandardMaterial>,
        cache: &mut Camouflage,
        level: u8,
    ) {
        let row = &self.rows[self.next - 1];
        let Some(body) = &self.bodies[row.race] else {
            return;
        };
        let source = row
            .color
            .and_then(|c| body.teams.get(&c))
            .map_or(&body.mat, |coat| &coat.material);
        cache.apply(cmd, materials, (row.e, &row.mesh, source), level, false);
        if let (Some(layer), Some(fur)) = (&row.fur, &body.fur) {
            cache.apply(
                cmd,
                materials,
                (layer.entity, &layer.mesh, &fur.material),
                level,
                true,
            );
        }
    }
}

// Stock skin textures store surface gloss in alpha. The importer's PBR
// conversion already copied it to roughness. It must not become opacity.
pub(super) fn skin(mut image: Image) -> Image {
    if let Some(data) = image.data.as_mut() {
        for pixel in data.as_chunks_mut::<4>().0 {
            pixel[3] = 255;
        }
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gloss_does_not_become_alpha() {
        let raw = ::image::RgbaImage::from_pixel(4, 4, ::image::Rgba([12, 23, 34, 7]));
        let tex = skin(detail::image(raw, true));
        assert!(
            tex.data
                .unwrap()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|v| *v == [12, 23, 34, 255])
        );
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_camouflage_is_shared_and_reversible_on_all_layers() {
        let mut world = World::new();
        let mut cast = Cast::default();
        let mut items = crate::items::Objects::default();
        let mut cache = Camouflage::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut images = Assets::default();
        let mut state = Snapshot::new(Mode::Deathmatch, 1, Arena::training());
        let mut a = Actor::new(1, false, V::ZERO, Race::Rabbit);
        a.armor = 10;
        a.gear = Gear::Dagger;
        state.items = vec![(V::ZERO, Gear::Dagger)];
        for id in 1..=3 {
            state.actors.insert(id, a.clone());
        }
        state
            .rules
            .traits
            .players
            .entry(2)
            .or_default()
            .appearance
            .camo = Some(0);
        let mut original = vec![];
        for level in [0, 1, 2, 2, 0] {
            state.rules.traits.base.appearance.camo = Some(level);
            cast.begin(&mut meshes, &mut materials, &mut images);
            items.begin(&mut meshes, &mut materials, &mut images);
            cache.begin(&materials);
            let costume = cast.dress(&a, None, None, &mut materials, &mut images);
            let mut cmd = world.commands();
            for id in 1..=3 {
                let camo = lichenthrope::traits::resolve(&state, id).appearance.camo;
                let root = Transform::from_xyz(id as f32, 0., 0.);
                assert!(cast.draw(
                    &mut cmd,
                    &mut meshes,
                    &a,
                    root,
                    0.,
                    Context {
                        costume: Some(costume),
                        ..default()
                    }
                ));
                cast.camouflage(&mut cmd, &mut materials, &mut cache, camo);
                items.actor(&mut cmd, &state, id, &a, root, cast.grip());
                items.camouflage(&mut cmd, &mut materials, &mut cache, camo);
            }
            items.map(&mut cmd, &state);
            items.camouflage(&mut cmd, &mut materials, &mut cache, 0);
            cast.finish(&mut cmd);
            items.finish(&mut cmd);
            world.flush();
            let mut ids = vec![];
            let mut count = 0;
            for (mat, shadow) in world
                .query::<(&MeshMaterial3d<StandardMaterial>, Has<NotShadowCaster>)>()
                .iter(&world)
            {
                ids.push(mat.0.id());
                let m = materials.get(&mat.0).unwrap();
                if m.alpha_mode == AlphaMode::Blend {
                    count += 1;
                    assert!(shadow);
                    assert_eq!(m.base_color.alpha(), if level == 1 { 0.64 } else { 0.18 });
                }
            }
            assert_eq!(
                world.get::<NotShadowCaster>(cast.rows[0].e).is_some(),
                level != 0
            );
            assert!(world.get::<NotShadowCaster>(cast.rows[1].e).is_none());
            assert_eq!(ids.len(), 13);
            assert_eq!(count, if level != 0 { 8 } else { 0 });
            assert_eq!(
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(cast.rows[0].e)
                    .unwrap()
                    .0,
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(cast.rows[2].e)
                    .unwrap()
                    .0
            );
            if level == 0 {
                ids.sort();
                if original.is_empty() {
                    original = ids;
                } else {
                    assert_eq!(ids, original);
                }
            }
        }
        assert_eq!(cache.surfaces.len(), 8);
    }
}
