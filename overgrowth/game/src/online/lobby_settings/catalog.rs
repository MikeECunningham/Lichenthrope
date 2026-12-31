//! Rules declared by the game and the active session mods. Keep the form
//! data in its provider and borrow it only during one lobby operation.
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Rule<'a> {
    pub key: &'a [u8],
    pub modes: &'a [u8],
    pub placement: &'a [u8],
    pub live: bool,
    default: i32,
    even: i32,
    team: i32,
    regular: u64,
    choices: u64,
}

impl Rule<'_> {
    pub fn valid(&self, value: i32, mode: &[u8]) -> bool {
        let count = if mode == SURVIVAL || mode == SURVIVORS {
            self.choices
        } else {
            self.regular
        };
        value >= 0 && (self.seed() || (value as u64) < count)
    }

    pub fn seed(&self) -> bool {
        self.choices == 0
    }

    pub fn fallback(&self) -> i32 {
        if self.team != 0 && self.team % 2 == 0 && self.even >= 0 {
            self.even
        } else {
            self.default
        }
    }

    unsafe fn read(row: Ptr) -> Self {
        unsafe {
            Self {
                key: text::bytes(row.add(LOBBY_SETTING_KEY)),
                modes: text::bytes(row.add(LOBBY_SETTING_MODES)),
                placement: text::bytes(row.add(LOBBY_SETTING_PLACEMENT)),
                live: row.add(LOBBY_SETTING_LIVE).cast::<bool>().read(),
                default: row.add(LOBBY_SETTING_DEFAULT_VALUE).cast::<i32>().read(),
                even: row
                    .add(LOBBY_SETTING_EVEN_TEAM_DEFAULT)
                    .cast::<i32>()
                    .read(),
                team: 0,
                regular: choice_count(row, false),
                choices: choice_count(row, true),
            }
        }
    }
}

// Stored team keys are canonical. Leading zeros, signs, repeated '@'
// separators and a missing team number must never alias a real team.
fn split_team(name: &[u8]) -> Option<(&[u8], i32)> {
    let Some(index) = name.iter().position(|&b| b == b'@') else {
        return Some((name, 0));
    };
    let suffix = &name[index + 1..];
    if suffix.is_empty() || suffix.len() > 4 || suffix[0] == b'0' {
        return None;
    }
    let mut team = 0;
    for &b in suffix {
        if !b.is_ascii_digit() {
            return None;
        }
        team = team * 10 + i32::from(b - b'0');
    }
    (team <= 4096).then_some((&name[..index], team))
}

unsafe fn definitions<'a>() -> impl Iterator<Item = Rule<'a>> {
    unsafe {
        let mods = view::elements::<8>(ffi::mod_loading_get_mods(ffi::mod_loading_instance()));
        (0..mods.len())
            .map(move |i| mods.get(i).cast::<Ptr>().read())
            .filter(|&provider| ffi::mod_instance_is_active(provider))
            .flat_map(|provider| {
                let settings = view::elements::<280>(
                    provider
                        .add(MOD_INSTANCE_SESSION)
                        .add(SESSION_CONTRACT_LOBBY_SETTINGS),
                );
                (0..settings.len()).map(move |i| Rule::read(settings.get(i)))
            })
    }
}

pub(super) unsafe fn seed_keys<'a>() -> impl Iterator<Item = Rule<'a>> {
    unsafe { definitions().filter(Rule::seed) }
}

pub(super) unsafe fn find<'a>(stored: &[u8]) -> Option<Rule<'a>> {
    unsafe {
        if stored.starts_with(b"pvp.") {
            return with_text(stored, |id| {
                let row = ffi::pv_p_rules_find(id);
                (!row.is_null()).then(|| Rule::read(row))
            });
        }
        let (key, team) = split_team(stored)?;
        if stored == b"teammate_revival" {
            return Some(Rule {
                regular: 4,
                choices: 4,
                ..Rule::default()
            });
        }
        if matches!(stored, b"shared_vision" | b"unseen_chokeholds") {
            return Some(Rule {
                regular: 2,
                choices: 2,
                default: i32::from(stored == b"shared_vision"),
                ..Rule::default()
            });
        }
        let mut rule = definitions()
            .find(|option| option.key == key && (option.placement == b"team") == (team != 0))?;
        rule.team = team;
        Some(rule)
    }
}

pub(super) fn cooperative(key: &[u8]) -> bool {
    if key.contains(&b'.') {
        key.starts_with(b"og-online-scaling.") || key.starts_with(b"og-online-progression.")
    } else {
        matches!(key, b"progression_shop" | b"progression_shared" | b"progression_timer")
            || key.starts_with(b"progression_shop_")
            || key.starts_with(b"challenge_")
    }
}

pub(super) fn includes(modes: &[u8], requested: &[u8], competitive: bool) -> bool {
    modes.is_empty()
        || modes
            .split(|b| *b == b',')
            .any(|token| token == requested || (competitive && token == b"pvp"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn team_setting_keys_are_unambiguous() {
        for team in 1..=4096 {
            let key = format!("m.role@{team}");
            assert_eq!(
                split_team(key.as_bytes()),
                Some((b"m.role".as_slice(), team))
            );
        }
        assert_eq!(split_team(b"x"), Some((b"x".as_slice(), 0)));
        for invalid in [
            "x@", "x@0", "x@01", "x@4097", "x@10000", "x@1@1", "x@-1", "x@+1", "x@1\0",
        ] {
            assert!(split_team(invalid.as_bytes()).is_none(), "{invalid}");
        }
    }

    #[test]
    fn mode_tokens_include_custom_modes_and_do_not_match_substrings() {
        assert!(includes(b"pvp,survival", b"ctf", true));
        assert!(includes(b"ctf,arena", b"ctf", true));
        assert!(!includes(b"pvp_extra,custom_ctf", b"ctf", true));
        assert!(!includes(b"pvp", b"campaign", false));
        assert!(includes(b"", b"campaign", false));
        assert!(cooperative(b"og-online-progression.shop"));
        assert!(cooperative(b"challenge_time"));
        assert!(cooperative(b"progression_shop"));
        assert!(!cooperative(b"progression"));
        assert!(!cooperative(b"progression_levels"));
        assert!(!cooperative(b"example.progression_xp"));
    }

    #[test]
    fn even_team_default_and_survival_choices_come_from_the_definition() {
        let mut rule = Rule {
            choices: 4,
            regular: 3,
            default: 1,
            even: 2,
            ..Rule::default()
        };
        for (team, expected) in [(0, 1), (1, 1), (2, 2), (3, 1), (4, 2)] {
            rule.team = team;
            assert_eq!(rule.fallback(), expected);
        }
        assert!(rule.valid(3, b"survival"));
        assert!(!rule.valid(3, b"other"));
        assert!(!rule.valid(-1, b"survival"));
        assert!(Rule::default().valid(i32::MAX, b"survival"));
    }
}
