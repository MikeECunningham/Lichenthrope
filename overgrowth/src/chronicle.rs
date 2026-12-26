//! Human command recording at the live engine's fixed-step boundary. Render
//! pacing is never part of the stream. Commands cover every tick. An
//! observation compares independently advanced worlds at a sampled tick.
use lichenthrope_game::job::data_pool;

pub(crate) mod checkpoint;
mod diagnostics;
mod entry;
mod environment;
pub(crate) mod events;
mod files;
mod inputs;
mod invite;
mod library;
mod link;
mod match_setup;
mod menu;
pub(crate) mod mod_sync;
pub(crate) mod orders;
pub(crate) mod reduce;
mod resume;
pub(crate) mod rollback;
#[cfg(target_endian = "little")]
mod scenery;
mod stall;
mod tape;
mod viewer;
mod watch;
use inputs::{Action, Change, Hold, Keys, State};
use lichenthrope_game::Measurements;
use std::{
    cell::{Cell, RefCell},
    ffi::{OsString, c_void},
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
};
use tape::{Header, Reader, Writer};
type Digest = [u8; 16];

#[derive(Default)]
pub struct Options {
    pub(super) follow_levels: bool,
    record: Option<PathBuf>,
    campaign: Option<String>,
    room: match_setup::Options,
    replay: Option<PathBuf>,
    resume: bool,
    cache: Option<PathBuf>,
    interval: Option<u64>,
    checksum_every: Option<u32>,
    seek: Option<u64>,
    commands: Option<PathBuf>,
    trace: Option<PathBuf>,
    batch: Option<i32>,
    ticks: Option<u64>,
    probe: Option<rollback::probe::Probe>,
    strict: bool,
    link: link::Options,
}
impl Options {
    pub fn option(&mut self, key: &str, arg: OsString) -> Result<(), String> {
        let positive = || {
            arg.to_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|&n| n > 0)
                .ok_or_else(|| format!("{key} requires a positive integer"))
        };
        let path = || std::path::absolute(&arg).map_err(|e| e.to_string());
        match key {
            "--match" => self.room.mode = Some(arg.into_string().map_err(|_| "Invalid mode")?),
            "--players" | "--bots" | "--teams" => {
                let count = arg
                    .to_str()
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(|| format!("Invalid number for {key}"))?;
                match key {
                    "--players" => self.room.players = Some(count),
                    "--bots" => self.room.bots = Some(count),
                    _ => self.room.teams = Some(count),
                }
            }
            "--layout" => {
                self.room.layout = Some(match arg.to_str() {
                    Some("original") => 0,
                    Some("bare") => 1,
                    Some("pvp") => 2,
                    Some("weapons") => 3,
                    _ => return Err("Unknown map layout".into()),
                })
            }
            "--setting" => self
                .room
                .setting(arg.to_str().ok_or("Invalid mode setting")?)?,
            "--command-host" => {
                self.link.host = Some(arg.into_string().map_err(|_| "Invalid address")?)
            }
            "--command-join" => {
                self.link.join = Some(arg.into_string().map_err(|_| "Invalid host")?)
            }
            "--command-peers" => {
                self.link.peers = Some(positive()?.try_into().map_err(|_| "Invalid guest count")?)
            }
            "--local-seats" => {
                self.link.seats = Some(positive()?.try_into().map_err(|_| "Invalid seat count")?)
            }
            "--rollback-check" => self.probe = Some(rollback::probe::Probe::parse(arg.to_str())?),
            "--prediction" => {
                self.link.prediction = Some(
                    arg.to_str()
                        .and_then(|s| s.parse().ok())
                        .ok_or("Expected 0..=24 ticks")?,
                )
            }
            "--command-delay" => {
                self.link.delay = Some(positive()?.try_into().map_err(|_| "Invalid delay")?)
            }
            "--checkpoint-cache" => self.cache = Some(path()?),
            "--checkpoint-every" => self.interval = Some(positive()?),
            "--checksum-every" => {
                self.checksum_every = Some(
                    arg.to_str()
                        .and_then(|v| v.parse().ok())
                        .ok_or("--checksum-every requires a nonnegative integer")?,
                );
            }
            "--seek" => self.seek = Some(positive()?),
            "--campaign" => {
                self.campaign = Some(arg.into_string().map_err(|_| "Invalid campaign ID")?)
            }
            "--record" => self.record = Some(path()?),
            "--resume" | "--replay" | "--verify" => {
                if self.replay.is_some() {
                    return Err("Choose one replay stream".into());
                }
                self.replay = Some(path()?);
                self.resume = key == "--resume";
                self.strict = self.resume || key == "--verify"
            }
            "--commands" => self.commands = Some(path()?),
            "--trace" => self.trace = Some(path()?),
            "--step-batch" => {
                self.batch = Some(
                    i32::try_from(positive()?)
                        .ok()
                        .filter(|&n| n <= 1024)
                        .ok_or("Batch must be between 1 and 1024")?,
                )
            }
            "--ticks" => self.ticks = Some(positive()?),
            _ => return Err(format!("Unknown replay option {key}")),
        }
        Ok(())
    }
}

/// Keep the exact byte stream of one sequential BLAKE3 calculation. The
/// scene samples are ready before the rule and script state is captured.
fn digest_actors(rows: &Measurements, hash: &mut blake3::Hasher) {
    hash.reset();
    #[cfg(target_endian = "little")]
    {
        let (actors, bodies) = rows.checksum_bytes();
        hash.update(actors).update(bodies);
    }
    #[cfg(target_endian = "big")]
    {
        for actor in &rows.observed {
            for x in actor
                .codes
                .map(|v| v as u32)
                .into_iter()
                .chain(actor.bits)
                .chain(actor.decisions)
            {
                hash.update(&x.to_le_bytes());
            }
        }
        for word in rows.bodies.as_flattened() {
            hash.update(&word.to_le_bytes());
        }
    }
    let actions = rows.actions.records();
    if actions.len() != 0 {
        hash.update(b"Lichenthrope actions v1");
        hash.update(&(actions.len() as u64).to_le_bytes());
        for (id, motion, intent) in actions {
            hash.update(&id.to_le_bytes());
            for bytes in [motion, intent] {
                hash.update(&(bytes.len() as u64).to_le_bytes());
                hash.update(bytes);
            }
        }
    }
}
enum PlacementPass<'a> {
    #[cfg(target_endian = "little")]
    Cached(&'a mut scenery::Cache, Option<&'a rayon_core::ThreadPool>),
    Parallel(&'a rayon_core::ThreadPool),
}

fn finish_digest(
    hash: &mut blake3::Hasher,
    rows: &Measurements,
    prefix: &[u8],
    rules: &[u8],
    mut scenery: Option<PlacementPass<'_>>,
) -> Digest {
    if !prefix.is_empty() || !rules.is_empty() || !rows.placements.is_empty() {
        // World placements precede the rule stream. Hash the
        // borrowed words on the checksum worker instead of copying them
        // into a second Vec on the scene owner's thread every tick.
        let length = prefix.len() + rules.len() + std::mem::size_of_val(rows.placements.as_slice());
        hash.update(b"Lichenthrope rules v1");
        hash.update(&(length as u64).to_le_bytes());
        #[cfg(target_endian = "little")]
        {
            let bytes = rows.placement_bytes();
            if let Some(PlacementPass::Cached(state, pool)) = &mut scenery
                && let Some(version) = rows.placement_versions()
                && let Some(sum) = state.finish(hash, bytes, prefix, rules, *pool, version)
            {
                return sum.as_bytes()[..16].try_into().unwrap();
            }
            if let Some(
                PlacementPass::Parallel(workers) | PlacementPass::Cached(_, Some(workers)),
            ) = scenery
            {
                workers.install(|| {
                    hash.update_rayon(bytes);
                });
            } else {
                hash.update(bytes);
            }
        }
        #[cfg(target_endian = "big")]
        for word in &rows.placements {
            hash.update(&word.to_le_bytes());
        }
        hash.update(prefix).update(rules);
    }
    hash.finalize().as_bytes()[..16].try_into().unwrap()
}

struct Session {
    follow_levels: bool,
    seed: u32,
    checkpoints: checkpoint::Index,
    header: Header,
    destination: Option<PathBuf>,
    writer: Option<reduce::Recording>,
    reader: Option<Reader>,
    branch: Option<u64>,
    viewer: Option<viewer::Viewer>,
    script: Option<Vec<Hold>>,
    trace: Option<BufWriter<File>>,
    frame: u64,
    until: u64,
    batch: Option<i32>,
    probe: Option<rollback::probe::Probe>,
    strict: bool,
    link: Option<link::Link>,
    rollback: rollback::Window,
    outgoing: Vec<Change>,
    local_only: bool,
    current: Keys,
    previous: Keys,
    trace_bodies: diagnostics::Bodies,
    inspect: i32,
    expected: Option<Digest>,
    compared: u64,
    error: Option<String>,
    first_mismatch: Option<u64>,
}
thread_local! {
    static SESSION:RefCell<Option<Session>>=const{RefCell::new(None)};
    static ENTRY_PENDING:Cell<bool>=const{Cell::new(false)};
    static NOW:Cell<Option<u32>>=const{Cell::new(None)};
}
pub use lichenthrope_game::timeline::active;
pub fn failed() -> bool {
    active()
        && with(|s| {
            if let Some(error) = lichenthrope_game::timeline::take_error() {
                s.error = Some(error)
            }
            s.error.is_some()
        })
}
impl Session {
    fn publish_access(&self) {
        lichenthrope_game::spectator::configure(
            usize::from(self.viewer.is_some()),
            Default::default(),
        );
        // A takeover branches in the middle of a chapter and keeps its clock.
        if self.frame == 0 {
            lichenthrope_game::timeline::watch::reset();
        }
        events::configure(self);
        lichenthrope_game::placements_changed();
        // StartLobbyGame supplies the first shared identity. A retry resets
        // Progression before the next level is captured, sometimes on a
        // different loader thread. Never take the next ID from a local clock.
        let run = self
            .header
            .entry
            .as_ref()
            .and_then(|e| e.profile_run())
            .or_else(|| self.link.as_ref().map(|l| l.profile_run.as_str()));
        lichenthrope_game::timeline::retry::prepare(run.map(|id| retry_identity(id, self.seed)));
        crate::portable::rounding();
        crate::profiles::appearance::playback(if self.reader.is_some() || self.branch.is_some() {
            self.header
                .entry
                .as_ref()
                .and_then(|entry| entry.appearance.as_ref())
        } else {
            None
        });
        use lichenthrope_game::timeline::{Access, set_access};
        lichenthrope_game::timeline::views::allocate(
            self.link
                .as_ref()
                .map(|link| (link.local_base, link.local_count)),
        );
        lichenthrope_game::timeline::views::pause_policy(
            self.link.as_ref().is_some_and(|l| l.all_pause()),
        );
        set_access(if self.reader.is_some() {
            Access::Playback
        } else if let Some(link) = &self.link {
            if link.local_base != 0 {
                Access::Guest
            } else {
                Access::Host
            }
        } else if self.branch.is_some() {
            Access::Branch
        } else {
            Access::Live
        });
    }
}

fn retry_identity(prior: &str, seed: u32) -> (String, i32) {
    let mut hash = blake3::Hasher::new();
    hash.update(b"Lichenthrope retry run v1")
        .update(&seed.to_le_bytes())
        .update(prior.as_bytes());
    let id = format!("commands-{}", hash.finalize().to_hex());
    // A replay or another player using this level seed gets the same
    // randomised wave layout, irrespective of the profile's award history.
    let mut waves = blake3::Hasher::new();
    waves
        .update(b"Lichenthrope retry waves v1")
        .update(&seed.to_le_bytes());
    let next = i32::from_le_bytes(waves.finalize().as_bytes()[..4].try_into().unwrap());
    (id, next & i32::MAX)
}

#[test]
fn retries_advance_awards_without_leaking_identity_into_the_wave_seed() {
    let first = retry_identity("public-session", 137);
    assert_eq!(first, retry_identity("public-session", 137));
    assert!(first.0.starts_with("commands-") && first.0.len() == 73);
    let second = retry_identity(&first.0, 137);
    assert_ne!(first.0, second.0);
    assert_eq!(first.1, second.1);
    assert_ne!(first.1, retry_identity("public-session", 138).1);
}

pub(crate) fn read_only() -> bool {
    lichenthrope_game::timeline::access().read_only()
}
pub(crate) fn save_prefix(
    path: &std::path::Path,
    level: &str,
) -> std::io::Result<Option<(u64, [u8; 32])>> {
    if read_only() {
        return Ok(None);
    }
    SESSION.with_borrow_mut(|session| {
        let Some(s) = session else { return Ok(None) };
        if s.rollback.active() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "Awaiting confirmed inputs",
            ));
        }
        if s.first_mismatch.is_some() || s.error.is_some() {
            // None authorizes a non-timeline save. Reject the whole
            // transaction here so it cannot replace an earlier verified card.
            return Err(std::io::Error::other(
                "Cannot save a failed or divergent timeline",
            ));
        }
        if level != s.header.level {
            return Ok(None);
        }
        let Some(writer) = s.writer.as_mut() else {
            return Ok(None);
        };
        let prefix = writer.ready()?.snapshot(path)?;
        if let Some((_, id)) = &prefix {
            s.checkpoints.snapshot(id)
        }
        Ok(prefix)
    })
}
#[unsafe(no_mangle)]
extern "C" fn lich_sim_millis(real: u32) -> u32 {
    NOW.get().unwrap_or(real)
}
fn with<T>(f: impl FnOnce(&mut Session) -> T) -> T {
    SESSION.with_borrow_mut(|v| f(v.as_mut().expect("active replay on engine thread")))
}
pub fn setup(launch: &mut crate::Options) -> Result<(), String> {
    // Menu launches and chapter changes construct their own Options later.
    if let Some(interval) = launch.timeline.checksum_every {
        reduce::override_interval(interval);
    }
    if let Some(session) = build(launch)? {
        library::init(PathBuf::from(crate::save_dir(launch.write.clone())?));
        session.publish_access();
        SESSION.set(Some(session));
        crate::portable::begin_simulation();
    }
    Ok(())
}
fn build(launch: &mut crate::Options) -> Result<Option<Session>, String> {
    let mut o = std::mem::take(&mut launch.timeline);
    o.link.validate()?;
    if let Some(probe) = o.probe {
        if !o.strict || o.replay.is_none() || o.resume {
            return Err("Rollback checks require --verify".into());
        }
        if !probe.starts_after_seek(o.seek) {
            return Err("Start the rollback check at or after the requested seek tick".into());
        }
    }
    if o.follow_levels
        && (o.campaign.is_none()
            || o.record.is_none()
            || o.replay.is_some()
            || o.room.mode.is_some()
            || o.link.enabled())
    {
        return Err("--follow-levels requires an offline --campaign and --record".into());
    }
    o.room.validate(o.link.enabled(), o.replay.is_some())?;
    if o.room.mode.is_some() && o.record.is_none() && !o.link.enabled() {
        let dir = PathBuf::from(crate::save_dir(launch.write.clone())?).join("Replays");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        o.record = Some(dir.join("Last game.lct"));
    }
    if o.campaign.is_some()
        && o.room.mode.is_none()
        && (o.record.is_none() || o.replay.is_some() || o.link.enabled())
    {
        return Err("--campaign requires a new offline --record with --level".into());
    }
    if o.link.enabled() && o.replay.is_some() {
        return Err("A replay cannot open a live link".into());
    }
    let stream = o.record.is_some() || o.replay.is_some() || o.link.enabled();
    if o.seek.is_some() && o.replay.is_none() {
        return Err("Seeking requires a replay".into());
    }
    if (o.cache.is_some() || o.interval.is_some()) && o.record.is_none() && o.replay.is_none() {
        return Err("Checkpoints need --record or --replay".into());
    }
    if !stream {
        if o.batch.is_some() || o.ticks.is_some() || o.trace.is_some() || o.commands.is_some() {
            return Err("Use --record or --replay for simulation controls".into());
        }
        if launch.tests || launch.dds || launch.clear_cache || launch.dry_run {
            return Ok(None);
        }
    }
    if o.replay.is_some()
        && ((!o.resume && (o.record.is_some() || o.commands.is_some()))
            || !launch.level.is_empty()
            || launch.seed.is_some())
    {
        return Err("Replay supplies its own level, commands and seed".into());
    }
    if o.trace.as_ref().is_some_and(|p| {
        [o.replay.as_ref(), o.record.as_ref(), o.commands.as_ref()].contains(&Some(p))
    }) || o.record.is_some() && (o.record == o.commands || o.record == o.replay)
    {
        return Err("Use separate paths for recording, commands and trace".into());
    }
    let reader = o
        .replay
        .as_ref()
        .map(|path| Reader::open(path).map_err(|e| format!("{}: {e}", path.display())))
        .transpose()?;
    let mut until = o.ticks.unwrap_or(u64::MAX);
    let mut branch = None;
    if let Some(r) = &reader {
        launch.level = r.header.level.clone().into();
        launch.seed = Some(r.header.seed);
        launch.flags.retain(|&x| x != "no_dialogues");
        if r.header.no_dialogues {
            launch.flags.push("no_dialogues")
        }
        if o.resume {
            let tick = o.seek.unwrap_or(r.count);
            if tick > r.count || tick >= until {
                return Err("Takeover must be within the recording and before --ticks".into());
            }
            branch = Some(tick);
        } else {
            until = until.min(r.count);
        }
    }
    if o.seek.is_some_and(|n| n >= until) {
        return Err("Seek must be before the last requested tick".into());
    }
    let level = if stream {
        launch
            .level
            .clone()
            .into_string()
            .map_err(|_| "Level path must be UTF-8")?
    } else {
        String::new()
    };
    let seed = *launch.seed.get_or_insert_with(|| {
        let elapsed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        (elapsed.as_nanos() as u32) ^ std::process::id()
    });
    let mut header = Header {
        level_history: reader
            .as_ref()
            .map(|r| r.header.level_history.clone())
            .unwrap_or_default(),
        witness: tape::WITNESS,
        level,
        environment: None,
        entry: reader
            .as_ref()
            .and_then(|r| r.header.entry.clone())
            .or_else(|| {
                o.room
                    .mode
                    .as_ref()
                    .map(|_| entry::Entry::lobby(&o.room, o.campaign.as_ref()))
            })
            .or_else(|| o.campaign.map(entry::Entry::story)),
        seed,
        no_dialogues: launch.flags.contains(&"no_dialogues"),
    };
    if stream {
        header.validate()?;
        launch.flags.push("skip_loading_pause");
    }
    let script = o
        .commands
        .map(|path| -> Result<Vec<Hold>, String> {
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let events: Vec<Hold> = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if events.iter().any(|v| !v.valid()) {
                return Err("Invalid input span".into());
            }
            Ok(events)
        })
        .transpose()?;
    let link = if o.link.enabled() {
        let peer = link::Link::start(&o.link, &mut header, until)?;
        if let Some(entry) = &mut header.entry {
            entry.room = Some(o.room.room(peer.required()));
            entry.validate()?;
        }
        Some(peer)
    } else {
        None
    };
    let checkpoints = if o.record.is_some() || reader.is_some() {
        let cache = if let Some(path) = o.cache {
            path
        } else {
            PathBuf::from(crate::save_dir(launch.write.clone())?).join("Cache/Chronicle")
        };
        checkpoint::Index::new(
            &cache,
            o.interval.unwrap_or(1_200),
            branch.or(o.seek).unwrap_or_default(),
            reader.as_ref(),
        )
    } else {
        Default::default()
    };
    let seed = header.seed;
    launch.seed = Some(seed);
    let trace = o
        .trace
        .map(|p| {
            File::options()
                .write(true)
                .create_new(true)
                .open(&p)
                .map(BufWriter::new)
                .map_err(|e| format!("{}: {e}", p.display()))
        })
        .transpose()?;
    if stream {
        eprintln!("Timeline {} seed {seed}", header.level);
    } else {
        eprintln!("Simulation seed {seed}");
    }
    Ok(Some(Session {
        follow_levels: o.follow_levels,
        seed,
        checkpoints,
        header,
        destination: o.record,
        writer: None,
        reader,
        branch,
        viewer: (o.replay.is_some() && !o.strict && until > 1)
            .then(|| viewer::Viewer::new(o.ticks)),
        script,
        trace,
        frame: 0,
        until,
        batch: o.batch,
        strict: o.strict,
        probe: o.probe,
        link,
        rollback: rollback::Window::new(o.probe.map(|p| p.width).or(o.link.prediction)),
        outgoing: vec![],
        local_only: false,
        current: Keys::new(),
        previous: Keys::new(),
        trace_bodies: diagnostics::Bodies::requested(),
        inspect: std::env::var("LICH_TRACE_ACTOR")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(-1),
        expected: None,
        compared: 0,
        error: None,
        first_mismatch: None,
    }))
}
pub fn steps(live: i32) -> i32 {
    lichenthrope_game::timeline::persistence::begin_frame();
    if !active() {
        return live;
    }
    with(|s| {
        if s.error.is_some() {
            // A paused replay must still reach the stop transition.
            return 1;
        }
        if s.frame < s.checkpoints.target {
            return (s.checkpoints.target - s.frame).min(64) as i32;
        }
        let n = s.batch.unwrap_or(live);
        if let Some(ref mut v) = s.viewer {
            let steps = v.steps(n);
            v.party
                .as_ref()
                .map_or(steps, |p| p.limit_steps(steps, s.frame, s.until))
        } else {
            n
        }
    })
}
pub fn leave_viewer() -> bool {
    with(|s| {
        let Some(v) = &mut s.viewer else { return false };
        if let Some(mut party) = v.party.take() {
            party.poll(v, s.checkpoints.cursor(s.frame), s.until);
            v.party = Some(party);
        }
        v.leaving
    })
}
pub fn viewing() -> bool {
    with(|s| s.viewer.is_some())
}
pub fn streaming() -> bool {
    with(|s| s.streaming())
}
pub(crate) fn floor_claim_key() -> Option<(u32, u64)> {
    active().then(|| with(|s| (s.seed, s.frame)))
}
/// Sampled at the same boundary as NOW. Settling builds the initial pose
/// without consuming an input or a tick. During prediction the session frame
/// is rewound, so no elapsed time leaks from a previously simulated future.
pub(crate) fn script_tick(advance: bool) -> Option<u64> {
    with(|s| Some(s.frame.saturating_add(u64::from(advance))))
}
pub fn sample_hardware() -> bool {
    with(|s| s.script.is_none() && s.reader.is_none())
}
pub fn paired() -> bool {
    with(|s| s.link.is_some() && s.reader.is_none())
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Poll {
    Advance,
    Wait,
    Paused,
}

/// Restore local hardware before SDL polling. A network stall or a linked
/// pause still has a live personal menu, but must not consume, replace or
/// advance the current simulation row. Carry held private buttons through
/// those polls so Start/Escape toggles once even across a correction.
pub(crate) fn poll_local(mut step: impl FnMut(lichenthrope_game::EngineOp) -> i32, poll: Poll) {
    use lichenthrope_game::EngineOp::*;
    let menu_only = poll != Poll::Advance;
    with(|s| s.local_only = true);
    step(Inject);
    with(|s| {
        s.link.as_mut().expect("command peer").private.clear();
        s.local_only = menu_only;
    });
    if menu_only {
        step(UiInput);
        step(Toggle);
        let menus = step(Capture) as u32;
        with(|s| {
            let link = s.link.as_mut().expect("command peer");
            if poll == Poll::Wait {
                link.stall.finish(&link.sampled, menus);
            } else {
                // A deliberate world pause cancels uncommitted actions.
                link.stall = stall::Buffer::default();
            }
            s.local_only = false;
        });
        step(Inject);
    }
}

// An occupied menu consumes gameplay commands on that actor, including
// the camera axes. Just like button holds this is a persistent input, so
// opening and closing cost one delta each regardless of menu duration.
const MENU_FOCUS: &[u8] = b"Lich.MenuFocus";
pub fn capture_menus(mut mask: u32) {
    if mask == 0 {
        return;
    }
    with(|s| {
        while mask != 0 {
            s.current.insert(
                Action(mask.trailing_zeros(), MENU_FOCUS.to_vec()),
                State {
                    count: 0,
                    deep: 0,
                    bits: 1f32.to_bits(),
                },
            );
            mask &= mask - 1;
        }
    })
}
pub fn simulated_menus() -> u32 {
    with(|s| {
        s.current.keys().fold(0, |mask, a| {
            if a.0 < 32 && a.1 == MENU_FOCUS {
                mask | (1 << a.0)
            } else {
                mask
            }
        })
    })
}
pub fn stage(seats: i32) {
    with(|s| {
        if let Some(link) = &mut s.link
            && s.reader.is_none()
        {
            if seats != link.required() as i32 {
                s.error = Some(format!(
                    "The level has {seats} human controllers. The command peers requested {}.",
                    link.required()
                ));
            }
            s.outgoing = link.stage(&mut s.current);
        }
    });
}
#[derive(Eq, PartialEq)]
enum Policy {
    Crash,
    Warn,
    Log,
}
fn policy() -> Policy {
    match std::env::var("LICHENTHROPE_DESYNC").as_deref() {
        Ok("crash") => Policy::Crash,
        Ok("log") => Policy::Log,
        _ => Policy::Warn,
    }
}
/// The original reset calls Update(1) and finalizes the skeleton before
/// the first image is drawn, even if the game starts paused. Use a single
/// deterministic, input-neutral pass here. Never consume a recorded command,
/// advance time, or let a previous map's last held key affect this pass.
pub fn settle(run: impl FnOnce()) {
    if !ENTRY_PENDING.replace(false) || !active() {
        return;
    }
    let Some((prior, seed, frame)) =
        with(|s| (s.error.is_none()).then(|| (std::mem::take(&mut s.current), s.seed, s.frame)))
    else {
        return;
    };
    crate::portable::rounding();
    NOW.set(Some((u128::from(frame) * 1000 / 120) as u32));
    crate::random::enter_step(seed, !frame);
    run();
    crate::random::leave_step();
    NOW.set(None);
    with(|s| {
        s.current = prior;
        // Chapter selection runs before the new graph exists. By this
        // barrier the actual scene and any replacement recording are live.
        if s.streaming() {
            // SAFETY: exclusive main-thread barrier after world loading.
            if let Err(e) = unsafe { s.checkpoints.capture.mount() } {
                s.checkpoints.capture = Default::default();
                eprintln!("Using full checkpoint pages for this map: {e}");
            }
            match unsafe { checkpoint::navigation::fingerprint() } {
                Ok(id) => s.checkpoints.navigation = id,
                Err(reason) => {
                    s.error = Some(format!("Cannot identify AI navigation surface: {reason}"));
                }
            }
        }
    });
}

pub fn begin() -> bool {
    with(|s| {
        if s.frame >= s.until || s.error.is_some() {
            return false;
        }
        if s.probe.is_some() && s.rollback.active() {
            inputs::predict(&mut s.current);
            s.expected = None;
        } else if let Some(r) = s.reader.as_mut() {
            match r.next(s.frame) {
                Ok((changes, expected)) => {
                    if let Err(e) = inputs::patch(&mut s.current, changes) {
                        s.error = Some(e);
                        return false;
                    }
                    s.expected = expected;
                }
                Err(e) => {
                    s.error = Some(e.to_string());
                    return false;
                }
            }
        } else {
            std::mem::swap(&mut s.current, &mut s.previous);
            s.current.clear();
            inputs::predict(&mut s.previous);
            if let Some(input) = s.rollback.replay(s.frame) {
                s.current.clone_from(input);
            } else if let Some(events) = &s.script {
                for span in events {
                    span.apply(s.frame, &mut s.current)
                }
            }
        }
        if s.link.is_some() && s.reader.is_none() {
            crate::profiles::PendingAwards::begin();
        }
        NOW.set(Some(((u128::from(s.frame) + 1) * 1000 / 120) as u32));
        mod_sync::begin(s.seed, s.frame + 1);
        crate::script_vm::begin_step(true);
        lichenthrope_game::random::begin_contacts(s.seed, s.frame);
        lichenthrope_game::timeline::advance(s.frame + 1);
        crate::random::enter_step(s.seed, s.frame);
        true
    })
}
impl Session {
    fn streaming(&self) -> bool {
        self.destination.is_some()
            || self.reader.is_some()
            || self.writer.is_some()
            || self.link.is_some()
            || self.branch.is_some()
    }
    fn check_peer(&mut self) -> Result<(), String> {
        if self.first_mismatch.is_none()
            && let Some(tick) = self.link.as_ref().and_then(link::Link::mismatch)
        {
            // A disagreeing client no longer has a publishable film, even on
            // disconnect or a level transition. Dropping a complete Writer
            // unlinks its temporary and recovery journal without replacing
            // the last game. Trace output remains available for diagnosis.
            self.first_mismatch = Some(tick);
            self.writer = None;
            let message = format!("MULTIPLAYER DESYNC at simulation tick {tick}");
            if policy() == Policy::Crash {
                return Err(message);
            }
            eprintln!("{message}");
        }
        Ok(())
    }
    fn commit_tick(&mut self, result: rollback::Outcome) -> Result<(), String> {
        if let Some(trace) = self.trace.as_mut() {
            trace.write_all(&result.trace).map_err(|e| e.to_string())?;
            trace.write_all(b"\n").map_err(|e| e.to_string())?;
        }
        if let Some(w) = self.writer.as_mut()
            && self.reader.is_none()
        {
            w.write(result.changes, result.hash)
                .map_err(|e| e.to_string())?;
        }
        if self.first_mismatch.is_none() {
            result.rewards.commit();
        }
        Ok(())
    }
    fn close_tick(&mut self, result: rollback::Outcome) -> Result<(), String> {
        if let Some(link) = self.link.as_mut()
            && self.reader.is_none()
            && self.rollback.replay(self.frame).is_none()
        {
            link.publish(
                self.frame,
                std::mem::take(&mut self.outgoing),
                result.hash.immediate()?,
            )?;
        }
        let comparison = if let Some(expected) = self.expected {
            let actual = result
                .hash
                .immediate()?
                .ok_or("Missing replay observation")?;
            self.compared += 1;
            (actual != expected).then_some((expected, actual))
        } else {
            None
        };
        if self.rollback.active() {
            self.rollback.keep(self.frame, &self.current, result)?;
        } else {
            self.commit_tick(result)?;
        }
        if let Some((expected, hash)) = comparison
            && self.first_mismatch.is_none()
        {
            self.first_mismatch = Some(self.frame);
            self.writer = None;
            let warning = format!(
                "Desync at tick {}. Expected {expected:02x?}, got {hash:02x?}",
                self.frame
            );
            if self.strict {
                return Err(warning);
            }
            eprintln!("{warning}");
        }
        self.frame += 1;
        Ok(())
    }
}

pub(crate) fn end(results: &mut reduce::Results) -> bool {
    NOW.set(None);
    crate::random::leave_step();
    let stop = with(|s| {
        if !s.streaming() {
            s.frame += 1;
            return false;
        }
        if let Err(e) = results.finish(s).and_then(|result| s.close_tick(result)) {
            s.error = Some(e)
        }
        s.error.is_some() || s.frame >= s.until
    });
    if stop && library::automatic() {
        library::leave();
        return false;
    }
    stop
}

pub fn finish() -> Result<(), String> {
    drop(crate::profiles::PendingAwards::take());
    lichenthrope_game::timeline::persistence::predict(false);
    lichenthrope_game::timeline::set_active(false);
    crate::profiles::appearance::playback(None);
    lichenthrope_game::timeline::watch::reset();
    events::reset();
    lichenthrope_game::timeline::views::allocate(None);
    lichenthrope_game::timeline::set_access(lichenthrope_game::timeline::Access::Live);
    let Some(s) = SESSION.take() else {
        return Ok(());
    };
    close(s, library::automatic())
}
fn close(mut s: Session, automatic: bool) -> Result<(), String> {
    if !s.streaming() {
        return Ok(());
    }
    if let Some(trace) = s.trace.as_mut() {
        trace.flush().map_err(|e| e.to_string())?
    }
    if s.error.is_none()
        && let Some(link) = s.link.as_mut()
    {
        let closing = link.finish(s.frame);
        s.rollback.report();
        s.error = closing.err();
    }
    // The last poll may receive a bad heartbeat and then lose the socket
    // before returning to the simulation. Check it on error paths as well.
    if let Err(error) = s.check_peer() {
        s.error = Some(error);
    }
    if let Some(err) = s.error.take() {
        // Even a lost connection leaves a useful replay. The writer never
        // receives predicted rows. Preserve only a complete, nonempty prefix,
        // and still report the real connection failure to the caller.
        if s.link.is_some()
            && s.reader.is_none()
            && let Some(writer) = s.writer.take()
            && let Ok(writer) = writer.finish()
            && let Some(ticks) = writer.confirmed()
        {
            match writer.commit() {
                Ok(id) => {
                    s.checkpoints.commit(&id);
                    eprintln!("Recovered {ticks} confirmed ticks after disconnect");
                }
                Err(error) => eprintln!("Could not finalize the replay: {error}"),
            }
        }
        return Err(err);
    }
    if s.probe.is_some() && s.rollback.corrections() == 0 {
        return Err("No rollback check ran in the selected interval".into());
    }
    if s.branch.is_some() && s.reader.is_some() {
        return Err("Stopped before takeover, new recording discarded".into());
    }
    if s.frame == 0 {
        // A player may leave before the first unpaused tick. Discard
        // only the automatic scratch recording. Never replace Last game
        // with an empty tape or hide an explicit capture/link failure.
        if automatic && s.reader.is_none() && s.link.is_none() {
            return Ok(());
        }
        return Err("Timeline ended before the first simulation tick".into());
    }
    if s.strict && s.reader.is_some() && s.frame == s.until && s.compared == 0 {
        return Err(
            "Timeline integrity checked. No recorded world checks in the replayed interval.".into(),
        );
    }
    // A viewer may quit early or reach a chosen --ticks limit. The
    // complete stream hash was checked on open. Publish only anchors from
    // a clean playback, including those reached before the requested stop.
    if let Some(r) = s.reader.as_ref()
        && (!s.strict || s.frame == s.until)
        && s.first_mismatch.is_none()
    {
        s.checkpoints.commit(&r.id);
    }
    if let Some(writer) = s.writer.take() {
        let digest = writer
            .finish()
            .and_then(Writer::commit)
            .map_err(|e| e.to_string())?;
        s.checkpoints.commit(&digest);
        let ticks = s.rollback.confirmed(s.frame);
        if automatic && ticks > 1 {
            library::remember(s.header.level.clone(), digest);
        }
        eprintln!("Recorded {ticks} ticks");
    } else if s.link.is_some() || s.branch.is_some() {
        return Ok(());
    } else if s.strict && s.frame < s.until {
        return Err(format!(
            "Verification stopped at {}/{} ticks",
            s.frame, s.until
        ));
    } else if let Some(first) = s.first_mismatch {
        eprintln!(
            "Replayed {} ticks with divergence from tick {first}",
            s.frame
        );
    } else if s.compared == 0 {
        eprintln!(
            "Replayed {} ticks. File integrity checked, no world samples in this interval.",
            s.frame
        );
    } else {
        eprintln!(
            "Replayed {} ticks with matching observations ({} world checks)",
            s.frame, s.compared
        );
    }
    Ok(())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_read_key(player: u32, name: *const u8, len: usize, key: &State) {
    if *key == State::default() {
        return;
    }
    let name = unsafe { std::slice::from_raw_parts(name, len) };
    // Never transmit a private menu edge as a held gameplay button. The
    // confirmed world effect is recorded independently of the GUI.
    with(|s| {
        if matches!(name, b"quit" | b"menu_pause_shortcut") {
            if let Some(link) = &mut s.link
                && player < link.local_count
            {
                link.private.insert(Action(player, name.to_vec()), *key);
            }
        } else if s.local_only {
            if let Some(link) = &mut s.link
                && player < link.local_count
            {
                link.stall.read(player, name, *key);
            }
        } else if name != MENU_FOCUS {
            s.current.insert(Action(player, name.to_vec()), *key);
        }
    });
}
#[unsafe(no_mangle)]
extern "C" fn lich_write_keys(
    player: u32,
    pad: *mut c_void,
    set: extern "C" fn(*mut c_void, *const u8, usize, &State),
) {
    with(|s| {
        let write = |keys: &Keys| {
            for (action, state) in keys {
                if action.0 == player && !orders::reserved(&action.1) && action.1 != MENU_FOCUS {
                    set(pad, action.1.as_ptr(), action.1.len(), state);
                }
            }
        };
        if s.local_only {
            let link = s.link.as_ref().expect("network controller restore");
            write(link.stall.restore(&link.sampled));
            write(&link.private);
        } else {
            write(&s.current);
        }
    });
}
