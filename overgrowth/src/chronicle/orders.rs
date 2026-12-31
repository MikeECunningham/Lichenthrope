//! Shop and reward orders ride the same seat-authorized delta as buttons.
//! Unlike a held key, an order lasts for exactly one tick, never enters the
//! engine's binding table and cannot repeat when a command packet is late.
use super::inputs::{Action, Keys, State};
use lichenthrope_game::timeline::orders::{self, Order};
use serde::Deserialize;

pub(super) const PULSE: State = State {
    count: 1,
    deep: 1,
    bits: 1.0_f32.to_bits(),
};

pub(super) fn reserved(key: &[u8]) -> bool {
    key.first() == Some(&0)
}
pub(super) fn valid(seat: u32, key: &[u8], state: State) -> bool {
    seat < 32
        && state == PULSE
        && (Order::decode(key).is_some()
            || super::events::valid(seat, key, state)
            || super::arrivals::valid(seat, key, state))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Gesture {
    tick: u64,
    #[serde(default)]
    player: u32,
    actor: u32,
    target: u32,
    generation: u32,
    shop: String,
    #[serde(default)]
    key: String,
}
impl Gesture {
    fn order(&self) -> Option<Order> {
        Order::new(
            self.actor,
            self.target,
            self.generation,
            &self.shop,
            &self.key,
        )
    }
    pub fn valid(&self) -> bool {
        self.player < 32 && self.order().is_some()
    }
    pub fn apply(&self, tick: u64, keys: &mut Keys) {
        if self.tick == tick
            && let Some(order) = self.order()
        {
            push(keys, self.player, &order);
        }
    }
}

fn push(keys: &mut Keys, seat: u32, order: &Order) {
    let n = keys
        .keys()
        .filter(|a| a.0 == seat && reserved(&a.1))
        .count();
    if let Ok(index) = u8::try_from(n)
        && let Some(data) = order.encode(index)
    {
        keys.insert(Action(seat, data), PULSE);
    }
}
pub(crate) fn sample() {
    super::events::sample();
    let pending = orders::sample();
    if pending.is_empty() {
        return;
    }
    super::with(|s| {
        if s.reader.is_none() {
            for (seat, order) in pending {
                push(&mut s.current, seat, &order);
            }
        }
    })
}

pub(super) fn rank(seed: u32, tick: u64, seat: u32) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(&seed.to_le_bytes())
        .update(&tick.to_le_bytes())
        .update(&seat.to_le_bytes());
    *hash.finalize().as_bytes()
}

fn collect(keys: &Keys, seed: u32, tick: u64) -> Vec<(u32, Order)> {
    let mut list = Vec::new();
    for (a, &state) in keys {
        if !reserved(&a.1) || state != PULSE {
            continue;
        }
        if let Some((index, order)) = Order::decode(&a.1) {
            // Take turns when two players spend the same resource on
            // the same tick. The tie breaker does not advance gameplay RNG.
            list.push((index, rank(seed, tick, a.0), a.0, order));
        }
    }
    list.sort_by_key(|(index, tie, seat, _)| (*index, *tie, *seat));
    list.dedup_by_key(|(index, _, seat, _)| (*index, *seat));
    list.into_iter()
        .map(|(_, _, seat, order)| (seat, order))
        .collect()
}

pub(crate) fn resolve() {
    super::events::resolve();
    // Drop the session borrow before entering game code. A successful
    // purchase may request a save or run another mod's callback.
    let orders = super::with(|s| collect(&s.current, s.seed, s.frame));
    for (seat, order) in orders {
        // SAFETY: called on the engine thread before the scene step.
        let accepted = unsafe { order.apply(seat) };
        if std::env::var_os("LICH_TRACE_ORDERS").is_some() {
            eprintln!("Shop command seat {seat} accepted={accepted}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chronicle::inputs::{difference, patch};
    #[test]
    fn menu_order_is_not_a_held_button() {
        let buy = Order::new(255, 255, 4, "buy", "bone").unwrap();
        let mut first = Keys::new();
        push(&mut first, 0, &buy);
        let mut replay = Keys::new();
        let delta = difference(&first, &replay);
        patch(&mut replay, delta).unwrap();
        assert_eq!(collect(&replay, 123, 5), vec![(0, buy)]);
        patch(&mut replay, Vec::new()).unwrap();
        assert!(replay.is_empty());
        let args = Order::new(1, 1, 1, "ready", "").unwrap().encode(0).unwrap();
        assert!(!valid(32, &args, PULSE));
        assert!(!valid(1, &args, State::default()));
    }
    #[test]
    fn simultaneous_requests_respect_local_order_and_have_no_fixed_host_preference() {
        let mut pending = Keys::new();
        for seat in [0, 1] {
            for verb in ["buy", "ready"] {
                push(
                    &mut pending,
                    seat,
                    &Order::new(seat, seat, 2, verb, "").unwrap(),
                );
            }
        }
        let mut first = [false; 2];
        for tick in 0..64 {
            let run = collect(&pending, 1, tick);
            assert_eq!(run, collect(&pending, 1, tick));
            first[run[0].0 as usize] = true;
            for seat in [0, 1] {
                let row: Vec<_> = run
                    .iter()
                    .filter(|(s, _)| *s == seat)
                    .map(|(_, o)| o.clone())
                    .collect();
                assert_eq!(row[0], Order::new(seat, seat, 2, "buy", "").unwrap());
                assert_eq!(row[1], Order::new(seat, seat, 2, "ready", "").unwrap());
            }
        }
        assert_eq!(first, [true, true]);
    }
}
