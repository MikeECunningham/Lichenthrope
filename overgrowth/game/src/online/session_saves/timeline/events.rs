//! Local script and menu requests cross a seat-authorized input boundary.
//! Only resolved events may affect the world. Playback accepts no new input.
#![forbid(unsafe_code)]
use crate::{WorldAction as Menu, text::ScriptText};
use std::cell::{Cell, RefCell};

const TAG: &[u8] = b"\0I\x01";
pub const LIMIT: u8 = 8;
const WIDTH: usize = 64;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Event {
    Control(Menu),
    Team { target: u32, team: u16 },
    Admit { target: u32, policy: u8 },
    Input { channel: String, values: [i32; 3] },
}
pub fn channel(name: &str) -> bool {
    (3..=WIDTH).contains(&name.len())
        && name.contains('.')
        && name.split('.').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
}
impl Event {
    pub fn encode(&self, index: u8) -> Vec<u8> {
        let size = match self {
            Self::Control(_) => 0,
            Self::Team { .. } => 6,
            Self::Admit { .. } => 5,
            Self::Input { channel, .. } => 12 + channel.len(),
        };
        let mut data = Vec::with_capacity(TAG.len() + 2 + size);
        data.extend_from_slice(TAG);
        data.push(index);
        match self {
            Self::Control(menu) => data.push(*menu as u8),
            Self::Team { target, team } => {
                data.push(3);
                data.extend(target.to_le_bytes());
                data.extend(team.to_le_bytes());
            }
            Self::Admit { target, policy } => {
                data.push(4);
                data.extend(target.to_le_bytes());
                data.push(*policy);
            }
            Self::Input { channel, values } => {
                data.push(0);
                data.extend(values.iter().flat_map(|x| x.to_le_bytes()));
                data.extend_from_slice(channel.as_bytes())
            }
        }
        data
    }
    pub fn decode(seat: u32, bytes: &[u8]) -> Option<(u8, Self)> {
        let [index, tag, rest @ ..] = bytes.strip_prefix(TAG)? else {
            return None;
        };
        if *index >= LIMIT || seat >= 32 {
            return None;
        }
        if *tag == 4 {
            let [a, b, c, d, policy] = *rest else {
                return None;
            };
            let target = u32::from_le_bytes([a, b, c, d]);
            return (seat == 0 && target != u32::MAX && policy <= 2)
                .then_some((*index, Self::Admit { target, policy }));
        }
        if *tag == 3 {
            let [a, b, c, d, x, y] = *rest else {
                return None;
            };
            let target = u32::from_le_bytes([a, b, c, d]);
            let team = u16::from_le_bytes([x, y]);
            return (target != u32::MAX && (1..=4096).contains(&team))
                .then_some((*index, Self::Team { target, team }));
        }
        if *tag != 0 {
            return (rest.is_empty() && seat == 0)
                .then(|| Menu::from_code(*tag))
                .flatten()
                .map(|m| (*index, Self::Control(m)));
        }
        let name = std::str::from_utf8(rest.get(12..)?).ok()?;
        if !channel(name) {
            return None;
        }
        let values =
            std::array::from_fn(|i| i32::from_le_bytes(rest[i * 4..i * 4 + 4].try_into().unwrap()));
        Some((
            *index,
            Self::Input {
                channel: name.to_owned(),
                values,
            },
        ))
    }

    pub fn tagged(data: &[u8]) -> bool {
        data.starts_with(TAG)
    }
}
#[derive(Default)]
struct Queue {
    /// Local physical device indices until the transport assigns seats.
    pending: Vec<(u32, Event)>,
    /// Global human indices for the duration of one simulated tick.
    current: Vec<(u32, Event)>,
    players: u32,
    local: u32,
    replay: bool,
}
thread_local! {
    static ROOM:RefCell<Queue>=RefCell::default();
    static ENABLED:Cell<bool>=const{Cell::new(false)};
}

pub fn reset() {
    configure(false);
}
pub fn configure(streaming: bool) {
    ROOM.set(Queue::default());
    ENABLED.set(streaming);
}
pub fn enabled() -> bool {
    ENABLED.get()
}
pub fn begin(replay: bool, players: u32, local: u32) {
    ROOM.with_borrow_mut(|q| {
        q.replay = replay;
        q.players = players;
        q.local = local;
        q.current.clear();
    });
}
pub fn end() {
    ROOM.with_borrow_mut(|q| {
        q.current.clear();
        q.replay = false;
    });
}

/// No VM code may run while the queue is being drained.
pub fn sample(consume: impl FnOnce(std::vec::Drain<'_, (u32, Event)>)) {
    ROOM.with_borrow_mut(|q| {
        if !q.pending.is_empty() {
            consume(q.pending.drain(..))
        }
    })
}

pub fn resolve(read: impl FnOnce(u32) -> Vec<(u32, Event)>) {
    if enabled() {
        ROOM.with_borrow_mut(|q| q.current = read(q.players))
    }
}
fn queue(local: u32, event: Event) -> bool {
    use super::{Access, access};
    if !ENABLED.get() || access() == Access::Playback {
        return false;
    }
    if matches!(event, Event::Control(_) | Event::Admit { .. })
        && (local != 0 || access() == Access::Guest)
    {
        return false;
    }
    ROOM.with_borrow_mut(|q| {
        if local >= q.local
            || q.replay
            || q.pending.iter().filter(|(n, _)| *n == local).count() >= LIMIT as usize
        {
            return false;
        }
        q.pending.push((local, event));
        true
    })
}

pub(crate) fn admit(target: u32, policy: i32) -> bool {
    target != u32::MAX
        && (0..=2).contains(&policy)
        && queue(
            0,
            Event::Admit {
                target,
                policy: policy as u8,
            },
        )
}

pub fn take_admission() -> Option<(u32, u8)> {
    ROOM.with_borrow_mut(|q| {
        let i = q
            .current
            .iter()
            .position(|entry| matches!(entry, (0, Event::Admit { .. })))?;
        match q.current.remove(i).1 {
            Event::Admit { target, policy } => Some((target, policy)),
            _ => None,
        }
    })
}

pub(crate) fn lich_team_submit(local: u32, target: u32, team: i32) -> bool {
    (1..=4096).contains(&team)
        && target != u32::MAX
        && queue(
            local,
            Event::Team {
                target,
                team: team as u16,
            },
        )
}

// Resolve all choices at one fixed boundary. A host can move any seat.
// Try the last request first, with host precedence on a conflict. A bad
// request never blocks a valid one or re-enters an active queue borrow.
pub fn teams(mut apply: impl FnMut(u32, u32, u16) -> bool) {
    if !ENABLED.get() {
        return;
    }
    let mut choices: Vec<_> = ROOM.with_borrow(|q| {
        q.current
            .iter()
            .rev()
            .filter_map(|&(seat, ref event)| {
                if let Event::Team { target, team } = *event {
                    Some((seat, target, team))
                } else {
                    None
                }
            })
            .collect()
    });
    choices.sort_by_key(|&(seat, _, _)| seat != 0);
    let mut done = Vec::new();
    for (seat, target, team) in choices {
        if !done.contains(&target) && apply(seat, target, team) {
            done.push(target);
        }
    }
}

pub(crate) extern "C" fn lich_session_submit(
    name: &ScriptText,
    local: u32,
    code: i32,
    a: i32,
    b: i32,
) -> bool {
    let Ok(name) = std::str::from_utf8(name.bytes()) else {
        return false;
    };
    channel(name)
        && queue(
            local,
            Event::Input {
                channel: name.to_owned(),
                values: [code, a, b],
            },
        )
}
impl Queue {
    fn on(&self, name: &[u8]) -> impl Iterator<Item = (u32, [i32; 3])> {
        self.current
            .iter()
            .filter_map(move |(seat, input)| match input {
                Event::Input { channel, values } if channel.as_bytes() == name => {
                    Some((*seat, *values))
                }
                _ => None,
            })
    }
}
pub(crate) extern "C" fn lich_session_count(name: &ScriptText) -> u32 {
    ROOM.with_borrow(|q| q.on(name.bytes()).count() as u32)
}

pub(crate) fn read(name: &ScriptText, index: u32) -> Option<(u32, [i32; 3])> {
    ROOM.with_borrow(|q| q.on(name.bytes()).nth(index as usize))
}
pub(crate) extern "C" fn lich_timeline_menu(code: i32) -> bool {
    if !ENABLED.get() {
        return false;
    }
    if let Ok(value) = u8::try_from(code)
        && let Some(menu) = Menu::from_code(value)
    {
        queue(0, Event::Control(menu));
    }
    // In a replay or on an unauthorized seat, suppress the legacy direct
    // mutation too. False means no timeline owns this session.
    true
}
pub fn take_menu() -> Option<Menu> {
    ROOM.with_borrow_mut(|q| {
        if let Some(index) = q
            .current
            .iter()
            .position(|entry| matches!(entry, (0, Event::Control(_))))
            && let (_, Event::Control(menu)) = q.current.remove(index)
        {
            return Some(menu);
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admission_is_a_validated_host_pulse() {
        let event = Event::Admit {
            target: 257,
            policy: 1,
        };
        let mut bytes = event.encode(0);
        assert_eq!(Event::decode(1, &bytes), None);
        assert_eq!(Event::decode(0, &bytes), Some((0, event)));
        *bytes.last_mut().unwrap() = 3;
        assert_eq!(Event::decode(0, &bytes), None);
    }

    fn test_input(n: i32) -> Event {
        Event::Input {
            channel: "rules.vote".to_string(),
            values: [n, i32::MIN, i32::MAX],
        }
    }
    #[test]
    fn repeated_or_simultaneous_changes_do_not_end_a_life_twice() {
        configure(true);
        ROOM.with_borrow_mut(|q| {
            q.current = vec![
                (0, Event::Team { target: 9, team: 1 }),
                (3, Event::Team { target: 9, team: 4 }),
                (1, Event::Team { target: 2, team: 5 }),
                (0, Event::Team { target: 9, team: 2 }),
                (2, Event::Team { target: 2, team: 3 }),
            ]
        });
        let mut accepted = Vec::new();
        teams(|seat, target, team| {
            if seat == 2 {
                return false;
            }
            accepted.push((seat, target, team));
            true
        });
        assert_eq!(accepted, [(0, 9, 2), (1, 2, 5)]);
        reset();
    }

    #[test]
    fn events_are_bounded_typed_and_have_no_text_payload() {
        for key in [
            "plain", "", ".vote", "mod.", "a..b", "test.a()", "m.o\0d", "a. x",
        ] {
            assert!(!channel(key))
        }
        assert!(channel("my-addon_2.ui.custom_vote"));
        assert!(!channel(&format!("a.{}", "x".repeat(WIDTH))));
        let event = test_input(-101);
        let bytes = event.encode(3);
        for i in 0..17 {
            assert!(Event::decode(1, &bytes[..i]).is_none())
        }
        assert_eq!(Event::decode(1, &bytes), Some((3, event.clone())));
        assert!(Event::decode(1, &event.encode(LIMIT)).is_none());
    }
    #[test]
    fn menu_requests_are_consumed_once_and_do_not_leak_to_next_level() {
        reset();
        assert!(!lich_timeline_menu(1));
        configure(true);
        ROOM.with_borrow_mut(|q| {
            q.local = 1;
            q.current = vec![(0, test_input(0)), (0, Event::Control(Menu::ClearBots))];
        });
        assert_eq!(take_menu(), Some(Menu::ClearBots));
        assert_eq!(take_menu(), None);
        assert_eq!(ROOM.with_borrow(|q| q.on(b"rules.vote").count()), 1);
        assert!(queue(0, test_input(20)));
        assert!(!queue(1, test_input(21)));
        end();
        ROOM.with_borrow_mut(|q| q.replay = true);
        assert!(!queue(0, test_input(99)));
        reset();
        assert!(ROOM.with_borrow(|q| q.pending.is_empty() && q.current.is_empty()));
    }

    #[test]
    fn draining_preserves_local_seats_and_reuses_the_allocation() {
        configure(true);
        begin(false, 4, 2);
        assert!(queue(1, test_input(8)));
        assert!(!queue(2, test_input(6)));
        assert!(!queue(1, Event::Control(Menu::ClearBots)));
        let capacity = ROOM.with_borrow(|q| q.pending.capacity());
        sample(|events| assert_eq!(events.collect::<Vec<_>>(), vec![(1, test_input(8))]));
        sample(|_| panic!("pending inputs were already consumed"));
        assert_eq!(ROOM.with_borrow(|q| q.pending.capacity()), capacity);
        begin(true, 4, 2);
        assert!(!queue(1, test_input(7)));
        reset();
    }
}
