//! Threaded level load. The display thread may pump SDL, draw the loading
//! screen and service errors while the worker constructs the next level.
//! An unsuccessful read still terminates the loop. No UI flag doubles as a
//! cross-thread synchronization primitive.
use super::*;

pub(super) struct Finished {
    pub(super) at: f32,
    pub(super) ready: bool,
}

fn scoped<T: Send>(load: impl FnOnce() -> T + Send, mut screen: impl FnMut()) -> T {
    std::thread::scope(|scope| {
        let enter = crate::job::prepare_loader();
        let job = std::thread::Builder::new()
            .name("Level loading".into())
            // Match the engine's pthread stack for deep XML and scene trees.
            .stack_size(8 * 1024 * 1024)
            .spawn_scoped(scope, move || {
                enter();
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
/// Called on the main thread for an exclusively loading engine. The active
/// engine must stay published and its new scene must be used only by the
/// loading worker until the scope has joined.
pub(super) unsafe fn drive(engine: Ptr, path: &crate::AssetPath) -> bool {
    unsafe {
        // Only the immutable path crosses threads. The engine publishes a
        // single instance for its whole lifetime. It cannot be replaced
        // inside the loading loop, even while the UI services requests.
        assert_eq!(engine_instance(), engine);
        *engine.add(ENGINE_LOADING_IN_PROGRESS).cast::<bool>() = true;
        *engine.add(ENGINE_LAST_LOADING_INPUT_TIME).cast::<i32>() = ffi::sdl_ts_get_ticks() as i32;
        let done = scoped(
            || load_level_data(engine_instance(), path),
            || {
                ffi::engine_load_screen_loop(engine, true);
                ffi::display_last_queued_error();
            },
        );
        *engine.add(ENGINE_FINISHED_LOADING_TIME).cast::<f32>() = done.at;
        *engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() = done.ready;
        *engine.add(ENGINE_LOADING_IN_PROGRESS).cast::<bool>() = false;
        done.ready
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
