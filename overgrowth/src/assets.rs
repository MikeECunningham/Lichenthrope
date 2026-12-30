//! Overgrowth attack, reaction and character data. Copyright 2022 Wolfire
//! Games LLC. Apache-2.0. A document owns all paths until the asset reads
//! them. Numbers and flags pass by value, without native temporary records.
#![forbid(unsafe_code)]
use crate::{collision::normalize, xml::document::ElementRef};
use std::ffi::CStr;

impl ElementRef<'_> {
    fn flag(self, key: &CStr) -> bool {
        self.val(key) == Some(b"true")
    }
    fn float(self, key: &CStr, old: f32) -> f32 {
        self.number(key).unwrap_or(old)
    }
    fn xyz(self, keys: [&CStr; 3], old: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|i| self.float(keys[i], old[i]))
    }
    fn range(self, previous: [f32; 2]) -> [f32; 2] {
        if let Some(v) = self.number(c"val") {
            [v, v]
        } else {
            [
                self.float(c"min", previous[0]),
                self.float(c"max", previous[1]),
            ]
        }
    }
}

#[derive(Default)]
pub(crate) struct Attack<'doc> {
    pub(crate) paths: [Option<&'doc CStr>; 9],
    pub(crate) height: i32,
    pub(crate) direction: i32,
    pub(crate) flags: [bool; 6],
    pub(crate) has_cut: bool,
    pub(crate) has_stab: bool,
    pub(crate) cut_type: i32,
    pub(crate) stab_type: i32,
    pub(crate) impact: [f32; 3],
    pub(crate) cut: [f32; 3],
    pub(crate) stab: [f32; 3],
    pub(crate) ranges: [[f32; 2]; 4],
}

fn plane_kind(value: Option<&[u8]>) -> i32 {
    // Match the original strcmp test, including its reversed light/heavy
    // result. Correcting this here would change existing content.
    i32::from(value.is_some_and(|v| v != b"light"))
}

pub(crate) fn attack(root: ElementRef<'_>) -> Attack<'_> {
    let mut a = Attack {
        height: 1,
        direction: 1,
        impact: [0., 0., 1.],
        ..Attack::default()
    };
    let xyz = [c"x", c"y", c"z"];
    for e in root.children() {
        match e.name() {
            b"animations" => {
                for (i, k) in [
                    c"unblocked",
                    c"blocked",
                    c"throw",
                    c"thrown",
                    c"thrown_counter",
                ]
                .iter()
                .enumerate()
                {
                    let value = e.get(k);
                    if value.is_some() {
                        a.paths[i] = value;
                    }
                }
            }
            b"flags" => {
                a.flags = [
                    c"swap_stance",
                    c"swap_stance_blocked",
                    c"unblockable",
                    c"flesh_unblockable",
                    c"mobile",
                    c"as_layer",
                ]
                .map(|k| e.flag(k));
                for (i, k) in [(5, c"alternate"), (6, c"special")] {
                    let value = e.get(k);
                    if value.is_some() {
                        a.paths[i] = value;
                    }
                }
                a.height = match e.val(c"height") {
                    Some(b"high") => 0,
                    Some(b"medium") => 1,
                    Some(b"low") => 2,
                    _ => a.height,
                };
                a.direction = match e.val(c"direction") {
                    Some(b"right") => 0,
                    Some(b"front") => 1,
                    Some(b"left") => 2,
                    _ => a.direction,
                };
            }
            b"reaction" => a.paths[7] = e.text(),
            b"materialevent" if e.text().is_some() => a.paths[8] = e.text(),
            b"impact_dir" => a.impact = e.xyz(xyz, a.impact),
            b"cut_plane" => {
                a.has_cut = true;
                a.cut = normalize(e.xyz(xyz, a.cut));
                a.cut_type = plane_kind(e.val(c"type"));
            }
            b"stab_dir" => {
                a.has_stab = true;
                a.stab = normalize(e.xyz(xyz, a.stab));
                a.stab_type = plane_kind(e.val(c"type"));
            }
            b"block_damage" => a.ranges[0] = e.range(a.ranges[0]),
            b"sharp_damage" => a.ranges[1] = e.range(a.ranges[1]),
            b"damage" => a.ranges[2] = e.range(a.ranges[2]),
            b"force" => a.ranges[3] = e.range(a.ranges[3]),
            _ => {}
        }
    }
    a
}

pub(crate) fn reaction<'doc>(root: ElementRef<'doc>, mut push: impl FnMut(&'doc CStr)) -> i32 {
    let mut mirror = 0;
    for e in root.children() {
        match e.name() {
            b"reaction" => {
                if let Some(path) = e.text() {
                    push(path);
                }
            }
            b"flags" => {
                mirror = match e.val(c"mirrored") {
                    Some(b"true") => 1,
                    Some(b"maybe") => 2,
                    _ => mirror,
                }
            }
            _ => {}
        }
    }
    mirror
}

pub(crate) fn reaction_choice(severity: f32, count: usize) -> usize {
    ((severity * 0.999 * count as f32) as usize).min(count.saturating_sub(1))
}

#[derive(Debug, PartialEq)]
pub(crate) enum CharacterField<'a> {
    Model(&'a CStr),
    Skeleton(&'a CStr),
    Fur(&'a CStr),
    Morph(&'a CStr),
    Channel(usize, &'a CStr),
    Animation(&'a CStr, &'a CStr),
    Attack(&'a CStr, &'a CStr),
    Tag(&'a CStr, &'a CStr),
    Voice(&'a CStr),
    Team(&'a CStr),
    Clothing(&'a CStr),
    Sound(&'a CStr),
    Shape(&'a CStr, i32),
    Anchor(&'a CStr, [f32; 3], [f32; 3]),
    Viseme(&'a CStr, &'a CStr),
}

pub(crate) fn character<'doc>(
    root: ElementRef<'doc>,
    mut put: impl FnMut(CharacterField<'doc>),
) -> [f32; 3] {
    use CharacterField::*;
    let mut scales = [1.; 3];
    for e in root.children() {
        match e.name() {
            b"appearance" => {
                if let Some(v) = e.get(c"obj_path") {
                    put(Model(v));
                }
                if let Some(v) = e.get(c"skeleton") {
                    put(Skeleton(v));
                }
                if let Some(v) = e.get(c"fur") {
                    put(Fur(v));
                }
                if let Some(v) = e.get(c"morph") {
                    put(Morph(v));
                }
                for (i, k) in [c"channel_0", c"channel_1", c"channel_2", c"channel_3"]
                    .iter()
                    .enumerate()
                {
                    if let Some(v) = e.get(k) {
                        put(Channel(i, v));
                    }
                }
                scales[0] = e.float(c"model_scale", scales[0]);
                scales[1] = e.float(c"default_scale", scales[1]);
            }
            b"animations" | b"attacks" | b"tags" => {
                for (key, value) in e.attributes() {
                    put(match e.name() {
                        b"animations" => Animation(key, value),
                        b"attacks" => Attack(key, value),
                        _ => Tag(key, value),
                    });
                }
            }
            b"voice" => {
                if let Some(path) = e.get(c"path") {
                    put(Voice(path));
                }
                scales[2] = e.float(c"pitch", scales[2]);
            }
            b"team" => {
                if let Some(v) = e.text() {
                    put(Team(v));
                }
            }
            b"clothing" => {
                if let Some(v) = e.text() {
                    put(Clothing(v));
                }
            }
            b"soundmod" => {
                if let Some(v) = e.text() {
                    put(Sound(v));
                }
            }
            b"morphs" => {
                for shape in e.children() {
                    if !shape.flag(c"default") {
                        put(Shape(shape.key(), shape.int(c"num_steps").unwrap_or(1)));
                    }
                    if let Some(x) = shape.number(c"start_x") {
                        put(Anchor(
                            shape.key(),
                            [x, shape.float(c"start_y", 0.), shape.float(c"start_z", 0.)],
                            shape.xyz([c"end_x", c"end_y", c"end_z"], [0.; 3]),
                        ));
                    }
                }
            }
            b"visemes" => {
                for v in e.children() {
                    if let Some(value) = v.text() {
                        put(Viseme(v.key(), value));
                    }
                }
            }
            _ => {}
        }
    }
    scales
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset::asset::reader::parse;
    #[test]
    fn character_keeps_attribute_order_and_only_emits_present_values() {
        use CharacterField::*;
        let xml = c"<character><!--x--><appearance obj_path='model' channel_2='mask' model_scale='1.2x'/><attacks spin='s' jab='j'/><voice pitch='bad'/><morphs><ear num_steps='4'/><lip default='true' start_x='1' end_z='2'/></morphs><team/><visemes><a>ah</a></visemes></character>";
        parse(xml, |root| {
            let mut entries = Vec::new();
            let scales = character(root, |e| entries.push(e));
            assert_eq!(
                entries,
                [
                    Model(c"model"),
                    Channel(2, c"mask"),
                    Attack(c"spin", c"s"),
                    Attack(c"jab", c"j"),
                    Shape(c"ear", 4),
                    Anchor(c"lip", [1., 0., 0.], [0., 0., 2.]),
                    Viseme(c"a", c"ah"),
                ]
            );
            assert_eq!(scales, [1.2, 1., 1.]);
        })
        .unwrap();
    }
    #[test]
    fn missing_reactions_and_non_text_children_are_skipped() {
        parse(c"<reaction><flags mirrored='maybe'/><reaction/><reaction><!--comment-->ignored</reaction><reaction>yes</reaction></reaction>", |root| {
            let mut names = Vec::new();
            assert_eq!(reaction(root, |n| names.push(n)), 2);
            assert_eq!(names, [c"yes"]);
        }).unwrap();
    }
    #[test]
    fn damage_ranges_and_flags() {
        let xml=c"<attack><flags height='low' direction='right' swap_stance='true' mobile='true'/><damage min='1.25' max='2.5'/><force val='0.5' max='9'/><impact_dir x='1'/><stab_dir z='2'/></attack>";
        parse(xml, |root| {
            let a = attack(root);
            assert_eq!((a.height, a.direction), (2, 0));
            assert_eq!(a.flags, [true, false, false, false, true, false]);
            assert_eq!(a.impact, [1., 0., 1.]);
            assert_eq!(a.ranges[2], [1.25, 2.5]);
            assert_eq!(a.ranges[3], [0.5, 0.5]);
            assert_eq!(a.stab, [0., 0., 1.]);
        })
        .unwrap();
        assert!(parse(c"", |_| ()).is_none());
    }
    #[test]
    fn reaction_choice_handles_endpoints() {
        assert_eq!(reaction_choice(0., 5), 0);
        assert_eq!(reaction_choice(1., 5), 4);
        assert_eq!(reaction_choice(0.5, 5), 2);
    }
}
