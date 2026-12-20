// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Preserve the gameplay tests in Overdone's WeaponCategories::ReadMechanics.
//! XML ordering matters for repeated overrides and appended weapon lines.
use super::catalog::{Attribute, Bytes, Element, Source};
use crate::discovery::asset;
use std::collections::BTreeMap;

pub(super) struct Mechanics {
    model: Bytes,
    sharpness: Bytes,
    tangent_model: bool,
    fields: Vec<Bytes>,
    // Derived from the fields, also used to configure the store.
    pub attack: bool,
    pub hands: i32,
    pub sheathe: bool,
}

impl PartialEq for Mechanics {
    fn eq(&self, rhs: &Self) -> bool {
        self.model == rhs.model
            && self.sharpness == rhs.sharpness
            && self.tangent_model == rhs.tangent_model
            && self.fields == rhs.fields
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Item,
    Points,
    Other,
}

fn append(out: &mut Bytes, part: &[u8]) {
    out.extend(part.len().to_string().as_bytes());
    out.push(b':');
    out.extend(part);
}

fn attribute(section: Section, tag: &[u8], key: &[u8], value: &Attribute) -> Bytes {
    let raw = &value.raw;
    let hands = section == Section::Item && tag == b"grip" && key == b"hands";
    let range =
        section == Section::Item && tag == b"range" && matches!(key, b"extend" | b"multiply");
    let point = section == Section::Points && matches!(key, b"x" | b"y" | b"z");
    let mass = section == Section::Item && tag == b"physics" && key == b"mass";
    if !hands && !range && !point && !mass {
        return raw.clone();
    }
    let invalid = || [b"raw:".as_slice(), raw].concat();
    // The loader splits at the first literal space, including unknown units.
    let unit = if mass {
        raw.iter().position(|&b| b == b' ').unwrap_or(raw.len())
    } else {
        raw.len()
    };
    let Some(parsed) = strict_number(&raw[..unit]) else {
        return invalid();
    };
    if hands {
        return match value.integer {
            Some(i) if f64::from(i) == parsed => i.to_string().into_bytes(),
            _ => invalid(),
        };
    }
    if parsed.abs() > f64::from(f32::MAX) {
        return invalid();
    }
    // Float attributes use the same double parse followed by a float
    // cast as TinyXML. The spelling has already passed the stricter test.
    let n = parsed as f32;
    if !n.is_finite() {
        return invalid();
    }
    let bits = if n == 0.0 { 0 } else { n.to_bits() };
    let mut out = bits.to_string().into_bytes();
    out.extend(&raw[unit..]);
    out
}

fn strict_number(input: &[u8]) -> Option<f64> {
    use std::ffi::CString;
    unsafe extern "C" {
        fn strtod(src: *mut u8, end: *mut u8) -> f64;
    }
    // Keep decimal, hex and exponent syntax consistent with the item loader.
    // strtod never retains its input and the end pointer stays in the buffer.
    if input.is_empty() {
        return None;
    }
    // Fast path for the decimal notation used in stock items. Hex floats,
    // leading whitespace and other C spellings still use the engine parser.
    if let Ok(number) = std::str::from_utf8(input).ok()?.parse::<f64>() {
        return number.is_finite().then_some(number);
    }
    let arg = CString::new(input).ok()?;
    let mut end = std::ptr::null_mut::<u8>();
    let n = unsafe { strtod(arg.as_ptr().cast_mut().cast(), (&raw mut end).cast()) };
    (n.is_finite() && std::ptr::eq(end, arg.as_ptr().cast::<u8>().wrapping_add(input.len())))
        .then_some(n)
}

fn element(node: &Element, section: Section) -> Bytes {
    let mut out = Vec::new();
    append(&mut out, &node.name);
    for (key, value) in &node.attributes {
        append(&mut out, key);
        append(&mut out, &attribute(section, &node.name, key, value));
    }
    if node.children.is_empty()
        && let Some(text) = &node.text
    {
        append(&mut out, text);
    }
    let child_section = if section == Section::Item && node.name == b"points" {
        Section::Points
    } else {
        Section::Other
    };
    for child in &node.children {
        append(&mut out, &element(child, child_section));
    }
    out
}

pub(super) struct Files<'a, S> {
    pub source: &'a S,
    found: BTreeMap<Bytes, bool>,
}
impl<'a, S: Source> Files<'a, S> {
    pub fn new(source: &'a S) -> Self {
        Self {
            source,
            found: BTreeMap::new(),
        }
    }
    fn has(&mut self, path: &[u8]) -> bool {
        if let Some(&present) = self.found.get(path) {
            return present;
        }
        let present = asset(path) && self.source.available(path);
        self.found.insert(path.into(), present);
        present
    }
    fn texture(&mut self, path: &[u8]) -> bool {
        self.has(path)
            || self.has(&[path, b"_converted.dds"].concat())
            || self.has(&[path, b"_converted.crn"].concat())
    }
    fn present(&mut self, part: &[u8]) -> bool {
        !part.starts_with(b"Data/") || self.has(part)
    }
    fn references(&mut self, node: &Element) -> bool {
        node.text.as_deref().is_none_or(|text| self.present(text))
            && node.attributes.values().all(|attr| self.present(&attr.raw))
            && node.children.iter().all(|child| self.references(child))
    }

    pub fn inspect(&mut self, path: &[u8]) -> Option<Mechanics> {
        if !asset(path) {
            return None;
        }
        let item = self.source.read(path, b"item")?;
        if item.value(b"type")? != b"weapon"
            || item.named(b"type").count() != 1
            || item.named(b"appearance").count() != 1
            || !self.references(&item)
        {
            return None;
        }
        let mut hands = 1;
        let mut sheathe = false;
        let mut attack = matches!(item.value(b"label"), Some(b"sword" | b"rapier"));
        let mut fields = Vec::new();
        for child in &item.children {
            match child.name.as_slice() {
                b"appearance" => continue,
                b"attack_override" => attack |= !child.attributes.is_empty(),
                b"grip" => hands = child.number(b"hands").unwrap_or(hands),
                b"sheathe" => sheathe = true,
                _ => {}
            }
            fields.push(element(child, Section::Item));
        }
        let appearance = item.first(b"appearance")?.get(b"obj_path");
        if !asset(appearance) {
            return None;
        }
        let obj = self.source.read(appearance, b"Object")?;
        let model = obj.value(b"Model")?;
        let shader = obj.value(b"ShaderName")?;
        let sharpness = obj.value(b"SharpnessMap").unwrap_or_default();
        for tag in [b"ColorMap".as_slice(), b"NormalMap", b"TranslucencyMap"] {
            if tag == b"TranslucencyMap" && obj.first(tag).is_none() {
                continue;
            }
            if !self.texture(obj.value(tag)?) {
                return None;
            }
        }
        // A CPU sharpness sample cannot be reconstructed from a GPU conversion.
        if !sharpness.is_empty()
            && !self.has(sharpness)
            && !self.has(&[sharpness, b"_image_sample_cache"].concat())
        {
            return None;
        }
        if !self.has(model) {
            return None;
        }
        Some(Mechanics {
            model: model.into(),
            sharpness: sharpness.into(),
            tangent_model: shader == b"cubemap",
            fields,
            attack,
            hands,
            sheathe,
        })
    }
}
