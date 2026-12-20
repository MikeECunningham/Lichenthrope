//! Test unseeded legacy math without linking the application's quaternion
//! symbols or normal deterministic scalar exports into the reference.
#![allow(dead_code, unused_imports)]
extern crate self as lichenthrope_game;

include!("random.rs");
#[path = "../../src"]
mod physics {
    pub mod scalar;
}
#[path = "../../src/collision.rs"]
mod collision;
#[path = "../../src/engine_math.rs"]
mod engine_math;
#[path = "../../src/flags.rs"]
mod flags;
#[path = "../../src/pcg.rs"]
mod pcg;
