// Rust implementation of the Bullet 2.89 default scheduler API.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Non-Bevy callers can use a small dedicated pool. The scheduler owns its
//! workers, while the submitted closure belongs to its caller until the join.
use super::*;
use std::sync::mpsc::{Sender, channel};
use std::thread::{JoinHandle, spawn};

bt_table!("17LichTaskScheduler","16btITaskScheduler";drop_in_place,destroy,maximum,count,resize,run,reduce_sum,hint,activate,deactivate);
#[repr(C)]
struct DefaultPool {
    header: Scheduler,
    workers: Vec<Worker>,
}
struct Worker {
    send: Option<Sender<Request>>,
    task: Option<JoinHandle<()>>,
}
struct Request {
    body: Body,
    run: Run,
    a: i32,
    b: i32,
    finished: Sender<()>,
}
// SAFETY: the caller partitions non-overlapping indices under Bullet's
// parallelFor contract and waits for every request before releasing body.
unsafe impl Send for Request {}
impl Worker {
    fn new() -> Self {
        let (send, recv) = channel::<Request>();
        let task = spawn(move || {
            let _ = index();
            for req in recv {
                let _env = Floating::canonical();
                unsafe { (req.run)(req.body, req.a, req.b) }
                req.finished.send(()).unwrap()
            }
        });
        Self {
            send: Some(send),
            task: Some(task),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.send.take();
        self.task.take().unwrap().join().unwrap();
    }
}
#[unsafe(export_name = "_Z11btSpinPausev")]
extern "C" fn pause() {
    std::hint::spin_loop()
}
#[unsafe(export_name = "_Z28btCreateDefaultTaskSchedulerv")]
extern "C" fn create() -> This {
    let pool = DefaultPool {
        header: Scheduler {
            table: VIRTUALS,
            name: c"Rust".as_ptr(),
            active: false,
            saved: 0,
        },
        workers: Vec::new(),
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
    p.workers.len() as i32 + 1
}
extern "C" fn resize(p: &mut DefaultPool, n: i32) {
    p.workers
        .resize_with(n.clamp(1, 64) as usize - 1, Worker::new)
}
unsafe extern "C" fn run(p: &DefaultPool, start: i32, end: i32, grain: i32, body: Body) {
    if start >= end {
        return;
    }
    let invoke = unsafe { method::<Run>(body, 2) };
    let grain = grain.max(1);
    let blocks = (end - start - 1) / grain + 1;
    let n = count(p).min(blocks);
    if n < 2 || running() {
        unsafe { invoke(body, start, end) };
        return;
    }
    enter();
    let (tx, rx) = channel();
    let cut = |i: i32| {
        (i64::from(start) + i64::from(blocks) * i64::from(i) / i64::from(n) * i64::from(grain))
            .min(end.into()) as i32
    };
    for i in 1..n {
        let req = Request {
            body,
            run: invoke,
            a: cut(i),
            b: cut(i + 1),
            finished: tx.clone(),
        };
        p.workers[i as usize - 1]
            .send
            .as_ref()
            .unwrap()
            .send(req)
            .unwrap()
    }
    drop(tx);
    unsafe { invoke(body, start, cut(1)) }
    for _ in 1..n {
        rx.recv().unwrap()
    }
    leave()
}
extern "C" fn reduce_sum(_: This, a: i32, b: i32, grain: i32, body: Body) -> f32 {
    super::sum(a, b, grain, body)
}
