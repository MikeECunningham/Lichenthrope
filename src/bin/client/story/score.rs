//! Load the chapter score from the local installation. Simultaneous stems
//! stay in phase as a dialogue, combat or victory cue changes the active mix.
use super::*;
use bevy::audio::Volume;
use lichenthrope::scenery::asset;
use quick_xml::{Reader, events::Event};

const SAD: i32 = -4;
const CALM: i32 = -3;

#[derive(Default)]
struct Bank {
    songs: BTreeMap<i32, String>,
    victory: String,
    defeat: String,
}

fn tracks(key: &str) -> Option<Bank> {
    if key.is_empty()
        || key.len() > 64
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return None;
    }
    let mut bank = Bank::default();
    let source = match key {
        "arena" => {
            bank.victory = "Sounds/versus/fight_win1_1.wav".into();
            bank.defeat = "Sounds/versus/fight_lose1_1.wav".into();
            "SubArena/layers".into()
        }
        "cats" | "crete" | "slaver" | "rescue" | "swamp" => {
            let prefix = if key == "slaver" { "the_slavers" } else { key };
            bank.victory = format!("Music/{key}_loop/{prefix}_success.wav");
            bank.defeat = format!("Music/{key}_loop/{prefix}_defeat.wav");
            if key == "swamp" {
                "swamp_loop/swamp_layer".into()
            } else {
                format!("{key}_loop/layers")
            }
        }
        _ if key.starts_with("lugaru_") => "lugaru".into(),
        _ => key.to_owned(),
    };
    let file = asset(&format!("Music/{source}.xml"))?;
    if file.metadata().ok()?.len() > 512 * 1024 {
        return None;
    }
    let raw = std::fs::read_to_string(file).ok()?;
    let mut xml = Reader::from_str(&raw);
    loop {
        match xml.read_event().ok()? {
            Event::Empty(t) | Event::Start(t) if t.name().as_ref() == b"Song" => {
                let get = |k: &str| {
                    t.try_get_attribute(k)
                        .ok()
                        .flatten()
                        .and_then(|a| std::str::from_utf8(&a.value).ok().map(str::to_owned))
                };
                let (Some(name), Some(path)) = (get("name"), get("file_path")) else {
                    continue;
                };
                if !path.starts_with("Data/Music/") || !path.to_ascii_lowercase().ends_with(".ogg")
                {
                    continue;
                }
                let n = if let Some((_, suffix)) = name.rsplit_once("_layer_") {
                    suffix.parse::<i32>().ok().filter(|i| (0..=9).contains(i))
                } else if source == "lugaru" {
                    if name == key {
                        Some(1)
                    } else if name == "lugaru_combat" {
                        Some(3)
                    } else {
                        None
                    }
                } else {
                    [
                        ("ambient-tense", 1),
                        ("ambient-happy", CALM),
                        ("combat", 3),
                        ("sad", SAD),
                    ]
                    .into_iter()
                    .find_map(|(suffix, layer)| name.ends_with(suffix).then_some(layer))
                };
                if let Some(n) = n {
                    bank.songs.insert(n, path);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    (!bank.songs.is_empty()).then_some(bank)
}

fn sample(path: &str, audio: &mut Assets<AudioSource>) -> Option<Handle<AudioSource>> {
    let file = asset(path)?;
    if file.metadata().ok()?.len() > 32 << 20 {
        return None;
    }
    let bytes = std::fs::read(file).ok()?;
    if !bytes.starts_with(b"OggS")
        && !(bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE"))
    {
        return None;
    }
    Some(audio.add(AudioSource {
        bytes: bytes.into(),
    }))
}

fn scene(c: &Client) -> Option<(&str, &Progress)> {
    if c.screen == Screen::Menu || c.screenshot.is_some() {
        return None;
    }
    let story = c.state().game.campaign.as_ref()?;
    let key = &story.chapters.get(story.index)?.story.as_ref()?.score;
    (!key.is_empty()).then_some((key, &story.progress))
}

#[derive(Component)]
pub struct Stem {
    i: i32,
    gain: f32,
}
#[derive(Default)]
pub struct Mixer {
    score: String,
    success: Option<Handle<AudioSource>>,
    defeat: Option<Handle<AudioSource>>,
    cursor: Option<(u32, u64)>,
    muted_until: u64,
    fallen: bool,
}
pub fn mix(
    mut commands: Commands,
    c: Res<Client>,
    time: Res<Time>,
    mut audio: ResMut<Assets<AudioSource>>,
    mut mixer: Local<Mixer>,
    mut stems: Query<(Entity, &mut Stem, Option<&mut AudioSink>)>,
) {
    let current = scene(&c);
    let key = current.map(|(key, _)| key).unwrap_or_default();
    if key != mixer.score {
        for (id, ..) in &stems {
            commands.entity(id).despawn()
        }
        *mixer = Mixer {
            score: key.to_owned(),
            ..default()
        };
        let Some(bank) = tracks(key) else { return };
        for (i, path) in bank.songs {
            if let Some(song) = sample(&path, &mut audio) {
                commands.spawn((
                    Stem { i, gain: 0. },
                    AudioPlayer::new(song),
                    PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
                ));
            }
        }
        mixer.success = sample(&bank.victory, &mut audio);
        mixer.defeat = sample(&bank.defeat, &mut audio);
        return;
    }
    let Some((_, p)) = current else { return };
    let s = c.state();
    let fallen = !s
        .actors
        .values()
        .any(|a| a.alive() && !a.bot && a.team == 1);
    if let Some((revision, at)) = mixer.cursor
        && revision == c.revision
        && s.tick >= at
        && s.tick - at < u64::from(HZ)
    {
        let cue = if fallen && !mixer.fallen {
            mixer.defeat.clone()
        } else if p.sting.is_some_and(|t| t > at && t <= s.tick) {
            mixer.success.clone()
        } else {
            None
        };
        if let Some(sound) = cue {
            commands.spawn((
                AudioPlayer::new(sound),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.32)),
            ));
            mixer.muted_until = s.tick.saturating_add(u64::from(HZ) * 5);
        }
    } else {
        mixer.muted_until = 0
    }
    mixer.cursor = Some((c.revision, s.tick));
    mixer.fallen = fallen;
    let combat = s.last_seen.iter().any(|(&(from, to), &at)| {
        s.tick.saturating_sub(at) < u64::from(HZ) * 3
            && s.actors
                .get(&from)
                .is_some_and(|a| a.alive() && a.team != 1)
            && s.actors.get(&to).is_some_and(|a| a.alive() && a.team == 1)
    });
    let active = if fallen {
        SAD
    } else if p.music != -1 {
        p.music
    } else if combat {
        3
    } else if !s.actors.values().any(|a| a.team != 1 && a.alive()) {
        CALM
    } else {
        1
    };
    let paused = c.screen == Screen::Paused || c.paused;
    let target =
        if matches!(active, CALM | 3) && !stems.iter().any(|(_, layer, _)| layer.i == active) {
            1
        } else {
            active
        };
    let blend = (time.delta_secs() * 3.5).clamp(0., 1.);
    for (_, mut layer, sink) in &mut stems {
        let Some(mut sink) = sink else { continue };
        if paused {
            if !sink.is_paused() {
                sink.pause()
            }
            continue;
        }
        if sink.is_paused() {
            sink.play()
        }
        let gain = if target == layer.i && !paused && s.tick >= mixer.muted_until {
            0.24
        } else {
            0.
        };
        layer.gain += (gain - layer.gain) * blend;
        sink.set_volume(Volume::Linear(layer.gain));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the local Overgrowth soundtrack"]
    fn stems_and_cues() {
        let mut audio = Assets::<AudioSource>::default();
        for name in [
            "slaver",
            "swamp",
            "crete",
            "cats",
            "rescue",
            "arena",
            "lugaru_ambient_grass",
            "lugaru_ambient_desert",
            "lugaru_ambient_snow",
            "atense",
            "challengelevel",
            "bancients",
            "bending",
            "empry",
            "prologue",
            "e-a4-a",
            "hub",
            "reaper",
            "Aending",
            "e-a4-a2",
            "spiritual",
            "bboss",
            "bfending",
            "b4b2",
            "folticliff",
        ] {
            let bank = tracks(name).unwrap_or_else(|| panic!("no songs for {name}"));
            assert!(bank.songs.contains_key(&1), "{name}");
            for path in bank
                .songs
                .values()
                .chain([&bank.victory, &bank.defeat])
                .filter(|p| !p.is_empty())
            {
                use bevy::audio::Decodable;
                let handle = sample(path, &mut audio).unwrap_or_else(|| panic!("missing {path}"));
                assert!(
                    audio.get(&handle).unwrap().decoder().next().is_some(),
                    "{path}"
                );
            }
        }
    }
}
