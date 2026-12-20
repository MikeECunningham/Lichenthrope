//! Link a small driver against the shipping Rust MT and shuffle.
#![allow(dead_code, unused_imports)]
#[path = "../../game/src/random/mt.rs"]
mod random;

#[unsafe(no_mangle)]
unsafe extern "C" fn shuffle(seed: u32, entries: *mut i32, count: usize, after: *mut u32) {
    let mut rng = random::Twister::seeded(seed);
    let values = unsafe { std::slice::from_raw_parts_mut(entries, count) };
    random::shuffle(&mut rng, values);
    for i in 0..16 {
        unsafe { after.add(i).write(random::lich_mt_draw(&mut rng)) }
    }
    // A later shuffle uses the advanced stream, including any rejected draws.
    random::shuffle(&mut rng, values);
    unsafe { after.add(16).write(random::lich_mt_draw(&mut rng)) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn draw_words(seed: u32, out: *mut u32, n: usize) {
    let mut rng = random::Twister::seeded(seed);
    for word in unsafe { std::slice::from_raw_parts_mut(out, n) } {
        *word = random::lich_mt_draw(&mut rng);
    }
}
