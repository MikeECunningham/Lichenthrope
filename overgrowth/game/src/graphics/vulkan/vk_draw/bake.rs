//! Parallel creation from immutable snapshots. Only the render thread can
//! publish results, retire duplicates or drop a program. Every path that
//! destroys a shader module first joins outstanding jobs via stop().
// SPDX-License-Identifier: Apache-2.0
use super::factory::Job;
use super::*;
use ash::vk;
use bevy_tasks::{AsyncComputeTaskPool, ComputeTaskPool, Task, TaskPoolBuilder, block_on};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering::*},
    },
};

#[derive(Default)]
struct Queue {
    next: AtomicUsize,
    made: AtomicUsize,
    stop: AtomicBool,
}
impl Queue {
    fn run(&self, count: usize, mut build: impl FnMut(usize)) {
        while !self.stop.load(Acquire) {
            let index = self.next.fetch_add(1, Relaxed);
            if index >= count {
                break;
            }
            build(index);
            self.made.fetch_add(1, Release);
        }
    }
}

// Keep menu work off the pool driving the active frame. Priority belongs
// to the background threads, never to the caller or to a gameplay worker.
fn background_pool() -> &'static AsyncComputeTaskPool {
    AsyncComputeTaskPool::get_or_init(|| {
        let cpus = std::thread::available_parallelism().map_or(1, usize::from);
        TaskPoolBuilder::new()
            .thread_name("Lichenthrope background".into())
            .stack_size(8 * 1024 * 1024)
            .num_threads((cpus / 4).clamp(1, 3))
            .on_thread_spawn(|| {
                crate::rounding();
                ffi::sdl_set_thread_priority(SDL_THREAD_PRIORITY_LOW);
            })
            .build()
    })
}

// One immutable input per independent driver call. Bevy returns immediate
// scoped submissions in submission order, so handles stay paired with keys.
// Avoid ticking unrelated executor work on the render or loading thread.
fn build_all<I: Sync, O: Send + 'static>(
    pool: Option<&bevy_tasks::TaskPool>,
    input: &[I],
    make: impl Fn(&I) -> O + Sync,
) -> Vec<O> {
    let Some(pool) = pool.filter(|pool| pool.thread_num() > 1 && input.len() > 1) else {
        return input.iter().map(make).collect();
    };
    pool.scope_with_executor(false, None, |scope| {
        for item in input {
            scope.spawn(async { make(item) });
        }
    })
}

unsafe fn jobs() -> Vec<Job> {
    unsafe {
        let samples =
            ffi::graphics_config_fsaa_samples(ffi::graphics_instance().add(GRAPHICS_CONFIG));
        // A name can occur with different optional stages. Prewarm only
        // the exact program that wrote each pipeline description.
        let mut programs = HashMap::new();
        super::super::vk_programs::for_each(|p| {
            programs
                .entry(p.flags)
                .or_insert_with(HashMap::new)
                .insert(p.name.clone(), p.program.clone());
        });
        let mut queued = HashSet::new();
        pipeline_library()
            .snapshot()
            .into_iter()
            .filter_map(|line| {
                let record = pipeline::decode(&line, samples)?;
                let program = programs.get(&record.flags)?.get(record.name)?;
                let mut key = record.key;
                key.program = program.id;
                key.vertex =
                    pipeline::vertex_hash(record.attributes.iter().copied(), &record.divisors);
                if cache::get(&key).is_some() || !queued.insert(key) {
                    return None;
                }
                Some(Job {
                    program: program.clone(),
                    key,
                    attributes: record.attributes,
                    divisors: record.divisors,
                })
            })
            .collect()
    }
}

/// On-demand misses use the same factory as both warm-up paths.
pub(super) unsafe fn resolve(
    key: pipeline::Key,
    info: &Info,
    input: &VertexInput,
) -> Option<vk::Pipeline> {
    unsafe {
        if let Some(handle) = cache::get(&key) {
            return Some(handle);
        }
        let job = Job {
            key,
            program: info.program.clone(),
            attributes: input.attributes.to_vec(),
            divisors: input.divisors,
        };
        if job.divisors.iter().any(|&d| d > 1) {
            warning("a vertex divisor above 1 (drawn as 1)");
        }
        let Some(handle) = cache::compiler().build(&job) else {
            warning(&format!(
                "vkCreateGraphicsPipelines failed for {}",
                String::from_utf8_lossy(&info.name)
            ));
            return None;
        };
        cache::insert(key, handle);
        record(&key, info, input);
        Some(handle)
    }
}

/// # Safety
/// The programs and device are live until this returns.
pub(crate) unsafe fn level() {
    unsafe {
        if !backend::vk_backend_ready() {
            return;
        }
        stop();
        let start = std::time::Instant::now();
        let compiler = cache::compiler();
        let jobs = jobs();
        if jobs.is_empty() {
            return;
        }
        let pool = ComputeTaskPool::try_get().map(|pool| &**pool);
        let threads = pool.map_or(1, |p| p.thread_num()).min(jobs.len());
        let results = build_all(pool, &jobs, |job| compiler.build(job));
        let mut made = 0u64;
        for (job, result) in jobs.iter().zip(results) {
            if let Some(handle) = result {
                made += u64::from(cache::insert(job.key, handle));
            }
        }
        cache::save();
        crate::logging::Line::new(INFO, b"__", b"vk_draw/bake.rs", line!() as i32)
            .bytes(b"Vulkan: ")
            .number(made)
            .bytes(b" of ")
            .number(jobs.len() as u64)
            .bytes(b" recorded pipelines made ahead (")
            .number(start.elapsed().as_millis() as u64)
            .bytes(b" ms, ")
            .number(threads as u32)
            .bytes(b" threads)")
            .newline();
    }
}
type Ready = (pipeline::Key, vk::Pipeline);
struct Work {
    jobs: Vec<Job>,
    compiler: Arc<cache::Compiler>,
    queue: Queue,
    done: Mutex<Vec<Ready>>,
}
impl Work {
    fn progress(&self) -> (u64, u64) {
        (self.queue.made.load(Acquire) as u64, self.jobs.len() as u64)
    }
    fn take(&self) -> Vec<Ready> {
        std::mem::take(&mut *self.done.lock().unwrap())
    }
    unsafe fn run(&self) {
        unsafe {
            self.queue.run(self.jobs.len(), |i| {
                let job = &self.jobs[i];
                if let Some(handle) = self.compiler.build(job) {
                    self.done.lock().unwrap().push((job.key, handle));
                }
            });
        }
    }
}

struct Background {
    work: Arc<Work>,
    handles: Vec<Task<()>>,
}

// Dropping a Bevy task only requests cancellation. A driver call may
// already be in progress, even when a different task has panicked.
fn join_workers(handles: &mut Vec<Task<()>>) {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    let mut failure = None;
    for task in handles.drain(..) {
        // Each task is consumed, never polled again after an unwind.
        if let Err(error) = catch_unwind(AssertUnwindSafe(|| block_on(task))) {
            failure.get_or_insert(error);
        }
    }
    if let Some(error) = failure
        && !std::thread::panicking()
    {
        resume_unwind(error);
    }
}

impl Background {
    fn join(&mut self) {
        self.work.queue.stop.store(true, Release);
        join_workers(&mut self.handles);
    }
}
impl Drop for Background {
    fn drop(&mut self) {
        self.join();
    }
}

thread_local! {
    static BACKGROUND:std::cell::RefCell<Option<Background>>=const{std::cell::RefCell::new(None)};
    static COMPLETE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
pub(super) fn progress() -> Option<(u64, u64)> {
    BACKGROUND.with_borrow(|active| active.as_ref().map(|b| b.work.progress()))
}
pub(super) fn complete() -> bool {
    COMPLETE.get()
}

/// # Safety
/// Stop is registered before program or device teardown.
pub(crate) unsafe fn start() {
    if progress().is_some() || complete() || !backend::vk_backend_ready() {
        return;
    }
    let compiler = unsafe { cache::compiler() };
    let jobs = unsafe { jobs() };
    COMPLETE.set(true);
    if jobs.is_empty() {
        return;
    }
    let pool = background_pool();
    let count = pool.thread_num().min(3).min(jobs.len());
    let work = Arc::new(Work {
        jobs,
        compiler,
        queue: Queue::default(),
        done: Mutex::default(),
    });
    let mut group = Background {
        work,
        handles: Vec::with_capacity(count),
    };
    for _ in 0..count {
        let job = group.work.clone();
        group.handles.push(pool.spawn(async move {
            // SAFETY: group joins even on early exit before program teardown.
            unsafe { job.run() }
        }));
    }
    crate::logging::Line::new(INFO, b"__", b"vk_draw/bake.rs", line!() as i32)
        .bytes(b"Vulkan: warming up ")
        .number(group.work.jobs.len() as u64)
        .bytes(b" recorded pipelines on ")
        .number(group.handles.len() as u32)
        .bytes(b" threads")
        .newline();
    BACKGROUND.set(Some(group));
}

// Release the queue lock before retiring any duplicated result.
unsafe fn publish(items: Vec<Ready>) {
    for (key, handle) in items {
        unsafe {
            cache::insert(key, handle);
        }
    }
}
pub(super) unsafe fn drain() {
    let items = BACKGROUND.with_borrow(|active| active.as_ref().map(|b| b.work.take()));
    if let Some(items) = items {
        unsafe {
            publish(items);
        }
    }
}
pub(super) unsafe fn stop() {
    if let Some(mut background) = BACKGROUND.take() {
        background.join();
        let (made, total) = background.work.progress();
        unsafe {
            publish(background.work.take());
        }
        if made < total {
            COMPLETE.set(false);
        }
    }
}
pub(super) unsafe fn shutdown() {
    unsafe {
        stop();
    }
    COMPLETE.set(false);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_failed_bake_still_joins_its_neighbours() {
        let pool = TaskPoolBuilder::new().num_threads(2).build();
        let finished = Arc::new(AtomicBool::new(false));
        let flag = finished.clone();
        let mut handles = vec![
            pool.spawn(async { panic!("worker failed") }),
            pool.spawn(async move {
                flag.store(true, Release);
            }),
        ];
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            join_workers(&mut handles);
        }));
        assert!(result.is_err());
        assert!(finished.load(Acquire));
        assert!(handles.is_empty());
    }
    #[test]
    fn foreground_bakes_each_index_exactly_once() {
        let jobs = (0..997).collect::<Vec<_>>();
        let expected = jobs.iter().map(|n| n * 3).collect::<Vec<_>>();
        for threads in [0, 1, 2, 8] {
            let pool = (threads > 0).then(|| TaskPoolBuilder::new().num_threads(threads).build());
            let calls = AtomicUsize::new(0);
            let handles = build_all(pool.as_ref(), &jobs, |index| {
                calls.fetch_add(1, Relaxed);
                if index % 10 == 0 {
                    std::thread::yield_now();
                }
                index * 3
            });
            assert_eq!(handles, expected);
            assert_eq!(calls.load(Relaxed), jobs.len());
        }
    }
    #[test]
    fn cancellation_finishes_claimed_work_and_reports_only_completed_jobs() {
        let work = Queue::default();
        work.run(12, |i| {
            if i == 4 {
                work.stop.store(true, Release);
            }
        });
        work.run(12, |_| panic!("ran after cancellation"));
        assert_eq!(work.made.load(Acquire), 5);
    }
}
