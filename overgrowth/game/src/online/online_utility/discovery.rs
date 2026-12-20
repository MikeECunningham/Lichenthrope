// SPDX-License-Identifier: Apache-2.0
//! Browser advertisements and admission identity. The browser's compact
//! display string is lossy. The handshake always uses the full sorted IDs.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Entry {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) version: String,
    pub(super) active: bool,
    pub(super) supported: bool,
}

pub(crate) fn asset(p: &[u8]) -> bool {
    (6..=255).contains(&p.len())
        && p.starts_with(b"Data/")
        && !p.windows(2).any(|w| w == b"..")
        && p.iter()
            .all(|b| (32..127).contains(b) && !b"\"\\:<>|?*".contains(b))
}

pub(super) fn character(value: &[u8]) -> bool {
    asset(value) && value.ends_with(b".xml")
}
pub(super) fn player(value: &[u8]) -> bool {
    (3..=24).contains(&value.len())
        && value
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b' ')
}
pub(super) fn command(value: &[u8]) -> bool {
    value.len() > 1 && value[0] == b'/'
}
pub(super) fn tokens(message: &str) -> impl Iterator<Item = &str> {
    message
        .get(1..)
        .unwrap_or_default()
        .split(' ')
        .filter(|s| !s.is_empty())
}
pub(super) fn incompatible(entries: &[Entry]) -> String {
    entries
        .iter()
        .filter(|m| m.active && !m.supported)
        .map(|m| format!("\"{}\"", m.id))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn identity(entries: &[Entry]) -> String {
    let mut lines = vec![];
    for m in entries.iter().filter(|m| m.active) {
        let mut value = m.id.clone();
        if !m.version.is_empty() {
            value.push('@');
            value.push_str(m.version.as_str());
        }
        if !m.supported {
            value = format!("[{value}]");
        }
        lines.push(value);
    }
    lines.sort_unstable();
    lines.join(", ")
}
pub(super) fn digest(text: &str) -> String {
    let hash = text.bytes().fold(14695981039346656037u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(1099511628211)
    });
    format!("{hash:016x}")
}
fn field(s: &str) -> String {
    let mut value = String::new();
    for c in s.chars() {
        if value.len() + c.len_utf8() > 48 {
            break;
        }
        value.push(if c == '|' || c.is_ascii_control() {
            ' '
        } else {
            c
        });
    }
    value
}
pub(super) fn browser(entries: &[Entry], limit: usize) -> String {
    let mut mods = entries.iter().filter(|m| m.active).collect::<Vec<_>>();
    mods.sort_by_key(|m| m.id.as_str());
    let mut list = String::new();
    for (i, m) in mods.iter().enumerate() {
        let mut row = field(m.id.as_str());
        if !m.version.is_empty() {
            row.push('@');
            row.push_str(&field(m.version.as_str()));
        }
        row.push('=');
        row.push_str(&field(m.name.as_str()));
        let overflow = list.len() + row.len() + 8 > limit;
        if !list.is_empty() {
            list.push('|');
        }
        if overflow {
            list.push_str(&format!("+{}", mods.len() - i));
            break;
        }
        list.push_str(&row);
    }
    list
}

pub(super) fn difference(list: &str, entries: &[Entry]) -> [String; 5] {
    let mut installed = BTreeMap::new();
    for m in entries {
        if m.active || !installed.contains_key(m.id.as_str()) {
            installed.insert(m.id.as_str(), m);
        }
    }
    let mut seen = BTreeSet::new();
    let mut more = 0u32;
    let mut out: [Vec<String>; 5] = Default::default();
    for row in list.split('|').filter(|s| !s.is_empty()) {
        if let Some(count) = row.strip_prefix('+') {
            let digits = count.trim_start().bytes().take_while(u8::is_ascii_digit);
            more = digits.fold(0u32, |n, b| {
                n.saturating_mul(10).saturating_add(u32::from(b - b'0'))
            });
            continue;
        }
        let (key, title) = row.split_once('=').unwrap_or((row, ""));
        let (raw, version) = key.split_once('@').unwrap_or((key, ""));
        let id = field(raw);
        if id.is_empty() {
            continue;
        }
        let name = if title.is_empty() {
            id.clone()
        } else {
            field(title)
        };
        let schema = field(version);
        out[0].push(name.clone());
        if let Some(m) = installed.get(id.as_str()) {
            if !m.active {
                out[3].push(if !m.name.is_empty() {
                    field(m.name.as_str())
                } else {
                    name.clone()
                });
            }
            if schema != m.version.as_str() {
                out[1].push(if schema.is_empty() {
                    format!("{name} (original schema)")
                } else {
                    format!("{name} (network {schema})")
                });
            }
        } else {
            out[2].push(name);
        }
        seen.insert(id);
    }
    if more > 0 {
        out[0].push(format!("+{more} more"));
    } else {
        // A shortened listing cannot reliably establish which extra mods
        // the client needs to disable.
        for (id, m) in installed {
            if m.active && !seen.contains(id) {
                out[4].push(field(if m.name.is_empty() {
                    id
                } else {
                    m.name.as_str()
                }));
            }
        }
    }
    out.map(|col| col.join("|"))
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Server browser",
        discovery_order_does_not_affect_the_handshake_or_digest,
        truncated_list_never_recommends_disabling_a_hidden_host_mod,
        renamed_and_disabled_mods_use_host_ids_and_distinct_version_hints,
        character_paths_are_relative_printable_xml,
        command_spacing_is_preserved_as_token_boundaries
    );
    use super::*;
    fn entry(id: &str, name: &str, version: &str) -> Entry {
        Entry {
            id: id.into(),
            name: name.into(),
            version: version.into(),
            active: true,
            supported: true,
        }
    }
    #[cfg_attr(test, test)]
    fn discovery_order_does_not_affect_the_handshake_or_digest() {
        let mut mods = [
            entry("m2", "late", "2"),
            entry("m1", "first", ""),
            Entry {
                supported: false,
                ..entry("m3", "other", "")
            },
        ];
        let expected = identity(&mods);
        assert_eq!(expected, "[m3], m1, m2@2");
        mods.reverse();
        assert_eq!(identity(&mods), expected);
        assert_eq!(digest("hello"), "a430d84680aabd0b");
    }
    #[cfg_attr(test, test)]
    fn truncated_list_never_recommends_disabling_a_hidden_host_mod() {
        let mods = [entry("m1", "Display", ""), entry("m2", "Two", "3")];
        let list = browser(&mods, 18);
        assert_eq!(list, "m1=Display|+1");
        let diff = difference(&list, &mods);
        assert_eq!(diff[0], "Display|+1 more");
        assert_eq!(diff[4], "");
    }
    #[cfg_attr(test, test)]
    fn renamed_and_disabled_mods_use_host_ids_and_distinct_version_hints() {
        let mods = [
            Entry {
                active: false,
                ..entry("alpha", "Local", "3")
            },
            entry("z", "Extra", ""),
        ];
        assert_eq!(
            difference("alpha@1=Remote|beta=New", &mods),
            ["Remote|New", "Remote (network 1)", "New", "Local", "Extra"]
        );
        assert_eq!(field("a|b\tc\n"), "a b c ");
        assert_eq!(field(&format!("{}雪", "a".repeat(47))), "a".repeat(47));
    }
    #[cfg_attr(test, test)]
    fn character_paths_are_relative_printable_xml() {
        assert!(asset(b"Data/Characters/turner.xml"));
        for bad in [
            "Data/../turner.xml",
            "/Data/file",
            "Data/\\name",
            "Data/text\nfile",
            "Data/a:b",
        ] {
            assert!(!asset(bad.as_bytes()));
        }
        assert!(!character(b"Data/cat.png"));
        assert!(character(b"Data/cat.xml"));
    }

    #[cfg_attr(test, test)]
    fn command_spacing_is_preserved_as_token_boundaries() {
        assert!(command(b"/help"));
        assert!(!command(b"/"));
        assert_eq!(
            tokens("/to  2    hello  雪 ").collect::<Vec<_>>(),
            ["to", "2", "hello", "雪"]
        );
        assert_eq!(tokens("雪").count(), 0);
        assert!(player(b"Gold Rabbit 12"));
        assert!(!player(b"xx"));
        assert!(!player(b"Test/Rabbit"));
        assert!(!player(&[b'x'; 25]));
    }
}
