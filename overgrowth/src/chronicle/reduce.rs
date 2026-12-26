//! Command changes are captured on every tick. World measurements are
//! optional and only ever constructed on the scene owner. Local recordings
//! move the finished buffers to a worker without cloning a world or the VM.
mod cadence;
mod recording;
use super::{Change, Digest, Keys, Session, digest_actors, finish_digest, inputs, rollback, with};
use bevy_ecs::prelude::*;
use cadence::Plan;
pub(super) use cadence::override_interval;
use lichenthrope_game::Measurements;
pub(super) use recording::{Check, Recording};
use std::mem::swap;

#[derive(Resource, Default)]
pub(crate) struct Commands {
    current: Keys,
    previous: Keys,
    recording: bool,
}
impl Commands {
    fn exchange(&mut self, s: &mut Session) {
        swap(&mut self.current, &mut s.current);
        swap(&mut self.previous, &mut s.previous);
    }

    /// Called after staging and injecting all local and remote commands.
    pub(crate) fn capture(&mut self) {
        with(|s| {
            self.recording = s.writer.is_some();
            self.exchange(s);
        });
    }
}

#[derive(Resource, Default)]
pub(crate) struct Observation {
    plan: Plan,
    sample: Option<Box<Sample>>,
}

pub(crate) enum Request<'a> {
    Measure(&'a mut Measurements),
    Camera(u64),
    Skip,
}

impl Observation {
    pub(crate) fn begin(&mut self, preference: i32) -> Request<'_> {
        self.plan = Plan::Skip;
        let camera = with(|s| {
            let plan = match Plan::for_tick(s, preference) {
                Ok(plan) => plan,
                Err(reason) => {
                    s.error = Some(reason);
                    return None;
                }
            };
            if plan == Plan::Skip {
                return s.viewer.is_some().then_some(s.frame);
            }
            if let Some(w) = &mut s.writer {
                match w.recycle() {
                    Ok(Some(buffers)) => self.sample = Some(buffers),
                    Ok(None) => (),
                    Err(e) => {
                        s.error = Some(e.to_string());
                        return None;
                    }
                }
            }
            self.plan = plan;
            let sample = self.sample.get_or_insert_with(Default::default);
            sample.frame = s.frame;
            sample.trace = s.trace.is_some();
            sample.trace_bodies = s.trace_bodies;
            sample.rows.inspect = s.inspect;
            None
        });
        if self.plan != Plan::Skip {
            Request::Measure(self.sample.as_mut().unwrap().buffer())
        } else if let Some(frame) = camera {
            Request::Camera(frame)
        } else {
            Request::Skip
        }
    }

    pub(crate) fn capture(&mut self, reports: &lichenthrope_game::Reports) {
        self.sample.as_mut().unwrap().capture(reports);
    }

    pub(crate) fn capture_rules(&mut self) {
        if self.plan != Plan::Skip {
            self.sample.as_mut().unwrap().rules.capture();
        }
    }
}

#[derive(Default)]
pub(super) struct Sample {
    rules: Rules,
    scenery: SceneryWorkers,
    frame: u64,
    rows: Measurements,
    trace: bool,
    trace_bodies: super::diagnostics::Bodies,
    game: Vec<u8>,
}
impl Sample {
    fn buffer(&mut self) -> &mut Measurements {
        self.rows.observed.clear();
        // PlacementRows reuses unchanged scenery in the previous tick’s buffer.
        self.rows.bodies.clear();
        self.rows.fields.clear();
        self.rows.equipment = true;
        self.rows.actions.reset(true);
        &mut self.rows
    }
    /// Collect after the last actor and constraint have been advanced.
    fn capture(&mut self, reports: &lichenthrope_game::Reports) {
        with(|s| {
            if s.viewer.is_some() {
                lichenthrope_game::spectator::observe(
                    s.frame,
                    self.rows
                        .observed
                        .iter()
                        .filter(|row| row.codes[1] == 0)
                        .map(|row| {
                            (
                                row.codes[0],
                                std::array::from_fn(|i| f32::from_bits(row.bits[i])),
                            )
                        }),
                );
            }
            self.game.clear();
            super::mod_sync::witness(&mut self.game);
            {
                let id = &s.checkpoints.navigation;
                self.game.extend_from_slice(id);
                if self.trace {
                    self.rows.fields.insert(
                        "@navigation".into(),
                        (
                            id.len() as i32,
                            u64::from_le_bytes(id[..8].try_into().unwrap()),
                        ),
                    );
                }
            }

            if self.trace
                && std::env::var("LICH_TRACE_PLACEMENTS")
                    .is_ok_and(|ticks| ticks.split(',').any(|n| n.parse::<u64>() == Ok(self.frame)))
            {
                eprintln!("World placements {} {:?}", self.frame, self.rows.placements);
            }
            if !reports.checksum_bytes().is_empty() {
                self.game.extend_from_slice(reports.checksum_bytes());
                if self.trace {
                    {
                        self.rows
                            .fields
                            .insert("@focus".into(), reports.focus_activity());
                    }
                    let [reports, contacts] = reports.activity();
                    self.rows.fields.insert("@squad".into(), reports);
                    self.rows.fields.insert("@contacts".into(), contacts);
                }
            }
            {
                let start = self.game.len();
                if let Err(e) = super::checkpoint::script_roots(&mut self.game) {
                    s.error = Some(format!(
                        "Cannot checksum script state at tick {}: {e}",
                        s.frame
                    ));
                    return;
                }
                let roots = &self.game[start..];
                if !roots.is_empty() {
                    let length = roots.len();
                    if self.trace {
                        let hash = blake3::hash(roots);
                        self.rows.fields.insert(
                            "@script-roots".into(),
                            (
                                length as i32,
                                u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap()),
                            ),
                        );
                    }
                    self.game.extend_from_slice(&(length as u32).to_le_bytes());
                }
            }
            if self.trace {
                let links = lichenthrope_game::timeline::companions();
                if !links.is_empty() {
                    let leaders = links.values().collect::<std::collections::BTreeSet<_>>();
                    self.rows.fields.insert(
                        "@escorts".into(),
                        (links.len() as i32, leaders.len() as u64),
                    );
                }
            }
        });
    }
}

#[derive(Default)]
struct Rules(Vec<u8>, super::diagnostics::Sections);
impl Rules {
    // Must run on the session owner before EndTick. The separate buffer
    // can retain capacity between ticks without borrowing live VM state.
    fn capture(&mut self) {
        self.0.clear();
        self.1.clear();
        with(|s| {
            if let Err(e) = super::checkpoint::witness(
                s.frame,
                &mut self.0,
                s.trace.as_ref().map(|_| &mut self.1),
            ) {
                s.error = Some(format!(
                    "Cannot checksum game rules at tick {}: {e}",
                    s.frame
                ));
            }
        });
    }
}

#[derive(Default)]
struct SceneryWorkers {
    #[cfg(target_endian = "little")]
    cache: super::scenery::Cache,
    workers: Option<rayon_core::ThreadPool>,
    requested: usize,
}

impl SceneryWorkers {
    // Avoid Rayon's machine-wide default pool and leave small maps serial.
    fn prepare(&mut self, rows: &Measurements) -> Option<super::PlacementPass<'_>> {
        if cfg!(target_endian = "big") || size_of_val(rows.placements.as_slice()) < 1024 * 1024 {
            return None;
        }
        let count = lichenthrope_game::job::workers().clamp(0, 3) as usize;
        if self.requested != count {
            self.requested = count;
            self.workers = if count >= 2 {
                rayon_core::ThreadPoolBuilder::new()
                    .num_threads(count)
                    .thread_name(|i| format!("Scenery checksum {i}"))
                    .build()
                    .ok()
            } else {
                None
            };
        }
        #[cfg(target_endian = "little")]
        if rows.placement_versions().is_some() {
            return Some(super::PlacementPass::Cached(
                &mut self.cache,
                self.workers.as_ref(),
            ));
        }
        self.workers.as_ref().map(super::PlacementPass::Parallel)
    }
}

impl Sample {
    fn sort(&mut self) {
        self.rows
            .observed
            .sort_unstable_by_key(|s| (s.codes[0], s.codes[1]));
    }

    fn action_fields(&mut self) {
        for (actor, motion, intent) in self.rows.actions.records() {
            for (name, bytes) in [("motion", motion), ("intent", intent)] {
                if self.rows.inspect == actor {
                    for (i, word) in bytes.chunks(8).enumerate() {
                        let mut raw = [0u8; 8];
                        raw[..word.len()].copy_from_slice(word);
                        self.rows.fields.insert(
                            format!("@{name}:{actor}:byte{:04}", 8 * i),
                            (word.len() as i32, u64::from_le_bytes(raw)),
                        );
                    }
                }
                let h = blake3::hash(bytes);
                self.rows.fields.insert(
                    format!("@{name}:{actor}"),
                    (
                        bytes.len() as i32,
                        u64::from_le_bytes(h.as_bytes()[..8].try_into().unwrap()),
                    ),
                );
            }
        }
    }

    fn checksum(&mut self) -> Digest {
        self.sort();
        let mut prefix = blake3::Hasher::new();
        digest_actors(&self.rows, &mut prefix);
        static VERIFY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let reference = (!self.rows.placements.is_empty()
            && *VERIFY.get_or_init(|| std::env::var_os("LICH_CHECK_PLACEMENTS").is_some()))
        .then(|| {
            finish_digest(
                &mut prefix.clone(),
                &self.rows,
                &self.game,
                &self.rules.0,
                None,
            )
        });
        let sum = finish_digest(
            &mut prefix,
            &self.rows,
            &self.game,
            &self.rules.0,
            self.scenery.prepare(&self.rows),
        );
        if let Some(reference) = reference {
            assert_eq!(
                sum, reference,
                "scenery checksum differs at tick {}",
                self.frame
            );
        }
        sum
    }
}

#[derive(Resource, Default)]
pub(crate) struct Changes(Vec<Change>);
#[derive(Resource, Default)]
pub(crate) struct Output {
    check: Option<Check>,
    trace: Option<Result<Vec<u8>, String>>,
}

pub(crate) fn encode_commands(keys: Res<Commands>, mut changes: ResMut<Changes>) {
    if keys.recording {
        changes.0 = inputs::difference(&keys.current, &keys.previous);
    }
}
pub(crate) fn seal(mut observation: ResMut<Observation>, mut output: ResMut<Output>) {
    let obs = &mut *observation;
    output.trace = None;
    output.check = Some(match obs.plan {
        Plan::Skip => Check::Ready(None),
        Plan::Defer => Check::Deferred(obs.sample.take().unwrap()),
        plan => {
            let sample = obs.sample.as_mut().unwrap();
            let digest = if plan == Plan::Immediate {
                Some(sample.checksum())
            } else {
                sample.sort();
                None
            };
            if sample.trace {
                sample.action_fields();
                output.trace = Some(super::diagnostics::encode(
                    sample.frame,
                    &sample.rows,
                    &sample.game,
                    &sample.rules.0,
                    &sample.rules.1,
                    sample.trace_bodies,
                ));
            }
            Check::Ready(digest)
        }
    });
}

#[derive(bevy_ecs::system::SystemParam)]
pub(crate) struct Results<'w> {
    commands: ResMut<'w, Commands>,
    changes: ResMut<'w, Changes>,
    output: ResMut<'w, Output>,
}

impl Results<'_> {
    /// Reunite the samples with the session before saving an anchor. Keep
    /// storage allocated across ticks and across prediction corrections.
    pub(super) fn finish(&mut self, s: &mut Session) -> Result<rollback::Outcome, String> {
        self.commands.exchange(s);
        let changes = std::mem::take(&mut self.changes.0);
        let hash = self.output.check.take().ok_or("Missing timeline result")?;
        let trace = self.output.trace.take().transpose()?.unwrap_or_default();
        Ok(rollback::Outcome {
            changes,
            hash,
            trace,
            rewards: crate::profiles::PendingAwards::take(),
        })
    }
}

pub(crate) fn register(world: &mut World) {
    world.init_resource::<Commands>();
    world.init_resource::<Observation>();
    world.init_resource::<Changes>();
    world.init_resource::<Output>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use lichenthrope_game::ActorSample;
    fn digest(rows: &Measurements, game: &[u8]) -> Digest {
        let mut hash = blake3::Hasher::new();
        digest_actors(rows, &mut hash);
        finish_digest(&mut hash, rows, &[], game, None)
    }
    #[test]
    fn parallel_placement_checksum_matches_serial_with_actor_and_rule_data() {
        let mut rows = Measurements::default();
        rows.placements.extend(0..1_100_013);
        let workers = rayon_core::ThreadPoolBuilder::new()
            .num_threads(3)
            .build()
            .unwrap();
        let mut hash = blake3::Hasher::new();
        hash.update(b"recorded inputs");
        let reference = finish_digest(&mut hash.clone(), &rows, b"state", b"rules", None);
        assert_eq!(
            finish_digest(
                &mut hash,
                &rows,
                b"state",
                b"rules",
                Some(super::super::PlacementPass::Parallel(&workers))
            ),
            reference
        );
    }

    #[test]
    fn splitting_rule_capture_is_invisible_across_block_and_chunk_boundaries() {
        let mut rows = Measurements::default();
        rows.placements.extend(1..=127);
        let bytes = (0..4352).map(|x| (x * 43) as u8).collect::<Vec<_>>();
        let mut hasher = blake3::Hasher::new();
        for size in [0, 31, 1024, 3295, 4352] {
            let data = &bytes[..size];
            let expected = digest(&rows, data);
            for n in [0, 1, 63, 64, 65, 1023, 1024, 1025, 2048, size] {
                let (left, right) = data.split_at(n.min(size));
                digest_actors(&rows, &mut hasher);
                assert_eq!(
                    finish_digest(&mut hasher, &rows, left, right, None),
                    expected
                );
            }
            rows.bodies
                .push(std::array::from_fn(|i| i as u32 + size as u32));
        }
    }
    #[test]
    fn placement_checksum_matches_field_order() {
        let mut data = Measurements::default();
        let mut encoded = Vec::new();
        for i in 0..1025_u32 {
            let w = i.wrapping_mul(0xe374_125d);
            data.placements.push(w);
            encoded.extend_from_slice(&w.to_le_bytes());
        }
        encoded.extend_from_slice(b"remaining gameplay rules");
        let old = digest(&Measurements::default(), &encoded);
        assert_eq!(digest(&data, b"remaining gameplay rules"), old);
        data.placements[514] ^= 1;
        assert_ne!(digest(&data, b"remaining gameplay rules"), old);
    }

    #[test]
    fn bulk_checksum_is_compatible_with_fieldwise_recordings() {
        let game = b"consecutive rules";
        for count in [0, 1, 3, 32] {
            let mut rows = Measurements::default();
            let mut reference = Vec::new();
            for i in 0..count {
                let sample = ActorSample {
                    codes: std::array::from_fn(|n| i - n as i32),
                    bits: std::array::from_fn(|n| (n as f32 * -0.134).to_bits()),
                    decisions: std::array::from_fn(|n| u32::MAX - n as u32),
                };
                reference.extend(sample.codes.into_iter().flat_map(i32::to_le_bytes));
                reference.extend(sample.bits.into_iter().flat_map(u32::to_le_bytes));
                reference.extend(sample.decisions.into_iter().flat_map(u32::to_le_bytes));
                rows.observed.push(sample);
            }
            for i in 0..count * 34 {
                let body = std::array::from_fn(|n| i as u32 * 21 + n as u32);
                reference.extend(body.into_iter().flat_map(u32::to_le_bytes));
                rows.bodies.push(body);
            }
            assert_eq!(
                digest(&rows, &[]),
                blake3::hash(&reference).as_bytes()[..16]
            );
            reference.extend_from_slice(b"Lichenthrope rules v1");
            reference.extend_from_slice(&(game.len() as u64).to_le_bytes());
            reference.extend_from_slice(game);
            assert_eq!(
                digest(&rows, game),
                blake3::hash(&reference).as_bytes()[..16]
            );
        }
    }
}
