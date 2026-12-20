//! Causal simulation, networking and persistent timelines. The client only
//! samples devices and presents a view of these types.
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
pub mod animation;
mod bot;
pub mod campaign;
mod combat;
pub mod cosmetics;
mod director;
pub mod import;
mod inventory;
pub mod lobby;
pub mod model;
pub mod modes;
pub mod mods;
mod nav;
pub mod net;
mod physics;
pub mod ragdoll;
pub mod scenery;
pub mod script;
pub mod shop;
mod sim;
mod spatial;
mod timeline;
pub mod traits;
pub mod variant;
pub use sim::Simulation;
pub use timeline::{CheckpointInfo, Cue, Recording, Timeline, hex};
pub const SIMULATION_VERSION: u32 = 3;
pub const FORMAT_VERSION: u32 = 2;
