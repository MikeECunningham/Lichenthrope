//! One-tick script input. A UI callback can ask for an action, but cannot
//! choose the remote sender, run an expression, or mutate a replay. Resolve
//! the local device through the ordinary seat map before a mod sees it.
use super::{Action, Keys, Session, State, orders};
use crate::host_abi::Text;
use serde::Deserialize;
use std::cell::{Cell, RefCell};

const TAG: &[u8] = b"\0I\x01";
const LIMIT: u8 = 8;
const WIDTH: usize = 64;

use lichenthrope_game::WorldAction as Menu;

#[derive(Debug, Clone, Eq, PartialEq)]
enum Event {
    Control(Menu),
    Team { target: u32, team: u16 },
    Input { channel: String, values: [i32; 3] },
}
fn channel(name: &str) -> bool {
    (3..=WIDTH).contains(&name.len())
        && name.contains('.')
        && name.split('.').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
}
impl Event {
    fn encode(&self, index: u8) -> Vec<u8> {
        let mut data = Vec::from(TAG);
        data.push(index);
        match self {
            Self::Control(menu) => data.push(*menu as u8),
            Self::Team { target, team } => {
                data.push(3);
                data.extend(target.to_le_bytes());
                data.extend(team.to_le_bytes());
            }
            Self::Input { channel, values } => {
                data.push(0);
                data.extend(values.iter().flat_map(|x| x.to_le_bytes()));
                data.extend_from_slice(channel.as_bytes())
            }
        }
        data
    }
    fn decode(seat: u32, bytes: &[u8]) -> Option<(u8, Self)> {
        let [index, tag, rest @ ..] = bytes.strip_prefix(TAG)? else {
            return None;
        };
        if *index >= LIMIT || seat >= 32 {
            return None;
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
    fn push(&self, seat: u32, keys: &mut Keys) {
        let n = keys
            .keys()
            .filter(|a| a.0 == seat && a.1.starts_with(TAG))
            .count();
        if n < usize::from(LIMIT) {
            keys.insert(Action(seat, self.encode(n as u8)), orders::PULSE);
        }
    }
}
pub(super) fn valid(seat: u32, raw: &[u8], state: State) -> bool {
    state == orders::PULSE && Event::decode(seat, raw).is_some()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Gesture {
    tick: u64,
    #[serde(default)]
    player: u32,
    mod_input: String,
    code: i32,
    #[serde(default)]
    arg0: i32,
    #[serde(default)]
    arg1: i32,
}
impl Gesture {
    pub fn valid(&self) -> bool {
        self.player < 32 && channel(&self.mod_input)
    }
    pub fn apply(&self, tick: u64, keys: &mut Keys) {
        if self.tick == tick && self.valid() {
            Event::Input {
                channel: self.mod_input.clone(),
                values: [self.code, self.arg0, self.arg1],
            }
            .push(self.player, keys);
        }
    }
}
/// Matches a Players menu request. The target is the stable roster id,
/// not the scene object (a character can be replaced on respawn).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TeamGesture {
    tick: u64,
    #[serde(default)]
    player: u32,
    target: u32,
    respawn_team: u16,
}
impl TeamGesture {
    pub fn valid(&self) -> bool {
        self.player < 32 && self.target != u32::MAX && (1..=4096).contains(&self.respawn_team)
    }

    pub fn apply(&self, tick: u64, keys: &mut Keys) {
        if self.tick == tick {
            Event::Team {
                target: self.target,
                team: self.respawn_team,
            }
            .push(self.player, keys);
        }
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
    static TEAMS:Cell<bool>=const{Cell::new(false)};
}
pub(super) fn reset() {
    ENABLED.set(false);
    TEAMS.set(false);
    ROOM.set(Queue::default());
}
pub(super) fn configure(s: &Session) {
    reset();
    ENABLED.set(s.streaming());
    TEAMS.set(s.streaming());
}
// Calls while applying late inputs may read history but cannot re-enqueue.
pub(crate) fn begin(replay: bool, seats: i32) {
    if !ENABLED.get() {
        return;
    }
    let players = seats.clamp(1, 32) as u32;
    let (local, readonly) = super::with(|s| {
        (
            s.link.as_ref().map_or(players, |l| l.local_count),
            s.reader.is_some(),
        )
    });
    ROOM.with_borrow_mut(|q| {
        q.replay = replay || readonly;
        q.players = players;
        q.local = local;
        q.current.clear();
    });
}
pub(crate) fn end() {
    ROOM.with_borrow_mut(|q| {
        q.current.clear();
        q.replay = false;
    });
}
pub(super) fn sample() {
    let impulses = ROOM.with_borrow_mut(|q| std::mem::take(&mut q.pending));
    if !impulses.is_empty() {
        super::with(|s| {
            for (seat, event) in impulses {
                event.push(seat, &mut s.current)
            }
        });
    }
}
fn ordered(keys: &Keys, seed: u32, tick: u64, players: u32) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for (Action(seat, bytes), value) in keys {
        if *value == orders::PULSE
            && *seat < players
            && let Some((index, event)) = Event::decode(*seat, bytes)
        {
            events.push((index, orders::rank(seed, tick, *seat), *seat, event));
        }
    }
    events.sort_by_key(|(index, rank, seat, _)| (*index, *rank, *seat));
    events.dedup_by_key(|(index, _, seat, _)| (*index, *seat));
    events
        .into_iter()
        .map(|(_, _, seat, event)| (seat, event))
        .collect()
}
pub(super) fn resolve() {
    if ENABLED.get() {
        ROOM.with_borrow_mut(|q| {
            q.current = super::with(|s| ordered(&s.current, s.seed, s.frame, q.players));
        })
    }
}

fn queue(local: u32, event: Event) -> bool {
    use lichenthrope_game::timeline::{Access, access};
    if !ENABLED.get() || access() == Access::Playback {
        return false;
    }
    if matches!(event, Event::Control(_)) && (local != 0 || access() == Access::Guest) {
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
#[unsafe(no_mangle)]
extern "C" fn lich_team_changes() -> bool {
    TEAMS.get()
}

#[unsafe(no_mangle)]
extern "C" fn lich_team_submit(local: u32, target: u32, team: i32) -> bool {
    TEAMS.get()
        && (1..=4096).contains(&team)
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
pub(crate) fn teams(mut apply: impl FnMut(u32, u32, u16) -> bool) {
    if !TEAMS.get() {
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

#[unsafe(no_mangle)]
extern "C" fn lich_session_submit(name: &Text, local: u32, code: i32, a: i32, b: i32) -> bool {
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
#[unsafe(no_mangle)]
extern "C" fn lich_session_count(name: &Text) -> u32 {
    ROOM.with_borrow(|q| q.on(name.bytes()).count() as u32)
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_session_read(
    name: &Text,
    index: u32,
    seat: *mut u32,
    code: *mut i32,
    a: *mut i32,
    b: *mut i32,
) -> bool {
    let event = ROOM.with_borrow(|q| q.on(name.bytes()).nth(index as usize));
    let (owner, [kind, first, second]) = event.unwrap_or_default();
    // AngelScript can alias out arguments. Write sequentially and never
    // form several Rust references to a single script variable.
    unsafe {
        if !seat.is_null() {
            seat.write_unaligned(owner)
        }
        if !code.is_null() {
            code.write_unaligned(kind)
        }
        if !a.is_null() {
            a.write_unaligned(first)
        }
        if !b.is_null() {
            b.write_unaligned(second)
        }
    }
    event.is_some()
}
#[unsafe(no_mangle)]
extern "C" fn lich_timeline_menu(code: i32) -> bool {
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
pub(crate) fn take_menu() -> Option<Menu> {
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
    use crate::chronicle::inputs::{difference, patch, predict};
    fn test_input(n: i32) -> Event {
        Event::Input {
            channel: "rules.vote".to_string(),
            values: [n, i32::MIN, i32::MAX],
        }
    }
    #[test]
    fn switches_require_a_target_a_bounded_team_and_one_tick() {
        let event = Event::Team {
            target: 255,
            team: 4096,
        };
        let wire = event.encode(5);
        assert_eq!(Event::decode(3, &wire), Some((5, event)));
        assert!(Event::decode(0, &wire[..wire.len() - 1]).is_none());
        for (target, team) in [(u32::MAX, 1), (1, 0), (2, 4097)] {
            assert!(Event::decode(2, &Event::Team { target, team }.encode(0)).is_none());
        }
        let mut keys = Keys::default();
        keys.insert(Action(3, wire), orders::PULSE);
        predict(&mut keys);
        assert!(keys.is_empty());
    }

    #[test]
    fn repeated_or_simultaneous_changes_do_not_end_a_life_twice() {
        TEAMS.set(true);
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
    fn only_host_may_request_a_menu_operation() {
        for button in [Menu::Restart, Menu::ClearBots] {
            let command = Event::Control(button).encode(0);
            assert!(orders::valid(0, &command, orders::PULSE));
            for guest in 1..32 {
                assert!(!orders::valid(guest, &command, orders::PULSE))
            }
            assert!(!orders::valid(0, &command, State::default()));
            assert!(Event::decode(0, &[command, vec![1]].concat()).is_none());
        }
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
    fn prediction_never_repeats_an_input_and_replay_keeps_author_seat() {
        let mut actual = Keys::default();
        for i in 0..20 {
            test_input(i).push(1, &mut actual)
        }
        test_input(55).push(2, &mut actual);
        test_input(-1).push(3, &mut actual);
        let mut restored = Keys::default();
        patch(&mut restored, difference(&actual, &Keys::default())).unwrap();
        let events = ordered(&restored, 32, 650, 3);
        let authored: Vec<_> = events
            .iter()
            .filter(|(s, _)| *s == 1)
            .map(|(_, x)| x.clone())
            .collect();
        assert_eq!(
            authored,
            (0..i32::from(LIMIT)).map(test_input).collect::<Vec<_>>()
        );
        assert_eq!(events.len(), LIMIT as usize + 1);
        assert!(events.contains(&(2, test_input(55))));
        predict(&mut restored);
        assert!(restored.is_empty());
    }
    #[test]
    fn menu_requests_are_consumed_once_and_do_not_leak_to_next_level() {
        reset();
        assert!(!lich_timeline_menu(1));
        ENABLED.set(true);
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
}
