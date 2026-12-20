//! Sound is a consumer, never a replay input or a simulation timer.
use super::{Client, Screen, drive};
use bevy::{audio::Volume, prelude::*};
use lichenthrope::model::{Actor, Id, M, Team, Tick, rng};
use std::collections::BTreeMap;

pub struct Sounds;
impl Plugin for Sounds {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(
            Update,
            (
                play,
                ambience,
                super::story::speak,
                super::story::score::mix,
            )
                .after(drive),
        );
    }
}
#[derive(Resource, Default)]
struct Samples {
    foot: Vec<Handle<AudioSource>>,
    splash: Vec<Handle<AudioSource>>,
    wade: Vec<Handle<AudioSource>>,
    land: Vec<Handle<AudioSource>>,
    hit: Vec<Handle<AudioSource>>,
    gong: Vec<Handle<AudioSource>>,
    swing: Vec<Handle<AudioSource>>,
    block: Vec<Handle<AudioSource>>,
    grip: Vec<Handle<AudioSource>>,
}
fn load(mut commands: Commands, mut audio: ResMut<Assets<AudioSource>>) {
    let dir = lichenthrope::scenery::data();
    let Some(base) = dir else {
        commands.insert_resource(Samples::default());
        return;
    };
    let mut group = |name: &str, count: u32| {
        (1..=count)
            .filter_map(|n| {
                let path = base.join("Sounds").join(if count == 1 {
                    format!("{name}.wav")
                } else {
                    format!("{name}{n}.wav")
                });
                let data = std::fs::read(path).ok()?;
                if !data.starts_with(b"RIFF") || data.get(8..12) != Some(b"WAVE") {
                    return None;
                }
                Some(audio.add(AudioSource { bytes: data.into() }))
            })
            .collect()
    };
    commands.insert_resource(Samples {
        foot: group("Footsteps-Grass", 7),
        splash: group("water_foley/bodyfall_water_", 3),
        wade: group("water_foley/steps_water_", 8),
        land: group("DirtImpact", 5),
        hit: group("FistImpact_", 5),
        gong: group("Gong", 1),
        swing: group("whoosh/hit_whoosh_", 5),
        block: group("hit/hit_block_", 6),
        grip: group("hit/grip_", 5),
    });
}
#[derive(Default)]
struct Listener {
    tick: Tick,
    revision: u32,
    actors: BTreeMap<Id, Actor>,
    scores: BTreeMap<Team, i32>,
    wave: u32,
    round: u16,
}
fn play(mut commands: Commands, c: Res<Client>, samples: Res<Samples>, mut last: Local<Listener>) {
    let s = c.state();
    if s.tick == last.tick {
        return;
    }
    if matches!(c.screen, Screen::Play | Screen::Replay | Screen::Finished)
        && s.tick > last.tick
        && s.tick - last.tick < 24
        && c.revision == last.revision
        && c.screenshot.is_none()
    {
        let mut play = |group: &[Handle<AudioSource>], id: Id, volume: f32| {
            if group.is_empty() {
                return;
            }
            let i = rng(s.seed, s.tick, id, 55) as usize % group.len();
            commands.spawn((
                AudioPlayer::new(group[i].clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
            ));
        };
        if s.game.campaign.is_none()
            && (s.game.round != last.round
                || s.game.wave != last.wave
                || s.game.scores != last.scores && s.tick / 120 != last.tick / 120)
        {
            play(&samples.gong, 0, 0.28);
        }
        let ear = s.actors.get(&c.actor).map(|a| a.pos).unwrap_or_default();
        for (&id, a) in &s.actors {
            let Some(old) = last.actors.get(&id) else {
                continue;
            };
            let gain = 1. / (1. + (a.pos - ear).len() as f32 / (M * 5) as f32);
            if gain < 0.12 {
                continue;
            }
            let wet = |p| {
                s.arena
                    .water
                    .iter()
                    .any(|v| v.depth(p).is_some_and(|d| d > 0))
            };
            if wet(a.pos) && !wet(old.pos) {
                play(&samples.splash, id, gain * 0.5);
            }
            if a.action == lichenthrope::model::Action::Strike && a.cooldown > old.cooldown {
                play(&samples.swing, id, gain * 0.22)
            }
            if a.held_by.is_some() && old.held_by.is_none() {
                play(&samples.grip, id, gain * 0.38)
            }
            if a.guard + 100 < old.guard && a.hp == old.hp && a.bleed == old.bleed {
                play(&samples.block, id, gain * 0.58)
            } else if a.hp < old.hp || a.bleed < old.bleed {
                play(&samples.hit, id, gain * 0.62)
            } else if !old.grounded && a.grounded {
                play(&samples.land, id, gain * 0.48)
            } else if a.alive()
                && a.grounded
                && a.vel.flat().len() > 80
                && (s.tick + id as u64 * 7) / 26 != (last.tick + id as u64 * 7) / 26
            {
                play(
                    if wet(a.pos) {
                        &samples.wade
                    } else {
                        &samples.foot
                    },
                    id,
                    gain * 0.24,
                )
            }
        }
    }
    last.tick = s.tick;
    last.revision = c.revision;
    last.actors.clone_from(&s.actors);
    last.wave = s.game.wave;
    last.round = s.game.round;
    last.scores.clone_from(&s.game.scores);
}

// Authored ambient loops follow the camera through oriented sound zones.
// They never run inside a rollback and are destroyed when the scene changes.
#[derive(Component)]
struct Zone {
    origin: Vec3,
    axes: [Vec3; 3],
    global: bool,
    falloff: f32,
    gain: f32,
}
impl Zone {
    fn volume(&self, p: Vec3) -> f32 {
        if self.global {
            return self.gain;
        }
        let dist = self.axes.iter().fold(0f32, |d, axis| {
            let extent = axis.length();
            d.max((p - self.origin).dot(axis.normalize_or_zero()).abs() - extent * 2.)
        });
        self.gain * (1. - dist / self.falloff).max(0.)
    }
}
#[derive(Default)]
struct Mix {
    key: Option<(u32, String)>,
}
fn zones(text: &str) -> Vec<(String, Zone)> {
    use quick_xml::{Reader, events::Event};
    let mut rdr = Reader::from_str(text);
    let mut out = vec![];
    let mut current = None;
    let mut path = String::new();
    while let Ok(event) = rdr.read_event() {
        match event {
            Event::Empty(t) | Event::Start(t) => {
                let attr = |name: &str| {
                    t.try_get_attribute(name)
                        .ok()
                        .flatten()
                        .map(|v| String::from_utf8_lossy(&v.value).into_owned())
                        .unwrap_or_default()
                };
                if t.name().as_ref() == b"Hotspot"
                    && attr("type_file").ends_with("/ambient_sound.xml")
                    && let Some((center, basis)) = lichenthrope::import::placement(&t)
                {
                    let axes = [0, 1, 2]
                        .map(|i| Vec3::from_array(basis.map(|row| row[i] as f32 / M as f32)));
                    current = Some(Zone {
                        origin: super::world(center),
                        axes,
                        global: false,
                        falloff: 1.,
                        gain: 1.,
                    });
                    path.clear()
                } else if let Some(z) = &mut current
                    && t.name().as_ref() == b"parameter"
                {
                    let val = attr("val");
                    let amount = val
                        .parse::<f32>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .unwrap_or(1.);
                    match attr("name").as_str() {
                        "Sound Path" => path = val,
                        "Fade Distance" => z.falloff = amount.max(0.01),
                        "Gain" => z.gain = amount.clamp(0., 1.),
                        "Global" => z.global = val == "1",
                        _ => (),
                    }
                }
            }
            Event::End(t) if t.name().as_ref() == b"Hotspot" => {
                if let Some(zone) = current.take()
                    && path.starts_with("Data/Sounds/")
                    && path.ends_with(".wav")
                {
                    out.push((std::mem::take(&mut path), zone));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    out
}
fn ambience(
    mut commands: Commands,
    c: Res<Client>,
    mut mixer: Local<Mix>,
    mut audio: ResMut<Assets<AudioSource>>,
    cameras: Query<(&Camera, &Transform), With<super::art::Lens>>,
    mut loops: Query<(Entity, &Zone, Option<&mut AudioSink>)>,
) {
    let key = (c.screen != Screen::Menu && c.screenshot.is_none())
        .then(|| (c.revision, c.state().arena.source.clone()));
    if mixer.key != key {
        for (id, _, _) in &loops {
            commands.entity(id).despawn()
        }
        mixer.key = key;
        let Some((_, name)) = &mixer.key else { return };
        let Some(file) = lichenthrope::scenery::asset(name) else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&file) else {
            return;
        };
        let src = lichenthrope::scenery::AssetsForLevel::new(&file);
        let mut voices = BTreeMap::new();
        for (path, zone) in zones(&text).into_iter().take(24) {
            if !voices.contains_key(&path) {
                let Some(file) = src.get(&path) else { continue };
                if file.metadata().map_or(true, |m| m.len() > 32 * 1024 * 1024) {
                    continue;
                }
                let Ok(data) = std::fs::read(&file) else {
                    continue;
                };
                if data.get(8..12) != Some(b"WAVE") {
                    continue;
                }
                voices.insert(path.clone(), audio.add(AudioSource { bytes: data.into() }));
            }
            commands.spawn((
                zone,
                AudioPlayer::new(voices[&path].clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            ));
        }
    }
    for (_, zone, sink) in &mut loops {
        let Some(mut sink) = sink else { continue };
        let gain = cameras
            .iter()
            .filter(|(cam, _)| cam.is_active)
            .map(|(_, t)| zone.volume(t.translation))
            .fold(0f32, f32::max);
        sink.set_volume(Volume::Linear(if c.screen == Screen::Paused || c.paused {
            0.
        } else {
            gain * 0.25
        }));
    }
}
