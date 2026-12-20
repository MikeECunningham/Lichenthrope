//! Source/Main/main.cpp (Wolfire Games LLC, Apache-2.0), ported to a Bevy schedule.
//! The world exists only between Engine::Initialize and Engine::Dispose.
mod geometry;
mod renderer;
use bevy_app::{App, First, Update};
use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
use bevy_tasks::{ComputeTaskPool, TaskPoolBuilder};
use lichenthrope_game::Runtime;
use std::time::{Duration, Instant};

#[derive(Resource)]
struct Display {
    rendering: bool,
    pacer: FramePacer,
}

#[derive(Default)]
struct FramePacer {
    next: Option<(i32, Instant)>,
}

impl FramePacer {
    /// Reserve one frame when due. Count both drawing and presentation
    /// against its budget, independent of the simulation's fixed step.
    fn wait(&mut self, limit: i32, now: Instant) -> Duration {
        if limit <= 0 {
            self.next = None;
            return Duration::ZERO;
        }
        let fps = limit.clamp(15, 500);
        let period = Duration::from_nanos(1_000_000_000 / fps as u64);
        let mut start = now;
        if let Some((active, due)) = self.next
            && active == fps
        {
            if now < due {
                return due - now;
            }
            // Ignore small timer overshoots when choosing the next deadline.
            // After a slow draw or a long pause, restart without a burst.
            if now - due <= period / 8 {
                start = due;
            }
        }
        self.next = Some((fps, start + period));
        Duration::ZERO
    }
}

fn pump(mut game: NonSendMut<Runtime>) {
    game.pump();
}

fn update(mut game: NonSendMut<Runtime>, mut simulation: NonSendMut<crate::engine::GameLoop>) {
    game.update(&mut *simulation);
}

fn frame(app: &mut App) {
    // Bevy's main schedule can run more often than the render sub-app.
    app.sub_apps_mut().main.run_default_schedule();
    let world = app.world();
    let display = world.resource::<Display>();
    let game = world.non_send::<Runtime>();
    if game.quitting() {
        app.world_mut().non_send_mut::<Runtime>().present();
    } else if display.rendering || game.needs_save_prompt() {
        let (limit, menu) = game.frame_limit();
        let wait = app
            .world_mut()
            .resource_mut::<Display>()
            .pacer
            .wait(limit, Instant::now());
        if wait.is_zero() {
            renderer::draw(app);
        } else {
            // Keep input and simulation responsive between presentations.
            let poll = Duration::from_millis(if menu { 8 } else { 1 });
            std::thread::sleep(wait.min(poll));
        }
    }
    app.world_mut().clear_trackers();
}

/// Presentation follows the monotonic clock. The engine requests zero or more complete
/// simulation ticks in Update. In particular, a rollback may run Update's
/// fixed-step schedule several times without repeating extraction, draw passes or submit.
pub(crate) fn run(runtime: Runtime, disable_rendering: bool) -> Runtime {
    if crate::chronicle::failed() {
        return runtime;
    }
    // Bound Bevy's executor on many-core hosts. Heavy native-facing jobs use
    // the scoped pool configured by jobs::install with their own stack/TLS rules.
    ComputeTaskPool::get_or_init(|| {
        TaskPoolBuilder::new()
            .num_threads(crate::jobs::workers().clamp(1, 8) as usize)
            .thread_name("Lichenthrope ECS".into())
            .stack_size(8 * 1024 * 1024)
            .on_thread_spawn(crate::portable::rounding)
            .build()
    });
    let mut app = App::new();
    app.insert_non_send(runtime)
        .insert_non_send(crate::engine::GameLoop::new())
        .insert_resource(Display {
            rendering: !disable_rendering,
            pacer: FramePacer::default(),
        })
        .add_systems(First, pump)
        .add_systems(Update, update)
        .add_plugins(renderer::GameRenderer);
    // Both schedules only call the non-Send engine owner. Launching an
    // executor per input poll adds an extra barrier before the fixed ticks.
    for label in [First.intern(), Update.intern()] {
        app.edit_schedule(label, |s| {
            s.set_executor(bevy_ecs::schedule::SingleThreadedExecutor::new());
        });
    }
    app.finish();
    app.cleanup();
    eprintln!("Lichenthrope · Rust frame schedule active · Bevy RenderApp");
    while !app.world().non_send::<Runtime>().quitting() {
        frame(&mut app);
    }
    app.world_mut()
        .remove_non_send::<Runtime>()
        .expect("session owner")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_includes_draw_and_present_and_never_wraps_when_late() {
        let mut pacer = FramePacer::default();
        let start = Instant::now();
        let dt = Duration::from_nanos(16_666_666);
        assert!(pacer.wait(60, start).is_zero());
        assert_eq!(
            pacer.wait(60, start + Duration::from_millis(10)),
            dt - Duration::from_millis(10)
        );
        let late = start + Duration::from_millis(35);
        assert!(pacer.wait(60, late).is_zero());
        assert_eq!(pacer.wait(60, late), dt);
        let resume = start + Duration::from_secs(43_200);
        assert!(pacer.wait(60, resume).is_zero());
        assert_eq!(pacer.wait(60, resume), dt);
        assert!(pacer.wait(0, resume).is_zero());
        assert!(pacer.wait(900, resume).is_zero());
        assert_eq!(pacer.wait(900, resume), Duration::from_millis(2));
        assert!(pacer.wait(1, resume).is_zero());
        assert_eq!(pacer.wait(1, resume).as_nanos(), 66_666_666);
    }

    #[test]
    fn scheduling_jitter_does_not_accumulate_at_fractional_frame_periods() {
        let start = Instant::now();
        let mut clock = FramePacer::default();
        for i in 0..144 {
            let now = start
                + Duration::from_nanos(1_000_000_000 * i / 144 + if i == 0 { 0 } else { 110_000 });
            assert!(clock.wait(144, now).is_zero());
        }
        let elapsed = clock.next.unwrap().1 - start;
        assert!(elapsed.abs_diff(Duration::from_secs(1)) < Duration::from_micros(1));
    }
}
