//! The chapter interpreter owns actor IDs. Resolve art from the matching
//! level-local object only at chapter boundaries, including replay seeks.
use super::*;
use lichenthrope::{
    campaign::story::Script,
    cosmetics::{COLLECTIONS, Category},
    scenery::asset,
};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

pub type Palette = [[u8; 3]; 5];
const NEUTRAL: Palette = [[255; 3]; 5];
const EXTRAS: &[(&str, Race)] = &[
    ("female_rabbit_1", Race::Rabbit),
    ("female_rabbit_2", Race::Rabbit),
    ("female_rabbit_3", Race::Rabbit),
    ("male_rabbit_1", Race::Rabbit),
    ("male_rabbit_2", Race::Rabbit),
    ("male_rabbit_3", Race::Rabbit),
    ("pale_rabbit_civ", Race::Rabbit),
    ("lt_dog_big", Race::Dog),
];

#[derive(Clone)]
struct Entry {
    key: &'static str,
    race: Race,
    colors: Palette,
    pieces: Vec<campaign_gear::Piece>,
}

#[derive(Default)]
pub(super) struct Chapter {
    revision: Option<(u32, usize)>,
    looks: BTreeMap<Id, Entry>,
}
fn actor(file: &str) -> Option<Entry> {
    let path = asset(file)?;
    if path.metadata().ok()?.len() > 1 << 20 {
        return None;
    }
    let raw = fs::read_to_string(path).ok()?;
    let mut reader = Reader::from_str(&raw);
    loop {
        match reader.read_event().ok()? {
            Event::Start(e) if e.name().as_ref() == b"Character" => {
                let key = reader.read_text(e.name()).ok()?;
                let name = key.decode().ok()?;
                let key = name
                    .trim()
                    .strip_prefix("Data/Characters/")?
                    .strip_suffix(".xml")?;
                let key = if key == "base_guard" { "guard" } else { key };
                let choice = COLLECTIONS
                    .iter()
                    .find_map(|c| {
                        let Category::Outfit(race) = c.category else {
                            return None;
                        };
                        c.looks.iter().find(|l| l.id == key).map(|l| (l.id, race))
                    })
                    .or_else(|| EXTRAS.iter().copied().find(|(k, _)| *k == key))?;
                return Some(Entry {
                    key: choice.0,
                    race: choice.1,
                    colors: NEUTRAL,
                    pieces: vec![],
                });
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}
pub(super) fn attr(e: &BytesStart<'_>, name: &str) -> Option<String> {
    String::from_utf8(e.try_get_attribute(name).ok()??.value.into_owned()).ok()
}
fn tint(e: &BytesStart<'_>) -> Option<(usize, [u8; 3])> {
    let channel = attr(e, "channel")?.parse().ok()?;
    let f = |name| {
        let v = attr(e, name)?.parse::<f32>().ok()?;
        v.is_finite()
            .then(|| (v.clamp(0., 1.) * 255.).round() as u8)
    };
    Some((channel, [f("red")?, f("green")?, f("blue")?]))
}
fn load(source: &str, index: usize, script: &Script) -> Option<BTreeMap<Id, Entry>> {
    let path = asset(source)?;
    if path.metadata().ok()?.len() > 64 << 20 {
        return None;
    }
    let raw = fs::read(path).ok()?;
    let mut reader = Reader::from_reader(raw.as_slice());
    reader.config_mut().expand_empty_elements = true;
    let mut active = None;
    let mut out = BTreeMap::new();
    let mut files = BTreeMap::new();
    let mut groups = 0usize;
    let mut anchors = std::collections::VecDeque::<Vec<Anchor>>::new();
    let mut ratio = 1.;
    loop {
        match reader.read_event().ok()? {
            Event::Start(e) if e.name().as_ref() == b"ActorObject" => {
                active = None;
                anchors.clear();
                groups = 0;
                ratio = attr(&e, "s0")
                    .and_then(|v| v.parse::<f32>().ok())
                    .filter(|v| v.is_finite() && *v > 0.25 && *v < 4.)
                    .unwrap_or(1.);
                if let Some(key) = attr(&e, "id").and_then(|k| k.parse().ok())
                    && let Some(id) = script.actor_id(index, key)
                    && let Some(file) = attr(&e, "type_file")
                    && let Some(appearance) =
                        files.entry(file).or_insert_with_key(|k| actor(k)).clone()
                {
                    active = Some(id);
                    out.insert(id, appearance);
                }
            }
            Event::End(e) if e.name().as_ref() == b"ActorObject" => active = None,
            Event::Start(e) if active.is_some() && e.name().as_ref() == b"EnvObjectAttachment" => {
                anchors.push_back(vec![])
            }
            Event::Start(e) if active.is_some() && e.name().as_ref() == b"BoneConnect" => {
                if let Some(slots) = anchors.back_mut()
                    && let Some(anchor) = campaign_gear::anchor(&e)
                {
                    slots.push(anchor);
                }
            }
            // Groups are single children. Their nested props lack individual
            // bone transforms and must not shift the following plate indices.
            Event::Start(e)
                if active.is_some() && matches!(e.name().as_ref(), b"Group" | b"Prefab") =>
            {
                if groups == 0 {
                    anchors.pop_front();
                }
                groups += 1;
            }
            Event::End(e) if matches!(e.name().as_ref(), b"Group" | b"Prefab") => {
                groups = groups.saturating_sub(1)
            }
            Event::Start(e)
                if active.is_some() && groups == 0 && e.name().as_ref() == b"EnvObject" =>
            {
                if let Some(attached) = anchors.pop_front()
                    && let Some(piece) = campaign_gear::parse(&e, attached, ratio)
                    && let Some(entry) = active.and_then(|id| out.get_mut(&id))
                {
                    entry.pieces.push(piece);
                }
            }
            Event::Start(e) if e.name().as_ref() == b"Color" => {
                if let Some(entry) = active.and_then(|i| out.get_mut(&i))
                    && let Some((slot, rgb)) = tint(&e)
                    && let Some(dst) = entry.colors.get_mut(slot)
                {
                    *dst = rgb;
                }
            }
            Event::Eof => return Some(out),
            _ => {}
        }
    }
}
impl Chapter {
    pub(super) fn equipment(&self, id: Option<Id>, race: Race) -> &[campaign_gear::Piece] {
        id.and_then(|id| self.looks.get(&id))
            .filter(|look| look.race == race)
            .map_or(&[], |look| look.pieces.as_slice())
    }
}
impl Cast {
    pub fn models(&self) -> impl Iterator<Item = (&'static str, [u8; 3])> + '_ {
        self.chapter
            .looks
            .values()
            .flat_map(|entry| entry.pieces.iter().map(|piece| (piece.name, piece.color)))
    }
    pub fn campaign(&mut self, s: &Snapshot, revision: u32) -> bool {
        let next = s.game.campaign.as_ref().map(|book| (revision, book.index));
        if next == self.chapter.revision {
            return false;
        }
        self.chapter.revision = next;
        self.chapter.looks = s
            .game
            .campaign
            .as_ref()
            .and_then(|book| {
                let script = book.chapters.get(book.index)?.story.as_ref()?;
                load(&s.arena.source, book.index, script)
            })
            .unwrap_or_default();
        for body in self.bodies.iter_mut().flatten() {
            body.teams.retain(|k, _| matches!(k, Dye::Team(_)));
        }
        true
    }

    pub fn campaign_outfit(
        &mut self,
        id: Id,
        a: &Actor,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Option<(usize, Palette)> {
        let look = self.chapter.looks.get(&id)?;
        if look.race != a.race {
            return None;
        }
        let colors = look.colors;
        let index = self.costume_index(a, Some(look.key), materials, images);
        self.outfit(index, Some(Dye::Scripted(colors)), materials, images);
        Some((index, colors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_dog_fort_armor_follows_getup_and_yields_to_upgrades() {
        let mut script = Script::default();
        let actor = Actor::new(2, true, V::ZERO, Race::Dog);
        script.people.insert(2123, actor.clone());
        let mut cast = Cast::default();
        cast.chapter.looks = load("Levels/og_story/09_Dog_Fort_Rescue.xml", 0, &script).unwrap();
        let id = script.actor_id(0, 2123).unwrap();
        let pieces = cast.chapter.equipment(Some(id), Race::Dog);
        assert!(
            pieces
                .iter()
                .any(|p| p.name == "breastplate" && p.slot == 0)
        );
        let count = pieces.len();
        let chest = pieces.iter().filter(|p| p.slot == 0).count();
        assert!(count > 5 && count > chest);
        let mut state = Snapshot::new(Mode::Deathmatch, 44, Arena::training());
        state.actors.clear();
        let mut falling = actor.clone();
        falling.stunned = rag::KNOCKDOWN;
        state.actors.insert(id, falling.clone());
        for _ in 0..140 {
            rag::advance(&mut state, false, false);
        }
        let mut world = World::new();
        let (mut meshes, mut materials, mut images) =
            (Assets::default(), Assets::default(), Assets::default());
        let mut items = crate::items::Objects::default();
        items.begin(&mut meshes, &mut materials, &mut images);
        items.chapter(&cast, &mut meshes, &mut materials);
        let mut first = None;
        for pass in 0..3 {
            cast.begin(&mut meshes, &mut materials, &mut images);
            let (costume, colors) = cast
                .campaign_outfit(id, &actor, &mut materials, &mut images)
                .unwrap();
            let mut commands = world.commands();
            let context = Context {
                actor: Some(id),
                costume: Some(costume),
                authored: Some(colors),
                armor: if pass == 2 {
                    Some([2, 0, 0, 0, 0, 0, 0, 0, 0])
                } else {
                    None
                },
                ragdoll: if pass == 0 {
                    None
                } else {
                    state.ragdolls.get(&id)
                },
                ..default()
            };
            let current = if pass == 0 { &actor } else { &falling };
            assert!(cast.draw(
                &mut commands,
                &mut meshes,
                current,
                Transform::IDENTITY,
                0.,
                context
            ));
            let grip = cast.grip().unwrap();
            let expected = if pass == 2 { count - chest } else { count };
            assert_eq!(grip.authored.len(), expected);
            assert_eq!(grip.armor.len(), usize::from(pass == 2));
            let chest = grip
                .authored
                .iter()
                .find(|(name, _, _)| *name == "breastplate");
            if pass == 0 {
                first = Some(chest.unwrap().2);
            } else if pass == 1 {
                assert_ne!(first.unwrap(), chest.unwrap().2);
            } else {
                assert!(chest.is_none());
            }
            for (_, _, p) in &grip.authored {
                assert!(p.translation.length() < 3. && p.rotation.is_finite());
            }
            items.begin(&mut meshes, &mut materials, &mut images);
            items.actor(
                &mut commands,
                &state,
                id,
                current,
                Transform::IDENTITY,
                cast.grip(),
            );
            items.finish(&mut commands);
            cast.finish(&mut commands);
            world.flush();
            let visible = world.query::<&Mesh3d>().iter(&world).count();
            assert_eq!(
                visible,
                expected
                    + usize::from(pass == 2)
                    + 1
                    + usize::from(cast.bodies[costume].as_ref().unwrap().fur.is_some())
            );
        }
    }

    #[test]
    fn scripted_dye_preserves_gloss_and_all_five_palette_channels() {
        let source = DyeSource {
            channels: 1,
            texture: ::image::RgbaImage::from_pixel(5, 1, ::image::Rgba([255, 255, 255, 119])),
            mask: ::image::RgbaImage::from_fn(5, 1, |x, _| {
                ::image::Rgba(std::array::from_fn(
                    |i| if i == x as usize { 255 } else { 0 },
                ))
            }),
        };
        let colors = [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 255, 0],
            [0, 255, 255],
        ];
        let image = source.bake(Dye::Scripted(colors)).unwrap();
        let data = image.data.as_deref().unwrap();
        for (pixel, expected) in data.as_chunks::<4>().0.iter().zip(colors) {
            assert_eq!(&pixel[..3], &expected);
            assert_eq!(pixel[3], 119);
        }
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_campaign_cast_uses_authored_rigs_and_palettes() {
        let manifest = asset("Mods/wolfire_overgrowth_campaign/mod.xml").unwrap();
        let s = lichenthrope::campaign::load(&manifest, 72, 0, 0).unwrap();
        let mut cast = Cast::default();
        cast.campaign(&s, 1);
        let mut plates = 0;
        let mut seen = std::collections::BTreeSet::new();
        for (index, chapter) in s
            .game
            .campaign
            .as_ref()
            .unwrap()
            .chapters
            .iter()
            .enumerate()
        {
            let script = chapter.story.as_ref().unwrap();
            let cast = load(&chapter.arena.source, index, script).unwrap();
            for (&key, person) in &script.people {
                let id = script.actor_id(index, key).unwrap();
                let actor = cast
                    .get(&id)
                    .unwrap_or_else(|| panic!("{} missing actor {key}", chapter.id));
                for piece in &actor.pieces {
                    plates += 1;
                    if seen.insert(piece.name) && piece.name != campaign_gear::WOOD {
                        let file = format!("Models/Gear/dog_armor/dog_armor_{}.obj", piece.name);
                        assert!(asset(&file).is_some(), "{file}");
                    }
                    assert!(piece.slot < 9 && !piece.plate.anchors.is_empty());
                }
                assert_eq!(
                    person.race, actor.race,
                    "{} actor {key} {}",
                    chapter.id, actor.key
                );
            }
        }
        assert!(
            plates > 500 && seen.len() > 10,
            "{plates} attachments, {seen:?}"
        );
        assert!(
            cast.chapter
                .looks
                .values()
                .any(|entry| entry.colors != NEUTRAL)
        );
        let mut images = Assets::default();
        let mut materials = Assets::default();
        for &(k, race) in EXTRAS {
            let spec =
                Appearance::installed(k, species(race)).unwrap_or_else(|| panic!("{k} appearance"));
            let body = Body::load(
                &lichenthrope::scenery::data().unwrap(),
                spec,
                &mut images,
                &mut materials,
            )
            .unwrap_or_else(|| panic!("{k} animated rig"));
            assert!(!body.verts.is_empty());
        }
        cast.campaign(&Snapshot::new(Mode::Deathmatch, 1, Arena::training()), 2);
        assert!(cast.chapter.looks.is_empty());
    }
}
