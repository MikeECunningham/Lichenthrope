//! One execution per simulation tick, including catch-up and corrections.
//!
//! Campaign callbacks, input devices, the scene and the AngelScript VM share
//! the main thread. Explicit dependencies protect their original ordering.
//! Output systems get immutable, pointer-free snapshots. No worker touches
//! the current scene, a session socket or another system's output.
use super::perception::{self, Perception};
use crate::chronicle::{self, reduce};
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::ScheduleLabel;
use lichenthrope_game::EngineCall;
use lichenthrope_game::EngineOp::{self, *};

pub(super) enum Dispatch {
    Live(lichenthrope_game::EngineFrame),
    #[cfg(test)]
    Test(Box<dyn FnMut(EngineCall<'_>) -> i32>),
}

pub(super) struct Frame {
    pub dispatch: Dispatch,
    pub timing: super::timing::Sample,
}
impl Frame {
    #[inline]
    pub(super) fn call(&mut self, request: EngineCall<'_>) -> i32 {
        match &mut self.dispatch {
            Dispatch::Live(frame) => frame.dispatch(request),
            #[cfg(test)]
            Dispatch::Test(answer) => answer(request),
        }
    }
    fn run(&mut self, op: EngineOp) -> i32 {
        self.call(EngineCall::Step(op, 0))
    }
    fn yes(&mut self, op: EngineOp) -> bool {
        self.run(op) != 0
    }
}

#[derive(Resource, Clone, Copy, Default)]
pub(super) struct Tick {
    pub fixed: bool,
    pub streaming: bool,
    pub capture: bool,
    pub paired: bool,
    pub replay: bool,
}
#[derive(Resource, Default)]
pub(super) struct Break(pub bool);

#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Simulate;

pub(super) fn install(world: &mut World) {
    world.init_resource::<Tick>();
    world.init_resource::<Break>();
    world.init_resource::<Perception>();
    world.init_resource::<perception::SquadSight>();
    reduce::register(world);
    let mut steps = Schedule::new(Simulate);
    // The owner must run the scene and VM serially. Forking separate tasks
    // for a small input diff, sort and checksum costs more than the work,
    // even with 24 actors. Large jobs still use the scoped Bevy worker pool.
    steps.set_executor(bevy_ecs::schedule::SingleThreadedExecutor::new());
    steps.add_systems((
        (
            inputs,
            perception::capture,
            (perception::index_motion, perception::index_reports),
            scene,
            scripts,
            retire,
            observe,
            finish_tick,
            commit,
        )
            .chain(),
        reduce::encode_commands
            .after(inputs)
            .before(commit)
            .run_if(streaming),
        reduce::actors
            .after(observe)
            .before(commit)
            .run_if(streaming),
        reduce::trace
            .after(reduce::actors)
            .after(finish_tick)
            .before(commit)
            .run_if(streaming),
        reduce::checksum
            .after(reduce::actors)
            .after(finish_tick)
            .before(commit)
            .run_if(streaming),
    ));
    world.add_schedule(steps);
}

fn streaming(tick: Res<Tick>) -> bool {
    tick.streaming
}

fn inputs(mut frame: NonSendMut<Frame>, tick: Res<Tick>, mut keys: ResMut<reduce::Commands>) {
    crate::portable::rounding();
    if tick.fixed {
        frame.run(BeginTick(chronicle::script_tick(true)));
        if tick.streaming {
            chronicle::events::begin(tick.replay, frame.run(SeatCount));
        }
    }
    frame.run(Avatar);
    frame.run(DebugDraw);
    if !frame.yes(Paused) {
        frame.run(GameClock);
    }
    if tick.paired && tick.capture && !tick.replay {
        chronicle::poll_local(|op| frame.run(op), chronicle::Poll::Advance);
    }
    if !tick.replay {
        if !tick.streaming || !chronicle::viewing() {
            frame.run(Controls);
        }
        if tick.capture {
            // In a linked game the next Inject replaces device state with
            // synchronized inputs for all computers. A menu is always
            // attached to the physical device and has no prediction delay.
            if tick.paired {
                frame.run(Toggle);
            }
            chronicle::capture_menus(frame.run(Capture) as u32);
        }
        if tick.fixed {
            chronicle::orders::sample();
        }
        if tick.paired {
            chronicle::stage(frame.run(SeatCount));
        }
    }
    if tick.fixed {
        chronicle::orders::resolve();
    }
    if tick.streaming {
        if !tick.capture || tick.paired {
            frame.run(Inject);
        }
        lichenthrope_game::timeline::views::simulation_menus(Some(chronicle::simulated_menus()));
        keys.capture();
    }
}

fn scene(
    mut frame: NonSendMut<Frame>,
    tick: Res<Tick>,
    mut perception: ResMut<Perception>,
    mut reports: ResMut<perception::SquadSight>,
) {
    frame.timing.mark(0);
    crate::portable::rounding();
    frame.run(Flares);
    // Controls can pause the current tick. Network operations can also
    // disconnect during a step, so re-check before synchronizing meshes.
    if frame.yes(Paused) {
        frame.run(Camera);
    } else {
        reports.apply(|| perception.apply(|| frame.run(Scene(chronicle::floor_claim_key()))));
        // Prediction retries have already been counted on the first pass.
        if !tick.replay {
            lichenthrope_game::traffic::simulation_tick();
        }
    }
    if frame.yes(Online) {
        frame.run(SyncObjects);
    }
    if frame.yes(Online) {
        frame.run(SyncMeshes);
    }
    if !frame.yes(Playing) {
        frame.run(Editor);
    }
    frame.run(Bake);
    if !frame.yes(Paused) {
        frame.run(Effects);
    }
}

fn scripts(mut frame: NonSendMut<Frame>, tick: Res<Tick>) {
    frame.timing.mark(1);
    crate::portable::rounding();
    chronicle::events::teams(|seat, target, team| frame.yes(ChangeTeam { seat, target, team }));
    while let Some(action) = chronicle::events::take_menu() {
        frame.run(Request(action));
        if action == lichenthrope_game::WorldAction::Restart {
            break;
        }
    }
    frame.run(Level);
    if !tick.fixed && tick.local_menu_after_scene() {
        frame.run(Toggle);
    }
    if tick.fixed {
        frame.run(FlushCharacters);
    }
}

fn retire(mut frame: NonSendMut<Frame>, tick: Res<Tick>) {
    frame.timing.mark(2);
    // Deleting a parent can enqueue its children. A size snapshot loses
    // those children, and keeping a borrowed iterator risks invalidation.
    let mut index = 0;
    while index < frame.run(DeleteCount) as usize {
        frame.call(EngineCall::Step(DeleteAt, index));
        index += 1;
    }
    frame.run(ClearDeletes);
    frame.run(Profiles);
    if tick.fixed {
        frame.run(LocalSessionTick);
        frame.run(Campaign);
        frame.run(ResolveGroups);
        chronicle::checkpoint::finalize_scripts();
        chronicle::mod_sync::commit();
    }
}

fn observe(
    mut frame: NonSendMut<Frame>,
    tick: Res<Tick>,
    reports: Res<perception::SquadSight>,
    mut snapshot: ResMut<reduce::Observation>,
) {
    frame.timing.mark(3);
    if tick.streaming {
        frame.call(EngineCall::Observe(snapshot.buffer()));
        snapshot.capture(&reports.0);
    }
}

fn finish_tick(mut frame: NonSendMut<Frame>, tick: Res<Tick>, mut rules: ResMut<reduce::Rules>) {
    frame.timing.mark(4);
    if tick.streaming {
        rules.capture();
    }
    if tick.fixed {
        frame.run(EndTick);
    }
}

fn commit(
    mut frame: NonSendMut<Frame>,
    tick: Res<Tick>,
    mut results: reduce::Results,
    mut done: ResMut<Break>,
) {
    frame.timing.mark(5);
    done.0 = false;
    if !tick.fixed {
        return;
    }
    lichenthrope_game::timeline::views::simulation_menus(None);
    chronicle::events::end();
    let stop = chronicle::end(&mut results);
    if tick.streaming && chronicle::checkpoint::requested() {
        frame.run(Checkpoint);
    }
    // A physical Escape press isn't a gameplay command. In particular it
    // must never stop one of the services partway through the current tick.
    if !stop && tick.local_menu_after_scene() {
        frame.run(Toggle);
    }
    if stop {
        frame.run(Stop);
    }
    // A transition belongs to a particular simulation tick. A longer
    // render batch must not run extra AI or controller samples on the old map.
    done.0 = stop
        || (tick.streaming
            && (chronicle::checkpoint::at_destination() || frame.run(StatePending) != 0));
}

impl Tick {
    fn local_menu_after_scene(&self) -> bool {
        !self.replay && (!self.streaming || self.capture && !self.paired)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_menu_is_owned_by_current_devices_only() {
        let mut tick = Tick::default();
        assert!(tick.local_menu_after_scene());
        tick.streaming = true;
        assert!(!tick.local_menu_after_scene());
        tick.capture = true;
        assert!(tick.local_menu_after_scene());
        tick.paired = true;
        assert!(!tick.local_menu_after_scene());
        tick.paired = false;
        tick.replay = true;
        assert!(!tick.local_menu_after_scene());
    }
}
