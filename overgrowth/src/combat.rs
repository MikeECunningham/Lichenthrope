//! Actor health deltas are accumulated by the Bevy tick. Scalar damage,
//! recovery, guard decisions and script bindings live in the game crate.
pub(crate) use lichenthrope_game::combat::{CHECKS, Hit, lich_hit};
pub(crate) mod injuries;
