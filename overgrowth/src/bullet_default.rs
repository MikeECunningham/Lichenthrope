// Rust implementation of the Bullet 2.89 default scheduler API.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! A standalone SDK scheduler owns a Bevy pool. The game adapter uses the
//! engine's existing Bevy workers. Both borrow the task only until join.
use super::*;
use bevy_tasks::{TaskPool, TaskPoolBuilder};

bt_table!("17LichTaskScheduler", super::abstract_class::INFO;drop_in_place,destroy,maximum,count,resize,run,reduce_sum,hint,activate,deactivate);
#[repr(C)]
struct DefaultPool {
    header: Scheduler,
    workers: Option<TaskPool>,
}

struct Busy;
impl Drop for Busy {
    fn drop(&mut self) {
        leave();
    }
}
#[unsafe(export_name = "_Z11btSpinPausev")]
extern "C" fn pause() {
    std::hint::spin_loop()
}
#[unsafe(export_name = "_Z28btCreateDefaultTaskSchedulerv")]
extern "C" fn create() -> This {
    let pool = DefaultPool {
        header: Scheduler::new(VIRTUALS, c"Rust".as_ptr()),
        workers: None,
    };
    Box::into_raw(Box::new(pool)).cast()
}
unsafe extern "C" fn drop_in_place(p: This) {
    unsafe { ptr::drop_in_place(p.cast::<DefaultPool>()) }
}
unsafe extern "C" fn destroy(p: This) {
    unsafe { drop(Box::from_raw(p.cast::<DefaultPool>())) }
}
extern "C" fn maximum(_: This) -> i32 {
    64
}
extern "C" fn count(p: &DefaultPool) -> i32 {
    p.workers
        .as_ref()
        .map_or(1, |pool| pool.thread_num() as i32 + 1)
}
extern "C" fn resize(p: &mut DefaultPool, n: i32) {
    let n = n.clamp(1, 64);
    if n == count(p) {
        return;
    }
    // Drain the previous pool before any new helper reserves a Bullet index.
    p.workers = None;
    if n > 1 {
        p.workers = Some(
            TaskPoolBuilder::new()
                .num_threads((n - 1) as usize)
                .thread_name("Bullet".to_owned())
                .stack_size(8 * 1024 * 1024)
                .on_thread_spawn(|| {
                    index();
                })
                .build(),
        );
    }
}
unsafe extern "C" fn run(p: &DefaultPool, start: i32, end: i32, grain: i32, body: Body) {
    if start >= end {
        return;
    }
    let invoke: Run = unsafe { method(body, 2) };
    let apply = |a, b| unsafe { invoke(body, a, b) };
    let work = unsafe { Work::new(&apply) };
    let grain = i64::from(grain.max(1));
    let blocks = (i64::from(end) - i64::from(start) - 1) / grain + 1;
    let n = i64::from(count(p)).min(blocks);
    let Some(pool) = p.workers.as_ref().filter(|_| n > 1 && !running()) else {
        return unsafe { work.process(start, end) };
    };
    enter();
    let _busy = Busy;
    let cut = |i: i64| (i64::from(start) + (blocks * i / n) * grain).min(i64::from(end)) as i32;
    let execute = |i| {
        let _env = Floating::canonical();
        // SAFETY: consecutive cuts partition start..end on grain boundaries.
        unsafe { work.process(cut(i), cut(i + 1)) }
    };
    pool.scope_with_executor(false, None, |scope| {
        for i in 1..n {
            let execute = &execute;
            scope.spawn(async move { execute(i) });
        }
        execute(0);
    });
}
extern "C" fn reduce_sum(_: This, a: i32, b: i32, grain: i32, body: Body) -> f32 {
    super::sum(a, b, grain, body)
}
