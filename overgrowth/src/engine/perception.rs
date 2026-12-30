//! Snapshot positions and intent before the scene or scripts advance.
//! Seeing an actor and remembering a sighting are separate. The game still
//! performs visibility tests, team checks and damage on live actors.
#![forbid(unsafe_code)]
use super::ticks::{Frame, Tick};
use bevy_ecs::prelude::*;
use lichenthrope_game::{EngineCall, Perception, Reports};

pub(super) fn capture(
    mut frame: NonSendMut<Frame>,
    tick: Res<Tick>,
    mut read: ResMut<Perception>,
    mut reports: ResMut<Reports>,
) {
    read.clear();
    reports.clear();
    if tick.fixed {
        reports.set_focus(true);
        frame.call(EngineCall::ReadActors(&mut read, &mut reports));
    }
}

pub(super) fn index_motion(mut read: ResMut<Perception>) {
    read.index();
}
pub(super) fn index_reports(mut reports: ResMut<Reports>) {
    reports.index();
}
