//! Source/Main/engine.cpp, Engine::Update. Copyright 2022 Wolfire Games LLC,
//! modified by Overgrowth Online. Apache-2.0. The state transitions and the
//! cadence of simulation vs menu updates live here.
use lichenthrope_game::{Driver, EngineCall, EngineOp};

mod perception;
mod ticks;
mod timing;
use crate::combat::injuries::Injuries;
use bevy_app::{App, Plugin, Update};
use bevy_ecs::prelude::{Schedule, World};
use ticks::{Dispatch, Frame, Simulate, Tick};

/// Install the simulation in the main world. Its cadence is controlled
/// by the recorded timeline, independently of presentation and FixedTime.
pub(crate) struct Simulation;
impl Plugin for Simulation {
    fn build(&self, app: &mut App) {
        app.init_resource::<Injuries>();
        ticks::install(app.world_mut());
        app.add_systems(Update, run_frame);
    }
}

fn run_frame(world: &mut World) {
    // Only this exclusive system can drive a simulation. Keep the runtime
    // out of reach of other systems while its scene and clock are borrowed.
    let mut runtime = world
        .remove_non_send::<lichenthrope_game::Runtime>()
        .expect("session owner");
    world.schedule_scope(Simulate, |world, steps| {
        runtime.update(&mut GameLoop { world, steps });
    });
    world.insert_non_send(runtime);
}

struct GameLoop<'w> {
    world: &'w mut World,
    steps: &'w mut Schedule,
}

impl GameLoop<'_> {
    fn drive(&mut self, ui_steps: i32, dispatch: Dispatch) {
        assert!(
            !self.world.contains_non_send::<Frame>(),
            "nested engine update"
        );
        self.world.insert_non_send(Frame {
            dispatch,
            timing: Default::default(),
        });
        let scope = ActiveFrame(self);
        update(ui_steps, scope.0);
    }
    fn call(&mut self, op: EngineOp, index: usize) -> i32 {
        self.world
            .non_send_mut::<Frame>()
            .call(EngineCall::Step(op, index))
    }
    fn settle(&mut self) {
        crate::chronicle::settle(|| {
            use EngineOp::*;
            // Prop culling and script queries both consult the world transform
            // before the first per-camera skinning pass. Place groups and
            // mounts after resetting the skeleton, just as on a normal tick.
            let clock = crate::chronicle::script_tick(false);
            for op in [
                BeginTick(clock),
                Inject,
                FlushCharacters,
                ResolveGroups,
                EndTick,
            ] {
                self.call(op, 0);
            }
        });
    }
    fn advance(&mut self, tick: Tick) -> bool {
        let profiling = timing::Sample::enabled();
        if profiling {
            self.world.non_send_mut::<Frame>().timing.begin(tick);
        }
        *self.world.resource_mut::<Tick>() = tick;
        if tick.fixed {
            self.world
                .resource_scope(|world, mut totals: bevy_ecs::prelude::Mut<Injuries>| {
                    totals.run(|| {
                        lichenthrope_game::Removals::during(Injuries::discard, || {
                            self.steps.run(world);
                        });
                    });
                });
        } else {
            self.steps.run(self.world);
        }
        if profiling {
            self.world.non_send_mut::<Frame>().timing.finish();
        }
        self.world.resource::<ticks::Break>().0
    }
}

// Removing the frame on unwind matters too. Its handle refers to the current
// engine, which may be destroyed before the rest of the main world.
struct ActiveFrame<'a, 'w>(&'a mut GameLoop<'w>);
impl Drop for ActiveFrame<'_, '_> {
    fn drop(&mut self) {
        self.0.world.remove_non_send::<Frame>();
    }
}

// SAFETY: ActiveFrame bounds access to this update. The Simulate schedule
// balances BeginTick/EndTick, including prediction replay. The engine handle
// is only read by main-thread systems, after checking the live menu and map.
unsafe impl Driver for GameLoop<'_> {
    fn confirmed_chapter_ticks(&self) -> Option<u64> {
        crate::chronicle::checkpoint::confirmed_chapter_ticks()
    }
    fn run(&mut self, ui_steps: i32, frame: lichenthrope_game::EngineFrame) {
        self.drive(ui_steps, Dispatch::Live(frame));
    }
}

fn update(ui_steps: i32, game: &mut GameLoop<'_>) {
    use EngineOp::*;
    macro_rules! run {
        ($op:ident) => {
            game.call($op, 0)
        };
    }
    macro_rules! yes {
        ($op:ident) => {
            run!($op) != 0
        };
    }

    run!(Sound);
    if yes!(ShuttingDown) {
        run!(StopNetwork);
    }
    if yes!(Online) {
        run!(Receive);
    }

    if !yes!(Loaded) || yes!(Waiting) {
        run!(QuietAssets);
        for _ in 0..ui_steps {
            run!(UiInput);
            run!(UiClock);
            if yes!(MenuActive) && !yes!(Waiting) {
                run!(MenuUpdate);
                if yes!(MenuClosing) {
                    run!(DeleteMenu);
                } else if !yes!(StatePending) {
                    run!(Popups);
                }
            }
        }
        run!(MenuSound);
        if yes!(Waiting) {
            run!(ClearWait);
            // Only the host's level start releases a joining client.
            let waiting = if yes!(IsClient) {
                !yes!(MapStart)
            } else {
                yes!(LoadingInputPending)
                    && (yes!(HasTip) || yes!(Online))
                    && !yes!(SkipPause)
                    && !yes!(NoDialogs)
                    && !yes!(Interrupted)
            };
            if waiting {
                run!(Wait);
            } else if yes!(StartPaused) {
                run!(Pause);
            }
        }
        run!(Campaign);
        if yes!(Loaded) && !yes!(Waiting) {
            game.settle();
        }
        return;
    }

    game.settle();
    if yes!(Playing) {
        run!(LevelAssets);
    } else {
        run!(QuietAssets);
    }
    if lichenthrope_game::timeline::views::held() {
        use crate::chronicle::rollback::Gate;
        match crate::chronicle::rollback::hold() {
            Gate::Pause => (),
            Gate::Advance => {
                game.call(LinkedPause(false), 0);
            }
            _ => {
                game.call(LinkedPause(false), 0);
                run!(Stop);
                return;
            }
        }
    }
    if yes!(Paused) {
        let linked = lichenthrope_game::timeline::views::held();
        for _ in 0..ui_steps {
            run!(UiClock);
            run!(Avatar);
            run!(DebugDraw);
            if linked {
                crate::chronicle::poll_local(|op| game.call(op, 0), crate::chronicle::Poll::Paused);
            } else {
                run!(UiInput);
                run!(UiCamera);
                if !yes!(Playing) {
                    run!(Editor);
                }
                run!(Level);
                run!(PausedCharacters);
                run!(Toggle);
            }
            run!(Profiles);
        }
    } else {
        if yes!(HasSlowMo) && !yes!(AllowCinema) {
            run!(CancelSlowMo);
        }
        let fixed = crate::chronicle::active();
        let streaming = fixed && crate::chronicle::streaming();
        let paired = streaming && crate::chronicle::paired();
        let capture = streaming && crate::chronicle::sample_hardware();
        let viewing = streaming && crate::chronicle::viewing();
        if viewing {
            // Transport buttons control the displayed cursor. Consume them
            // before choosing the target and this frame's batch, including
            // while paused. No input poll belongs inside a playback tick.
            run!(UiInput);
            if crate::chronicle::leave_viewer() {
                run!(Stop);
                return;
            }
            use crate::chronicle::checkpoint::{self, Navigation};
            match checkpoint::navigation() {
                Navigation::Play => {}
                Navigation::Takeover => {
                    // Sample live input on the next display frame. The
                    // transport edge belongs to the viewer, never the player.
                    run!(Checkpoint);
                    return;
                }
                Navigation::Apply => {
                    run!(Checkpoint);
                }
                Navigation::Load(map, level) => {
                    if game
                        .world
                        .non_send_mut::<Frame>()
                        .call(EngineCall::ReplayLevel(&map, &level))
                        == 0
                    {
                        checkpoint::load_failed();
                    }
                    return;
                }
                Navigation::Wait => return,
            }
        }
        let game_steps = crate::chronicle::steps(run!(GameSteps));
        for _ in 0..ui_steps {
            run!(UiClock);
        }
        let mut remaining = game_steps;
        while remaining > 0 {
            let mut replay = false;
            if streaming && !paired && !capture {
                use crate::chronicle::rollback::probe;
                let depth = probe::depth();
                if depth != 0 {
                    if !yes!(PredictionAnchor) {
                        probe::failed();
                        run!(Stop);
                        break;
                    }
                    for _ in 0..depth {
                        if !crate::chronicle::begin()
                            || game.advance(Tick {
                                fixed,
                                streaming,
                                paired,
                                capture,
                                replay: true,
                            })
                        {
                            break;
                        }
                    }
                    if game.call(PredictionAnchor, 1) == 0 {
                        run!(Stop);
                        break;
                    }
                }
            }
            if paired {
                use crate::chronicle::rollback::Gate;
                match crate::chronicle::rollback::gate() {
                    Gate::Advance => (),
                    Gate::Stop => {
                        run!(Stop);
                        break;
                    }
                    Gate::Pause => {
                        game.call(LinkedPause(true), 0);
                        break;
                    }
                    Gate::Wait => {
                        if capture {
                            crate::chronicle::poll_local(
                                |op| game.call(op, 0),
                                crate::chronicle::Poll::Wait,
                            );
                        } else {
                            run!(UiInput);
                        }
                        break;
                    }
                    Gate::Pin => {
                        if !yes!(PredictionAnchor) {
                            break;
                        }
                    }
                    Gate::Restore => {
                        if game.call(PredictionAnchor, 1) == 0 {
                            run!(Stop);
                            break;
                        }
                        continue;
                    }
                    Gate::Replay => replay = true,
                }
            }
            if !replay {
                remaining -= 1;
            }
            if fixed && !crate::chronicle::begin() {
                run!(Stop);
                break;
            }
            if game.advance(Tick {
                fixed,
                streaming,
                paired,
                capture,
                replay,
            }) || yes!(Paused)
            {
                // A personal menu can freeze the game on the first of
                // several catch-up steps. Never record a second (idle)
                // tick that would advance actors during a UI-free replay.
                break;
            }
        }
        run!(GameSound);
    }
    run!(FinishLevel);
    if !crate::chronicle::active() {
        run!(Campaign);
    }
}

#[repr(C)]
struct HistoryEntry {
    skip: bool,
    same_type: bool,
    same_id: bool,
}

#[derive(Clone, Copy)]
enum Destination {
    Previous,
    Type,
    Id,
}

fn find_history(entries: &[HistoryEntry], mode: Destination) -> Option<usize> {
    entries.iter().position(|entry| {
        !entry.skip
            && match mode {
                Destination::Previous => true,
                Destination::Type => entry.same_type,
                Destination::Id => entry.same_id,
            }
    })
}

/// Caller commits the deque change only on success. A failed search leaves
/// the full campaign/menu history available for the next request.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_destination(mode: i32, ptr: *const HistoryEntry, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    // SAFETY: history is an immutable vector of len flags during the search.
    let history = unsafe { std::slice::from_raw_parts(ptr, len) };
    let mode = match mode {
        1 => Destination::Previous,
        2 => Destination::Type,
        3 => Destination::Id,
        _ => return len,
    };
    find_history(history, mode).unwrap_or(len)
}

#[cfg(test)]
mod tests {
    use super::{EngineOp::*, *};
    use std::{cell::RefCell, rc::Rc};
    fn play(
        steps: i32,
        mut answer: impl FnMut(EngineOp, usize) -> i32 + 'static,
    ) -> Vec<(EngineOp, usize)> {
        let tape = Rc::new(RefCell::new(Vec::new()));
        let log = tape.clone();
        let mut app = App::new();
        app.add_plugins(Simulation);
        app.world_mut().schedule_scope(Simulate, |world, schedule| {
            GameLoop {
                world,
                steps: schedule,
            }
            .drive(
                steps,
                Dispatch::Test(Box::new(move |call| {
                    let EngineCall::Step(op, idx) = call else {
                        return 0;
                    };
                    log.borrow_mut().push((op, idx));
                    answer(op, idx)
                })),
            );
        });
        assert!(!app.world().contains_non_send::<Frame>());
        Rc::try_unwrap(tape)
            .expect("engine callback escaped the frame")
            .into_inner()
    }
    fn actions(steps: i32, answer: impl FnMut(EngineOp, usize) -> i32 + 'static) -> Vec<EngineOp> {
        play(steps, answer).into_iter().map(|v| v.0).collect()
    }

    #[test]
    fn no_state_or_level_tick_while_client_waits() {
        let actions = actions(2, |op, _| {
            matches!(op, Loaded | Waiting | IsClient | SkipPause) as i32
        });
        assert!(actions.contains(&Wait));
        assert!(!actions.contains(&Scene(None)));
        assert_eq!(actions.iter().filter(|&&op| op == UiClock).count(), 2);
    }
    #[test]
    fn frame_is_unpublished_even_if_a_driver_call_panics() {
        let mut app = App::new();
        app.add_plugins(Simulation);
        let owner = Rc::new(());
        let live = owner.clone();
        app.world_mut().schedule_scope(Simulate, |world, steps| {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mock = Dispatch::Test(Box::new(move |_| {
                    let _owner = &live;
                    panic!("test interrupted frame");
                }));
                GameLoop { world, steps }.drive(1, mock);
            }));
            assert!(result.is_err());
            assert!(!world.contains_non_send::<Frame>());
            assert_eq!(Rc::strong_count(&owner), 1);
        });
    }

    #[test]
    fn multiple_simulation_ticks_use_the_main_world_without_repeating_update() {
        use bevy_ecs::prelude::*;
        #[derive(Resource, Default)]
        struct Steps(u32);
        let mut app = App::new();
        app.add_plugins(Simulation)
            .init_resource::<Steps>()
            .add_systems(Simulate, |mut steps: ResMut<Steps>| steps.0 += 1);
        // Supply the same menu/clock decisions as a busy presentation frame.
        app.world_mut().schedule_scope(Simulate, |world, steps| {
            let mock = Dispatch::Test(Box::new(|call| match call {
                EngineCall::Step(Loaded | Playing, _) => 1,
                EngineCall::Step(GameSteps, _) => 4,
                _ => 0,
            }));
            GameLoop { world, steps }.drive(1, mock);
        });
        assert_eq!(app.world().resource::<Steps>().0, 4);
        assert!(!app.world().contains_non_send::<Frame>());
        assert!(app.world().contains_resource::<Injuries>());
    }
    #[test]
    fn pause_in_controls_stops_physics_immediately() {
        let mut paused = false;
        let actions = actions(1, move |op, _| {
            if op == Controls {
                paused = true;
            }
            (matches!(op, Loaded | Playing | GameSteps) || op == Paused && paused) as i32
        });
        assert!(actions.contains(&GameClock) && actions.contains(&Camera));
        assert!(!actions.contains(&Scene(None)) && !actions.contains(&Effects));
    }
    #[test]
    fn pause_at_end_of_step_stops_a_multistep_frame() {
        let mut paused = false;
        let actions = actions(2, move |op, _| match op {
            Loaded | Playing => 1,
            GameSteps => 8,
            Paused => paused as i32,
            Toggle => {
                paused = true;
                0
            }
            _ => 0,
        });
        for action in [GameClock, Scene(None), Level, Toggle] {
            assert_eq!(actions.iter().filter(|&&op| op == action).count(), 1);
        }
    }
    #[test]
    fn deletion_can_extend_the_queue() {
        let mut count = 1;
        let log = play(1, move |op, _| match op {
            Loaded | Playing | GameSteps => 1,
            DeleteCount => count,
            DeleteAt => {
                count = 3;
                0
            }
            _ => 0,
        });
        let deleted: Vec<_> = log
            .into_iter()
            .filter(|(op, _)| *op == DeleteAt)
            .map(|(_, i)| i)
            .collect();
        assert_eq!(deleted, [0, 1, 2]);
    }
    #[test]
    fn state_search_skips_transient_menus() {
        let flags = [
            HistoryEntry {
                skip: true,
                same_type: true,
                same_id: true,
            },
            HistoryEntry {
                skip: false,
                same_type: false,
                same_id: false,
            },
            HistoryEntry {
                skip: false,
                same_type: true,
                same_id: false,
            },
        ];
        assert_eq!(find_history(&flags, Destination::Previous), Some(1));
        assert_eq!(find_history(&flags, Destination::Type), Some(2));
        assert_eq!(find_history(&flags, Destination::Id), None);
    }
}
