//! Parallel creation from immutable snapshots. Only the render thread can
//! publish results, retire duplicates or drop a program. Every path that
//! destroys a shader module first joins outstanding jobs via stop().
// SPDX-License-Identifier: Apache-2.0
use super::factory::Job;
use super::*;
use ash::vk;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering::*},
    },
    thread::{self, JoinHandle},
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

fn cpus() -> usize {
    thread::available_parallelism().map_or(1, usize::from)
}
fn builder() -> thread::Builder {
    thread::Builder::new()
        .name("Vulkan pipelines".into())
        .stack_size(8 * 1024 * 1024)
}

fn scoped(count: usize, threads: usize, work: impl Fn(usize) + Sync) {
    let queue = Queue::default();
    let run = || queue.run(count, &work);
    thread::scope(|scope| {
        for _ in 1..threads {
            if builder().spawn_scoped(scope, run).is_err() {
                break;
            }
        }
        run();
    });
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
        let threads = cpus().saturating_sub(1).clamp(1, 8).min(jobs.len());
        let results: Vec<_> = (0..jobs.len()).map(|_| OnceLock::new()).collect();
        scoped(jobs.len(), threads, |i| {
            if let Some(handle) = compiler.build(&jobs[i]) {
                results[i]
                    .set(handle)
                    .expect("pipeline index claimed exactly once");
            }
        });
        let mut made = 0u64;
        for (job, result) in jobs.iter().zip(results) {
            if let Some(handle) = result.into_inner() {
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
            ffi::sdl_set_thread_priority(SDL_THREAD_PRIORITY_LOW);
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
    handles: Vec<JoinHandle<()>>,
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
    let count = (cpus() / 4).clamp(1, 3).min(jobs.len());
    let work = Arc::new(Work {
        jobs,
        compiler,
        queue: Queue::default(),
        done: Mutex::default(),
    });
    let mut handles = Vec::with_capacity(count);
    for _ in 0..count {
        let group = work.clone();
        match builder().spawn(move || unsafe { group.run() }) {
            Ok(thread) => handles.push(thread),
            Err(_) => break,
        }
    }
    if handles.is_empty() {
        COMPLETE.set(false);
        return;
    }
    crate::logging::Line::new(INFO, b"__", b"vk_draw/bake.rs", line!() as i32)
        .bytes(b"Vulkan: warming up ")
        .number(work.jobs.len() as u64)
        .bytes(b" recorded pipelines on ")
        .number(handles.len() as u32)
        .bytes(b" threads")
        .newline();
    BACKGROUND.set(Some(Background { work, handles }));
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
    if let Some(background) = BACKGROUND.take() {
        background.work.queue.stop.store(true, Release);
        for handle in background.handles {
            handle.join().expect("Vulkan warm-up worker");
        }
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
    fn foreground_bakes_each_index_exactly_once() {
        for threads in [1, 2, 8] {
            let results: Vec<_> = (0..997).map(|_| AtomicUsize::new(0)).collect();
            scoped(results.len(), threads, |i| {
                results[i].fetch_add(1, Relaxed);
            });
            assert!(results.iter().all(|r| r.load(Relaxed) == 1));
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
