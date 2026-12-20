//! Match creation extracts numeric combat parameters from installed files.
//! Nothing in the simulation consults the filesystem, including on a miss.
use super::{Roots, attr, fixed, read};
use crate::model::{Attack, Gear, M};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::path::Path;

fn span(tag: &BytesStart<'_>) -> Option<[i32; 2]> {
    let value = |k| {
        let v = fixed(&attr(tag, k)?)?;
        (0..=M * 10).contains(&v).then_some((v * 1000 + M / 2) / M)
    };
    let (l, h) = (value("min")?, value("max")?);
    (l <= h).then_some([l, h])
}

fn one(roots: &Roots, name: &str, gear: Gear, reach: i32) -> Option<Attack> {
    let path = roots.find(&format!("Data/Attacks/{name}.xml"), ".xml")?;
    let bytes = read(&path, 128 * 1024).ok()?;
    let mut xml = Reader::from_reader(&bytes[..]);
    let mut entry = Attack {
        name: name.into(),
        gear,
        reach,
        ..Default::default()
    };
    loop {
        match xml.read_event().ok()? {
            Event::Start(t) | Event::Empty(t) => match t.name().as_ref() {
                b"animations" => {
                    let rel = attr(&t, "unblocked")?;
                    let base = Path::new(&rel).file_stem()?.to_str()?;
                    let file = roots.find(&format!("Data/Animations/{base}.anm"), ".anm")?;
                    let (impact, duration) = crate::animation::timing(&file)?;
                    if impact > duration || duration > 1200 {
                        return None;
                    }
                    entry.clip = base.strip_prefix("r_").unwrap_or(base).into();
                    entry.impact = impact;
                    entry.duration = duration;
                }
                b"damage" => entry.blunt = span(&t)?,
                b"sharp_damage" => entry.sharp = span(&t)?,
                b"block_damage" => entry.pressure = span(&t)?,
                b"force" => entry.force = attr(&t, "val")?.parse::<u32>().ok()?.min(100000),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    (!entry.clip.is_empty()).then_some(entry)
}
pub(super) fn read_set(roots: &Roots) -> Vec<Attack> {
    use Gear::*;
    [
        ("frontkick", Empty, 190),
        ("jab", Empty, 133),
        ("spinkick", Empty, 203),
        ("roundhouse", Empty, 184),
        ("lowkick", Empty, 162),
        ("legcannon", Empty, 238),
        ("knifeslash", Dagger, 165),
        ("knifebackslash", Dagger, 155),
        ("smallswordslashleft", Sword, 228),
        ("smallswordslashright", Sword, 228),
        ("smallswordthrust", Sword, 242),
        ("staffslash", Staff, 250),
        ("staffslashclose", Staff, 185),
        ("staffstab", Staff, 275),
        ("staffsweep", Staff, 253),
        ("spearslash", Spear, 264),
        ("spearslashclose", Spear, 185),
        ("spearstab", Spear, 295),
        ("spearsweep", Spear, 261),
    ]
    .into_iter()
    .filter_map(|(name, gear, range)| one(roots, name, gear, range))
    .collect()
}
