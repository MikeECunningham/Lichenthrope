//! Shared match seed and scoped game, script, pose and contact streams.
//! The host enters a step and supplies stable job and actor identities.
mod draws;
pub use draws::{Submission, actor, draw, enter_step, grant, in_range, leave_step, submission};
pub(crate) use draws::{
    attack_range, clock_seed, loading, pose_rand, pose_range, range_guard, reseed, script_phase, script_rand,
    script_range,
};
use std::sync::atomic::{AtomicU64, Ordering};
mod contact;
pub(crate) use contact::impact;
pub use contact::{Stream, begin_contacts, end_contacts};
mod mt;
pub use mt::{Twister, lich_mt_draw};
pub mod games;
static SEED: AtomicU64 = AtomicU64::new(0);
pub fn seed() -> Option<u32> {
    SEED.load(Ordering::Acquire)
        .checked_sub(1)
        .map(|v| v as u32)
}
pub fn restore_seed(seed: u32) {
    SEED.store(u64::from(seed) + 1, Ordering::Release);
    games::reset();
}
pub fn mix_seed(root: u32, domain: usize, generation: u64) -> u32 {
    // SplitMix64 finalizer over the map generation and stream tag.
    let mut x = (u64::from(root) << 32) | (domain as u64 + 1);
    x = x.wrapping_add(generation.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (x ^ (x >> 31)) as u32
}

/// Match the engine's inclusive integer-to-float mapping. A constant
/// interval never consumes a draw from the current stream.
pub fn range(min: f32, max: f32) -> f32 {
    draws::range(min, max, draw)
}
