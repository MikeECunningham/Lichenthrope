//! MT19937 state and selection with the Linux SDK’s word consumption.
pub(super) const WORDS: usize = 624;
#[repr(C)]
#[derive(Clone)]
pub struct Twister {
    pub(super) words: [u32; WORDS],
    pub(super) next: u32,
}

#[unsafe(no_mangle)]
extern "C" fn lich_mt_init(state: &mut Twister, seed: u32) {
    state.words[0] = seed;
    for i in 1..WORDS {
        let x = state.words[i - 1];
        state.words[i] = (x ^ (x >> 30))
            .wrapping_mul(1812433253)
            .wrapping_add(i as u32);
    }
    state.next = WORDS as u32;
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_mt_draw(state: &mut Twister) -> u32 {
    if state.next >= WORDS as u32 {
        for i in 0..WORDS {
            let x = (state.words[i] & 0x8000_0000) | (state.words[(i + 1) % WORDS] & 0x7fff_ffff);
            state.words[i] = state.words[(i + 397) % WORDS]
                ^ (x >> 1)
                ^ if x & 1 == 1 { 0x9908_b0df } else { 0 };
        }
        state.next = 0;
    }
    let mut y = state.words[state.next as usize];
    state.next += 1;
    y ^= y >> 11;
    y ^= (y << 7) & 0x9d2c_5680;
    y ^= (y << 15) & 0xefc6_0000;
    y ^ (y >> 18)
}

impl Twister {
    pub fn seeded(seed: u32) -> Self {
        let mut state = Self {
            words: [0; WORDS],
            next: 0,
        };
        lich_mt_init(&mut state, seed);
        state
    }

    // Match the two 32-bit draws used by generate_canonical<double,53>.
    pub(crate) fn probability(&mut self) -> f64 {
        const SCALE: f64 = 4294967296.0;
        let low = f64::from(lich_mt_draw(self));
        let high = f64::from(lich_mt_draw(self));
        ((low + high * SCALE) / (SCALE * SCALE)).min(1.0f64.next_down())
    }

    // Multiply-high mapping with rejection. Draw even for a singleton to
    // leave the progression stream at the same word as the original game.
    pub(crate) fn index(&mut self, count: u32) -> usize {
        debug_assert!(count > 0);
        let threshold = count.wrapping_neg() % count;
        loop {
            let product = u64::from(lich_mt_draw(self)) * u64::from(count);
            if product as u32 >= threshold {
                return (product >> 32) as usize;
            }
        }
    }
}

/// Preserve the Linux game's shuffle and exact word consumption. For short
/// lists two swaps fit in one uniform index. The first swap stands alone
/// when the list length is even. Empty and singleton lists draw nothing.
pub(crate) fn shuffle<T>(rng: &mut Twister, values: &mut [T]) {
    let n = u32::try_from(values.len()).expect("too many players");
    if n <= 1 {
        return;
    }
    if n > u32::MAX / n {
        for i in 1..n {
            values.swap(i as usize, rng.index(i + 1));
        }
        return;
    }
    let mut i = 1;
    if n.is_multiple_of(2) {
        values.swap(1, rng.index(2));
        i += 1;
    }
    while i < n {
        let choices = i + 2;
        let pair = rng.index((i + 1) * choices);
        values.swap(i as usize, pair / choices as usize);
        values.swap(i as usize + 1, pair % choices as usize);
        i += 2;
    }
}
