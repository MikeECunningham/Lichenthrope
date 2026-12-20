//! Progression shop definitions in display order. The build and team
//! records use a different, fixed stat order shared with the save visitor.
use super::*;
use crate::economy::{self, Gains};
use std::ffi::CStr;

pub(super) const RACE_PRICE: [f64; 5] = [0.25, 0.5, 1., 4., 16.];

pub(super) struct Stat {
    pub key: &'static CStr,
    pub label: &'static CStr,
    gain: Gains,
    pub prefix: &'static CStr,
    pub benefit: &'static CStr,
    pub rank: usize,
}

pub(super) static STATS: [Stat; 10] = [
    Stat {
        key: c"bone_health",
        label: c"Bone health",
        gain: economy::DURABILITY,
        prefix: c"+",
        benefit: c"% resilience to blunt damage",
        rank: STAT_RANKS_BONE_HEALTH,
    },
    Stat {
        key: c"flesh_health",
        label: c"Flesh health",
        gain: economy::DURABILITY,
        prefix: c"+",
        benefit: c"% resilience to blood loss",
        rank: STAT_RANKS_FLESH_HEALTH,
    },
    Stat {
        key: c"damage",
        label: c"Damage",
        gain: economy::DAMAGE,
        prefix: c"+",
        benefit: c"% attack damage",
        rank: STAT_RANKS_DAMAGE,
    },
    Stat {
        key: c"speed",
        label: c"Movement speed",
        gain: economy::SPEED,
        prefix: c"+",
        benefit: c"% of base movement speed",
        rank: STAT_RANKS_SPEED,
    },
    Stat {
        key: c"throw_distance",
        label: c"Throw distance",
        gain: economy::THROW_DISTANCE,
        prefix: c"+",
        benefit: c"% of base throwing range",
        rank: STAT_RANKS_THROW_DISTANCE,
    },
    Stat {
        key: c"throw_speed",
        label: c"Throw speed",
        gain: economy::THROW_SPEED,
        prefix: c"+",
        benefit: c"% of base launch speed",
        rank: STAT_RANKS_THROW_SPEED,
    },
    Stat {
        key: c"fall_resistance",
        label: c"Fall resistance",
        gain: economy::DAMAGE,
        prefix: c"Hard landings deal ",
        benefit: c"% less damage",
        rank: STAT_RANKS_FALL_RESISTANCE,
    },
    Stat {
        key: c"stealth_passive",
        label: c"Passive stealth",
        gain: economy::PASSIVE_STEALTH,
        prefix: c"Standing sight and hearing ranges shrink by ",
        benefit: c"% of base range",
        rank: STAT_RANKS_STEALTH_PASSIVE,
    },
    Stat {
        key: c"stealth_active",
        label: c"Active stealth",
        gain: economy::STEALTH,
        prefix: c"Crouched sight and hearing ranges shrink by ",
        benefit: c"% of base range",
        rank: STAT_RANKS_STEALTH_ACTIVE,
    },
    Stat {
        key: c"luck",
        label: c"Luck",
        gain: economy::LUCK,
        prefix: c"+",
        benefit: c" percentage points to free choice chance. Better rolls and extra choices at ranks 3, 9 and 18",
        rank: STAT_RANKS_LUCK,
    },
];

impl Stat {
    pub fn percent(&self, current_rank: i32) -> f64 {
        // Fall resistance describes the total reduction after purchase.
        // Other cards show the increase granted by the next rank.
        let gain = if self.rank == STAT_RANKS_FALL_RESISTANCE {
            1.0 - f64::from(economy::fall_factor(
                self.gain,
                current_rank.wrapping_add(1),
            ))
        } else {
            self.gain.next(current_rank)
        };
        (gain * 10_000.).round() / 100.
    }
}

pub(super) fn find(key: &[u8]) -> Option<&'static Stat> {
    STATS.iter().find(|stat| stat.key.to_bytes() == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rank_has_a_unique_card_even_when_display_order_differs() {
        let mut seen = [false; 10];
        for stat in &STATS {
            let i = stat.rank / size_of::<i32>();
            assert_eq!(stat.rank % size_of::<i32>(), 0);
            assert!(!seen[i]);
            seen[i] = true;
            assert!(std::ptr::eq(find(stat.key.to_bytes()).unwrap(), stat));
        }
        assert!(seen.into_iter().all(|b| b));
        assert!(find(b"damage\0extra").is_none());
    }

    #[test]
    fn benefits_use_the_same_curves_as_the_combat_effects() {
        assert_eq!(find(b"bone_health").unwrap().percent(0), 16.);
        assert_eq!(find(b"flesh_health").unwrap().percent(20), 4.);
        assert_eq!(find(b"damage").unwrap().percent(0), 12.);
        assert_eq!(find(b"throw_speed").unwrap().percent(40), 0.75);
        assert_eq!(find(b"fall_resistance").unwrap().percent(0), 10.71);
        assert_eq!(find(b"luck").unwrap().percent(20), 1.);
    }
}
