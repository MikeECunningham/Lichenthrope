//! Threaded level load. The display thread may pump SDL, draw the loading
//! screen and service errors while the worker constructs the next level.
//! An unsuccessful read still terminates the loop. No UI flag doubles as a
//! cross-thread synchronization primitive.
use super::*;

pub(super) struct Finished {
    pub(super) at: f32,
    pub(super) ready: bool,
}

struct Load {
    engine: Ptr,
    // Path contains fixed byte arrays and an enum. Copy the padding too
    // without forming references to uninitialized bytes.
    path: std::mem::MaybeUninit<[u32; 1027]>,
}

// SAFETY: No reference to an engine is moved between threads. The only
// use of this address is in load_level_data, with the same loading mutex
// and exclusive access to the new scene until the scope joins. Nobody
// handles a second level request on this engine during that interval.
unsafe impl Send for Load {}

impl Load {
    unsafe fn run(mut self) -> Finished {
        unsafe { load_level_data(self.engine, self.path.as_mut_ptr().cast()) }
    }
}

fn scoped<T: Send>(load: impl FnOnce() -> T + Send, mut screen: impl FnMut()) -> T {
    std::thread::scope(|scope| {
        let enter = crate::job::prepare_loader();
        let job = std::thread::Builder::new()
            .name("Level loading".into())
            // Match the engine's pthread stack for deep XML and scene trees.
            .stack_size(8 * 1024 * 1024)
            .spawn_scoped(scope, move || {
                if let Some(enter) = enter {
                    enter();
                }
                load()
            })
            .expect("could not start level loading thread");
        while !job.is_finished() {
            screen();
        }
        match job.join() {
            Ok(done) => done,
            Err(cause) => std::panic::resume_unwind(cause),
        }
    })
}

/// # Safety
/// Called on the main thread for an exclusively loading engine. The path
/// is valid at entry. The engine must stay live until all work has joined.
pub(super) unsafe fn drive(engine: Ptr, path: Ptr) {
    unsafe {
        let request = Load {
            engine,
            path: path.cast::<std::mem::MaybeUninit<[u32; 1027]>>().read(),
        };
        *engine.add(ENGINE_LOADING_IN_PROGRESS).cast::<bool>() = true;
        *engine.add(ENGINE_LAST_LOADING_INPUT_TIME).cast::<i32>() = ffi::sdl_ts_get_ticks() as i32;
        let done = scoped(
            || request.run(),
            || {
                ffi::engine_load_screen_loop(engine, true);
                ffi::display_last_queued_error();
            },
        );
        *engine.add(ENGINE_FINISHED_LOADING_TIME).cast::<f32>() = done.at;
        *engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() = done.ready;
        *engine.add(ENGINE_LOADING_IN_PROGRESS).cast::<bool>() = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_main_thread_requests_until_ready_or_failed() {
        for ready in [true, false] {
            let main = std::thread::current().id();
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            let mut payload = Vec::new();
            let data = &mut payload;
            let finished = scoped(
                move || {
                    assert_ne!(main, std::thread::current().id());
                    rx.recv().unwrap();
                    data.push(42);
                    Finished { at: 1.5, ready }
                },
                || {
                    assert_eq!(main, std::thread::current().id());
                    let _ = tx.try_send(());
                    std::thread::yield_now();
                },
            );
            assert_eq!(payload, [42]);
            assert_eq!(finished.at, 1.5);
            assert_eq!(finished.ready, ready);
        }
    }
}
