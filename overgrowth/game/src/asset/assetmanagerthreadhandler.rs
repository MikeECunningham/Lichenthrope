//! Asset/assetmanagerthreadhandler from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetmanagerthreadhandler.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::Ptr;
use std::{sync::mpsc, thread};

/// Each asset manager has one FIFO lane for disk operations and a second
/// for decoding. Never interleave two steps of the same loader. The manager
/// owns submission, progression and all script callbacks.
struct Lane<I, O> {
    input: Option<mpsc::Sender<I>>,
    output: mpsc::Receiver<O>,
    handle: Option<thread::JoinHandle<()>>,
    pending: usize,
}

impl<I: Send + 'static, O: Send + 'static> Lane<I, O> {
    fn start(name: &str, step: impl Fn(I) -> O + Send + 'static) -> Self {
        let (input, jobs) = mpsc::channel();
        let (results, output) = mpsc::channel();
        let handle = thread::Builder::new()
            .name(name.into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                for job in jobs {
                    if results.send(step(job)).is_err() {
                        break;
                    }
                }
            })
            .expect("asset worker thread");
        Self {
            input: Some(input),
            output,
            handle: Some(handle),
            pending: 0,
        }
    }

    fn submit(&mut self, input: I) {
        self.input
            .as_ref()
            .unwrap()
            .send(input)
            .expect("asset worker stopped");
        self.pending += 1;
    }

    fn receive(&mut self, barrier: bool) -> Option<O> {
        if self.pending == 0 {
            return None;
        }
        let result = if barrier {
            self.output.recv().expect("missing asset work")
        } else {
            match self.output.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => return None,
                Err(mpsc::TryRecvError::Disconnected) => panic!("asset worker stopped"),
            }
        };
        self.pending -= 1;
        Some(result)
    }
}

impl<I, O> Drop for Lane<I, O> {
    fn drop(&mut self) {
        // Closing the sender wakes a blocked worker, which also completes
        // all previously accepted requests before we free any loader.
        drop(self.input.take());
        if let Some(task) = self.handle.take() {
            task.join().expect("asset worker panicked");
        }
    }
}

struct Request {
    loader: Ptr,
    id: u32,
    step: i32,
}
pub(super) struct Completed {
    pub id: u32,
    pub result: i32,
}

// SAFETY: The manager sets in_queue before submitting and keeps the loader
// live and exclusive until receipt or shutdown. Workers never call scripts.
unsafe impl Send for Request {}
type Worker = Lane<Request, Completed>;

use crate::dispatch::resources::asset_loader_base_do_load_step as load_step;

// These two private fields of AssetManager are opaque to the rest of the
// SDK. Their locations remain ABI-compatible. The actual worker state is
// Rust-owned and allocated only on the first submission to that lane.
pub(super) unsafe fn init(slot: Ptr) {
    unsafe {
        slot.cast::<Option<Box<Worker>>>().write(None);
    }
}
pub(super) unsafe fn submit(slot: Ptr, name: &str, loader: Ptr, id: u32, step: i32) {
    unsafe {
        let lane = &mut *slot.cast::<Option<Box<Worker>>>();
        let worker = lane.get_or_insert_with(|| {
            Box::new(Worker::start(name, |job| Completed {
                id: job.id,
                result: load_step(job.loader, job.step),
            }))
        });
        worker.submit(Request { loader, id, step });
    }
}
pub(super) unsafe fn next(slot: Ptr) -> Option<Completed> {
    unsafe {
        let worker = (*slot.cast::<Option<Box<Worker>>>()).as_mut()?;
        // A deterministic session commits the preceding pass together,
        // regardless of how much wall-clock time the renderer spent.
        worker.receive(crate::timeline::active())
    }
}
pub(super) unsafe fn close(slot: Ptr) {
    unsafe {
        drop((*slot.cast::<Option<Box<Worker>>>()).take());
    }
}

// Also expose the lane destructor to SDK callers. Closing a manager
// takes both workers before unloading assets or retiring pending reads.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queued_steps_finish_in_submission_order() {
        let (go, wait) = mpsc::channel();
        let mut queue = Lane::start("asset test", move |i: u32| {
            if i == 0 {
                wait.recv().unwrap();
            }
            (i, i.wrapping_mul(3))
        });
        for i in 0..4097 {
            queue.submit(i);
        }
        assert!(queue.receive(false).is_none());
        go.send(()).unwrap();
        for i in 0..4097 {
            assert_eq!(queue.receive(true), Some((i, 3 * i)));
        }
        assert!(queue.receive(true).is_none());
    }
    #[test]
    fn shutdown_finishes_pending_jobs_before_destroying_storage() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        let total = Arc::new(AtomicUsize::new(0));
        let copy = total.clone();
        let mut queue = Lane::start("shutdown test", move |n| {
            copy.fetch_add(n, Ordering::Relaxed);
        });
        for n in 1..=100 {
            queue.submit(n);
        }
        drop(queue);
        assert_eq!(total.load(Ordering::Relaxed), 5050);
    }
}
