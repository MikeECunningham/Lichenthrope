// Altered Rust port of Bullet 2.89 parallel dispatch.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! The client has one scheduler. The C++ task scheduler interface, its
//! vtables and the alternate SDK pools live in the comparison build.
pub(super) use super::bullet_shared::{index, lock, try_lock, unlock};
use super::{
    bullet_shared::{Floating, Work},
    jobs,
};
use std::{
    cell::Cell,
    sync::atomic::{
        AtomicBool,
        Ordering::{Acquire, Release},
    },
};

static INSTALLED: AtomicBool = AtomicBool::new(false);
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn claim_main_thread() {
    index();
}

pub fn install_worker_pool(enabled: bool) -> bool {
    // A switch changes the next batch, never a batch in flight. The pool
    // is owned by the same simulation thread that claims index zero.
    if index() != 0 {
        eprintln!("Bullet's threads: main thread was not registered first");
        return false;
    }
    ENABLED.store(enabled, Release);
    INSTALLED.store(true, Release);
    eprintln!(
        "Bullet's threads: {} workers on the Bevy task pool",
        thread_count() - 1
    );
    true
}

pub fn worker_pool_installed() -> bool {
    INSTALLED.load(Acquire)
}

pub fn thread_count() -> i32 {
    if ENABLED.load(Acquire) {
        jobs::workers() + 1
    } else {
        1
    }
}

thread_local! {
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn running() -> bool {
    RUNNING.get()
}

struct Active(bool);
impl Drop for Active {
    fn drop(&mut self) {
        RUNNING.set(self.0);
    }
}

/// # Safety
/// The callback must accept concurrent, disjoint ranges of the body. Its
/// storage must remain live until return. All workers join inside solve.
pub(super) unsafe fn ranges(first: i32, end: i32, grain: i32, run: impl Fn(i32, i32)) {
    let _env = Floating::canonical();
    if first >= end {
        return;
    }
    let Some(n) = end
        .checked_sub(first)
        .filter(|_| thread_count() > 1 && !running())
    else {
        return run(first, end);
    };
    let work = unsafe { Work::new(&run) };
    jobs::solve(n, grain, &|a, b| {
        let _active = Active(RUNNING.replace(true));
        let _env = Floating::canonical();
        // The scheduler owns the cursor. Neither a game callback nor a
        // worker can choose another range or keep it beyond the join.
        unsafe { work.process(first + a, first + b) }
    });
}
