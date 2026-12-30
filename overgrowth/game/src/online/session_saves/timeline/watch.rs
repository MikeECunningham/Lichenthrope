//! The script stopwatch measures fixed game time inside a command tick.
//! UI, loading, and the engine profiler cannot change the saved lap origin.
//! Only the simulation owner publishes the tick and reads the checkpoint.
use std::cell::Cell;
use std::time::Instant;

thread_local! {
    static TICK: Cell<Option<u64>> = const { Cell::new(None) };
    static ORIGIN: Cell<Option<u64>> = const { Cell::new(None) };
    static REAL: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(crate) fn enter(tick: Option<u64>) {
    debug_assert!(TICK.get().is_none());
    TICK.set(tick);
}

pub(crate) fn leave() {
    TICK.set(None);
}

/// Legacy mods sometimes time an action with a UI function. Match ui_time
/// during the fixed update, including when that update is being replayed.
/// Outside the step the menu and renderer still have their own clock.
pub(crate) fn seconds() -> Option<f32> {
    TICK.get().map(|tick| (tick as f64 / 120.0) as f32)
}

/// SDL wraps at 32 bits. Compute from the same whole tick as the VM
/// stopwatch, avoiding cumulative rounding or a second host clock.
pub(crate) fn millis() -> Option<u32> {
    TICK.get().map(|tick| (u128::from(tick) * 1000 / 120) as u32)
}

#[test]
fn milliseconds_follow_rewinds_and_wrap_like_the_platform_clock() {
    reset();
    for tick in [1, 120, 2, 0, 515_396_076, u64::MAX] {
        enter(Some(tick));
        assert_eq!(millis(), Some((u128::from(tick) * 25 / 3) as u32));
        leave();
        assert_eq!(millis(), None);
    }
}

pub fn reset() {
    leave();
    ORIGIN.set(None);
    REAL.set(None);
}

pub fn origin() -> Option<u64> {
    ORIGIN.get()
}

pub fn restore(origin: Option<u64>) {
    ORIGIN.set(origin);
}

pub(crate) fn start() {
    if let Some(tick) = TICK.get() {
        ORIGIN.set(Some(tick));
    } else {
        REAL.set(Some(Instant::now()));
    }
}

fn nanos(tick: u64) -> u128 {
    u128::from(tick) * 1_000_000_000 / 120
}

pub(crate) fn lap() -> u64 {
    let elapsed = if let Some(now) = TICK.get() {
        let from = ORIGIN.replace(Some(now)).unwrap_or(now);
        // Subtract endpoints so 120 one-tick laps add up to exactly a second.
        nanos(now).saturating_sub(nanos(from))
    } else {
        let now = Instant::now();
        now.duration_since(REAL.replace(Some(now)).unwrap_or(now))
            .as_nanos()
    };
    u64::try_from(elapsed).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_seconds_follow_rewound_steps_only_inside_simulation() {
        reset();
        assert_eq!(seconds(), None);
        for (tick, expected) in [(30, 0.25), (90, 0.75), (30, 0.25)] {
            enter(Some(tick));
            assert_eq!(seconds(), Some(expected));
            leave();
            assert_eq!(seconds(), None);
        }
    }

    #[test]
    fn skipped_presentation_and_pause_do_not_change_laps() {
        reset();
        enter(Some(140));
        start();
        assert_eq!(lap(), 0);
        leave();
        let snapshot = origin();
        start();
        let _ = lap();
        assert_eq!(origin(), snapshot);
        enter(Some(260));
        assert_eq!(lap(), 1_000_000_000);
        leave();
        restore(snapshot);
        let mut total = 0;
        for n in 141..=260 {
            enter(Some(n));
            total += lap();
            leave();
        }
        assert_eq!(total, 1_000_000_000);
        reset();
    }

    #[test]
    fn a_new_game_or_rollback_cannot_read_a_future_timestamp() {
        reset();
        enter(Some(19));
        assert_eq!(lap(), 0);
        leave();
        enter(Some(1));
        assert_eq!(lap(), 0);
        leave();
        enter(Some(u64::MAX));
        assert_eq!(lap(), u64::MAX);
        reset();
        assert_eq!(origin(), None);
    }
}
