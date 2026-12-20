// Shared by the standalone engine math and attack drivers.
#[allow(unused_imports)]
#[path = "../../game/src"]
mod game {
    pub mod random;
}
#[allow(unused_imports)]
mod random {
    pub(crate) use crate::game::random::attack_range;
    pub use crate::game::random::*;
}
mod script_state {
    pub(crate) fn describe_draw(_: i32) {}
}

// Only the reference C++ drivers still need linker interception.
#[unsafe(no_mangle)]
extern "C" fn __wrap_srand(seed: u32) {
    game::random::reseed(seed)
}
#[unsafe(no_mangle)]
extern "C" fn __wrap_rand() -> i32 {
    random::draw()
}
#[unsafe(no_mangle)]
extern "C" fn lich_pose_rand() -> i32 {
    game::random::pose_rand()
}
#[unsafe(no_mangle)]
extern "C" fn lich_pose_range(a: f32, b: f32) -> f32 {
    game::random::pose_range(a, b)
}
#[unsafe(no_mangle)]
extern "C" fn lich_clock_seed(clock: u32) -> u32 {
    game::random::clock_seed(clock)
}
mod rules {
    // The driver never serializes. These bounds allow compiling the real
    // independent game RNG streams without the rest of the online runtime.
    pub trait Archive {
        fn reading(&self) -> bool;
        fn word(&mut self, value: u32) -> Result<u32, &'static str>;
        unsafe fn region(&mut self, data: *mut u8, n: usize) -> Result<(), &'static str>;
    }
}
mod timeline {
    pub fn active() -> bool {
        false
    }
}
