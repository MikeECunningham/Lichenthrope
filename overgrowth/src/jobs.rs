//! One range scheduler for simulation and physics. Only this module can split
//! a submission, invoke its kernel or release its borrow of the Bevy pool.
//! The caller supplies guards for rounding, profiling and per-range RNG.
#![forbid(unsafe_code)]

use bevy_tasks::TaskPool;
use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicI32, AtomicU64, Ordering::Relaxed},
    },
};

/// The host can bracket a range but never gets the kernel or mutable bounds.
/// Guards remain on the thread which creates them, even for nested jobs.
pub trait Context: Sized + Sync {
    fn nested() -> bool;
    fn capture() -> Self;
    fn needs_ranges(&self) -> bool;
    fn consumer(&self) -> impl Sized;
    fn range(&self, first: u64) -> impl Sized;
    fn kernel() -> impl Sized;
}

type Kernel<'a> = &'a (dyn Fn(i32, i32) + Sync);
struct Owner {
    tasks: Arc<TaskPool>,
    submit: fn(&TaskPool, i32, i32, Kernel<'_>),
}

thread_local! {
    // Simulation submissions must originate on the owner. Other consumers
    // (e.g. the level loader) may borrow the pool for independent work.
    static OWNER: RefCell<Option<Owner>> = const { RefCell::new(None) };
}
static WORKERS: AtomicI32 = AtomicI32::new(0);

pub fn workers() -> i32 {
    WORKERS.load(Relaxed)
}

pub fn shared_pool() -> Option<Arc<TaskPool>> {
    OWNER.with_borrow(|owner| owner.as_ref().map(|p| Arc::clone(&p.tasks)))
}

/// Drop the owner before assigning new thread indices.
pub fn shutdown() {
    drop(OWNER.take());
    WORKERS.store(0, Relaxed);
}

/// Use the same bounded Bevy pool for physics and ordinary submissions.
/// Only a context type is configurable. No foreign dispatcher can repeat,
/// omit or retain work that borrows the live solver.
pub fn install<C: Context>(tasks: TaskPool) {
    let workers = tasks.thread_num();
    assert!((1..=63).contains(&workers));
    let owner = Owner {
        tasks: Arc::new(tasks),
        submit: |pool, n, grain, run| dispatch_on::<C, _>(Some(pool), n, grain, C::nested(), run),
    };
    OWNER.with_borrow_mut(|slot| {
        assert!(slot.is_none(), "drain simulation pool before resetting");
        *slot = Some(owner);
    });
    WORKERS.store(workers as i32, Relaxed);
}

struct Batch<C, F> {
    context: C,
    run: F,
    cursor: AtomicU64,
    grain: u64,
    end: u64,
}

impl<C: Context, F: Fn(i32, i32) + Sync> Batch<C, F> {
    fn consume(&self) {
        // A helper may already have claimed the entire batch. Restore the
        // consumer's floating point environment even in that case.
        let _consumer = self.context.consumer();
        loop {
            let first = self.cursor.fetch_add(self.grain, Relaxed);
            if first >= self.end {
                break;
            }
            let last = (first + self.grain).min(self.end);
            let _random = self.context.range(first);
            let _kernel = C::kernel();
            (self.run)(first as i32, last as i32);
        }
    }
}

fn dispatch_on<C: Context, F: Fn(i32, i32) + Sync>(
    pool: Option<&TaskPool>,
    n: i32,
    grain: i32,
    nested: bool,
    run: F,
) {
    if n <= 0 {
        return;
    }
    let grain = grain.max(1);
    if nested || n <= grain {
        let _kernel = C::kernel();
        return run(0, n);
    }
    let context = C::capture();
    if pool.is_none() && !context.needs_ranges() {
        let _kernel = C::kernel();
        return run(0, n);
    }
    let batch = Batch {
        context,
        run,
        cursor: AtomicU64::new(0),
        grain: grain as u64,
        end: n as u64,
    };
    let Some(pool) = pool else {
        // Serial replays still use the same random stream per grain.
        return batch.consume();
    };
    let helpers = pool
        .thread_num()
        .min((batch.end.div_ceil(batch.grain) - 1) as usize);
    pool.scope(|scope| {
        for _ in 0..helpers {
            scope.spawn(async { batch.consume() });
        }
        batch.consume();
    });
}

/// Nested jobs do not reserve another random submission or enter the executor.
pub fn dispatch<C: Context>(n: i32, grain: i32, run: impl Fn(i32, i32) + Sync) {
    OWNER.with_borrow(|owner| {
        dispatch_on::<C, _>(
            owner.as_ref().map(|p| &*p.tasks),
            n,
            grain,
            C::nested(),
            run,
        );
    });
}

pub(super) fn solve(n: i32, grain: i32, run: Kernel<'_>) {
    OWNER.with_borrow(|owner| {
        if let Some(owner) = owner {
            (owner.submit)(&owner.tasks, n, grain, run);
        } else {
            run(0, n);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Test;
    thread_local! {
        static START: Cell<Option<u64>> = const { Cell::new(None) };
    }
    struct Range(Option<u64>);
    impl Drop for Range {
        fn drop(&mut self) {
            START.set(self.0);
        }
    }

    impl Context for Test {
        fn nested() -> bool {
            START.get().is_some()
        }
        fn capture() -> Self {
            Test
        }
        fn needs_ranges(&self) -> bool {
            true
        }
        fn consumer(&self) -> impl Sized {}
        fn range(&self, first: u64) -> impl Sized {
            Range(START.replace(Some(first)))
        }
        fn kernel() -> impl Sized {}
    }

    fn check(run: impl FnOnce(Kernel<'_>)) {
        let counts = [const { AtomicI32::new(0) }; 127];
        run(&|first, end| {
            assert_eq!(START.get(), Some(first as u64));
            assert_eq!(first % 5, 0);
            assert_eq!(end, (first + 5).min(127));
            dispatch::<Test>(10, 1, |a, b| {
                assert_eq!((a, b), (0, 10));
                assert_eq!(START.get(), Some(first as u64));
            });
            for i in first..end {
                counts[i as usize].fetch_add(1, Relaxed);
            }
        });
        assert!(counts.iter().all(|c| c.load(Relaxed) == 1));
        assert_eq!(START.get(), None);
    }

    #[test]
    fn serial_and_scoped_ranges_agree_and_the_pool_can_retire() {
        use bevy_tasks::TaskPoolBuilder;
        dispatch::<Test>(0, 1, |_, _| panic!("empty batch"));
        check(|run| dispatch::<Test>(127, 5, run));
        for n in [3, 1] {
            install::<Test>(TaskPoolBuilder::new().num_threads(n).build());
            assert_eq!(workers(), n as i32);
            check(|run| dispatch::<Test>(127, 5, run));
            check(|run| solve(127, 5, run));
            let old_pool = Arc::downgrade(&shared_pool().unwrap());
            shutdown();
            assert!(old_pool.upgrade().is_none());
            assert_eq!(workers(), 0);
        }
    }
}
