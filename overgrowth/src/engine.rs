//! Source/Main/engine.cpp, Engine::Update. Copyright 2022 Wolfire Games LLC,
//! modified by Overgrowth Online. Apache-2.0. The state transitions and the
//! cadence of simulation vs menu updates live here.
use lichenthrope_game::{Driver, EngineCall, EngineOp};

mod perception;
mod ticks;
mod timing;
use crate::combat::injuries::Injuries;
use bevy_ecs::prelude::{Schedule, World};
use ticks::{Frame, Tick};

// The fixed schedule owns a separate timeline world. The frontend may
// render once while this world advances zero, one or many times.
pub(crate) struct GameLoop {
    world: World,
    steps: Schedule,
}
impl GameLoop {
    pub(crate) fn new() -> Self {
        let mut world = World::new();
        world.init_resource::<Injuries>();
        let steps = ticks::schedule(&mut world);
        Self { world, steps }
    }
    fn call(&mut self, op: EngineOp, index: usize) -> i32 {
        (self.world.non_send_mut::<Frame>().0)(EngineCall::Step(op, index))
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
            self.world.non_send_mut::<Frame>().1.begin(tick);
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
            self.steps.run(&mut self.world);
        }
        if profiling {
            self.world.non_send_mut::<Frame>().1.finish();
        }
        self.world.resource::<ticks::Break>().0
    }
}

// SAFETY: the frame is owned by this update only. Frame is a non-send
// resource, removed after the last tick and before returning to the engine.
// The schedule balances BeginTick/EndTick, including prediction replay.
unsafe impl Driver for GameLoop {
    type Scene = crate::scene::Coordinator;
    fn confirmed_chapter_ticks(&self) -> Option<u64> {
        crate::chronicle::checkpoint::confirmed_chapter_ticks()
    }
    fn run(&mut self, ui_steps: i32, dispatch: impl FnMut(EngineCall<'_>) -> i32 + 'static) {
        self.world
            .insert_non_send(Frame(Box::new(dispatch), Default::default()));
        update(ui_steps, self);
        self.world
            .remove_non_send::<Frame>()
            .expect("active engine frame");
    }
}

fn update(ui_steps: i32, game: &mut GameLoop) {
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
                    if (game.world.non_send_mut::<Frame>().0)(EngineCall::ReplayLevel(&map, &level))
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
        GameLoop::new().run(steps, move |call| {
            let EngineCall::Step(op, idx) = call else {
                return 0;
            };
            log.borrow_mut().push((op, idx));
            answer(op, idx)
        });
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
        assert!(!actions.contains(&Scene));
        assert_eq!(actions.iter().filter(|&&op| op == UiClock).count(), 2);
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
        assert!(!actions.contains(&Scene) && !actions.contains(&Effects));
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
        for action in [GameClock, Scene, Level, Toggle] {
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
