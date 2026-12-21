//! Snapshot positions and intent before the scene or scripts advance.
//! Seeing an actor and remembering a sighting are separate. The game still
//! performs visibility tests, team checks and damage on live actors.
use super::ticks::{Frame, Tick};
use bevy_ecs::prelude::*;
use lichenthrope_game::{ActorMotion, EngineCall};

#[derive(Resource, Default)]
pub(super) struct Perception(Vec<ActorMotion>);

#[derive(Resource, Default)]
pub(super) struct SquadSight(pub(super) lichenthrope_game::Reports);

pub(super) fn capture(
    mut frame: NonSendMut<Frame>,
    tick: Res<Tick>,
    mut read: ResMut<Perception>,
    mut reports: ResMut<SquadSight>,
) {
    read.0.clear();
    reports.0.clear();
    if tick.fixed {
        reports.0.set_focus(true);
        frame.call(EngineCall::ReadActors(
            &mut read.0,
            true,
            Some(&mut reports.0),
        ));
    }
}

pub(super) fn index_motion(mut read: ResMut<Perception>) {
    read.0.sort_unstable_by_key(|row| row.id);
}
pub(super) fn index_reports(mut reports: ResMut<SquadSight>) {
    reports.0.index();
}

impl SquadSight {
    pub(super) fn apply<T>(&mut self, run: impl FnOnce() -> T) -> T {
        self.0.during(run)
    }
}
impl Perception {
    pub(super) fn apply<T>(&mut self, run: impl FnOnce() -> T) -> T {
        ActorMotion::with_view(&mut self.0, crate::chronicle::active(), run)
    }
}
