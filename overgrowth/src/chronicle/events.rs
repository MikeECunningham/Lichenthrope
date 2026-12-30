//! One-tick script input. A UI callback can ask for an action, but cannot
//! choose the remote sender, run an expression, or mutate a replay. Resolve
//! the local device through the ordinary seat map before a mod sees it.
#![forbid(unsafe_code)]
use super::{Action, Keys, Session, State, orders};
pub(super) use events::reset;
pub(crate) use events::{end, take_menu, teams};
#[cfg(test)]
use lichenthrope_game::WorldAction as Menu;
use lichenthrope_game::timeline::events::{self, Event, LIMIT, channel};
use serde::Deserialize;

fn push(keys: &mut Keys, seat: u32, event: &Event) {
    let n = keys
        .keys()
        .filter(|a| a.0 == seat && Event::tagged(&a.1))
        .count();
    if n < usize::from(LIMIT) {
        keys.insert(Action(seat, event.encode(n as u8)), orders::PULSE);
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
            push(
                keys,
                self.player,
                &Event::Input {
                    channel: self.mod_input.clone(),
                    values: [self.code, self.arg0, self.arg1],
                },
            );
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
            push(
                keys,
                self.player,
                &Event::Team {
                    target: self.target,
                    team: self.respawn_team,
                },
            );
        }
    }
}

pub(super) fn configure(s: &Session) {
    events::configure(s.streaming());
}
// Calls while applying late inputs may read history but cannot re-enqueue.
pub(crate) fn begin(replay: bool, seats: i32) {
    if !events::enabled() {
        return;
    }
    let players = seats.clamp(1, 32) as u32;
    let (local, readonly) = super::with(|s| {
        (
            s.link.as_ref().map_or(players, |l| l.local_count),
            s.reader.is_some(),
        )
    });

    events::begin(replay || readonly, players, local);
}
pub(super) fn sample() {
    events::sample(|impulses| {
        super::with(|s| {
            for (seat, event) in impulses {
                push(&mut s.current, seat, &event);
            }
        })
    })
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
    events::resolve(|players| super::with(|s| ordered(&s.current, s.seed, s.frame, players)))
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
    fn prediction_never_repeats_an_input_and_replay_keeps_author_seat() {
        let mut actual = Keys::default();
        for i in 0..20 {
            push(&mut actual, 1, &test_input(i))
        }
        push(&mut actual, 2, &test_input(55));
        push(&mut actual, 3, &test_input(-1));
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
}
