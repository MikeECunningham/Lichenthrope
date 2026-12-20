//! Authoritative attempt boundaries. Scripted modes report losses explicitly.
//! Campaign and arena poll the main party. Both commit through the same
//! idempotent event ledger before publishing any changes.
use super::*;
use crate::calls::with_text;
use crate::online::roster;

pub(super) unsafe fn ensure(online: Ptr) -> Ptr {
    unsafe {
        let holder = online.add(ONLINE_MODE_CHALLENGE_STATE);
        if !ffi::shared_ptr_as_bool(holder) {
            online_reset_mode_challenge(online);
        }
        ffi::shared_ptr_access_star(holder)
    }
}

pub(super) unsafe fn party(online: Ptr) -> Vec<roster::Seat> {
    unsafe {
        let session = online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        roster::seats(session)
    }
}

unsafe fn integer(actor: Ptr, name: &[u8]) -> Option<i32> {
    unsafe {
        with_text(name, |key| {
            ffi::movement_object_as_has_var(actor, key)
                .then(|| ffi::movement_object_as_get_int_var(actor, key))
        })
    }
}

pub(super) unsafe fn awake(actor: Ptr) -> bool {
    unsafe { !actor.is_null() && integer(actor, b"knocked_out") == Some(0) }
}

pub(super) unsafe fn attacking(actor: Ptr, target: i32) -> bool {
    unsafe {
        if integer(actor, b"state") == Some(2) && integer(actor, b"target_id") == Some(target) {
            return true;
        }
        integer(actor, b"goal") == Some(1)
            && integer(actor, b"chase_target_id") == Some(target)
            && with_text(b"combat_allowed", |key| {
                !ffi::movement_object_as_has_var(actor, key)
                    || ffi::movement_object_as_get_bool_var(actor, key)
            })
    }
}

fn scoped(lap: u32, level: &[u8], event: &[u8]) -> Vec<u8> {
    // The bytes are part of saved sessions, including level names which
    // may not be UTF-8. The first trip through the campaign has no prefix.
    let mut key = Vec::with_capacity(16 + level.len() + event.len());
    if lap != 0 {
        key.extend_from_slice(format!("loop{lap}|").as_bytes());
    }
    key.extend_from_slice(level);
    key.push(b'|');
    key.extend_from_slice(event);
    key
}

pub(super) unsafe fn key(online: Ptr, state: Ptr, event: &[u8]) -> Vec<u8> {
    unsafe {
        let lap = state
            .add(CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP)
            .cast::<u32>()
            .read();
        scoped(lap, text::bytes(online.add(ONLINE_LEVEL_NAME)), event)
    }
}

pub(super) unsafe fn set_encounter(state: Ptr, event: &[u8]) {
    unsafe {
        text::assign_n(
            state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER),
            event.as_ptr().cast_mut(),
            event.len() as u64,
        );
    }
}

pub(super) unsafe fn mode_reports_wipes(online: Ptr) -> bool {
    unsafe { ffi::online_is_survival_mode(online) || ffi::online_is_competitive(online) }
}

pub(super) unsafe fn next_serial(counter: Ptr) -> u64 {
    unsafe {
        let pointer = counter.cast::<u64>();
        let next = pointer.read().wrapping_add(1);
        pointer.write(next);
        next
    }
}

unsafe fn record_wipe(online: Ptr, state: Ptr) -> bool {
    unsafe {
        let serial = next_serial(state.add(CHALLENGE_RUNTIME_STATE_WIPE_SERIAL));
        let mut settings = sampling::rates(online);
        let changed = with_text(format!("wipe:{serial}").as_bytes(), |event| {
            ffi::state_wipe(
                state.add(CHALLENGE_RUNTIME_STATE_PROGRESS),
                event,
                state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER),
                (&raw mut settings).cast(),
            )
        });
        if changed {
            ffi::online_broadcast_lobby(online);
        }
        changed
    }
}

// Wait for the whole human roster to be observable. A character still
// being constructed or reloaded is not evidence that the party lost.
#[derive(Clone, Copy)]
enum Status {
    Away,
    Awake,
    Down,
}

fn tally(players: impl Iterator<Item = Option<Status>>) -> Option<(u32, u32)> {
    let (mut humans, mut awake) = (0, 0);
    for status in players {
        match status? {
            Status::Away => continue,
            Status::Awake => awake += 1,
            Status::Down => {}
        }
        humans += 1;
    }
    Some((humans, awake))
}

pub(super) unsafe fn sample(online: Ptr, state: Ptr) -> bool {
    unsafe {
        // A survival wave can overlap another team's wave. Only the wave
        // director knows when the last team was eliminated.
        if mode_reports_wipes(online) {
            return false;
        }
        let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
        let reference = actor(graph, online_challenge_reference_avatar(online));
        if reference.is_null() {
            return false;
        }
        let observations = party(online).into_iter().filter(|row| !row.bot).map(|row| {
            let member = actor(graph, row.actor);
            if member.is_null() {
                return None;
            }
            let knocked_out = integer(member, b"knocked_out")?;
            Some(
                if !member.add(OBJECT_ENABLED).cast::<bool>().read()
                    || !ffi::movement_object_as_on_same_team(member, reference)
                {
                    Status::Away
                } else if knocked_out == 0 {
                    Status::Awake
                } else {
                    Status::Down
                },
            )
        });
        let Some((humans, awake)) = tally(observations) else {
            return false;
        };
        if !ffi::wipe_tracker_observe(
            state.add(CHALLENGE_RUNTIME_STATE_WIPE_TRACKER),
            humans,
            awake,
            ffi::online_clock_ms(),
        ) {
            return false;
        }
        if text::bytes(state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER)).is_empty() {
            set_encounter(state, &key(online, state, b"retry:level"));
        }
        record_wipe(online, state)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Event {
    Begin,
    Wipe,
    Win,
    Completion,
}

impl Event {
    fn accepts(self, name: &[u8], scripted: bool, campaign: bool, arena: bool) -> bool {
        if !(1..=512).contains(&name.len()) {
            return false;
        }
        match self {
            // Don't let the original level script replace combat groups
            // when a campaign map is being played in sandbox.
            Self::Begin | Self::Win => campaign || !name.starts_with(b"campaign:"),
            Self::Wipe => scripted,
            Self::Completion => campaign || scripted || arena,
        }
    }
}

pub(super) unsafe fn apply(online: Ptr, name: Ptr, event: Event) {
    unsafe {
        if !playable(online) {
            return;
        }
        let scripted = mode_reports_wipes(online);
        if !event.accepts(
            text::bytes(name),
            scripted,
            ffi::online_is_campaign_play_mode(online),
            text::bytes(online.add(ONLINE_LOBBY_MODE)) == b"com-wolfire-arena",
        ) {
            return;
        }
        let state = ensure(online);
        let latched = state
            .add(CHALLENGE_RUNTIME_STATE_WIPE_TRACKER)
            .add(WIPE_TRACKER_LATCHED)
            .cast::<bool>();
        if matches!(event, Event::Begin) {
            let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
            state
                .add(CHALLENGE_RUNTIME_STATE_GRAPH)
                .cast::<Ptr>()
                .write(graph);
            text::assign(
                state.add(CHALLENGE_RUNTIME_STATE_LEVEL),
                online.add(ONLINE_LEVEL_NAME),
            );
        }
        if matches!(event, Event::Wipe) {
            if latched.read() {
                return;
            }
            latched.write(true);
        } else {
            sample(online, state);
        }
        let incoming = key(online, state, text::bytes(name));
        match event {
            Event::Begin => {
                if text::bytes(state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER)) != incoming {
                    ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_FOES));
                    ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES));
                }
                set_encounter(state, &incoming);
                if scripted {
                    latched.write(false);
                }
            }
            Event::Wipe => {
                set_encounter(state, &incoming);
                record_wipe(online, state);
            }
            Event::Win | Event::Completion => {
                let mut settings = sampling::rates(online);
                let record = match event {
                    Event::Win => ffi::state_win,
                    _ => ffi::state_completion,
                };
                let ledger = state.add(CHALLENGE_RUNTIME_STATE_PROGRESS);
                if with_text(&incoming, |id| {
                    record(ledger, id, (&raw mut settings).cast())
                }) {
                    ffi::online_broadcast_lobby(online);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_party_cannot_report_a_wipe() {
        use Status::*;
        let mut rows = [Some(Away), Some(Down), None, Some(Down)];
        roster::permutations(&mut rows, |rows| {
            assert_eq!(tally(rows.iter().copied()), None);
        });
        rows = [Some(Away), Some(Down), Some(Awake), Some(Down)];
        roster::permutations(&mut rows, |rows| {
            assert_eq!(tally(rows.iter().copied()), Some((3, 1)));
        });
        rows = [Some(Away), Some(Down), Some(Away), Some(Down)];
        assert_eq!(tally(rows.into_iter()), Some((2, 0)));
    }

    #[test]
    fn replayed_keys_keep_binary_names_and_campaign_laps() {
        assert_eq!(scoped(0, b"ridge", b"retry:level"), b"ridge|retry:level");
        assert_eq!(
            scoped(2, b"\xffhill", b"campaign:win"),
            b"loop2|\xffhill|campaign:win"
        );
    }

    #[test]
    fn script_ownership_and_limits_match_the_ledger() {
        for event in [Event::Begin, Event::Wipe, Event::Win, Event::Completion] {
            assert!(!event.accepts(&[], true, true, true));
            assert!(event.accepts(&[0; 512], true, true, true));
            assert!(!event.accepts(&[0; 513], true, true, true));
        }
        assert!(!Event::Win.accepts(b"campaign:1", false, false, true));
        assert!(Event::Begin.accepts(b"campaign:1", false, true, false));
        assert!(Event::Win.accepts(b"combat:1", false, false, false));
        assert!(!Event::Wipe.accepts(b"wipe", false, true, false));
        assert!(Event::Wipe.accepts(b"wipe", true, false, false));
        assert!(!Event::Completion.accepts(b"won", false, false, false));
        assert!(Event::Completion.accepts(b"won", false, false, true));
    }
}
