//! Challenge observations. The readout previews the same win the ledger
//! would accept, without consuming that win or advancing the clock.
use super::*;
use crate::json::jsoncpp::Value;
use crate::online::challenge_scaling::{self as scaling, Encounter, Forecast, Run, Settings};
use crate::view::tree;

const _: () = {
    use std::mem::offset_of;
    assert!(offset_of!(Encounter, wipes) == ENCOUNTER_RECORD_WIPES);
    assert!(offset_of!(Encounter, won) == ENCOUNTER_RECORD_WON);
    assert!(offset_of!(Encounter, relief) == ENCOUNTER_RECORD_RELIEF);
    assert!(offset_of!(Encounter, award) == ENCOUNTER_RECORD_WIN_AWARD);
    assert!(offset_of!(Run, pressure) == SNAPSHOT_PRESSURE);
    assert!(offset_of!(Run, elapsed) == SNAPSHOT_ACTIVE_SECONDS);
    assert!(offset_of!(Forecast, pressure) == WIN_PREVIEW_PRESSURE);
    assert!(offset_of!(Forecast, general) == WIN_PREVIEW_GENERAL_PRESSURE);
    assert!(offset_of!(Forecast, relief) == WIN_PREVIEW_ENCOUNTER_RELIEF);
    assert!(offset_of!(Forecast, next) == WIN_PREVIEW_NEXT_PRESSURE);
    assert!(offset_of!(Forecast, award) == WIN_PREVIEW_AWARD);
    assert!(offset_of!(Forecast, per_second) == WIN_PREVIEW_TIME_PER_SECOND);
    assert!(offset_of!(Forecast, completion) == WIN_PREVIEW_COMPLETION_AWARD);
    assert!(offset_of!(Forecast, wipe) == WIN_PREVIEW_WIPE_AWARD);
    assert!(offset_of!(Forecast, wipes) == WIN_PREVIEW_ENCOUNTER_WIPES);
    assert!(offset_of!(Forecast, pending) == WIN_PREVIEW_PENDING);
};

#[derive(Default)]
struct Observation<'a> {
    run: Run,
    encounter: &'a [u8],
    current: Option<Encounter>,
    count: usize,
}

impl Observation<'_> {
    fn preview(&self, settings: &Settings) -> Forecast {
        scaling::preview(
            settings,
            self.run.pressure,
            self.encounter.len(),
            self.count,
            self.current.as_ref(),
        )
    }
}

// Borrow for the duration of one read on the simulation thread.
unsafe fn observe<'a>(online: Ptr, state: Ptr) -> Observation<'a> {
    unsafe {
        if state.is_null() {
            return Observation::default();
        }
        let ledger = state.add(CHALLENGE_RUNTIME_STATE_PROGRESS);
        let encounter = if text::bytes(state.add(CHALLENGE_RUNTIME_STATE_LEVEL))
            == text::bytes(online.add(ONLINE_LEVEL_NAME))
        {
            text::bytes(state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER))
        } else {
            &[]
        };
        Observation {
            run: ledger.cast::<Run>().read(),
            count: tree::size(ledger.add(SNAPSHOT_ENCOUNTERS)) as usize,
            current: scaling::lookup(ledger, encounter),
            encounter,
        }
    }
}

pub(super) unsafe fn pressure(online: Ptr, general: bool) -> f32 {
    unsafe {
        if !online_difficulty_scaling_enabled(online) {
            return 0.;
        }
        let state = ffi::shared_ptr_access_get(online.add(ONLINE_MODE_CHALLENGE_STATE));
        if state.is_null() {
            return 0.;
        }
        if general {
            return state
                .add(CHALLENGE_RUNTIME_STATE_PROGRESS)
                .cast::<Run>()
                .read()
                .pressure as f32;
        }
        let settings = sampling::rates(online);
        observe(online, state).preview(&settings).pressure as f32
    }
}

#[derive(Default)]
struct Counts {
    wins: u32,
    completions: u64,
    wipes: u64,
}

unsafe fn counts(state: Ptr) -> Counts {
    if state.is_null() {
        return Counts::default();
    }
    unsafe {
        let ledger = state.add(CHALLENGE_RUNTIME_STATE_PROGRESS);
        let mut wins = 0;
        tree::visit(ledger.add(SNAPSHOT_ENCOUNTERS), |entry| {
            let record = entry.add(PAIR_SECOND_2).cast::<Encounter>().read();
            wins += u32::from(record.won);
        });
        Counts {
            wins,
            completions: tree::size(ledger.add(SNAPSHOT_COMPLETIONS)),
            wipes: tree::size(ledger.add(SNAPSHOT_WIPES)),
        }
    }
}

#[derive(Default)]
struct Clock {
    session: bool,
    paused: bool,
    waiting: bool,
    cutscene: bool,
    building: bool,
}

impl Clock {
    fn status(&self, settings: &Settings) -> (bool, &'static [u8]) {
        let enabled = settings.time_rate != 0
            || settings.round_rate != 0
            || (settings.performance_mode != 0 && settings.performance_rate != 0);
        if !self.session || !enabled {
            (false, b"off")
        } else if self.waiting {
            (false, b"waiting")
        } else if self.cutscene {
            (false, b"cutscene")
        } else if self.paused {
            (false, b"paused")
        } else {
            (!self.building, b"active")
        }
    }
}

fn describe(
    observed: &Observation<'_>,
    counts: Counts,
    settings: &Settings,
    clock: &Clock,
    master: bool,
    supports_completion: bool,
) -> Value {
    let forecast = observed.preview(settings);
    let mut result = Value::object();
    *result.member(b"master_enabled") = Value::boolean(master);
    *result.member(b"pressure") = Value::real(if master { forecast.pressure } else { 0. });
    *result.member(b"next_pressure") = Value::real(if master { forecast.next } else { 0. });
    *result.member(b"general_pressure") = Value::real(forecast.general);
    *result.member(b"encounter_relief") = Value::real(forecast.relief);
    *result.member(b"active_seconds") = Value::real(observed.run.elapsed);
    *result.member(b"wins") = Value::unsigned(counts.wins.into());
    *result.member(b"completions") = Value::unsigned(counts.completions);
    *result.member(b"wipes") = Value::unsigned(counts.wipes);
    *result.member(b"encounter") = Value::string(observed.encounter);
    *result.member(b"encounter_wipes") = Value::unsigned(forecast.wipes.into());
    *result.member(b"win_pending") = Value::boolean(forecast.pending);
    *result.member(b"expected_win_award") = Value::real(forecast.award);
    *result.member(b"time_per_second") = Value::real(forecast.per_second);
    *result.member(b"completion_award") = Value::real(forecast.completion);
    *result.member(b"wipe_award") = Value::real(forecast.wipe);
    let performance = result.member(b"performance");
    *performance.member(b"mode") = Value::integer(settings.performance_mode);
    *performance.member(b"rate") = Value::integer(settings.performance_rate);
    let rates = result.member(b"rates");
    *rates.member(b"time") = Value::integer(settings.time_rate);
    *rates.member(b"completion") = Value::integer(settings.round_rate);
    *rates.member(b"performance") = Value::integer(settings.performance_rate);
    *result.member(b"completion_supported") = Value::boolean(clock.session && supports_completion);
    *result.member(b"preview_basis") = Value::string(if forecast.pending {
        b"After the current win; no extra time, party defeat or level/match award"
    } else {
        b"Same pressure; no unfinished encounter award"
    });
    let (active, label) = clock.status(settings);
    *result.member(b"clock_active") = Value::boolean(active);
    *result.member(b"time_active") = Value::boolean(active && settings.time_rate != 0);
    *result.member(b"clock_state") = Value::string(label);
    result
}

pub(super) unsafe fn render(online: Ptr) -> Value {
    unsafe {
        let session = ffi::online_is_active(online);
        let settings = if session {
            sampling::rates(online)
        } else {
            Settings::default()
        };
        let state = if session {
            ffi::shared_ptr_access_get(online.add(ONLINE_MODE_CHALLENGE_STATE))
        } else {
            NULL
        };
        let master = online_difficulty_scaling_enabled(online);
        let supports_completion = session
            && (ffi::online_is_campaign_play_mode(online)
                || text::bytes(online.add(ONLINE_LOBBY_MODE)) == b"com-wolfire-arena"
                || encounters::mode_reports_wipes(online));
        let engine = ffi::engine_instance();
        let graph = ffi::engine_get_scene_graph(engine);
        let level = if graph.is_null() {
            NULL
        } else {
            graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read()
        };
        let frozen = !online
            .add(ONLINE_ONLINE_SESSION)
            .cast::<Ptr>()
            .read()
            .is_null()
            && ffi::online_time_frozen(online);
        let clock = Clock {
            session,
            paused: frozen
                || engine.add(ENGINE_PAUSED).cast::<bool>().read()
                || engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>().read(),
            waiting: online.add(ONLINE_LOADING).cast::<bool>().read()
                || ffi::online_lobby_waiting(online),
            cutscene: ffi::online_coop_cutscene(online)
                || (!level.is_null() && ffi::level_dialogue_camera_control(level)),
            building: ffi::online_lobby_build(online) || ffi::online_build_session(online),
        };
        describe(
            &observe(online, state),
            counts(state),
            &settings,
            &clock,
            master,
            supports_completion,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readout_quotes_the_frozen_encounter_without_advancing_it() {
        let mut observation = Observation {
            run: Run {
                pressure: 0.5,
                elapsed: 123.0,
            },
            encounter: b"level|combat:1",
            count: 1,
            current: Some(Encounter {
                wipes: 2,
                relief: 0.125,
                ..Encounter::default()
            }),
        };
        let settings = Settings {
            time_rate: 2,
            performance_mode: 3,
            performance_rate: 2,
            forced_win_gain: 0.02,
            ..Settings::default()
        };
        let mut clock = Clock {
            session: true,
            ..Clock::default()
        };
        let readout = describe(
            &observation,
            Counts::default(),
            &settings,
            &clock,
            true,
            true,
        );
        assert_eq!(readout.field(b"pressure").number(), Some(0.375));
        assert_eq!(readout.field(b"general_pressure").number(), Some(0.5));
        assert_eq!(readout.field(b"encounter_wipes").uint(), Some(2));
        assert!(readout.field_bool(b"win_pending"));
        assert!(readout.field_bool(b"time_active"));
        observation.current.as_mut().unwrap().won = true;
        clock.paused = true;
        let paused = describe(
            &observation,
            Counts::default(),
            &settings,
            &clock,
            false,
            true,
        );
        assert_eq!(paused.field(b"pressure").number(), Some(0.));
        assert_eq!(paused.field(b"general_pressure").number(), Some(0.5));
        assert!(!paused.field_bool(b"time_active"));
        assert!(!paused.field_bool(b"win_pending"));
        assert_eq!(paused.field_bytes(b"clock_state"), b"paused");
    }
}
