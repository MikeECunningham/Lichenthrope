//! Only the local recorder follows the user's check interval. Peers agree
//! on identical rows, and a reader follows the recording itself, including
//! a prefix copied from a different kind of session.
use super::Session;
use std::sync::OnceLock;

static INTERVAL: OnceLock<u32> = OnceLock::new();

pub(in crate::chronicle) fn override_interval(n: u32) {
    let _ = INTERVAL.set(n);
}

fn interval(preference: i32, cli: Option<u32>) -> u32 {
    cli.unwrap_or(match preference {
        1 => 1, // diagnostic
        2 => 0, // commands only
        _ => 8, // 15 Hz at 120 simulation ticks per second
    })
}

fn due(frame: u64, until: u64, every: u32) -> bool {
    every != 0 && (frame == 0 || frame + 1 == until || (frame + 1).is_multiple_of(u64::from(every)))
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) enum Plan {
    #[default]
    Skip,
    Trace,
    Immediate,
    Defer,
}

impl Plan {
    pub(super) fn for_tick(s: &Session, preference: i32) -> Result<Self, String> {
        let local = s.reader.is_none() && s.link.is_none();
        let check = if s.reader.is_some() {
            s.expected.is_some()
        } else if let Some(link) = &s.link {
            link.needs_confirmation(s.frame)?
        } else {
            s.writer.is_some()
                && due(
                    s.frame,
                    s.until,
                    interval(preference, INTERVAL.get().copied()),
                )
        };
        static DIAGNOSTICS: OnceLock<bool> = OnceLock::new();
        // A full trace observes even unverified ticks. For diagnosing a
        // disagreement between a traced and an ordinary peer, sample only
        // rows the latter would already have visited.
        static CHECKED_ONLY: OnceLock<bool> = OnceLock::new();
        let trace = (s.trace.is_some()
            && (check
                || !*CHECKED_ONLY
                    .get_or_init(|| std::env::var_os("LICH_TRACE_CHECKED").is_some())))
            || *DIAGNOSTICS.get_or_init(|| {
                [
                    "LICH_TRACE_WITNESS",
                    "LICH_TRACE_PLACEMENTS",
                    "LICH_CHECK_PLACEMENTS",
                ]
                .iter()
                .any(|key| std::env::var_os(key).is_some())
            });
        Ok(match (check, trace) {
            (false, false) => Self::Skip,
            (false, true) => Self::Trace,
            (true, false)
                if local
                    && !s.rollback.active()
                    && lichenthrope_game::job::workers() > 0
                    && bevy_tasks::ComputeTaskPool::try_get().is_some() =>
            {
                Self::Defer
            }
            (true, _) => Self::Immediate,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_never_mean_zero_interval_division() {
        assert_eq!(interval(0, None), 8);
        assert_eq!(interval(99, None), 8);
        assert_eq!(interval(1, None), 1);
        assert_eq!(interval(2, None), 0);
        assert_eq!(interval(0, Some(0)), 0);
        assert_eq!(interval(2, Some(17)), 17);
    }

    #[test]
    fn local_checks_cover_start_periodic_boundaries_and_explicit_end_once() {
        let checked = |stride| (0..19).filter(|&n| due(n, 19, stride)).collect::<Vec<_>>();
        assert_eq!(checked(8), [0, 7, 15, 18]);
        assert_eq!(checked(1).len(), 19);
        assert_eq!(checked(99), [0, 18]);
        assert!(checked(0).is_empty());
        assert!(due(0, 1, 8));
        assert!(!due(0, 1, 0));
        assert!(due(u64::MAX - 1, u64::MAX, 8));
    }
}
