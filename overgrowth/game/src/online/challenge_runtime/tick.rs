//! Per-host challenge tick. Read the scene first, then advance the saved
//! encounter. Neither the player-table order nor the movement-object order
//! determines how many combats started or how many wins were awarded.
use super::encounters::{self, awake};
use super::*;
use crate::math::scalar::{maximum, minimum};
use crate::online::challenge_scaling;
use crate::view::tree;
use std::collections::BTreeSet;

fn elapsed(last: f64, now: f64) -> f64 {
    if last == 0.0 {
        0.0
    } else {
        maximum(0.0, minimum(1.0, (now - last) / 1000.0))
    }
}

fn contains(text: &[u8], pattern: &[u8]) -> bool {
    text.windows(pattern.len()).any(|part| part == pattern)
}

fn scripted_group(name: &[u8], won: bool) -> bool {
    !name.is_empty() && !won && !contains(name, b"|combat:")
}

fn resume_group(name: &[u8], level: &[u8], won: bool) -> bool {
    !won && name
        .strip_prefix(level)
        .is_some_and(|tail| tail.starts_with(b"|combat:"))
}

unsafe fn authored(online: Ptr, graph: Ptr) -> bool {
    unsafe {
        if encounters::mode_reports_wipes(online) {
            return true;
        }
        if !ffi::online_is_campaign_play_mode(online) {
            return false;
        }
        let hotspots = view::elements::<8>(graph.add(SCENE_GRAPH_HOTSPOTS));
        (0..hotspots.len()).any(|i| {
            let object = hotspots.get(i).cast::<Ptr>().read();
            contains(
                text::bytes(ffi::hotspot_get_script_file(object)),
                b"overgrowth_level",
            )
        })
    }
}

pub(super) unsafe fn insert(foes: Ptr, mut id: i32) {
    let mut result = [0usize; 2];
    unsafe { ffi::set_insert(result.as_mut_ptr().cast(), foes, (&raw mut id).cast()) };
}

// Saved foe IDs are common IDs. Defer credit until every outstanding one
// resolves. A level load may create the characters over several ticks.
unsafe fn resolve(online: Ptr, graph: Ptr, state: Ptr) {
    unsafe {
        let pending = state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES);
        let foes = state.add(CHALLENGE_RUNTIME_STATE_FOES);
        let mut it = NULL;
        let mut end = NULL;
        let cursor = (&raw mut it).cast();
        tree::begin(cursor, pending);
        tree::end((&raw mut end).cast(), pending);
        while view::cursor(cursor) != end {
            let shared = tree::value(cursor).cast::<i32>().read();
            let id = ffi::online_get_object_id(online, shared);
            if actor(graph, id).is_null() {
                tree::next(cursor);
            } else {
                insert(foes, id);
                ffi::set_erase(cursor, pending, cursor);
            }
        }
    }
}

#[derive(Default)]
struct Combat {
    survivor: bool,
    targets: BTreeSet<i32>,
}

unsafe fn observe(online: Ptr, graph: Ptr) -> Combat {
    let mut combat = Combat::default();
    unsafe {
        let reference = actor(graph, online_challenge_reference_avatar(online));
        if reference.is_null() {
            return combat;
        }
        let roster = encounters::party(online);
        for player in roster {
            let member = actor(graph, player.actor);
            if !awake(member)
                || !member.add(OBJECT_ENABLED).cast::<bool>().read()
                || !ffi::movement_object_as_on_same_team(member, reference)
            {
                continue;
            }
            combat.survivor |= !player.bot;
            let position = view::Components::<3>::load(member.add(MOVEMENT_OBJECT_POSITION));
            let actors = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
            for i in 0..actors.len() {
                let foe = actors.get(i).cast::<Ptr>().read();
                if !foe.add(OBJECT_ENABLED).cast::<bool>().read()
                    || !awake(foe)
                    || ffi::movement_object_as_on_same_team(foe, member)
                    || view::Components::<3>::load(foe.add(MOVEMENT_OBJECT_POSITION))
                        .sub(position)
                        .length_squared()
                        > 1225.0
                {
                    continue;
                }
                let id = ffi::object_get_id(foe);
                if encounters::attacking(member, id)
                    || encounters::attacking(foe, ffi::object_get_id(member))
                {
                    combat.targets.insert(id);
                }
            }
        }
    }
    combat
}

unsafe fn combat_tick(online: Ptr, graph: Ptr, state: Ptr) {
    unsafe {
        let ledger = state.add(CHALLENGE_RUNTIME_STATE_PROGRESS);
        let name = state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER);
        let won = challenge_scaling::won(ledger, name);
        if scripted_group(text::bytes(name), won) {
            return;
        }

        let Combat { survivor, targets } = observe(online, graph);
        let foes = state.add(CHALLENGE_RUNTIME_STATE_FOES);
        if tree::empty(foes)
            && !targets.is_empty()
            && !resume_group(
                text::bytes(name),
                text::bytes(online.add(ONLINE_LEVEL_NAME)),
                won,
            )
        {
            let serial = encounters::next_serial(state.add(CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL));
            let key = encounters::key(online, state, format!("combat:{serial}").as_bytes());
            encounters::set_encounter(state, &key);
        }
        for target in targets {
            insert(foes, target);
        }

        if !survivor
            || tree::empty(foes)
            || !tree::empty(state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES))
        {
            return;
        }
        let mut defeated = true;
        tree::visit(foes, |entry| {
            if defeated && awake(actor(graph, entry.cast::<i32>().read())) {
                defeated = false;
            }
        });
        if defeated {
            let mut settings = sampling::rates(online);
            ffi::state_win(ledger, name, (&raw mut settings).cast());
            ffi::set_clear(foes);
        }
    }
}

pub(super) unsafe fn update(online: Ptr, graph: Ptr) {
    unsafe {
        if !ffi::online_is_hosting(online) || !modloading::enabled("scaling") {
            return;
        }
        let state = encounters::ensure(online);
        let now = ffi::online_clock_ms();
        let last = state.add(CHALLENGE_RUNTIME_STATE_LAST_TICK).cast::<f64>();
        let seconds = elapsed(last.replace(now), now);
        if !playable(online) {
            return;
        }

        let mut rates = sampling::rates(online);
        let current = state.add(CHALLENGE_RUNTIME_STATE_GRAPH).cast::<Ptr>();
        let level = state.add(CHALLENGE_RUNTIME_STATE_LEVEL);
        let requested = online.add(ONLINE_LEVEL_NAME);
        let changed = text::bytes(level) != text::bytes(requested);
        if current.read() != graph || changed {
            if changed {
                ffi::basic_string_clear(state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER));
                ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES));
            }
            current.write(graph);
            text::assign(level, requested);
            state
                .add(CHALLENGE_RUNTIME_STATE_WIPE_TRACKER)
                .add(WIPE_TRACKER_ALL_AWAKE_SINCE)
                .cast::<f64>()
                .write(0.);
            ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_FOES));
            encounters::sample(online, state);
            return;
        }
        let engine = ffi::engine_instance();
        if graph.is_null()
            || ffi::friendly_progression_shop_open()
            || ffi::online_time_frozen(online)
            || engine.add(ENGINE_PAUSED).cast::<bool>().read()
            || engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>().read()
            || ffi::online_coop_cutscene(online)
            || ffi::level_dialogue_camera_control(graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read())
        {
            return;
        }
        encounters::sample(online, state);
        let performance = rates.performance_mode != 0 && rates.performance_rate != 0;
        if rates.time_rate == 0 && rates.round_rate == 0 && !performance {
            return;
        }
        resolve(online, graph, state);
        ffi::state_advance(
            state.add(CHALLENGE_RUNTIME_STATE_PROGRESS),
            seconds,
            (&raw mut rates).cast(),
        );
        if performance && !authored(online, graph) {
            combat_tick(online, graph, state);
        }
        let published = state
            .add(CHALLENGE_RUNTIME_STATE_LAST_PUBLISH)
            .cast::<f64>();
        if now - published.read() > 5_000.0 {
            published.write(now);
            ffi::online_broadcast_lobby(online);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loaded_encounters_only_resume_if_unfinished_in_this_level() {
        assert!(resume_group(b"mesa|combat:17", b"mesa", false));
        assert!(!resume_group(b"mesa|combat:17", b"mesa", true));
        assert!(!resume_group(b"mesa2|combat:17", b"mesa", false));
        assert!(!scripted_group(b"mesa|combat:17", false));
        assert!(scripted_group(b"loop3|mesa|campaign:17", false));
        assert!(!scripted_group(b"loop3|mesa|campaign:17", true));
        assert!(!scripted_group(b"", false));
    }

    #[test]
    fn wall_time_at_load_and_unbounded_stalls_do_not_add_pressure() {
        assert_eq!(elapsed(0., 45_000.), 0.);
        assert_eq!(elapsed(1000., 1100.), 0.1);
        assert_eq!(elapsed(1000., 5.), 0.);
        assert_eq!(elapsed(1000., 40000.), 1.);
    }
}
