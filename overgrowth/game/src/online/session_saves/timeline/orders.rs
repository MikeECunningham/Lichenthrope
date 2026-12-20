//! A UI gesture is not a game mutation. A local device queues an intent for
//! its next input sample. Only the gameplay reducer can spend its wallet.
//! Keep these opcodes stable across recordings. They are not script calls.
use std::cell::RefCell;

pub const LIMIT: u8 = 8;
const ACTIONS: &[&str] = &[
    "buy",
    "sell",
    "sell_floor",
    "equip_slot",
    "equip_race",
    "ready",
    "heal_member",
    "reward",
    "force_finish",
    "loop",
    "equip",
    "drop",
];
const PREFIX: &[u8] = b"\0L\x01";
const MAX_KEY: usize = 224;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Order {
    actor: u32,
    target: u32,
    generation: u32,
    kind: u8,
    key: String,
}

impl Order {
    pub fn new(actor: u32, target: u32, generation: u32, verb: &str, key: &str) -> Option<Self> {
        if key.len() > MAX_KEY || key.chars().any(char::is_control) {
            return None;
        }
        let kind = ACTIONS.iter().position(|&action| action == verb)? as u8;
        Some(Self {
            actor,
            target,
            generation,
            kind,
            key: key.into(),
        })
    }

    pub fn encode(&self, index: u8) -> Option<Vec<u8>> {
        if index >= LIMIT {
            return None;
        }
        let mut data = Vec::with_capacity(17 + self.key.len());
        data.extend(PREFIX);
        data.extend([index, self.kind]);
        data.extend(self.actor.to_le_bytes());
        data.extend(self.target.to_le_bytes());
        data.extend(self.generation.to_le_bytes());
        data.extend(self.key.as_bytes());
        Some(data)
    }

    pub fn decode(input: &[u8]) -> Option<(u8, Self)> {
        let rest = input.strip_prefix(PREFIX)?;
        let [index, kind, ids @ ..] = rest else {
            return None;
        };
        if *index >= LIMIT {
            return None;
        }
        let word = |from| {
            Some(u32::from_le_bytes(
                ids.get(from..from + 4)?.try_into().ok()?,
            ))
        };
        let action = ACTIONS.get(*kind as usize)?;
        let key = std::str::from_utf8(ids.get(12..)?).ok()?;
        Some((
            *index,
            Self::new(word(0)?, word(4)?, word(8)?, action, key)?,
        ))
    }

    /// # Safety
    /// Call from the main thread after input reconciliation. Validate the
    /// recorded actor against the authenticated global seat on every pass,
    /// including replay, before the ordinary purchase validator is invoked.
    pub unsafe fn apply(&self, seat: u32) -> bool {
        if super::current_tick().is_none() {
            return false;
        }
        let accepted = unsafe {
            crate::online::friendly_progression::resolve_order(
                seat,
                self.actor,
                self.target,
                self.generation,
                ACTIONS[self.kind as usize],
                &self.key,
            )
        };
        crate::testing::shop::resolve(self, accepted);
        accepted
    }
}

thread_local! {
    static QUEUED: RefCell<Vec<(u32, Order)>> = const { RefCell::new(Vec::new()) };
}
pub(crate) fn last_queued() -> Option<Order> {
    QUEUED.with_borrow(|pending| pending.last().map(|(_, order)| order.clone()))
}

pub fn sample() -> Vec<(u32, Order)> {
    QUEUED.take()
}

pub(crate) fn enqueue(seat: u32, order: Order) -> bool {
    if super::access() == super::Access::Playback {
        return false;
    }
    let Some(local) = super::views::local_device(seat) else {
        return false;
    };
    QUEUED.with_borrow_mut(|pending| {
        if local >= 32 || pending.iter().filter(|(i, _)| *i == local).count() >= usize::from(LIMIT)
        {
            return false;
        }
        pending.push((local, order));
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_encoding_rejects_unknown_actions_and_invalid_keys() {
        for &verb in ACTIONS {
            let op = Order::new(255, 7, u32::MAX, verb, "0:cat_rapier").unwrap();
            let encoded = op.encode(LIMIT - 1).unwrap();
            assert_eq!(Order::decode(&encoded), Some((LIMIT - 1, op)));
            for end in 0..17 {
                assert!(Order::decode(&encoded[..end]).is_none());
            }
            let mut unknown = encoded;
            unknown[4] = 255;
            assert!(Order::decode(&unknown).is_none());
        }
        assert!(Order::new(0, 1, 2, "foo", "").is_none());
        assert!(Order::new(0, 1, 2, "buy", "\0").is_none());
        assert!(Order::new(0, 1, 2, "sell", &"x".repeat(MAX_KEY + 1)).is_none());
    }
}
