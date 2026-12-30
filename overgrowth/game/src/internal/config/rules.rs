// SPDX-License-Identifier: Apache-2.0
//! Config grammar, line ordering, graphics presets and difficulty presets
//! from Internal/config.cpp. Keys and values are byte strings: retaining a
//! path verbatim must not require that it can be decoded as UTF-8.

//! Settings keep their original byte strings and line order. The primary map
//! and the shadow overrides are separate. A fill only consults the primary.
use crate::view::order::indices::permutation;

fn trim(mut bytes: &[u8]) -> &[u8] {
    while matches!(bytes.first(), Some(b' ' | b'\t' | b'\r')) {
        bytes = &bytes[1..];
    }
    while matches!(bytes.last(), Some(b' ' | b'\t' | b'\r')) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}
fn split(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let text = line
        .windows(2)
        .position(|w| w == b"//")
        .map_or(line, |i| &line[..i]);
    let colon = text.iter().position(|&c| c == b':')?;
    Some((trim(&text[..colon]), trim(&text[colon + 1..])))
}

#[derive(Default)]
pub(crate) struct Parser {
    order: i32,
}
impl Parser {
    pub(crate) fn decode<'a>(
        &mut self,
        line: &'a [u8],
        mut skip: impl FnMut(&[u8]) -> bool,
    ) -> Option<(&'a [u8], &'a [u8], i32)> {
        let (key, value) = split(line)?;
        // A colon consumes an order tag even on empty or skipped keys.
        // Blank lines and comments do not. Each new Load starts at zero.
        let order = self.order;
        self.order = self.order.wrapping_add(1);
        if key.is_empty() || skip(key) {
            return None;
        }
        // Both a new configuration and Reset to Defaults need a concrete
        // entry for the renderer dropdown. A saved choice wins above.
        let value = match (key, value) {
            (b"renderer", b"default") if cfg!(windows) => &b"vulkan"[..],
            // Migrate saved Windows preferences before the renderer menu reads them.
            (b"renderer", b"d3d11" | b"d3d12" | b"dx11" | b"dx12") => &b"vulkan"[..],
            (b"renderer", b"default") => &b"gl"[..],
            _ => value,
        };
        Some((key, value, order))
    }
}

pub(crate) struct Line<'a> {
    pub key: &'a [u8],
    pub value: &'a [u8],
    pub order: i32,
}

pub(crate) fn encode(lines: &[Line]) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        lines
            .iter()
            .map(|line| line.key.len() + line.value.len() + 3)
            .sum(),
    );
    // Console-created keys and overlapping loads can have equal order tags.
    // Preserve the existing tie permutation without reordering the map.
    for i in permutation(lines.len(), false, None, |a, b| {
        lines[a].order < lines[b].order
    }) {
        let line = &lines[i];
        out.extend_from_slice(line.key);
        out.extend_from_slice(b": ");
        out.extend_from_slice(line.value);
        out.push(b'\n');
    }
    out
}

const GRAPHICS: [&str; 4] = ["Low", "Reduced", "Medium", "High"];
// Columns are indexed by GRAPHICS. These defaults also seed the Config
// instances accessible to the GUI through the original GetPresets API.
const OPTIONS: [(&str, [u8; 4]); 19] = [
    ("blood", [1, 2, 2, 2]),
    ("texture_reduce", [1, 0, 0, 0]),
    ("multisample", [1, 1, 1, 4]),
    ("anisotropy", [2, 4, 4, 4]),
    ("simple_fog", [1, 1, 1, 0]),
    ("depth_of_field", [0, 1, 1, 1]),
    ("depth_of_field_reduced", [1, 1, 0, 0]),
    ("detail_objects", [0, 1, 1, 1]),
    ("detail_object_decals", [0, 0, 0, 0]),
    ("detail_object_lowres", [1, 1, 1, 0]),
    ("detail_object_disable_shadows", [1, 1, 1, 0]),
    ("detail_objects_reduced", [1, 1, 0, 0]),
    ("simple_shadows", [1, 1, 1, 0]),
    ("tet_mesh_lighting", [0, 0, 0, 0]),
    ("motion_blur_amount", [0, 0, 0, 0]),
    ("no_reflection_capture", [1, 0, 0, 0]),
    ("particle_field", [0, 1, 1, 1]),
    ("particle_field_simple", [1, 1, 0, 0]),
    ("simple_water", [1, 0, 0, 0]),
];

pub(crate) struct Setting<'a> {
    pub key: &'a [u8],
    pub expected: &'a [u8],
    pub current: &'a [u8],
    pub preset: i32,
}
impl Setting<'_> {
    fn changed(&self) -> bool {
        self.expected != self.current
    }
}
pub(crate) fn graphics(rows: &[Setting]) -> &'static str {
    GRAPHICS
        .iter()
        .enumerate()
        .find(|(preset, _)| {
            !rows
                .iter()
                .any(|r| r.preset == *preset as i32 && r.changed())
        })
        .map_or("Custom", |(_, name)| *name)
}
pub(crate) fn changes<'a>(rows: &[Setting<'a>], name: &[u8]) -> Vec<(&'a [u8], &'a [u8])> {
    let Some(index) = GRAPHICS.iter().position(|s| s.as_bytes() == name) else {
        return vec![];
    };
    rows.iter()
        .filter(|s| s.preset == index as i32 && s.changed())
        .map(|s| (s.key, s.expected))
        .collect()
}

pub(crate) fn defaults(mut put: impl FnMut(usize, &[u8], &[u8])) {
    for (key, options) in OPTIONS {
        for (index, value) in options.into_iter().enumerate() {
            put(index, key.as_bytes(), &[b'0' + value]);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Difficulty {
    pub level: f32,
    pub time_scale: f32,
    pub tutorials: bool,
    pub ledge: bool,
    pub insane: bool,
}
const DIFFICULTY: [(&str, Difficulty); 4] = [
    (
        "Casual",
        Difficulty {
            level: 0.,
            time_scale: 0.8,
            tutorials: true,
            ledge: false,
            insane: false,
        },
    ),
    (
        "Hardcore",
        Difficulty {
            level: 0.5,
            time_scale: 1.,
            tutorials: true,
            ledge: false,
            insane: false,
        },
    ),
    (
        "Expert",
        Difficulty {
            level: 1.,
            time_scale: 1.,
            tutorials: false,
            ledge: false,
            insane: false,
        },
    ),
    (
        "Insane",
        Difficulty {
            level: 1.,
            time_scale: 1.,
            tutorials: false,
            ledge: false,
            insane: true,
        },
    ),
];
impl Difficulty {
    fn matches(self, expected: Self, ledge: bool) -> bool {
        self.level == expected.level
            && self.time_scale == expected.time_scale
            && self.tutorials == expected.tutorials
            && self.insane == expected.insane
            && (!ledge || self.ledge == expected.ledge)
    }
    pub(crate) fn label(self, ledge: bool, floor: bool) -> &'static str {
        let mut result = "Custom";
        for (name, preset) in DIFFICULTY {
            if floor {
                // Campaign progress rounds down on *both* axes.
                if self.level >= preset.level
                    && self.time_scale >= preset.time_scale
                    && (!preset.insane || self.insane)
                {
                    result = name
                } else {
                    break;
                }
            } else if self.matches(preset, ledge) {
                return name;
            }
        }
        result
    }
}
pub(crate) fn preset_number(name: &str) -> Option<usize> {
    DIFFICULTY
        .iter()
        .position(|(n, _)| *n == name)
        .map(|i| i + 1)
}

pub(crate) fn assign(name: &[u8], ledge: bool, mut set: impl FnMut(&str, &str)) {
    // Legacy saves call Nightmare by name. It enables scaling in addition
    // to selecting the Expert settings, without adding another visible row.
    let name = if name == b"Nightmare" {
        set("difficulty_scaling", "1");
        set("campaign_ai_scaling", "1");
        &b"Expert"[..]
    } else {
        // Existing script bridge matches a null-terminated string.
        name.split(|&b| b == 0).next().unwrap_or_default()
    };
    let Some((_, d)) = DIFFICULTY.iter().find(|(n, _)| n.as_bytes() == name) else {
        return;
    };
    set("game_difficulty", &d.level.to_string());
    set("insane_ai", if d.insane { "1" } else { "0" });
    set("global_time_scale_mult", &d.time_scale.to_string());
    set("tutorials", if d.tutorials { "1" } else { "0" });
    if ledge {
        set("auto_ledge_grab", if d.ledge { "1" } else { "0" });
    }
    set("campaign_mp_nightmare", "0");
}

pub(crate) fn names(difficulty: bool, mut put: impl FnMut(&'static str)) {
    if difficulty {
        for (name, _) in DIFFICULTY {
            put(name);
        }
    } else {
        for name in GRAPHICS {
            put(name);
        }
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    #[test]
    fn platform_renderer_is_a_default_only() {
        let mut parser = super::Parser::default();
        let line = b"renderer: default // platform";
        let default = parser.decode(line, |_| false).unwrap().1;
        assert_eq!(
            default,
            if cfg!(windows) {
                &b"vulkan"[..]
            } else {
                &b"gl"[..]
            }
        );
        assert!(parser.decode(line, |key| key == b"renderer").is_none());
        for renderer in ["dx11", "dx12", "d3d11", "d3d12"] {
            let line = format!("renderer: {renderer}");
            assert_eq!(parser.decode(line.as_bytes(), |_| false).unwrap().1, b"vulkan");
        }
        for renderer in ["gl", "vulkan"] {
            let line = format!("renderer: {renderer}");
            assert_eq!(
                parser.decode(line.as_bytes(), |_| false).unwrap().1,
                renderer.as_bytes()
            );
        }
    }

    crate::diagnostics::suite!(
        "SettingsChanges",
        first_colon_and_first_comment_have_different_roles,
        skipped_keys_still_contribute_to_position,
        shadow_defaults_consult_only_the_primary_map,
        serializer_preserves_bytes_and_terminating_newline,
        exact_preset_and_campaign_floor_are_independent,
        old_nightmare_name_keeps_manual_ledge_setting,
        graphics_apply_only_writes_changed_settings,
    );
    use super::*;
    use std::collections::BTreeMap;

    #[cfg_attr(test, test)]
    fn first_colon_and_first_comment_have_different_roles() {
        assert_eq!(
            split(b"\tplayer : Guest: Two \r // note"),
            Some((&b"player"[..], &b"Guest: Two"[..]))
        );
        assert_eq!(split(b"// colon: hidden"), None);
        assert_eq!(
            split(b"url: http://example"),
            Some((&b"url"[..], &b"http:"[..]))
        );
        assert_eq!(
            split(b"\x0bkey\x0b:  \r"),
            Some((&b"\x0bkey\x0b"[..], &b""[..]))
        );
        assert_eq!(split(b"raw:\0\xff"), Some((&b"raw"[..], &b"\0\xff"[..])));
    }

    #[cfg_attr(test, test)]
    fn skipped_keys_still_contribute_to_position() {
        let mut parser = Parser::default();
        assert!(parser.decode(b"//skip: 2", |_| false).is_none());
        assert!(parser.decode(b"\t: value", |_| false).is_none());
        assert!(
            parser
                .decode(b"skip: value", |key| key == b"skip")
                .is_none()
        );
        assert!(parser.decode(b"no separator", |_| false).is_none());
        let (_, value, order) = parser.decode(b"next: remains", |_| false).unwrap();
        assert_eq!(value, b"remains");
        assert_eq!(order, 2);
    }

    #[derive(Default)]
    struct Fixture {
        primary: BTreeMap<Vec<u8>, (Vec<u8>, i32)>,
        hidden: BTreeMap<Vec<u8>, (Vec<u8>, i32)>,
    }
    impl Fixture {
        fn load(&mut self, lines: Vec<&[u8]>, fill: bool, hidden: bool) {
            let mut parser = Parser::default();
            for line in lines {
                if let Some((key, value, order)) =
                    parser.decode(line, |k| fill && self.primary.contains_key(k))
                {
                    let map = if hidden {
                        &mut self.hidden
                    } else {
                        &mut self.primary
                    };
                    map.insert(key.to_vec(), (value.to_vec(), order));
                }
            }
        }
    }

    #[cfg_attr(test, test)]
    fn shadow_defaults_consult_only_the_primary_map() {
        let mut f = Fixture::default();
        f.load(vec![b"a: first", b"a: last"], false, false);
        f.load(vec![b"a: skipped", b"b: first", b"b: skipped"], true, false);
        f.load(vec![b"a: hidden", b"c: reset", b"c: newest"], true, true);
        assert_eq!(f.primary[b"a".as_slice()], (b"last".to_vec(), 1));
        assert_eq!(f.primary[b"b".as_slice()], (b"first".to_vec(), 1));
        assert!(!f.hidden.contains_key(b"a".as_slice()));
        assert_eq!(f.hidden[b"c".as_slice()], (b"newest".to_vec(), 2));
        f.load(vec![b"a: override"], false, true);
        assert_eq!(f.hidden[b"a".as_slice()], (b"override".to_vec(), 0));
    }

    #[cfg_attr(test, test)]
    fn serializer_preserves_bytes_and_terminating_newline() {
        assert_eq!(encode(&[]), b"");
        assert_eq!(
            encode(&[
                Line {
                    key: b"raw",
                    value: b"\0\xff",
                    order: 2
                },
                Line {
                    key: b"empty",
                    value: b"",
                    order: 3
                }
            ]),
            b"raw: \0\xff\nempty: \n"
        );
    }
    #[cfg_attr(test, test)]
    fn exact_preset_and_campaign_floor_are_independent() {
        for (name, d) in DIFFICULTY {
            assert!(!d.ledge, "{name} defaults to manual ledge grab");
            assert_eq!(d.label(true, false), name);
            assert_eq!(d.label(false, true), name);
            let manual = Difficulty {
                ledge: !d.ledge,
                ..d
            };
            assert_eq!(manual.label(true, false), "Custom");
            assert_eq!(manual.label(false, false), name);
        }
        let mut d = Difficulty {
            level: 1.,
            time_scale: 0.9,
            tutorials: false,
            ledge: false,
            insane: false,
        };
        assert_eq!(d.label(false, true), "Casual");
        d.time_scale = 1.;
        d.level = 0.999;
        assert_eq!(d.label(false, true), "Hardcore");
        d.time_scale = 0.799;
        assert_eq!(d.label(false, true), "Custom");
    }

    #[cfg_attr(test, test)]
    fn old_nightmare_name_keeps_manual_ledge_setting() {
        let mut state = BTreeMap::new();
        assign(b"Nightmare", false, |key, value| {
            state.insert(key.to_string(), value.to_string());
        });
        assert_eq!(state["game_difficulty"], "1");
        assert_eq!(state["campaign_ai_scaling"], "1");
        assert_eq!(state["difficulty_scaling"], "1");
        assert_eq!(state["campaign_mp_nightmare"], "0");
        assert_eq!(state["tutorials"], "0");
        assert!(!state.contains_key("auto_ledge_grab"));
        assign(b"nightmare", true, |_, _| {
            panic!("unexpected case-insensitive lookup")
        });
    }

    #[cfg_attr(test, test)]
    fn graphics_apply_only_writes_changed_settings() {
        let mut rows = vec![];
        let values = [b"0", b"1", b"2", b"3", b"4"];
        for (key, preset_values) in OPTIONS {
            for (preset, &expected) in preset_values.iter().enumerate() {
                rows.push(Setting {
                    key: key.as_bytes(),
                    expected: values[expected as usize],
                    current: values[preset_values[2] as usize],
                    preset: preset as i32,
                });
            }
        }
        assert_eq!(graphics(&rows), "Medium");
        assert!(changes(&rows, b"Medium").is_empty());
        assert!(changes(&rows, b"Unknown").is_empty());
        let changes = changes(&rows, b"Reduced");
        assert_eq!(changes.len(), 3);
        assert!(changes.iter().all(|(_, v)| *v == b"1"));
        for item in rows.iter_mut().filter(|item| item.key == b"simple_fog") {
            item.current = b"01";
        }
        assert_eq!(graphics(&rows), "Custom");
    }
}
