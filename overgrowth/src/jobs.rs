//! Overgrowth Online's Jobs API on Bevy's scoped task pool.
//! Scripts, the asset manager and the GL driver stay on the game thread.
//! Only jobs explicitly submitted by the engine run here. The scope is the
//! barrier between independent work and consuming the results in scene order.
use bevy_tasks::{TaskPool, TaskPoolBuilder};
use lichenthrope_game::job;
use std::{
    cell::{Cell, RefCell},
    sync::Arc,
    sync::atomic::{AtomicI32, AtomicU64, Ordering::Relaxed},
    time::Instant,
};

thread_local! {
    // Only the thread calling Init owns the pool. Calls from third-party
    // threads and nested calls must run inline, including during teardown.
    static POOL: RefCell<Option<Arc<TaskPool>>> = const { RefCell::new(None) };
    // Only the scoped level loader may borrow a pool from another thread,
    // and only for independent inputs. It owns no gameplay job indices.
    static LOADING: std::cell::OnceCell<Arc<TaskPool>> = const { std::cell::OnceCell::new() };
    static INDEX: Cell<i32> = const { Cell::new(0) };
}
static WORKERS: AtomicI32 = AtomicI32::new(0);
static BUSY: AtomicU64 = AtomicU64::new(0);

fn reset(request: i32, hardware: i32, configured: i32) -> i32 {
    let n = if request < 0 {
        configured.clamp(0, hardware.saturating_sub(1).max(0))
    } else {
        request
    }
    .min(63);
    POOL.with(|pool| {
        let mut pool = pool.borrow_mut();
        *pool = None; // drain and join before reusing the thread indices
        WORKERS.store(0, Relaxed);
        if n > 0 {
            let next = AtomicI32::new(1);
            let tasks = TaskPoolBuilder::new()
                .num_threads(n as usize)
                .thread_name("Lichenthrope".to_owned())
                // Native engine callbacks assume the Linux pthread stack size.
                .stack_size(8 * 1024 * 1024)
                .on_thread_spawn(move || {
                    crate::portable::rounding();
                    INDEX.set(next.fetch_add(1, Relaxed));
                })
                .build();
            WORKERS.store(tasks.thread_num() as i32, Relaxed);
            *pool = Some(Arc::new(tasks));
        }
    });
    workers()
}

pub(crate) fn workers() -> i32 {
    WORKERS.load(Relaxed)
}

fn worker_id() -> i32 {
    INDEX.get()
}

fn busy_ms() -> f64 {
    BUSY.swap(0, Relaxed) as f64 / 1e6
}

struct Batch<F> {
    run: F,
    cursor: AtomicU64,
    random_key: Option<crate::random::Submission>,
    presentation: bool,
    grain: u64,
    end: u64,
}

impl<F: Fn(i32, i32) + Sync> Batch<F> {
    fn consume(&self) {
        let _mode = crate::portable::presentation(self.presentation);
        // Helpers can finish all ranges before the owner claims its first.
        // Keep the caller's math environment independent of who won.
        crate::portable::rounding();
        let start = (job::measuring() && worker_id() != 0).then(Instant::now);
        loop {
            let first = self.cursor.fetch_add(self.grain, Relaxed);
            if first >= self.end {
                break;
            }
            let last = (first + self.grain).min(self.end);
            // Each range start is unique and its end is bounded by n.
            crate::random::in_range(self.random_key, first, || {
                invoke(&self.run, first as i32, last as i32)
            });
        }
        if let Some(start) = start {
            BUSY.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
        }
    }
}

/// Run independent ranges on the caller and the Bevy pool, then join every
/// worker. The ranges, including their random streams, do not depend on
/// the number of workers. Nested work inherits its parent's stream.
fn dispatch(n: i32, grain: i32, nested: bool, run: impl Fn(i32, i32) + Sync) {
    dispatch_batch(n, grain, nested, true, run)
}

/// The main thread calls this just before creating the load thread and
/// waits for it to exit before another level or a pool reset can start.
pub(crate) fn loading_context() -> job::LoaderStart {
    let pool = POOL.with_borrow(Clone::clone);
    Box::new(move || {
        crate::portable::rounding();
        if let Some(pool) = pool {
            LOADING.with(|slot| assert!(slot.set(pool).is_ok()));
        }
    })
}

/// Read-only jobs such as a cold-cache navigation rebuild do not consume
/// a gameplay submission ID. A warm cache must produce the same next seed.
pub(crate) fn independent(n: i32, run: &(dyn Fn(i32) + Sync)) {
    dispatch_batch(n, 1, job::inside(), false, |first, last| {
        for i in first..last {
            run(i);
        }
    })
}

fn dispatch_batch(
    n: i32,
    grain: i32,
    nested: bool,
    random_stream: bool,
    run: impl Fn(i32, i32) + Sync,
) {
    if n <= 0 {
        return;
    }
    let grain = grain.max(1);
    if nested || n <= grain {
        return invoke(&run, 0, n);
    }
    let random_key = if random_stream {
        crate::random::submission()
    } else {
        None
    };
    POOL.with(|pool| {
        let pool = pool.borrow();
        let batch = Batch {
            random_key,
            presentation: crate::portable::presenting(),
            run,
            cursor: AtomicU64::new(0),
            grain: grain as u64,
            end: n as u64,
        };
        let loading = if !random_stream && pool.is_none() {
            LOADING.with(|slot| slot.get().cloned())
        } else {
            None
        };
        let Some(pool) = pool.as_ref().or(loading.as_ref()) else {
            // Same work packets on a machine configured without workers.
            if random_key.is_some() {
                return batch.consume();
            }
            return invoke(&batch.run, 0, n);
        };
        let chunks = batch.end.div_ceil(batch.grain);
        let helpers = pool.thread_num().min((chunks - 1) as usize);
        // Spawn at most one consumer per worker. The owner helps and never
        // waits on a nested job. No tasks are detached into a future frame.
        // Do not steal a scene callback from the owner while it pumps
        // the loading screen. The loader only helps with its own batch.
        pool.scope_with_executor(loading.is_none(), None, |scope| {
            for _ in 0..helpers {
                scope.spawn(async { batch.consume() });
            }
            batch.consume();
        });
    });
}

pub(crate) fn install() {
    job::install(job::Services {
        start: |available, configured| {
            let workers = reset(-1, available, configured);
            eprintln!("Jobs: {workers} Bevy worker threads");
        },
        shutdown: || {
            reset(0, 0, 0);
        },
        workers,
        busy_ms,
        prepare_loader: loading_context,
        run: independent,
    });
    // SAFETY: dispatch borrows the callback. Each grain is taken exactly
    // once from the common cursor. TaskPool::scope joins before returning.
    // The inline path handles nested calls and disabled workers.
    unsafe {
        crate::physics::configure_workers(crate::physics::Workers {
            count: workers,
            schedule: |n, grain, run| dispatch(n, grain, job::inside(), run),
        })
    }
}

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        // Nested kernels may have called native routines that changed
        // flush-to-zero or the rounding mode. Do not leak them to the owner.
        crate::portable::rounding();
    }
}
fn invoke(run: impl Fn(i32, i32), first: i32, last: i32) {
    // A pool consumer can process several ranges. Inline, nested and
    // worker invocations all need the same starting environment.
    crate::portable::rounding();
    // Also restore the task bit if a Rust closure unwinds.
    let _job = job::enter();
    let _guard = Guard;
    run(first, last);
}

pub(crate) fn for_each<T: Sync>(work: &[T], grain: i32, run: impl Fn(&T) + Sync) {
    dispatch(
        i32::try_from(work.len()).expect("job count"),
        grain,
        job::inside(),
        |first, last| {
            for job in &work[first as usize..last as usize] {
                crate::portable::rounding();
                run(job);
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cold_cache_work_preserves_the_next_gameplay_seed() {
        use crate::random::{enter_step, in_range, leave_step, submission};
        fn draw(rebuild: bool) -> i32 {
            enter_step(93, 42);
            if rebuild {
                let seen = std::sync::atomic::AtomicU64::new(0);
                crate::jobs::independent(32, &|i| {
                    seen.fetch_or(1 << i, std::sync::atomic::Ordering::Relaxed);
                });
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
            let enter = loading_context();
            std::thread::spawn(move || {
                assert!(POOL.with_borrow(Option::is_none));
                enter();
                let loader = std::thread::current().id();
                let rows: Vec<_> = (0..500).map(|_| AtomicI32::new(0)).collect();
                let (send, recv) = std::sync::mpsc::sync_channel(1);
                let recv = std::sync::Mutex::new(recv);
                let seen = AtomicI32::new(0);
                independent(rows.len() as i32, &|i| {
                    assert!(job::inside());
                    if std::thread::current().id() != loader {
                        seen.store(1, Relaxed);
                        let _ = send.try_send(());
                    } else if workers > 0 && i == 0 {
                        recv.lock()
                            .unwrap()
                            .recv_timeout(std::time::Duration::from_secs(5))
                            .expect("missing loader worker");
                    }
                    let here = std::thread::current().id();
                    independent(2, &|_| {
                        assert_eq!(here, std::thread::current().id());
                        rows[i as usize].fetch_add(1, Relaxed);
                    });
                });
                assert_eq!(seen.load(Relaxed), i32::from(workers != 0));
                assert!(rows.iter().all(|n| n.load(Relaxed) == 2));
                for_each(&[0; 500], 1, |_| {
                    assert_eq!(std::thread::current().id(), loader)
                });
            })
            .join()
            .unwrap();
            assert!(
                POOL.with_borrow(|pool| pool.as_ref().is_none_or(|p| Arc::strong_count(p) == 1))
            );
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
                        "jobs::tests::callbacks_cannot_leak_their_float_environment"
                    ])
                    .env(CHILD, "1")
                    .status()
                    .unwrap()
                    .success()
            );
            return;
        }
        fn control() -> u32 {
            let mut word = 0u32;
            // SAFETY: write one MXCSR value to live aligned storage.
            unsafe {
                core::arch::asm!("stmxcsr [{0}]", in(reg) &mut word, options(nostack,preserves_flags))
            }
            word & !0x3f // ignore per-operation sticky flags
        }
        fn contaminate() {
            // Model a library enabling DAZ / FTZ and rounding down.
            let word = 0xbfc0u32;
            unsafe {
                core::arch::asm!("ldmxcsr [{0}]", in(reg) &word, options(nostack,preserves_flags,readonly))
            }
        }
        crate::portable::begin_simulation();
        let bad = AtomicI32::new(0);
        let observe = || {
            if control() != 0x1f80 {
                bad.fetch_add(1, Relaxed);
                crate::portable::rounding();
            }
        };
        // Force the interleaving where helpers have claimed every range
        // before the caller enters consume. It still exits through a job
        // boundary, even though there is no callback to reset its state.
        contaminate();
        Batch {
            run: |_, _| panic!("an exhausted consumer must not run a task"),
            cursor: AtomicU64::new(1),
            random_key: None,
            presentation: false,
            grain: 1,
            end: 1,
        }
        .consume();
        observe();
        for workers in [0, 1, 4] {
            reset(workers, 8, workers);
            {
                let _draw = crate::portable::presentation(true);
                for_each(&[0; 257], 4, |_| {
                    assert!(crate::portable::presenting());
                    for_each(&[0, 1], 1, |_| assert!(crate::portable::presenting()));
                });
                assert!(crate::portable::presenting());
                contaminate();
            }
            assert!(!crate::portable::presenting());
            observe();
            for_each(&[0; 257], 4, |_| assert!(!crate::portable::presenting()));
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
                dispatch(values.len() as i32, grain, false, |begin, end| {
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
            dispatch(output.len() as i32, 3, false, |start, end| {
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
