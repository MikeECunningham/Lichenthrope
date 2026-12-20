//! Integer stream used by the step scheduler and item rebound calculations.
use super::mix_seed;
use std::cell::Cell;

// Linux's default generator is a lagged additive sequence of 31 words.
// Indices are derived from the cursor so restoring one struct restores
// both pointers along with all carry bits.
#[derive(Clone, Copy)]
pub struct Stream {
    words: [u32; 31],
    cursor: usize,
}
impl Stream {
    pub const fn seeded(seed: u32) -> Self {
        let mut state = Self {
            words: [0; 31],
            cursor: 0,
        };
        state.words[0] = if seed == 0 { 1 } else { seed };
        // The seed alone is signed in the reference recurrence. After
        // that first step every value is in [0, 2^31 - 1). Fold at bit
        // 31 since 2^31 is congruent to one modulo the Park-Miller modulus.
        const MODULUS: u32 = i32::MAX as u32;
        let first = state.words[0] as i32 as i64;
        let mut value = (first * 16807).rem_euclid(MODULUS as i64) as u32;
        state.words[1] = value;
        let mut i = 2;
        while i < 31 {
            let product = value as u64 * 16807;
            let folded = (product as u32 & MODULUS) + (product >> 31) as u32;
            value = if folded >= MODULUS {
                folded - MODULUS
            } else {
                folded
            };
            state.words[i] = value;
            i += 1;
        }
        // glibc discards ten full laps. Each lap writes positions 3..31
        // and then 0..3, using words updated earlier in the same lap.
        // Walk the two slices in order. No per-draw modulus or shifting.
        let mut laps = 10;
        while laps != 0 {
            let mut j = 3;
            while j < 31 {
                state.words[j] = state.words[j].wrapping_add(state.words[j - 3]);
                j += 1;
            }
            let mut j = 0;
            while j < 3 {
                state.words[j] = state.words[j].wrapping_add(state.words[28 + j]);
                j += 1;
            }
            laps -= 1;
        }
        state
    }
    pub const fn draw(&mut self) -> i32 {
        let read = self.cursor;
        let write = if read < 28 { read + 3 } else { read - 28 };
        let sum = self.words[write].wrapping_add(self.words[read]);
        self.words[write] = sum;
        self.cursor = if read == 30 { 0 } else { read + 1 };
        (sum >> 1) as i32
    }
}

thread_local! {
    // Item sweeps and their script callbacks run on the scene owner.
    static CONTACTS: Cell<Option<u32>> = const { Cell::new(None) };
}

pub fn begin_contacts(seed: u32, tick: u64) {
    CONTACTS.set(Some(mix_seed(seed, 16, tick)));
}

pub fn end_contacts() {
    CONTACTS.set(None);
}

/// One accepted character impact starts the item's 400 ms cooldown. The
/// pair therefore identifies the event within a tick. Seeding here keeps
/// the original rejection sampler independent of impact sounds, blood and
/// asset-cache misses. No mutable cursor has to survive a rollback.
pub(crate) fn impact(item: i32, actor: i32) -> Option<Stream> {
    let key = (u64::from(item as u32) << 32) | u64::from(actor as u32);
    Some(Stream::seeded(mix_seed(CONTACTS.get()?, 17, key)))
}

impl Stream {
    pub(crate) fn between(&mut self, lo: f32, hi: f32) -> f32 {
        if lo == hi {
            return lo;
        }
        self.draw() as f32 / i32::MAX as f32 * (hi - lo) + lo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounce(item: i32, actor: i32) -> [u32; 8] {
        let mut draws = impact(item, actor).unwrap();
        std::array::from_fn(|_| draws.between(-1., 1.).to_bits())
    }

    #[test]
    fn hit_is_addressed_by_both_objects_and_simulation_time() {
        assert!(impact(1027, 725).is_none());
        begin_contacts(157, 1477);
        let expected = bounce(1027, 725);
        for id in -1..99 {
            assert_ne!(bounce(id, 725), expected);
            assert_ne!(bounce(1027, id), expected);
        }
        assert_eq!(bounce(1027, 725), expected);
        begin_contacts(157, 1478);
        assert_ne!(bounce(1027, 725), expected);
        begin_contacts(156, 1477);
        assert_ne!(bounce(1027, 725), expected);
        begin_contacts(157, 1477);
        assert_eq!(bounce(1027, 725), expected);
        end_contacts();
        assert!(impact(1027, 725).is_none());
    }
}
