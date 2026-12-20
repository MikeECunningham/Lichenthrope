//! Playable bodies. The array index is part of the saved progression
//! accounts and PvP rules. The script enum uses a different order.
use std::ffi::CStr;

pub(super) struct Race {
    pub name: &'static CStr,
    pub species: &'static CStr,
    pub character: &'static CStr,
    script: i32,
}

pub(super) const RABBIT: usize = 1;
pub(super) static RACES: [Race; 5] = [
    Race {
        name: c"Mouse",
        species: c"rat",
        character: c"Data/Characters/rat.xml",
        script: 3,
    },
    Race {
        name: c"Rabbit",
        species: c"rabbit",
        character: c"Data/Characters/turner.xml",
        script: 0,
    },
    Race {
        name: c"Cat",
        species: c"cat",
        character: c"Data/Characters/male_cat.xml",
        script: 4,
    },
    Race {
        name: c"Dog",
        species: c"dog",
        character: c"Data/Characters/dog_soldier.xml",
        script: 2,
    },
    Race {
        name: c"Wolf",
        species: c"wolf",
        character: c"Data/Characters/male_wolf.xml",
        script: 1,
    },
];

pub(super) fn script_tier(kind: i32) -> i32 {
    RACES
        .iter()
        .position(|r| r.script == kind)
        .map_or(-1, |i| i as i32)
}

pub(super) fn asset_tier(tag: &[u8]) -> i32 {
    RACES
        .iter()
        .position(|r| r.species.to_bytes() == tag)
        .map_or(-1, |i| i as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_kinds_and_asset_tags_select_the_same_saved_tiers() {
        for (kind, tier) in [1, 4, 3, 0, 2].into_iter().enumerate() {
            assert_eq!(script_tier(kind as i32), tier);
            assert_eq!(asset_tier(RACES[tier as usize].species.to_bytes()), tier);
        }
        assert_eq!(script_tier(-1), -1);
        assert_eq!(script_tier(5), -1);
        assert_eq!(asset_tier(b""), -1);
        assert_eq!(asset_tier(b"rabbit\0"), -1);
        assert_eq!(RACES[RABBIT].character, c"Data/Characters/turner.xml");
    }
}
