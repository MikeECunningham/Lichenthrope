//! Bullet 2.89 in Rust, including Overdone's parallel world and contact history.
//! Both the game crate and the Bevy driver use this module graph. The C++
//! comparison harness compiles it separately, without the game feature.
#[path = "../src/physics.rs"]
pub mod physics;
pub use physics::collision;
