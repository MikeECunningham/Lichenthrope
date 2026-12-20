//! Host-owned difficulty. Build an entire sample from the party and the
//! active rules at an attempt boundary. The actor update only consults the
//! resulting sample for its own level.
use super::super::challenge_scaling::Settings;
use super::*;
use crate::director::Sample;
use crate::internal::{config::lookup, modloading};
use crate::math::scalar::{maximum, minimum};

const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<Sample>() == 24);
    assert!(offset_of!(Sample, humans) == SAMPLE_HUMANS);
    assert!(offset_of!(Sample, bots) == SAMPLE_BOTS);
    assert!(offset_of!(Sample, pressure) == SAMPLE_PRESSURE);
    assert!(offset_of!(Sample, base) == SAMPLE_BASE);
    assert!(offset_of!(Sample, stats) == SAMPLE_STATS);
    assert!(offset_of!(Sample, ai) == SAMPLE_AI);
    assert!(offset_of!(Sample, armor) == SAMPLE_ARMOR);
    assert!(offset_of!(Sample, weapons) == SAMPLE_WEAPONS);
    assert!(offset_of!(Sample, ai_rate) == SAMPLE_AI_RATE);
    assert!(size_of::<Settings>() == 64);
    assert!(offset_of!(Settings, five_minute_gain) == SETTINGS_FIVE_MINUTE_GAIN);
    assert!(offset_of!(Settings, completion_gain) == SETTINGS_COMPLETION_GAIN);
    assert!(offset_of!(Settings, win_gain) == SETTINGS_WIN_GAIN);
    assert!(offset_of!(Settings, wipe_gain) == SETTINGS_WIPE_GAIN);
    assert!(offset_of!(Settings, forced_win_gain) == SETTINGS_FORCED_WIN_GAIN);
    assert!(offset_of!(Settings, retry_relief) == SETTINGS_RETRY_RELIEF);
    assert!(offset_of!(Settings, time_rate) == SETTINGS_TIME_RATE);
    assert!(offset_of!(Settings, round_rate) == SETTINGS_ROUND_RATE);
    assert!(offset_of!(Settings, performance_mode) == SETTINGS_PERFORMANCE_MODE);
    assert!(offset_of!(Settings, performance_rate) == SETTINGS_PERFORMANCE_RATE);
};

pub(super) unsafe fn rates(online: Ptr) -> Settings {
    unsafe {
        let Some(
            [
                five_minute_gain,
                completion_gain,
                win_gain,
                wipe_gain,
                forced_win_gain,
                retry_relief,
            ],
        ) = modloading::rules(
            "scaling",
            [
                b"five_minute_gain",
                b"completion_gain",
                b"win_gain",
                b"wipe_gain",
                b"forced_win_gain",
                b"retry_relief",
            ],
        )
        else {
            return Settings::default();
        };
        let mut settings = Settings {
            five_minute_gain,
            completion_gain,
            win_gain,
            wipe_gain,
            forced_win_gain,
            retry_relief,
            ..Settings::default()
        };
        if online_difficulty_scaling_enabled(online) {
            let option = |name: &[u8]| crate::online::lobby_settings::get(online, name);
            settings.time_rate = option(b"challenge_time");
            settings.round_rate = option(b"challenge_round");
            settings.performance_mode = option(b"challenge_performance");
            settings.performance_rate = option(b"challenge_performance_rate");
        }
        settings
    }
}

#[derive(Debug, Default, PartialEq)]
struct Party {
    humans: i32,
    bots: i32,
}

impl Party {
    fn add(&mut self, bot: bool, connected: bool, eligible: impl FnOnce() -> bool) {
        if (bot || connected) && eligible() {
            if bot {
                self.bots += 1;
            } else {
                self.humans += 1;
            }
        }
    }

    fn sample(self, difficulty: f32) -> Sample {
        // Zero is reserved for an unsampled scene. Even a solo bot
        // demonstration gets the one-human baseline.
        Sample {
            humans: self.humans.max(1),
            bots: self.bots,
            base: maximum(0., minimum(1., difficulty)),
            ..Sample::default()
        }
    }
}

pub(super) unsafe fn capture(online: Ptr, session: Ptr, new_match: bool) -> Sample {
    unsafe {
        // The hash table's iteration order can vary. Only commutative
        // integer counts leave this pass. No rolls or purchases happen here.
        let competitive = ffi::online_is_competitive(online);
        let mut party = Party::default();
        view::hash::entries(session.add(ONLINE_SESSION_PLAYER_STATES), |entry| {
            let player = entry.add(PAIR_SECOND);
            party.add(
                player.add(PLAYER_STATE_IS_BOT).cast::<bool>().read(),
                player.add(PLAYER_STATE_CONNECTED).cast::<bool>().read(),
                || {
                    competitive
                        || ffi::online_campaign_player_on_main_team(
                            online,
                            entry.add(PAIR_FIRST).cast::<u32>().read(),
                        )
                },
            );
        });
        let mut sample = party.sample(lookup::float("game_difficulty"));
        if online_difficulty_scaling_enabled(online) {
            sample.pressure = if new_match {
                online_mode_challenge_general_pressure(online)
            } else {
                online_mode_challenge_pressure(online)
            };
            sample.stats = (ffi::online_coop_campaign(online)
                || ffi::online_is_survival_mode(online)
                || competitive)
                && lookup::boolean("campaign_mp_scaling");
            sample.ai_rate = lookup::integer("campaign_ai_scaling_rate").clamp(0, 4);
            sample.ai = sample.ai_rate != 0 && lookup::boolean("campaign_ai_scaling");
            sample.armor = lookup::boolean("campaign_armor_scaling");
            sample.weapons = lookup::boolean("campaign_weapon_scaling");
        }
        sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sample_freezes_the_preset_even_for_an_empty_party() {
        let pending = Sample::default();
        assert_eq!(
            (pending.humans, pending.base, pending.ai_rate),
            (0, -1.0, 2)
        );
        assert_eq!(Settings::default().performance_rate, 2);
        for (preset, held) in [(-1., 0.), (0.72, 0.72), (2., 1.), (f32::NAN, 1.)] {
            let snapshot = Party::default().sample(preset);
            assert_eq!((snapshot.humans, snapshot.base), (1, held));
            assert!(!snapshot.ai && !snapshot.stats && !snapshot.armor && !snapshot.weapons);
        }
    }

    #[test]
    fn count_the_same_party_in_every_table_order() {
        let mut rows = [
            (true, false, true),
            (false, true, true),
            (false, false, true),
            (true, true, false),
            (false, true, true),
            (false, true, false),
        ];
        crate::online::roster::permutations(&mut rows, |input| {
            let mut party = Party::default();
            for &(bot, connected, ally) in input {
                party.add(bot, connected, || {
                    assert!(connected || bot);
                    ally
                });
            }
            let captured = party.sample(0.5);
            assert_eq!((captured.humans, captured.bots), (2, 1));
        });
    }
}
