//! Test unseeded legacy math without linking the application's quaternion
//! symbols or normal deterministic scalar exports into the reference.
#![allow(dead_code, unused_imports)]
extern crate self as lichenthrope_game;
extern crate self as lichenthrope_physics;

include!("random.rs");
#[path = "../../game/src/asset/kinds.rs"]
mod asset_kinds;
#[path = "../../src"]
mod physics {
    pub mod scalar;
}
#[path = "../../src/collision.rs"]
mod collision;
#[path = "../../src/movement.rs"]
mod movement;
#[path = "../../game/src/movement_blend.rs"]
mod movement_blend;
#[path = "../../src/quaternions.rs"]
mod quaternions;
#[path = "../../game/src/graphics/particles/model.rs"]
mod particles;
pub use particles::wind_at;
#[path = "../../src/engine_math.rs"]
mod engine_math;
#[path = "../../src/flags.rs"]
mod flags;
#[path = "../../src/pcg.rs"]
mod pcg;
