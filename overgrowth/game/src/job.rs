//! The worker marker belongs to the thread running this kernel. Entering
//! a nested kernel restores the caller's marker on return or unwind. A
//! guard cannot cross to another worker.
#![forbid(unsafe_code)]
use std::{
    collections::BTreeSet,
    marker::PhantomData,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, AtomicI32, Ordering::Relaxed},
    },
};

thread_local! {
    static IN_JOB: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    static PRESENTATION:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}

#[inline]
pub fn presenting() -> bool {
    PRESENTATION.get()
}

/// This scope is local to the graphics, decoder or mixer thread. The host
/// propagates it explicitly to borrowed worker threads during rendering.
#[must_use]
pub struct Presentation(Option<bool>, PhantomData<*mut ()>);
pub fn presentation(on: bool) -> Presentation {
    Presentation(Some(PRESENTATION.replace(on)), PhantomData)
}
impl Presentation {
    pub fn restore(&mut self) -> bool {
        self.0
            .take()
            .is_some_and(|previous| PRESENTATION.replace(previous) && !previous)
    }
}
impl Drop for Presentation {
    fn drop(&mut self) {
        self.restore();
    }
}

pub fn inside() -> bool {
    IN_JOB.get()
}

// Timing is optional. Avoid two clock reads and a shared counter update
// in every worker of every batch when the profiler is closed.
static MEASURE: AtomicBool = AtomicBool::new(false);
pub fn measuring() -> bool {
    MEASURE.load(Relaxed)
}

pub(crate) fn set_measuring(on: bool) {
    if MEASURE.swap(on, Relaxed) != on {
        // Don't charge any pending time from a previous profiling window.
        busy_ms();
    }
}

static VIOLATIONS: AtomicI32 = AtomicI32::new(0);
pub(crate) fn violations() -> i32 {
    VIOLATIONS.load(Relaxed)
}

/// Diagnostics only. The call site is a literal owned by the game and
/// never needs to be copied or passed through a C string.
pub(crate) fn check(site: &'static str) {
    if inside() {
        static SITES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
        VIOLATIONS.fetch_add(1, Relaxed);
        if SITES.lock().unwrap().insert(site) {
            let thread = std::thread::current();
            eprintln!(
                "Jobs: {site} inside a job (thread {}): not thread-safe",
                thread.name().unwrap_or("unnamed")
            );
        }
    }
}

#[must_use]
pub struct Guard {
    previous: bool,
    local: PhantomData<*const ()>,
}
impl Drop for Guard {
    fn drop(&mut self) {
        IN_JOB.set(self.previous);
    }
}

pub fn enter() -> Guard {
    Guard {
        previous: IN_JOB.replace(true),
        local: PhantomData,
    }
}

pub type LoaderStart = Box<dyn FnOnce() + Send>;
type Executor = fn(i32, &(dyn Fn(i32) + Sync));

/// A single registration keeps the loader, metrics and scheduler on the
/// same pool. Independent jobs may borrow their input for one call.
pub struct Services {
    pub start: fn(i32, i32),
    pub shutdown: fn(),
    pub workers: fn() -> i32,
    pub busy_ms: fn() -> f64,
    pub prepare_loader: fn() -> LoaderStart,
    pub run: Executor,
}

static SERVICES: OnceLock<Services> = OnceLock::new();

pub fn install(services: Services) {
    assert!(SERVICES.set(services).is_ok(), "duplicate game scheduler");
}

pub(crate) fn prepare_loader() -> Option<LoaderStart> {
    SERVICES.get().map(|s| (s.prepare_loader)())
}
pub(crate) fn start(available: i32, configured: i32) {
    if let Some(services) = SERVICES.get() {
        (services.start)(available, configured);
    }
}
pub(crate) fn shutdown() {
    if let Some(services) = SERVICES.get() {
        (services.shutdown)();
    }
}
pub(crate) fn workers() -> i32 {
    SERVICES.get().map_or(0, |s| (s.workers)())
}
pub(crate) fn busy_ms() -> f64 {
    SERVICES.get().map_or(0., |s| (s.busy_ms)())
}
fn executor() -> Option<Executor> {
    let service = SERVICES.get()?;
    ((service.workers)() > 0 && !inside()).then_some(service.run)
}

/// Only the owner of a chunk can access it until the batch has joined.
/// The optional slots give a scoped callback the original disjoint borrows
/// without reconstructing slices from raw pointers. One lock per chunk,
/// never per vertex. Jobs cannot share an output even on duplicate dispatch.
pub(crate) fn chunks<T: Send>(items: &mut [T], size: usize, run: impl Fn(&mut [T]) + Sync) {
    let Some(executor) = executor().filter(|_| items.len() > size) else {
        for chunk in items.chunks_mut(size) {
            run(chunk);
        }
        return;
    };
    let parts: Vec<_> = items
        .chunks_mut(size)
        .map(|chunk| std::sync::Mutex::new(Some(chunk)))
        .collect();
    executor(i32::try_from(parts.len()).expect("chunk count"), &|i| {
        let chunk = parts[i as usize]
            .lock()
            .unwrap()
            .take()
            .expect("duplicate chunk");
        run(chunk);
    });
    assert!(
        parts
            .into_iter()
            .all(|item| item.into_inner().unwrap().is_none()),
        "missing chunk"
    );
}

/// Map a bounded slice of immutable inputs into a stable vector of owned
/// outputs. Results never borrow the scene and are joined before commit.
pub(crate) fn ordered<I: Sync, O: Send + Sync>(items: &[I], f: impl Fn(&I) -> O + Sync) -> Vec<O> {
    let Some(executor) = executor().filter(|_| items.len() > 1) else {
        return items.iter().map(f).collect();
    };
    ordered_by(items, f, executor)
}
fn ordered_by<I: Sync, O: Send + Sync>(
    items: &[I],
    f: impl Fn(&I) -> O + Sync,
    executor: Executor,
) -> Vec<O> {
    let slots: Vec<_> = items.iter().map(|_| OnceLock::new()).collect();
    executor(i32::try_from(items.len()).expect("job count"), &|i| {
        let k = i as usize;
        assert!(slots[k].set(f(&items[k])).is_ok(), "duplicate work item");
    });
    slots
        .into_iter()
        .map(|s| s.into_inner().expect("missing work item"))
        .collect()
}

#[test]
fn ordered_map_does_not_publish_completion_order() {
    let items = [5, 2, 9, 3, 8];
    let out = ordered_by(
        &items,
        |&v| (v % 2 == 1).then_some(v * 2),
        |n, run| {
            std::thread::scope(|s| {
                for i in (0..n).rev() {
                    s.spawn(move || run(i));
                }
            });
        },
    );
    assert_eq!(out, [Some(10), None, Some(18), Some(6), None]);
}

#[test]
fn marker_is_thread_local_and_restored_on_unwind() {
    assert!(!inside());
    let outer = enter();
    assert!(inside());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            assert!(!inside());
            let result = std::panic::catch_unwind(|| {
                let _inner = enter();
                assert!(inside());
                panic!("simulated failed job");
            });
            assert!(result.is_err());
            assert!(!inside());
        });
        let _nested = enter();
        assert!(inside());
    });
    assert!(inside());
    drop(outer);
    assert!(!inside());
}
