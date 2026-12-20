//! Shots and dialogue use the same script cursor as replays and rollback.
//! Visuals and sound react to the simulation cursor without controlling it.
#[path = "story/lessons.rs"]
mod lessons;
#[path = "story/score.rs"]
pub mod score;
use super::*;
use lichenthrope::campaign::story::Progress;
use overlay::{BACK, FOG, Ink, WARM, WHITE, rect};

fn active_progress(s: &Snapshot) -> Option<&Progress> {
    if s.progression.until.is_some() {
        return None;
    }
    let p = &s.game.campaign.as_ref()?.progress;
    p.line.as_ref()?;
    Some(p)
}

pub fn active(s: &Snapshot) -> bool {
    active_progress(s).is_some()
}

pub fn camera(s: &Snapshot) -> Option<Transform> {
    let shot = active_progress(s)?.shot?;
    let rot = world(shot.angles);
    Some(
        Transform::from_translation(world(shot.eye)).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            rot.y.to_radians(),
            rot.x.to_radians(),
            rot.z.to_radians(),
        )),
    )
}

pub fn field_of_view(s: &Snapshot, aspect: f32) -> Option<f32> {
    let horizontal = (active_progress(s)?.shot?.fov as f32 / M as f32)
        .clamp(5., 150.)
        .to_radians();
    let vertical = 2. * ((horizontal * 0.5).tan() / aspect.max(0.1)).atan();
    Some(vertical.max(horizontal * 0.75))
}

pub fn placement(s: &Snapshot, id: Id) -> Option<Transform> {
    let pose = active_progress(s)?.stage.get(&id)?;
    // MovementObject positions are at the waist. Render rigs stand on a
    // foot origin, while raw shot coordinates stay clear of grid rounding.
    Some(
        Transform::from_translation(world(pose.position?) - Vec3::Y * 0.93).with_rotation(
            Quat::from_rotation_y((pose.yaw as f32 / M as f32).to_radians()),
        ),
    )
}

pub fn pose(s: &Snapshot, id: Id) -> Option<(&str, f32)> {
    let pose = active_progress(s)?.stage.get(&id)?;
    (!pose.clip.is_empty()).then_some((
        pose.clip.as_str(),
        s.tick.saturating_sub(pose.at) as f32 / HZ as f32,
    ))
}

fn wrapped(text: &str, width: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    let mut count = 0;
    for word in text.split_whitespace() {
        let n = word.chars().count();
        if count != 0 && count + n + 1 > width {
            rows.push(std::mem::take(&mut row));
            count = 0;
        }
        if count != 0 {
            row.push(' ');
            count += 1;
        }
        row.push_str(word);
        count += n;
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

pub fn paint(ink: &mut Ink, c: &Client, height: f32) -> bool {
    let s = c.state();
    let Some(p) = active_progress(s) else {
        lessons::draw(ink, c, height);
        return false;
    };
    if !matches!(c.screen, Screen::Play | Screen::Replay) {
        return false;
    }
    let line = p.line.as_ref().unwrap();
    let rows = wrapped(&line.text, 83);
    let h = 79. + 27. * rows.len() as f32;
    let y = height - h;
    let tint = line
        .color
        .map(|rgb| {
            let v = world(rgb).clamp(Vec3::splat(0.3), Vec3::ONE);
            Color::srgb(v.x, v.y, v.z)
        })
        .unwrap_or(WARM);
    ink.panel(rect(0., 0., 4000., 48.), BACK);
    ink.text(50., 12., 18., WHITE, &s.arena.name);
    if c.screen == Screen::Play {
        ink.text(
            858.,
            15.,
            15.,
            FOG,
            "E / X    Next line           Shift / B    Skip scene",
        );
    } else {
        ink.text(1028., 15., 15., FOG, "Replay     /     Dialogue");
    }
    ink.panel(rect(0., y, 4000., h), BACK);
    ink.panel(rect(80., y + 20., 3., h - 40.), tint);
    ink.text(105., y + 13., 24., tint, &line.speaker);
    for (i, text) in rows.iter().enumerate() {
        ink.text(106., y + 48. + 27. * i as f32, 22., WHITE, text);
    }
    let elapsed = s.tick.saturating_sub(p.began) as f32;
    let fraction = (elapsed / p.duration.max(1) as f32).clamp(0., 1.);
    ink.panel(rect(0., y - 2., 1280. * fraction, 2.), tint);
    if p.fade && elapsed < 20. {
        ink.panel(
            rect(0., 0., 4000., height),
            Color::srgba(0., 0., 0., 1. - elapsed / 20.),
        );
    }
    true
}

// Dialogue voices in the installed game are two sound groups per speaker,
// one for a new line, one for the short pulses as the character speaks.
// Read the routing table as data. No script is executed by the audio thread.
use std::collections::BTreeMap;
type Route = (u16, bool);
#[derive(Default)]
pub struct Voices {
    groups: Option<BTreeMap<Route, (String, f32)>>,
    sounds: BTreeMap<Route, (Vec<Handle<AudioSource>>, f32)>,
    previous: Option<(u32, u64, u64)>,
}
fn voice_routes(text: &str) -> BTreeMap<Route, (String, f32)> {
    let mut routes = BTreeMap::new();
    let mut active = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with("void PlayLineStartSound(") {
            active = Some(true);
        } else if line.starts_with("void PlayLineContinueSound(") {
            active = Some(false);
        } else if line == "}" {
            active = None;
        } else if let Some(start) = active
            && let Some((num, call)) = line.strip_prefix("case ").and_then(|s| s.split_once(':'))
            && let Ok(id) = num.parse::<u16>()
            && let Some((name, end)) = call
                .trim()
                .strip_prefix("PlaySoundGroup(\"Data/Sounds/")
                .and_then(|s| s.split_once(".xml\""))
            && name.len() <= 150
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'/'))
        {
            let gain = end
                .trim_start_matches(',')
                .trim()
                .split(')')
                .next()
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|g| g.is_finite())
                .unwrap_or(1.);
            routes.insert((id, start), (name.to_owned(), gain.clamp(0., 1.)));
        }
    }
    routes
}

fn read_cue(
    name: &str,
    gain: f32,
    audio: &mut Assets<AudioSource>,
) -> Option<(Vec<Handle<AudioSource>>, f32)> {
    use lichenthrope::scenery::asset;
    use quick_xml::{Reader, events::Event};
    let file = asset(&format!("Sounds/{name}.xml"))?;
    if file.metadata().ok()?.len() > 16384 {
        return None;
    }
    let text = std::fs::read_to_string(file).ok()?;
    let mut reader = Reader::from_str(&text);
    let group = loop {
        match reader.read_event().ok()? {
            Event::Empty(t) | Event::Start(t) if t.name().as_ref() == b"soundgroup" => break t,
            Event::Eof => return None,
            _ => {}
        }
    };
    let attr = |k: &str| {
        group
            .try_get_attribute(k)
            .ok()
            .flatten()
            .and_then(|a| std::str::from_utf8(&a.value).ok().map(str::to_owned))
    };
    let volume = attr("volume")
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|g| g.is_finite())
        .unwrap_or(1.)
        .clamp(0., 1.);
    let count = attr("variants")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1)
        .min(16);
    let sounds = (1..=count)
        .filter_map(|i| {
            let p = asset(&format!("Sounds/{name}_{i}.wav"))?;
            if p.metadata().ok()?.len() > 1 << 20 {
                return None;
            }
            let data = std::fs::read(p).ok()?;
            (data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE"))
                .then(|| audio.add(AudioSource { bytes: data.into() }))
        })
        .collect();
    Some((sounds, volume * gain))
}

pub fn speak(
    mut commands: Commands,
    c: Res<Client>,
    mut audio: ResMut<Assets<AudioSource>>,
    mut voices: Local<Voices>,
) {
    let state = c.state();
    let Some(p) = active_progress(state) else {
        voices.previous = None;
        return;
    };
    if !matches!(c.screen, Screen::Play | Screen::Replay) || c.screenshot.is_some() {
        return;
    }
    let line = p.line.as_ref().unwrap();
    let elapsed = state.tick.saturating_sub(p.began);
    let beat = elapsed / (u64::from(HZ) / 10);
    let stamp = (c.revision, p.began, beat);
    if voices.previous.replace(stamp) == Some(stamp) || beat * 4 >= line.text.chars().count() as u64
    {
        return;
    }
    let route = (line.voice, beat == 0);
    if !voices.sounds.contains_key(&route) {
        let routes = voices.groups.get_or_insert_with(|| {
            lichenthrope::scenery::asset("Scripts/dialogue.as")
                .filter(|p| p.metadata().is_ok_and(|m| m.len() < 1 << 20))
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|s| voice_routes(&s))
                .unwrap_or_default()
        });
        let samples = routes
            .get(&route)
            .and_then(|(name, gain)| read_cue(name, *gain, &mut audio))
            .unwrap_or_default();
        voices.sounds.insert(route, samples);
    }
    let (samples, gain) = &voices.sounds[&route];
    if samples.is_empty() {
        return;
    }
    let i = (lichenthrope::model::rng(state.seed, p.began + beat, line.actor, 407)
        % samples.len() as u64) as usize;
    commands.spawn((
        AudioPlayer::new(samples[i].clone()),
        PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain * 0.48)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed Overgrowth dialogue and sound groups"]
    fn original_dialogue_foley() {
        let path = lichenthrope::scenery::asset("Scripts/dialogue.as").unwrap();
        let routes = voice_routes(&std::fs::read_to_string(path).unwrap());
        assert_eq!(routes.len(), 38);
        let mut assets = Assets::<AudioSource>::default();
        for (name, volume) in routes.values() {
            let (samples, gain) =
                read_cue(name, *volume, &mut assets).unwrap_or_else(|| panic!("missing {name}"));
            assert!(gain > 0. && !samples.is_empty(), "{name}");
            use bevy::audio::Decodable;
            assert!(
                samples
                    .iter()
                    .all(|h| assets.get(h).unwrap().decoder().next().is_some()),
                "{name}"
            );
        }
    }
}
