//! Overgrowth Online's Jobs API on Bevy's scoped task pool.
//! Scripts, the asset manager and the GL driver stay on the game thread.
//! Only jobs explicitly submitted by the engine run here. The scope is the
//! barrier between independent work and consuming the results in scene order.
use crate::job;
use bevy_tasks::{TaskPool, TaskPoolBuilder};
pub use jobs::workers;
use lichenthrope_physics::physics::jobs::{self, Context};
use std::{
    cell::Cell,
    sync::Arc,
    sync::atomic::{AtomicI32, AtomicU64, Ordering::Relaxed},
    time::Instant,
};

thread_local! {
    // Only the scoped level loader may borrow a pool from another thread,
    // and only for independent inputs. It owns no gameplay job indices.
    static LOADING: std::cell::OnceCell<Arc<TaskPool>> = const { std::cell::OnceCell::new() };
    static INDEX: Cell<i32> = const { Cell::new(0) };
}
static BUSY: AtomicU64 = AtomicU64::new(0);

fn reset(request: i32, hardware: i32, configured: i32) -> i32 {
    let n = if request < 0 {
        configured.clamp(0, hardware.saturating_sub(1).max(0))
    } else {
        request
    }
    .min(63);
    // Join the old pool before handing its thread indices to new workers.
    jobs::shutdown();
    if n > 0 {
        let next = AtomicI32::new(1);
        let tasks = TaskPoolBuilder::new()
            .num_threads(n as usize)
            .thread_name("Lichenthrope".to_owned())
            // Native engine callbacks assume the Linux pthread stack size.
            .stack_size(8 * 1024 * 1024)
            .on_thread_spawn(move || {
                crate::rounding();
                INDEX.set(next.fetch_add(1, Relaxed));
            })
            .build();
        jobs::install::<Simulation>(tasks);
    }
    workers()
}

fn worker_id() -> i32 {
    INDEX.get()
}

pub(crate) fn busy_ms() -> f64 {
    BUSY.swap(0, Relaxed) as f64 / 1e6
}

struct Simulation {
    random_key: Option<crate::random::Submission>,
    presentation: bool,
}

struct Meter(Option<Instant>);
impl Meter {
    fn start() -> Self {
        Self((job::measuring() && worker_id() != 0).then(Instant::now))
    }
}
impl Drop for Meter {
    fn drop(&mut self) {
        if let Some(start) = self.0 {
            BUSY.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
        }
    }
}

impl Context for Simulation {
    fn nested() -> bool {
        job::inside()
    }
    fn capture() -> Self {
        Self {
            random_key: crate::random::submission(),
            presentation: job::presenting(),
        }
    }
    fn needs_ranges(&self) -> bool {
        self.random_key.is_some()
    }
    fn consumer(&self) -> impl Sized {
        let mode = job::presentation(self.presentation);
        crate::rounding();
        (Meter::start(), mode)
    }
    fn range(&self, first: u64) -> impl Sized {
        crate::random::range_guard(self.random_key, first)
    }
    fn kernel() -> impl Sized {
        crate::rounding();
        (Guard, job::enter())
    }
}

/// The main thread calls this just before creating the load thread and
/// waits for it to exit before another level or a pool reset can start.
pub(crate) fn prepare_loader() -> impl FnOnce() + Send {
    let pool = jobs::shared_pool();
    move || {
        crate::rounding();
        if let Some(pool) = pool {
            LOADING.with(|slot| assert!(slot.set(pool).is_ok()));
        }
    }
}

pub(crate) fn start(available: i32, configured: i32) {
    let workers = reset(-1, available, configured);
    eprintln!("Jobs: {workers} Bevy worker threads");
}

pub(crate) fn shutdown() {
    reset(0, 0, 0);
}

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        // Nested kernels may have called native routines that changed
        // flush-to-zero or the rounding mode. Do not leak them to the owner.
        crate::rounding();
    }
}
pub(crate) fn simulation(n: usize, grain: i32, run: impl Fn(usize) + Sync) {
    jobs::dispatch::<Simulation>(
        i32::try_from(n).expect("job count"),
        grain,
        |first, last| {
            for index in first as usize..last as usize {
                crate::rounding();
                run(index);
            }
        },
    );
}

/// Only the main thread and its scoped loader own an executor. The loader
/// cannot steal scene work while the main thread pumps the loading screen.
/// Independent tasks never ask the deterministic RNG for a submission.
fn independent() -> Option<(Arc<TaskPool>, bool)> {
    if job::inside() {
        return None;
    }
    jobs::shared_pool()
        .map(|p| (p, true))
        .or_else(|| LOADING.with(|slot| slot.get().cloned()).map(|p| (p, false)))
}

fn borrowed<T>(presenting: bool, work: impl FnOnce() -> T) -> T {
    let _mode = job::presentation(presenting);
    let _job = job::enter();
    let _guard = Guard;
    let _meter = Meter::start();
    crate::rounding();
    work()
}

/// Split disjoint borrows before spawning, with at most two tasks per
/// participant. Each task keeps the requested grain boundaries, including
/// the short final chunk. Nested kernels always stay on their calling thread.
pub(crate) fn chunks<T: Send>(items: &mut [T], size: usize, run: impl Fn(&mut [T]) + Sync) {
    let pool = (items.len() > size).then(independent).flatten();
    let Some((pool, assist)) = pool else {
        let _job = job::enter();
        items.chunks_mut(size).for_each(run);
        return;
    };
    let packets = items.len().div_ceil(size);
    let group = packets.div_ceil(2 * (pool.thread_num() + 1)) * size;
    let presenting = job::presenting();
    let execute = |batch: &mut [T]| {
        borrowed(presenting, || {
            for chunk in batch.chunks_mut(size) {
                crate::rounding();
                run(chunk);
            }
        });
    };
    let (owner, rest) = items.split_at_mut(group);
    pool.scope_with_executor(assist, None, |scope| {
        for batch in rest.chunks_mut(group) {
            scope.spawn(async { execute(batch) });
        }
        execute(owner);
    });
}

/// Bake independent navigation tiles. Bevy returns in spawn order when
/// every task is created by the scope itself. The owner takes the final
/// tile, so a loader can help without servicing unrelated graphics jobs.
pub(crate) fn ordered<I: Sync, O: Send + 'static>(
    items: &[I],
    f: impl Fn(&I) -> O + Sync,
) -> Vec<O> {
    let Some((pool, assist)) = (items.len() > 1).then(independent).flatten() else {
        return items.iter().map(f).collect();
    };
    let (last, tasks) = items.split_last().unwrap();
    let presenting = job::presenting();
    let execute = |item: &I| borrowed(presenting, || f(item));
    pool.scope_with_executor(assist, None, |scope| {
        for item in tasks {
            scope.spawn(async { execute(item) });
        }
        scope.spawn_on_scope(async { execute(last) });
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn for_each<T: Sync>(work: &[T], grain: i32, run: impl Fn(&T) + Sync) {
        simulation(work.len(), grain, |i| run(&work[i]));
    }
    #[test]
    fn cold_cache_work_preserves_the_next_gameplay_seed() {
        use crate::random::{enter_step, in_range, leave_step, submission};
        fn draw(rebuild: bool) -> i32 {
            enter_step(93, 42);
            if rebuild {
                let seen = std::sync::atomic::AtomicU64::new(0);
                let mut inputs = [0_u8; 32];
                for (i, item) in inputs.iter_mut().enumerate() {
                    *item = i as u8;
                }
                assert_eq!(
                    ordered(&inputs, |i| {
                        seen.fetch_or(1 << *i, std::sync::atomic::Ordering::Relaxed);
                        *i
                    }),
                    inputs
                );
                assert_eq!(seen.into_inner(), u32::MAX as u64);
            }
            let x = in_range(submission(), 5, crate::random::draw);
            leave_step();
            x
        }
        assert_eq!(draw(true), draw(false));
    }

    static RESET: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    fn level_loader_shares_workers_only_for_independent_batches() {
        let _reset = RESET.lock().unwrap();
        for workers in [0, 2] {
            reset(workers, 8, workers);
            let enter = prepare_loader();
            std::thread::spawn(move || {
                assert!(jobs::shared_pool().is_none());
                enter();
                let loader = std::thread::current().id();
                let rows: Vec<_> = (0..500).map(|_| AtomicI32::new(0)).collect();
                let (send, recv) = std::sync::mpsc::sync_channel(1);
                let recv = std::sync::Mutex::new(recv);
                let seen = AtomicI32::new(0);
                let outputs = ordered(&(0..rows.len()).collect::<Vec<_>>(), |&i| {
                    assert_eq!(job::inside(), workers > 0);
                    if std::thread::current().id() != loader {
                        seen.store(1, Relaxed);
                        let _ = send.try_send(());
                    } else if workers > 0 && i == rows.len() - 1 {
                        recv.lock()
                            .unwrap()
                            .recv_timeout(std::time::Duration::from_secs(5))
                            .expect("missing loader worker");
                    }
                    let here = std::thread::current().id();
                    let mut pair = [0u8; 2];
                    chunks(&mut pair, 1, |part| {
                        assert_eq!(here, std::thread::current().id());
                        rows[i].fetch_add(part.len() as i32, Relaxed);
                    });
                    i
                });
                assert!(outputs.into_iter().eq(0..rows.len()));
                assert_eq!(seen.load(Relaxed), i32::from(workers != 0));
                assert!(rows.iter().all(|n| n.load(Relaxed) == 2));
                for_each(&[0; 500], 1, |_| {
                    assert_eq!(std::thread::current().id(), loader)
                });
            })
            .join()
            .unwrap();
            assert!(jobs::shared_pool().is_none_or(|pool| Arc::strong_count(&pool) == 2));
        }
        reset(0, 0, 0);
    }

    #[test]
    fn disjoint_slices_keep_their_grain_tail_and_thread_context() {
        let _reset = RESET.lock().unwrap();
        for workers in [0, 1, 4] {
            reset(workers, 8, workers);
            for count in [0, 1, 4, 5, 11, 103, 2049] {
                let mut values = (0..count).collect::<Vec<usize>>();
                let _display = job::presentation(true);
                chunks(&mut values, 4, |work| {
                    assert!(job::presenting());
                    assert_eq!(work[0] % 4, 0);
                    assert_eq!(work.len(), (count - work[0]).min(4));
                    let id = std::thread::current().id();
                    chunks(work, 1, |item| {
                        assert_eq!(std::thread::current().id(), id);
                        item[0] += 10;
                    });
                });
                assert!(values.into_iter().eq(10..count + 10));
                assert!(!job::inside());
            }
        }
        reset(0, 0, 0);
    }

    #[test]
    fn scoped_rust_jobs_preserve_nested_tls_and_exactly_once_delivery() {
        let _reset = RESET.lock().unwrap();
        let rows: Vec<_> = (0..257).map(|_| AtomicI32::new(0)).collect();
        for n in [0, 1, 4] {
            reset(n, 8, n);
            let outside = job::inside();
            for_each(&rows, 4, |row| {
                let thread = worker_id();
                assert!(job::inside());
                for_each(&[1, 2, 4], 1, |weight| {
                    assert_eq!(thread, worker_id());
                    assert!(job::inside());
                    row.fetch_add(*weight, Relaxed);
                });
                assert!(job::inside());
            });
            assert!(rows.iter().all(|row| row.swap(0, Relaxed) == 7));
            assert_eq!(job::inside(), outside);
        }
        reset(0, 0, 0);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn callbacks_cannot_leak_their_float_environment() {
        // Selection is process-global. Exercise it outside the other
        // tests, which intentionally use both presentation and simulation math.
        const CHILD: &str = "LICH_TEST_JOB_FLOAT";
        if std::env::var_os(CHILD).is_none() {
            assert!(
                std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "job::pool::tests::callbacks_cannot_leak_their_float_environment"
                    ])
                    .env(CHILD, "1")
                    .status()
                    .unwrap()
                    .success()
            );
            return;
        }
        use crate::environment::tests::{contaminate, control};
        crate::timeline::set_active(true);
        crate::rounding();
        let bad = AtomicI32::new(0);
        let observe = || {
            if control() != 0x1f80 {
                bad.fetch_add(1, Relaxed);
                crate::rounding();
            }
        };
        // Force the interleaving where helpers have claimed every range
        // before the caller enters consume. It still exits through a job
        // boundary, even though there is no callback to reset its state.
        contaminate();
        drop(
            Simulation {
                random_key: None,
                presentation: false,
            }
            .consumer(),
        );
        observe();
        for workers in [0, 1, 4] {
            reset(workers, 8, workers);
            {
                let _draw = job::presentation(true);
                for_each(&[0; 257], 4, |_| {
                    assert!(job::presenting());
                    for_each(&[0, 1], 1, |_| assert!(job::presenting()));
                });
                assert!(job::presenting());
                contaminate();
            }
            assert!(!job::presenting());
            observe();
            for_each(&[0; 257], 4, |_| assert!(!job::presenting()));
            contaminate();
            for_each(&[0; 211], 5, |_| {
                observe();
                contaminate();
                for_each(&[0, 1], 1, |_| {
                    observe();
                    contaminate();
                });
                observe();
                contaminate();
            });
            observe();
        }
        reset(0, 0, 0);
        assert_eq!(bad.load(Relaxed), 0);
    }

    #[test]
    fn grain_and_order_independent_results() {
        let _reset = RESET.lock().unwrap();
        for (request, cores, config, actual) in [(-1, 8, 0, 0), (-1, 2, 5, 1), (4, 1, 0, 4)] {
            assert_eq!(reset(request, cores, config), actual);
            for grain in [0, 1, 7, 100, i32::MAX] {
                let values: Vec<_> = (0..5017).map(|_| AtomicI32::new(0)).collect();
                jobs::dispatch::<Simulation>(values.len() as i32, grain, |begin, end| {
                    for i in begin..end {
                        values[i as usize].fetch_add(i * i + 1, Relaxed);
                    }
                });
                for (i, value) in values.into_iter().enumerate() {
                    assert_eq!(value.into_inner(), i as i32 * i as i32 + 1);
                }
            }
        }
        let mut first = None;
        for n in [0, 1, 4, 0, 3] {
            reset(n, 4, n);
            crate::random::enter_step(42, 70);
            let output: Vec<_> = (0..1536).map(|_| AtomicI32::new(0)).collect();
            jobs::dispatch::<Simulation>(output.len() as i32, 3, |start, end| {
                for i in start..end {
                    output[i as usize].store(crate::random::draw(), Relaxed);
                }
            });
            let mut values: Vec<i32> = output.iter().map(|v| v.load(Relaxed)).collect();
            values.push(crate::random::draw());
            crate::random::leave_step();
            assert_ne!(values[0], values[3]);
            assert_eq!(&values, first.get_or_insert_with(|| values.clone()));
        }
        assert_eq!(reset(0, 0, 0), 0);
    }
}
