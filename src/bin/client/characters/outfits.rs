//! Presentation-only wardrobe. The local profile table supplies a character
//! key. All model, rig, coat and palette paths come from the installed XML.
use super::*;
use lichenthrope::scenery::asset;
use quick_xml::{Reader, events::Event};

pub(super) struct Appearance {
    pub rig: String,
    pub obj: String,
    pub tex: String,
    pub normal: String,
    pub fins: Option<String>,
    pub mask: Option<(String, u8)>,
    pub morph: Option<String>,
    pub scale: f32,
}

fn relative(path: &str, directory: &str, suffix: &str) -> Option<String> {
    let key = path.trim().strip_prefix(directory)?.strip_suffix(suffix)?;
    key.split('/')
        .all(|p| !p.is_empty() && !matches!(p, "." | "..") && !p.contains(['\\', ':']))
        .then(|| key.to_owned())
}
impl Appearance {
    pub fn default_for(index: usize) -> Self {
        let (rig, obj, tex, scale) = ASSETS[index];
        let mask = match index {
            0 => Some(("rats/rat/rat_m".into(), 2)),
            1 => Some(("IGF_Turner/IGF_Turner_palette".into(), 3)),
            3 => Some(("dogs/dog_soldier_m".into(), 1)),
            _ => None,
        };
        Self {
            rig: rig.into(),
            obj: obj.into(),
            tex: tex.into(),
            scale,
            normal: detail::NORMALS[index].into(),
            fins: (!detail::FINS[index].is_empty()).then(|| detail::FINS[index].into()),
            mask,
            morph: None,
        }
    }

    pub fn installed(key: &str, index: usize) -> Option<Self> {
        if !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return None;
        }
        let source = fs::read_to_string(asset(&format!("Characters/{key}.xml"))?).ok()?;
        let mut reader = Reader::from_str(&source);
        let e = loop {
            match reader.read_event().ok()? {
                Event::Empty(e) | Event::Start(e) if e.name().as_ref() == b"appearance" => break e,
                Event::Eof => return None,
                _ => {}
            }
        };
        let attr = |name: &str| {
            String::from_utf8(e.try_get_attribute(name).ok()??.value.into_owned()).ok()
        };
        let rig = relative(&attr("skeleton")?, "Data/Skeletons/r_", ".xml")?;
        let model = |path: &str| relative(path, "Data/Models/Characters/", ".obj");
        let texture = |path: &str| relative(path, "Data/Textures/Characters/", ".tga");
        let fins = attr("fur").as_deref().and_then(model);
        let morph = attr("morph").as_deref().and_then(model);
        let source = fs::read_to_string(asset(&attr("obj_path")?)?).ok()?;
        let mut reader = Reader::from_str(&source);
        let mut tags = BTreeMap::new();
        loop {
            match reader.read_event().ok()? {
                Event::Start(e)
                    if matches!(
                        e.name().as_ref(),
                        b"Model" | b"ColorMap" | b"NormalMap" | b"PaletteMap"
                    ) =>
                {
                    let name = String::from_utf8(e.name().as_ref().to_vec()).ok()?;
                    let path = reader.read_text(e.name()).ok()?;
                    tags.insert(name, path.decode().ok()?.into_owned());
                }
                Event::Eof => break,
                _ => {}
            }
        }
        let cloth = (0..3).find(|i| attr(&format!("channel_{i}")).as_deref() == Some("cloth"));
        let channels = if key == "turner" {
            3
        } else {
            1 << cloth.unwrap_or(0)
        };
        Some(Self {
            rig,
            obj: model(tags.get("Model")?)?,
            tex: texture(tags.get("ColorMap")?)?,
            normal: texture(tags.get("NormalMap")?)?,
            mask: tags
                .get("PaletteMap")
                .and_then(|p| texture(p))
                .map(|p| (p, channels)),
            fins,
            morph,
            // Clothing must not change gameplay reach or body proportions.
            scale: ASSETS[index].3,
        })
    }
}

impl Cast {
    pub fn dress(
        &mut self,
        a: &Actor,
        key: Option<&'static str>,
        tint: Option<[u8; 3]>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> usize {
        let index = self.costume_index(a, key, materials, images);
        self.outfit(index, palette(a, tint).map(Dye::Team), materials, images);
        index
    }
    pub(super) fn costume_index(
        &mut self,
        a: &Actor,
        key: Option<&'static str>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> usize {
        let base = species(a.race);
        match key {
            None => base,
            Some("turner" | "dog_soldier") => base,
            Some(key) => *self.costumes.entry((base, key)).or_insert_with(|| {
                let loaded = lichenthrope::scenery::data().and_then(|path| {
                    let appearance = Appearance::installed(key, base)?;
                    Body::load(&path, appearance, images, materials)
                });
                if loaded.is_none() {
                    warn!("Unavailable installed outfit {key}");
                    return base;
                }
                self.bodies.push(loaded);
                self.bodies.len() - 1
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_profile_costumes_load_with_rigs_and_materials() {
        let mut cast = Cast::default();
        let (mut meshes, mut materials, mut images) =
            (Assets::default(), Assets::default(), Assets::default());
        cast.begin(&mut meshes, &mut materials, &mut images);
        for collection in lichenthrope::cosmetics::COLLECTIONS {
            let lichenthrope::cosmetics::Category::Outfit(race) = collection.category else {
                continue;
            };
            let a = Actor::new(1, false, V::ZERO, race);
            for look in collection.looks {
                let key = look.id;
                let appearance =
                    Appearance::installed(key, species(race)).unwrap_or_else(|| panic!("{key}"));
                let i = cast.dress(&a, Some(key), None, &mut materials, &mut images);
                if !matches!(key, "turner" | "dog_soldier") {
                    assert!(i >= ASSETS.len(), "{key}");
                }
                let body = cast.bodies[i].as_ref().unwrap();
                assert_eq!(body.style.tex, appearance.tex);
                assert!(
                    materials
                        .get(&body.mat)
                        .unwrap()
                        .normal_map_texture
                        .is_some(),
                    "{key}"
                );
                assert_eq!(body.fur.is_some(), appearance.fins.is_some(), "{key}");
                let gait = cast.clips["run5"].pose(0.3, &body.bones);
                let mut mesh = body.mesh.clone();
                let offsets = body.morphs.apply([0; 5]);
                assert_eq!(!offsets.is_empty(), appearance.morph.is_some(), "{key}");
                assert!(body.skin(&mut mesh, &gait, &offsets).is_finite(), "{key}");
                let before = cast.bodies.len();
                assert_eq!(
                    i,
                    cast.dress(&a, Some(key), None, &mut materials, &mut images)
                );
                assert_eq!(cast.bodies.len(), before);
            }
        }
    }
}
