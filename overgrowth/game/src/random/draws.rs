//! Preserve the Linux rand() sequence consumed by Overgrowth and AngelScript.
//! Keep the state in Rust. An explicit game seed overrides only the clock
//! seeds, never a deliberate srand(n) elsewhere (including the engine tests).
//!
//! No process-wide rand/srand interception. The game, script VM and
//! deterministic simulation jobs call the stream they mean directly.
use super::{Stream, mix_seed, seed};
use std::{
    cell::{Cell, RefCell},
    sync::{Mutex, OnceLock},
};

static AMBIENT: Mutex<Stream> = Mutex::new(Stream::seeded(1));

pub(crate) fn clock_seed(clock: u32) -> u32 {
    seed().unwrap_or(clock)
}

// Cold streams are common. Most pose, worker and equipment scopes don't
// use all four domains. Defer even the warm-up to the first actual draw.
#[derive(Default)]
enum Draws {
    #[default]
    Idle,
    Seed(u32),
    Ready(Stream),
}

impl Draws {
    fn next(&mut self) -> i32 {
        if let Self::Seed(seed) = *self {
            *self = Self::Ready(Stream::seeded(seed));
        }
        match self {
            Self::Ready(stream) => stream.draw(),
            Self::Idle => AMBIENT.lock().unwrap_or_else(|e| e.into_inner()).draw(),
            Self::Seed(_) => unreachable!(),
        }
    }
}

thread_local! {
    static GAMEPLAY: RefCell<Draws> = const { RefCell::new(Draws::Idle) };
    static TRACE: Cell<bool> = const { Cell::new(false) };
}

pub fn enter_step(seed: u32, tick: u64) {
    ACTORS.set(Some(mix_seed(seed, 12, tick)));
    static POINT: OnceLock<Option<u64>> = OnceLock::new();
    TRACE.set(
        *POINT.get_or_init(|| std::env::var("LICH_TRACE_RANDOM_TICK").ok()?.parse().ok())
            == Some(tick),
    );
    let key = mix_seed(seed, 4, tick);
    BATCH.set(Some((key, 0)));
    LANE.set(Some((seed, tick)));
    SCRIPT.take();
    HITS.take();
    POSE.take();
    GAMEPLAY.replace(Draws::Seed(key));
}

pub fn leave_step() {
    super::end_contacts();
    ACTORS.set(None);
    TRACE.set(false);
    BATCH.set(None);
    LANE.set(None);
    SCRIPT.take();
    HITS.take();
    POSE.take();
    GAMEPLAY.take();
}

pub(crate) fn reseed(seed: u32) {
    GAMEPLAY.with_borrow_mut(|stream| {
        if matches!(stream, Draws::Idle) {
            *AMBIENT.lock().unwrap_or_else(|e| e.into_inner()) = Stream::seeded(seed);
        } else {
            *stream = Draws::Seed(seed);
        }
    });
}

pub fn draw() -> i32 {
    GAMEPLAY.with_borrow_mut(Draws::next)
}

#[test]
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn agrees_with_linux_even_for_large_seeds() {
    unsafe extern "C" {
        fn rand() -> i32;
        fn srand(seed: u32);
    }
    for seed in [
        0,
        1,
        7,
        123456,
        i32::MAX as u32,
        1 << 31,
        0x8000_0001,
        u32::MAX - 1,
        u32::MAX,
    ] {
        unsafe {
            srand(seed);
        }
        let mut s = Stream::seeded(seed);
        for _ in 0..4096 {
            assert_eq!(s.draw(), unsafe { rand() }, "seed {seed}");
        }
        let mut restored = s;
        for _ in 0..4096 {
            assert_eq!(s.draw(), restored.draw());
        }
    }
}

// Preserve the original 1- or 4-tick stagger independently of asset-cache
// hits, the previous map, and loader visitation order. A respawn or change
// of controller keeps the same actor in its original load-balancing bucket.
fn actor_phase(seed: u32, id: i32, period: i32) -> i32 {
    let shift = mix_seed(seed, 11, u64::from(id as u32)) % period as u32;
    shift as i32 - period
}
pub(crate) fn script_phase(id: i32, period: i32) -> i32 {
    let period = period.max(1);
    if crate::timeline::active()
        && let Some(seed) = seed()
    {
        actor_phase(seed, id, period)
    } else {
        pose_rand() % period - period
    }
}

#[test]
fn script_stagger_is_per_actor_and_within_the_original_range() {
    let actors = [-1, 0, 1, 18, 21, 2207, 2244, 5668, i32::MAX];
    let assign = |id| (id, actor_phase(158, id, 4));
    let expected: std::collections::BTreeMap<_, _> = actors.into_iter().map(assign).collect();
    assert_eq!(expected, actors.into_iter().rev().map(assign).collect());
    assert!(actors.iter().all(|&id| actor_phase(158, id, 1) == -1));
    assert!(expected.values().all(|p| (-4..0).contains(p)));
    assert!(expected.values().any(|p| *p != expected[&0]));
    assert!(
        actors
            .iter()
            .any(|&id| actor_phase(5, id, 4) != expected[&id])
    );
}

#[test]
fn game_streams_use_the_original_cpp_word_sequence() {
    // Little-endian draws from libstdc++ std::mt19937. The live C++
    // comparison is in tests/shuffle.cpp, outside the game executable.
    use super::{Twister, lich_mt_draw};
    for (seed, expected) in [
        (
            0,
            "6bbd2133317197fa999c8ae7527caa63db85bdaf0ecd541186314142a5c1ee1a",
        ),
        (
            1,
            "7023c71099cb4979de12bf22c3f626c9a3d015be47ce67b4873aff5d55bde63d",
        ),
        (
            5489,
            "d8104710ba2bdc68cf5c07e887c83946d135fd943f1c1eb240aff2eaa69ba66e",
        ),
        (
            0x8123_4567,
            "fbc578ee3ef553d4a67b3b54467d6019bf86b89c7ca6beffb3276faa51668028",
        ),
        (
            u32::MAX,
            "e6692d1c8508b93831a6cb620c620548de5cef8e09162d6599b15a7632e70c28",
        ),
    ] {
        let mut rng = Twister::seeded(seed);
        let mut hash = blake3::Hasher::new();
        for _ in 0..8192 {
            hash.update(&lich_mt_draw(&mut rng).to_le_bytes());
        }
        assert_eq!(hash.finalize().to_hex().as_str(), expected, "seed {seed}");
    }
}

// The loader, its animated progress screen, and level initialization can run
// on different threads or nest synchronously. The amount of time taken by
// disk reads must not shift a character's random initialization.
// Restore even an unused parent on early return or panic. The guard
// is deliberately local to the thread whose stream it temporarily owns.
#[must_use]
pub(crate) struct LoadStream {
    previous: Draws,
    thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl Drop for LoadStream {
    fn drop(&mut self) {
        GAMEPLAY.replace(std::mem::take(&mut self.previous));
    }
}

fn load_stream(tag: u32) -> LoadStream {
    let key = mix_seed(clock_seed(1), 5, tag.into());
    LoadStream {
        previous: GAMEPLAY.replace(Draws::Seed(key)),
        thread: std::marker::PhantomData,
    }
}

pub(crate) fn loading(tag: u32) -> Option<LoadStream> {
    crate::timeline::active().then(|| load_stream(tag))
}

// Isolate a scoped parallel submission from the parent and from the identity
// of the worker that happens to claim a particular range. Lazy seeding is
// important for physics kernels, most of which take no random samples.
thread_local! {
    static BATCH: Cell<Option<(u32, u64)>> = const { Cell::new(None) };
}
#[derive(Clone, Copy)]
pub struct Submission(u32);
pub fn submission() -> Option<Submission> {
    let (key, index) = BATCH.get()?;
    BATCH.set(Some((key, index.wrapping_add(1))));
    Some(Submission(mix_seed(key, 6, index)))
}
pub fn in_range<T>(key: Option<Submission>, start: u64, f: impl FnOnce() -> T) -> T {
    let _restore = range_guard(key, start);
    f()
}

/// Hold the selected stream for just the lifetime of a claimed work range.
pub(crate) fn range_guard(key: Option<Submission>, start: u64) -> Option<impl Drop> {
    Some(isolate(mix_seed(key?.0, 7, start)))
}

// Asset decoding, blood decals, particles, the sound mixer and the renderer
// consume different amounts of randomness. Never let those consumers select
// an AI maneuver, a contact's damage or the duration of a reaction.
thread_local! {
    static SCRIPT: RefCell<Option<Stream>> = const { RefCell::new(None) };
    static POSE: RefCell<Option<Stream>> = const { RefCell::new(None) };
    static HITS: RefCell<Option<Stream>> = const { RefCell::new(None) };
}
pub(crate) extern "C" fn script_rand() -> i32 {
    let draw = draw_in(&SCRIPT, 8);
    #[cfg(not(test))]
    if TRACE.get() {
        crate::script_state::describe_draw(draw);
    }
    draw
}
pub(super) fn range(min: f32, max: f32, source: impl FnOnce() -> i32) -> f32 {
    if min == max {
        return min;
    }
    source() as f32 / i32::MAX as f32 * (max - min) + min
}
pub(crate) extern "C" fn script_range(min: f32, max: f32) -> f32 {
    range(min, max, || script_rand())
}
pub(crate) fn attack_range(min: f32, max: f32) -> f32 {
    range(min, max, || draw_in(&HITS, 9))
}
#[test]
fn visual_noise_does_not_change_decisions_or_attack_rolls() {
    let sample = |count| {
        enter_step(127, 441);
        for _ in 0..count {
            draw();
        }
        let script = script_rand();
        for _ in 0..count {
            script_rand();
        }
        let hit = attack_range(0.25, 0.8);
        leave_step();
        (script, hit)
    };
    assert_eq!(sample(0), sample(363));
}

pub(crate) fn pose_rand() -> i32 {
    draw_in(&POSE, 10)
}
pub(crate) fn pose_range(min: f32, max: f32) -> f32 {
    range(min, max, pose_rand)
}

// Same-tick decisions cannot share a cursor across actors. Otherwise,
// adding a bot on the other side of the map changes this bot's next roll.
// Key the streams by the stable simulation ID, never an ECS entity index,
// pointer, task or thread number. Defer the 310-draw warm-up for every
// domain that a callback does not actually use.
thread_local! {
    static ACTORS: Cell<Option<u32>>=const{Cell::new(None)};
    static LANE: Cell<Option<(u32, u64)>>=const{Cell::new(None)};
}

#[inline]
fn draw_in(source: &'static std::thread::LocalKey<RefCell<Option<Stream>>>, domain: usize) -> i32 {
    source
        .with_borrow_mut(|stream| {
            if stream.is_none()
                && let Some((seed, index)) = LANE.get()
            {
                *stream = Some(Stream::seeded(mix_seed(seed, domain, index)));
            }
            stream.as_mut().map(Stream::draw)
        })
        .unwrap_or_else(draw)
}

struct Parent {
    // Restores thread-local streams. Never let a guard move to another worker.
    _local: std::marker::PhantomData<*mut ()>,
    gameplay: Draws,
    script: Option<Stream>,
    hits: Option<Stream>,
    pose: Option<Stream>,
    batch: Option<(u32, u64)>,
    lane: Option<(u32, u64)>,
}

impl Drop for Parent {
    fn drop(&mut self) {
        GAMEPLAY.replace(std::mem::take(&mut self.gameplay));
        SCRIPT.replace(self.script.take());
        HITS.replace(self.hits.take());
        POSE.replace(self.pose.take());
        BATCH.set(self.batch);
        LANE.set(self.lane);
    }
}

#[inline]
fn isolated<T>(seed: u32, f: impl FnOnce() -> T) -> T {
    let _restore = isolate(seed);
    f()
}

#[inline]
fn isolate(seed: u32) -> Parent {
    Parent {
        _local: std::marker::PhantomData,
        gameplay: GAMEPLAY.replace(Draws::Seed(seed)),
        script: SCRIPT.take(),
        hits: HITS.take(),
        pose: POSE.take(),
        batch: BATCH.replace(Some((seed, 0))),
        lane: LANE.replace(Some((seed, 0))),
    }
}

pub fn actor<T>(id: i32, after_pose: bool, f: impl FnOnce() -> T) -> T {
    actor_lane(id, 13 + usize::from(after_pose), f)
}

pub fn grant(id: i32, f: impl FnOnce()) {
    // Awarding equipment must not restart the planning or pose stream.
    actor_lane(id, 15, f)
}

fn actor_lane<T>(id: i32, domain: usize, f: impl FnOnce() -> T) -> T {
    let Some(key) = ACTORS.get() else { return f() };
    isolated(mix_seed(key, domain, id as u32 as u64), f)
}

#[cfg(test)]
mod tests_for_actor_streams {
    use super::*;
    fn sample() -> (i32, i32, i32, u32) {
        (
            draw(),
            script_rand(),
            pose_rand(),
            attack_range(0., 1.).to_bits(),
        )
    }

    #[test]
    fn turn_order_extra_draws_and_worker_assignment_do_not_change_other_actors() {
        let tick = |ids: &[i32], noisy: bool, threaded: bool| {
            enter_step(125, 16);
            let mut values = std::collections::BTreeMap::new();
            for &id in ids {
                let before = actor(id, false, || {
                    let before = sample();
                    if noisy && id == 13 {
                        for _ in 0..55 {
                            sample();
                        }
                    }
                    let key = submission();
                    let job = move || in_range(key, 12, sample);
                    let parallel = if threaded {
                        std::thread::spawn(job).join().unwrap()
                    } else {
                        job()
                    };
                    (before, parallel)
                });
                let after = actor(id, true, sample);
                values.insert(id, (before, after));
            }
            let level = sample();
            leave_step();
            (values, level)
        };
        let original = tick(&[9, 13, 44], false, false);
        assert_ne!(original.0[&9], original.0[&13]);
        assert_ne!(original.0[&9].0.0, original.0[&9].1);
        assert_eq!(original, tick(&[44, 13, 9], true, true));
        assert_eq!(original.0[&9], tick(&[9], false, false).0[&9]);
    }

    #[test]
    fn guard_and_recovery_rolls_ignore_render_noise_and_other_actors() {
        let resolve = |noise: usize| {
            enter_step(157, 1477);
            let rolls = actor(725, false, || {
                for _ in 0..noise {
                    draw();
                    actor(508, true, sample);
                }
                let block = script_range(0.0, 0.99);
                for _ in 0..noise {
                    draw();
                    script_rand();
                }
                (block.to_bits(), pose_rand() % 4)
            });
            leave_step();
            rolls
        };
        assert_eq!(resolve(0), resolve(17));
    }

    #[test]
    fn grants_do_not_reuse_a_planning_or_pose_stream() {
        enter_step(51, 900);
        let setup = actor(19, false, sample);
        let follow = actor(19, true, sample);
        grant(19, || {
            let draw = sample();
            assert_ne!(draw, setup);
            assert_ne!(draw, follow);
        });
        leave_step();
    }

    #[test]
    fn nested_loads_do_not_consume_lazy_actor_or_worker_seeds() {
        fn load() -> [i32; 3] {
            let _outer = load_stream(98);
            let first = draw();
            let inner = {
                let _inner = load_stream(55);
                draw()
            };
            let last = draw();
            [first, inner, last]
        }
        enter_step(3, 200);
        let expected = load();
        let reference = actor(11, false, || [draw(), draw()]);
        let actual = actor(11, false, || {
            assert_eq!(load(), expected);
            let n = draw();
            assert_eq!(load(), expected);
            let key = submission();
            let pair = |nested| {
                in_range(key, 9, || {
                    if nested {
                        assert_eq!(load(), expected)
                    }
                    draw()
                })
            };
            assert_eq!(pair(true), pair(false));
            [n, draw()]
        });
        leave_step();
        assert_eq!(actual, reference);
    }

    #[test]
    fn actor_scopes_do_not_advance_the_parent_step() {
        enter_step(42, 99);
        let reference = [sample(), sample()];
        leave_step();
        enter_step(42, 99);
        let first = sample();
        let setup = actor(3, false, sample);
        grant(3, || assert_ne!(setup, sample()));
        assert_ne!(actor(4, false, sample), setup);
        assert_eq!([first, sample()], reference);
        leave_step();
    }
}

#[cfg(test)]
#[test]
fn stock_script_and_port_share_gameplay_draws_not_effect_draws() {
    use crate::tactics::random_word;
    enter_step(157, 2999);
    let expected = [script_rand(), script_rand(), script_rand()];
    enter_step(157, 2999);
    let a = random_word();
    for _ in 0..40 {
        draw();
    }
    let b = script_rand();
    let c = random_word();
    leave_step();
    assert_eq!([a, b, c], expected);
}

#[test]
fn cold_step_domains_match_direct_initialization() {
    for tick in [0, 1, 203, 133377, u64::MAX] {
        enter_step(4501, tick);
        assert!(GAMEPLAY.with_borrow(|s| matches!(s, Draws::Seed(_))));
        let mut streams = [4, 8, 9, 10].map(|id| Stream::seeded(mix_seed(4501, id, tick)));
        for _ in 0..100 {
            assert_eq!(pose_rand(), streams[3].draw());
            assert_eq!(script_rand(), streams[1].draw());
            assert_eq!(attack_range(-2., 3.), streams[2].between(-2., 3.));
            assert_eq!(draw(), streams[0].draw());
        }
        leave_step();
    }
}

#[test]
fn explicit_seed_replaces_a_cold_scope_without_consuming_its_parent() {
    enter_step(6433, 275);
    let mut expected = Stream::seeded(mix_seed(6433, 4, 275));
    actor(34, false, || {
        reseed(19);
        assert_eq!(draw(), Stream::seeded(19).draw());
    });
    assert_eq!(draw(), expected.draw());
    {
        let _loader = load_stream(5);
        reseed(96);
        assert_eq!(draw(), Stream::seeded(96).draw());
    }
    assert_eq!(draw(), expected.draw());
    leave_step();
}
