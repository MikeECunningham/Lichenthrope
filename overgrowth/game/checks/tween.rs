//! Use the same class descriptors as the game when comparing easing curves.
#![allow(dead_code, unused_imports, unused_macros)]
type Ptr = *mut u8;

#[path = "../src/class.rs"]
mod class;
#[path = "../src/gui/imui/im_tween/curve.rs"]
mod curve;
#[path = "../src/gui/imui/im_tween/instances.rs"]
mod instances;
