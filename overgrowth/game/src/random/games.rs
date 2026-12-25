//! Persistent match decisions. The MT generators used to be function-local
//! statics, outside the state restored by rollback. Keep each sequence lazy
//! and independent, but give them a common session lifetime and checkpoint.
use super::{
    mix_seed,
    mt::{Twister, WORDS, lich_mt_draw, shuffle},
};
use std::sync::Mutex;

const LOBBY: usize = 0;
const TEAMS: usize = 1;
const REWARDS: usize = 2;
const MAP: usize = 3;

fn initial(root: Option<u32>, domain: usize, generation: u64) -> Twister {
    let seed = root.map_or_else(
        || {
            // Only an unseeded menu or the standalone game tests use this.
            let mut bits = [0; 4];
            getrandom::fill(&mut bits).expect("read initial game seed");
            u32::from_ne_bytes(bits)
        },
        |seed| mix_seed(seed, domain, generation),
    );
    Twister::seeded(seed)
}

#[derive(Default)]
struct Streams {
    persistent: [Option<Twister>; 3],
    map_generation: u64,
}

impl Streams {
    fn get(&mut self, root: Option<u32>, domain: usize) -> &mut Twister {
        self.persistent[domain].get_or_insert_with(|| initial(root, domain, 0))
    }

    // Weapon filtering explicitly constructs a fresh generator per call.
    fn map(&mut self, root: Option<u32>) -> Twister {
        let stream = initial(root, MAP, self.map_generation);
        self.map_generation = self.map_generation.wrapping_add(1);
        stream
    }

    fn visit(
        &mut self,
        a: &mut impl crate::rules::Archive,
        witness: bool,
    ) -> Result<(), &'static str> {
        let mut index = self.map_generation.to_le_bytes();
        // SAFETY: the index is exactly eight initialized bytes.
        unsafe {
            a.region(index.as_mut_ptr(), index.len())?;
        }
        self.map_generation = u64::from_le_bytes(index);
        // NewLobbySeed is a host menu operation. Restore it on rewind but
        // never compare browsing history with a guest.
        for slot in &mut self.persistent[usize::from(witness)..] {
            let cursor = a.word(slot.as_ref().map_or(u32::MAX, |r| r.next))?;
            if cursor == u32::MAX {
                *slot = None;
                continue;
            }
            if cursor > WORDS as u32 {
                return Err("invalid game random cursor");
            }
            let rng = slot.get_or_insert_with(|| Twister {
                words: [0; WORDS],
                next: 0,
            });
            rng.next = cursor;
            // SAFETY: live [u32; 624], every pattern valid and fully
            // initialized. Archive stores only the words, never a mutex.
            unsafe { a.region(rng.words.as_mut_ptr().cast(), size_of_val(&rng.words))? };
        }
        Ok(())
    }
}

static STREAMS: Mutex<Streams> = Mutex::new(Streams {
    persistent: [None, None, None],
    map_generation: 0,
});

pub(super) fn reset() {
    *STREAMS.lock().unwrap() = Streams::default();
}

pub fn checkpoint(a: &mut impl crate::rules::Archive, witness: bool) -> Result<(), &'static str> {
    let mut streams = STREAMS.lock().unwrap();
    if a.reading() {
        let mut saved = Streams::default();
        saved.visit(a, witness)?;
        *streams = saved;
        Ok(())
    } else {
        streams.visit(a, witness)
    }
}

pub(crate) fn rewards<T>(f: impl FnOnce(&mut Twister) -> T) -> T {
    f(STREAMS.lock().unwrap().get(super::seed(), REWARDS))
}

// A match reload can reset the lobby generator to the same first draw.
// Include the previous choice so successive returns do not alternate between
// that draw and the duplicate guard, even under an explicit --seed.
fn advance_lobby_seed(draw: u32, previous: i32) -> i32 {
    let next = match u64::try_from(previous) {
        Ok(value) => mix_seed(draw, LOBBY, value),
        Err(_) => draw,
    };
    let seed = (next >> 1) as i32;
    if seed == previous { seed ^ 1 } else { seed }
}

pub(crate) fn lobby_seed(previous: i32) -> i32 {
    let mut streams = STREAMS.lock().unwrap();
    advance_lobby_seed(lich_mt_draw(streams.get(super::seed(), LOBBY)), previous)
}

#[test]
fn fresh_lobby_choice_survives_match_rng_reset() {
    for draw in [0, 254149962 * 2, u32::MAX] {
        let mut seed = advance_lobby_seed(draw, -1);
        let mut visited = std::collections::HashSet::new();
        for _ in 0..64 {
            assert!(seed >= 0 && visited.insert(seed));
            seed = advance_lobby_seed(draw, seed);
        }
    }
}

pub(crate) fn map_stream() -> Twister {
    STREAMS.lock().unwrap().map(super::seed())
}
const _: () = assert!(size_of::<Twister>() == 2500 && align_of::<Twister>() == 4);

pub(crate) fn shuffle_seats(ids: &mut [i32]) {
    let mut streams = STREAMS.lock().unwrap();
    let rng = streams.get(super::seed(), TEAMS);
    if ids.len() > 1 {
        shuffle(rng, ids);
    }
}

// Keep the roster intact. Election consumes the same complete shuffle as
// random team placement, including when the first candidate would suffice.
pub(crate) fn pick_other(ids: &[i32], except: i32) -> i32 {
    elect(ids, except, shuffle_seats)
}

fn elect(ids: &[i32], except: i32, permute: impl FnOnce(&mut [i32])) -> i32 {
    let mut eligible = ids.to_vec();
    if eligible.len() > 1 {
        eligible.retain(|&seat| seat != except);
    }
    if eligible.is_empty() {
        return -1;
    }
    permute(&mut eligible);
    eligible[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn election_excludes_the_previous_role_only_with_alternatives() {
        assert_eq!(elect(&[], 4, |_| unreachable!()), -1);
        assert_eq!(elect(&[4], 4, |a| assert_eq!(a, [4])), 4);
        let roster = [6, 4, 1, 4, 3];
        let pick = elect(&roster, 4, |a| {
            assert_eq!(a, [6, 1, 3]);
            a.reverse();
        });
        assert_eq!(pick, 3);
        assert_eq!(roster, [6, 4, 1, 4, 3]);
        assert_eq!(elect(&[4, 4], 4, |_| unreachable!()), -1);
    }
    #[test]
    fn checkpoints_preserve_draw_order_and_lazy_initialization() {
        use crate::parameters::Tape;
        let seed = Some(0x75532511);
        fn play(g: &mut Streams, seed: Option<u32>) -> (u32, [i32; 7], usize, u32) {
            let lobby = lich_mt_draw(g.get(seed, LOBBY));
            let mut team = [5, 6, 7, 8, 9, 10, 11];
            shuffle(g.get(seed, TEAMS), &mut team);
            let winner = g.get(seed, REWARDS).index(3);
            let weapon = lich_mt_draw(&mut g.map(seed));
            (lobby, team, winner, weapon)
        }
        let mut g = Streams::default();
        for i in 0..1300 {
            if [0, 1, 207, 208, 623, 624, 625, 1249].contains(&i) {
                let mut start = Tape::default();
                g.visit(&mut start, false).unwrap();
                let expected = (0..16).map(|_| play(&mut g, seed)).collect::<Vec<_>>();
                g.visit(&mut Tape::from(&start.bytes), false).unwrap();
                for state in expected {
                    assert_eq!(play(&mut g, seed), state);
                }
            }
            play(&mut g, seed);
        }
    }
    #[test]
    fn invalid_generator_cursors_are_rejected() {
        use crate::parameters::Tape;
        let mut data = vec![0; 8];
        data.extend_from_slice(&625u32.to_le_bytes());
        let mut g = Streams::default();
        assert_eq!(
            g.visit(&mut Tape::from(&data), false),
            Err("invalid game random cursor")
        );
    }

    #[test]
    fn rotating_maps_and_teams_preserves_the_reward_stream() {
        let seed = Some(3);
        let mut played = Streams::default();
        let mut control = Streams::default();
        for _ in 0..128 {
            lich_mt_draw(played.get(seed, LOBBY));
            shuffle(played.get(seed, TEAMS), &mut [3, 5, 6, 7, 9]);
            played.map(seed);
            assert_eq!(
                lich_mt_draw(played.get(seed, REWARDS)),
                lich_mt_draw(control.get(seed, REWARDS))
            );
        }
        assert_ne!(
            lich_mt_draw(played.get(seed, TEAMS)),
            lich_mt_draw(control.get(seed, TEAMS))
        );
        assert_ne!(
            lich_mt_draw(&mut played.map(seed)),
            lich_mt_draw(&mut control.map(seed))
        );
    }
}
