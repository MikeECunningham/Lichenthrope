//! Overgrowth attack, reaction and character data. Copyright 2022 Wolfire
//! Games LLC. Apache-2.0. The native VFS and TinyXML parser resolve mod paths
//! and own the document. All reads and copies finish before it is destroyed.
use crate::collision::normalize;
use std::{
    ffi::{CStr, c_char, c_void},
    marker::PhantomData,
    ptr,
};

type Text = *const c_char;
type Node = *const c_void;
unsafe extern "C" {
    fn lich_xml_child(e: Node) -> Node;
    fn lich_xml_next(e: Node) -> Node;
    fn lich_xml_key(e: Node) -> Text;
    fn lich_xml_text(e: Node) -> Text;
    fn lich_xml_get(e: Node, k: Text) -> Text;
    fn lich_xml_float(e: Node, k: Text, v: &mut f32) -> i32;
    fn lich_xml_int(e: Node, k: Text, v: &mut i32) -> i32;
    fn lich_xml_first_attr(e: Node) -> Node;
    fn lich_xml_next_attr(a: Node) -> Node;
    fn lich_xml_attr_key(a: Node) -> Text;
    fn lich_xml_attr_val(a: Node) -> Text;
}

#[derive(Clone, Copy)]
struct Element<'doc>(Node, PhantomData<&'doc CStr>);
impl<'doc> Element<'doc> {
    fn children(self) -> impl Iterator<Item = Self> {
        // SAFETY: every element is derived from a live document and traversal
        // is read-only. TinyXML terminates child and attribute lists with null.
        let mut child = unsafe { lich_xml_child(self.0) };
        std::iter::from_fn(move || {
            if child.is_null() {
                return None;
            }
            let current = child;
            child = unsafe { lich_xml_next(child) };
            Some(Self(current, PhantomData))
        })
    }
    fn attributes(self) -> impl Iterator<Item = (Text, Text)> {
        let mut next = unsafe { lich_xml_first_attr(self.0) };
        std::iter::from_fn(move || {
            if next.is_null() {
                return None;
            }
            let current = next;
            unsafe {
                next = lich_xml_next_attr(next);
                Some((lich_xml_attr_key(current), lich_xml_attr_val(current)))
            }
        })
    }
    fn key(self) -> Text {
        unsafe { lich_xml_key(self.0) }
    }
    fn name(self) -> &'doc [u8] {
        unsafe { CStr::from_ptr(self.key()).to_bytes() }
    }
    fn text(self) -> Text {
        unsafe { lich_xml_text(self.0) }
    }
    fn get(self, key: &CStr) -> Text {
        unsafe { lich_xml_get(self.0, key.as_ptr()) }
    }
    fn val(self, key: &CStr) -> Option<&'doc [u8]> {
        let attr = self.get(key);
        (!attr.is_null()).then(|| unsafe { CStr::from_ptr(attr).to_bytes() })
    }
    fn flag(self, key: &CStr) -> bool {
        self.val(key) == Some(b"true")
    }
    fn float(self, key: &CStr, old: f32) -> f32 {
        let mut v = old;
        unsafe {
            lich_xml_float(self.0, key.as_ptr(), &mut v);
        }
        v
    }
    fn xyz(self, keys: [&CStr; 3], old: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|i| self.float(keys[i], old[i]))
    }
    fn range(self, previous: [f32; 2]) -> [f32; 2] {
        let mut v = 0.;
        if unsafe { lich_xml_float(self.0, c"val".as_ptr(), &mut v) } != 0 {
            [v, v]
        } else {
            [
                self.float(c"min", previous[0]),
                self.float(c"max", previous[1]),
            ]
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct Attack {
    paths: [Text; 9],
    height: i32,
    direction: i32,
    flags: [bool; 6],
    has_cut: bool,
    has_stab: bool,
    cut_type: i32,
    stab_type: i32,
    impact: [f32; 3],
    cut: [f32; 3],
    stab: [f32; 3],
    ranges: [[f32; 2]; 4],
}

fn plane_kind(value: Option<&[u8]>) -> i32 {
    // Match the original strcmp test, including its reversed light/heavy
    // result. Correcting this here would change existing content.
    i32::from(value.is_some_and(|v| v != b"light"))
}

fn attack(root: Element<'_>) -> Attack {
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
                    if !value.is_null() {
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
                    if !value.is_null() {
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
            b"materialevent" if !e.text().is_null() => a.paths[8] = e.text(),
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

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_attack(root: Node, out: &mut Attack) {
    *out = attack(Element(root, PhantomData));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_reaction(
    root: Node,
    ctx: *mut c_void,
    push: unsafe extern "C" fn(*mut c_void, Text),
) -> i32 {
    let mut mirror = 0;
    for e in Element(root, PhantomData).children() {
        match e.name() {
            b"reaction" if !e.text().is_null() => unsafe { push(ctx, e.text()) },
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

#[unsafe(no_mangle)]
extern "C" fn lich_reaction_choice(severity: f32, count: usize) -> usize {
    ((severity * 0.999 * count as f32) as usize).min(count.saturating_sub(1))
}

#[repr(i32)]
enum CharacterField {
    Model,
    Skeleton,
    Fur,
    Morph,
    Channel,
    Animation,
    Attack,
    Tag,
    Voice,
    Team,
    Clothing,
    Sound,
    Shape,
    Anchor,
    Viseme,
}
#[repr(C)]
struct Entry {
    kind: CharacterField,
    key: Text,
    value: Text,
    index: i32,
    start: [f32; 3],
    end: [f32; 3],
}
impl Entry {
    fn new(kind: CharacterField, value: Text) -> Self {
        Self {
            kind,
            key: ptr::null(),
            value,
            index: 0,
            start: [0.; 3],
            end: [0.; 3],
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_character(
    root: Node,
    ctx: *mut c_void,
    emit: unsafe extern "C" fn(*mut c_void, &Entry),
    scales: &mut [f32; 3],
) {
    use CharacterField::*;
    let put = |entry: Entry| {
        if !entry.value.is_null() {
            unsafe { emit(ctx, &entry) }
        }
    };
    *scales = [1.; 3];
    for e in Element(root, PhantomData).children() {
        match e.name() {
            b"appearance" => {
                for (kind, k) in [
                    (Model, c"obj_path"),
                    (Skeleton, c"skeleton"),
                    (Fur, c"fur"),
                    (Morph, c"morph"),
                ] {
                    put(Entry::new(kind, e.get(k)));
                }
                for (i, k) in [c"channel_0", c"channel_1", c"channel_2", c"channel_3"]
                    .iter()
                    .enumerate()
                {
                    put(Entry {
                        index: i as i32,
                        ..Entry::new(Channel, e.get(k))
                    });
                }
                scales[0] = e.float(c"model_scale", scales[0]);
                scales[1] = e.float(c"default_scale", scales[1]);
            }
            b"animations" | b"attacks" | b"tags" => {
                for (key, value) in e.attributes() {
                    let kind = match e.name() {
                        b"animations" => Animation,
                        b"attacks" => Attack,
                        _ => Tag,
                    };
                    put(Entry {
                        key,
                        ..Entry::new(kind, value)
                    });
                }
            }
            b"voice" => {
                put(Entry::new(Voice, e.get(c"path")));
                scales[2] = e.float(c"pitch", scales[2]);
            }
            b"team" => put(Entry::new(Team, e.text())),
            b"clothing" => put(Entry::new(Clothing, e.text())),
            b"soundmod" => put(Entry::new(Sound, e.text())),
            b"morphs" => {
                for shape in e.children() {
                    if !shape.flag(c"default") {
                        let mut steps = 1;
                        unsafe {
                            lich_xml_int(shape.0, c"num_steps".as_ptr(), &mut steps);
                        }
                        put(Entry {
                            index: steps,
                            ..Entry::new(Shape, shape.key())
                        });
                    }
                    let mut x = 0.;
                    if unsafe { lich_xml_float(shape.0, c"start_x".as_ptr(), &mut x) } != 0 {
                        put(Entry {
                            start: [x, shape.float(c"start_y", 0.), shape.float(c"start_z", 0.)],
                            end: shape.xyz([c"end_x", c"end_y", c"end_z"], [0.; 3]),
                            ..Entry::new(Anchor, shape.key())
                        });
                    }
                }
            }
            b"visemes" => {
                for v in e.children() {
                    put(Entry {
                        key: v.key(),
                        ..Entry::new(Viseme, v.text())
                    });
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    unsafe extern "C" {
        fn lich_xml_attack_test(text: Text, out: &mut Attack) -> bool;
    }
    #[test]
    fn damage_ranges_and_flags() {
        let xml=c"<attack><flags height='low' direction='right' swap_stance='true' mobile='true'/><damage min='1.25' max='2.5'/><force val='0.5' max='9'/><impact_dir x='1'/><stab_dir z='2'/></attack>";
        let mut a = Attack::default();
        assert!(unsafe { lich_xml_attack_test(xml.as_ptr(), &mut a) });
        assert_eq!((a.height, a.direction), (2, 0));
        assert_eq!(a.flags, [true, false, false, false, true, false]);
        assert_eq!(a.impact, [1., 0., 1.]);
        assert_eq!(a.ranges[2], [1.25, 2.5]);
        assert_eq!(a.ranges[3], [0.5, 0.5]);
        assert_eq!(a.stab, [0., 0., 1.]);
        assert!(!unsafe { lich_xml_attack_test(c"".as_ptr(), &mut a) });
    }
    #[test]
    fn reaction_choice_handles_endpoints() {
        assert_eq!(lich_reaction_choice(0., 5), 0);
        assert_eq!(lich_reaction_choice(1., 5), 4);
        assert_eq!(lich_reaction_choice(0.5, 5), 2);
    }
}
