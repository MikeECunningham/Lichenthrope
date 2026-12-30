//! Source adaptations for the Bevy host, replay library and command protocol.
//! A mod can contain non-UTF8 bytes even in a quoted asset path.
use lichenthrope_storage::OsStrExt;
use std::ffi::OsStr;
use std::path::Path;

mod command_link;
mod fixed;

struct Group {
    name: &'static [u8],
    label: &'static str,
    rules: &'static [(&'static [u8], &'static [u8])],
}

const GROUPS: &[Group] = include!("scripts/groups.rs");
const SURVIVAL: Group = include!("scripts/survival.rs");
const LOAD_MENU_DIGEST: &str = "443246516f78b538a78ef343bf882a145f4270e0d3316baad485b9aa68715c91";
// The released script and the build with live raider restoration share
// these hook sites. Keep checking the entire source before adapting either.
const SURVIVAL_DIGESTS: &[&str] = &[
    "46b866314573861e375377850c81ff734f9fc3572eed265100d7569cb3123f3f",
    "f2236d57391d4d5552a17f053b45b395b345f8b2dbe4fb373a95c90aae888fa7",
];

fn stock_survival(text: &[u8]) -> bool {
    SURVIVAL_DIGESTS.contains(&blake3::hash(text).to_hex().as_str())
}

// Compare the source *before* applying any edits. Custom versions and
// differently formatted overrides must retain their original behavior.
fn stock(text: &[u8], digest: &str) -> bool {
    blake3::hash(text).to_hex().as_str() == digest
}

fn find(text: &[u8], needle: &[u8]) -> Option<usize> {
    let mut at = 0;
    while at + needle.len() <= text.len() {
        at += text[at..].iter().position(|&b| b == needle[0])?;
        if text[at..].starts_with(needle) {
            return Some(at);
        }
        at += 1;
    }
    None
}

impl Group {
    // Validate every site first. A partially edited script keeps the
    // complete AngelScript implementation of that group.
    fn bind(&self, text: &mut Vec<u8>) -> bool {
        let mut edits = Vec::with_capacity(self.rules.len());
        for &(old, new) in self.rules {
            let Some(at) = find(text, old) else {
                return false;
            };
            if find(&text[at + old.len()..], old).is_some() {
                return false;
            }
            edits.push((at, at + old.len(), new));
        }
        edits.sort_unstable_by_key(|e| e.0);
        if edits.windows(2).any(|w| w[0].1 > w[1].0) {
            return false;
        }
        for (start, end, bytes) in edits.into_iter().rev() {
            if self.label == "tactics" {
                // Mixed parties switch controllers at runtime. Keep the exact
                // script decisions for Overhaul fighters alongside the native
                // classic implementation. Inline the compact native calls on the
                // first line so all script diagnostics retain their line numbers.
                let original = &text[start..end];
                let mut branch = b"if(!aio_on) { ".to_vec();
                for line in bytes.split(|&b| b == b'\n') {
                    let line = line.trim_ascii();
                    if !line.is_empty() {
                        branch.extend_from_slice(line);
                        branch.push(b' ');
                    }
                }
                branch.extend_from_slice(b"} else { ");
                branch.extend_from_slice(original.strip_suffix(b"\n").unwrap_or(original));
                branch.extend_from_slice(b" }");
                if original.ends_with(b"\n") {
                    branch.push(b'\n');
                }
                text.splice(start..end, branch);
            } else {
                text.splice(start..end, bytes.iter().copied());
            }
        }
        true
    }
}

pub fn adapt(path: &Path, core: bool, mut text: Vec<u8>, log: &mut dyn FnMut(&[u8])) -> Vec<u8> {
    if core && crate::chronicle::active() && command_link::bind(path, &mut text) {
        log(b"Command Link menu bound")
    }
    if core && path.ends_with("Data/Scripts/settings.as") {
        let checks = Group {
            name: b"settings.as",
            label: "local replay checks",
            rules: &[(
                br#"AddCheckBox("Automatic Ledge Grab", settings_content, "auto_ledge_grab");"#,
                br#"AddCheckBox("Automatic Ledge Grab", settings_content, "auto_ledge_grab");
        array<int> replay_check_modes = { 0, 1, 2 };
        array<string> replay_check_names = { "Every 8 ticks", "Every tick", "Off" };
        AddDropDown("Local Replay Checks", settings_content, DropdownConfiguration(replay_check_modes, replay_check_names, "replay_checks"));"#,
            )],
        };
        if checks.bind(&mut text) {
            log(b"Local replay checks menu bound");
        }
    }
    if core && path.ends_with("Data/Scripts/mainmenu.as") {
        let films=Group{name:b"mainmenu.as",label:"replay library",rules:&[
            (b"void BuildUI(){",b"void BuildUI(){\n    default_button_width = 590.0f;"),
            (br#"if(LobbyBeginHost(true))"#, br#"LichLink("role","ordinary");
            if(LobbyBeginHost(true))"#),
            (br#"else if( message.name == "Load game" ) this_ui.SendCallback("session_load_menu.as");"#,br#"else if(message.name=="Load game" || message.name=="Replays"){
            LichFilmBrowse(true,message.name=="Replays");
            this_ui.SendCallback("session_load_menu.as");
        }"#),
        ]};
        if films.bind(&mut text) {
            log(b"Replay library bound")
        }
    }
    if core
        && path.ends_with("Data/Scripts/session_load_menu.as")
        && stock(&text, LOAD_MENU_DIGEST)
    {
        text = include_bytes!("chronicle/load_menu.as").to_vec();
        text.extend_from_slice(include_bytes!("chronicle/command_panel.as"));
    }
    // The engine shop is directly available to every level. Only the replay
    // HUD and simultaneous final-clear handling need stock script bindings.
    // Match the full path suffix and source, so custom versions remain intact.
    if path.ends_with("og-online-survival/Data/Scripts/survival.as")
        && stock_survival(&text)
        && SURVIVAL.bind(&mut text)
    {
        log(b"Survival replay HUD and final clears bound");
    }
    if crate::chronicle::active() {
        fixed::bind(path, &mut text, core, |message| log(message));
    }
    if core && let Some(file) = path.file_name() {
        for g in GROUPS.iter().filter(|g| g.name == file.as_bytes()) {
            if g.bind(&mut text) {
                let msg = format!(
                    "Rust {} {} bound {}",
                    g.label,
                    file.to_string_lossy(),
                    g.rules.len()
                );
                log(msg.as_bytes());
            }
        }
    }
    if core
        && matches!(
            path.file_name().and_then(OsStr::to_str),
            Some("ledgegrab.as" | "playercontrol.as")
        )
    {
        let key = br#"GetConfigValueBool("auto_ledge_grab")"#;
        if let Some(index) = find(&text, key) {
            text.splice(
                index..index + key.len(),
                br#"LichLedgeAssist(this_mo.controller_id, GetConfigValueBool("auto_ledge_grab"))"#
                    .iter()
                    .copied(),
            );
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lines(s: &[u8]) -> u32 {
        1 + s.iter().filter(|&&b| b == b'\n').count() as u32
    }
    #[test]
    fn stock_combat_hooks_still_bind() {
        let root = Path::new(env!("OVERDONE_ROOT"));
        if root.as_os_str().is_empty() || !root.join("Data/Scripts/aschar.as").is_file() {
            // A source-only Rust checkout has no matching script distribution.
            return;
        }
        for name in [
            "aschar.as",
            "situationawareness.as",
            "enemycontrol.as",
            "threatcheck.as",
            "ledgegrab.as",
        ] {
            let path = root.join("Data/Scripts").join(name);
            let mut text = std::fs::read_to_string(path)
                .unwrap()
                .replace("\r\n", "\n")
                .into_bytes();
            let count = lines(&text);
            for group in GROUPS.iter().filter(|g| g.name == name.as_bytes()) {
                assert!(group.bind(&mut text), "{name}: {}", group.label);
            }
            assert_eq!(count, lines(&text));
            if name == "enemycontrol.as" {
                assert!(find(&text, b"LichChoose").is_some());
                assert!(find(&text, b"AIOAdjustAttackSubGoal").is_some());
                assert!(find(&text, b"AIOWantsAirAttack()").is_some());
            }
        }
        let menu = std::fs::read_to_string(root.join("Data/Scripts/session_load_menu.as")).unwrap();
        assert_eq!(blake3::hash(menu.replace("\r\n", "\n").as_bytes()).to_hex().as_str(), LOAD_MENU_DIGEST);
        let bytes = std::fs::read_to_string(
            root.join("Data/Mods/og-online-survival/Data/Scripts/survival.as"),
        )
        .unwrap();
        let mut text = bytes.replace("\r\n", "\n").into_bytes();
        assert!(stock_survival(&text), "Unknown Survival source {}", blake3::hash(&text));
        let mut custom = text.clone();
        custom.extend_from_slice(b"// mod override\n");
        assert!(!stock_survival(&custom));
        assert!(SURVIVAL.bind(&mut text));
    }

    #[test]
    fn exact_groups_are_transactional_and_preserve_lines() {
        for group in GROUPS.iter().chain([&SURVIVAL]) {
            let mut input = Vec::new();
            for (i, &(old, new)) in group.rules.iter().enumerate() {
                assert_eq!(lines(old), lines(new), "{} {i}", group.label);
                input.extend_from_slice(old);
                input.extend_from_slice(b"// next\n");
            }
            let mut modified = input.clone();
            modified[0] = 0;
            let snapshot = modified.clone();
            assert!(!group.bind(&mut modified));
            assert_eq!(modified, snapshot);
            let mut duplicate = input.clone();
            duplicate.extend_from_slice(group.rules[0].0);
            let snapshot = duplicate.clone();
            assert!(!group.bind(&mut duplicate));
            assert_eq!(duplicate, snapshot);
            let count = lines(&input);
            assert!(group.bind(&mut input), "{}", group.label);
            assert_eq!(lines(&input), count);
        }
    }
}
