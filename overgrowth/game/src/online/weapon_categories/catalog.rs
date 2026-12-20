// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Owned weapon rules, ordered independently of the mod scan and asset cache.
//! A category's first valid item defines gameplay for every appearance.
use super::{
    mechanics::{self, Mechanics},
    price_family,
};
use crate::discovery::asset;
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Bytes = Vec<u8>;

#[derive(Default)]
pub(super) struct Attribute {
    pub raw: Bytes,
    // The original loader uses TinyXML's own queries, which can accept
    // a numeric prefix. Keep that result distinct from a strict parse.
    pub integer: Option<i32>,
}

#[derive(Default)]
pub(super) struct Element {
    pub name: Bytes,
    pub attributes: BTreeMap<Bytes, Attribute>,
    pub text: Option<Bytes>,
    pub children: Vec<Element>,
}
impl Element {
    pub fn get(&self, key: &[u8]) -> &[u8] {
        self.attributes.get(key).map_or(&[], |a| a.raw.as_slice())
    }
    pub fn number(&self, key: &[u8]) -> Option<i32> {
        self.attributes.get(key)?.integer
    }
    pub fn named<'a>(&'a self, name: &'a [u8]) -> impl Iterator<Item = &'a Self> {
        self.children.iter().filter(move |n| n.name == name)
    }
    pub fn first(&self, name: &[u8]) -> Option<&Self> {
        self.children.iter().find(|n| n.name == name)
    }
    pub fn value(&self, name: &[u8]) -> Option<&[u8]> {
        self.first(name)?.text.as_deref()
    }
}

pub(super) trait Source {
    fn available(&self, path: &[u8]) -> bool;
    fn read(&self, path: &[u8], tag: &[u8]) -> Option<Element>;
    fn warn(&self, path: &[u8], different_from: Option<&[u8]>);
}

#[derive(Default)]
pub(super) struct Catalog {
    pub rows: Vec<Category>,
    pub index: Index,
}
#[derive(Default)]
pub(super) struct Index {
    pub category: BTreeMap<Bytes, usize>,
    pub paths: BTreeMap<Bytes, (usize, usize)>,
    pub legacy: BTreeMap<i32, Bytes>,
    pub selection: BTreeMap<Bytes, i32>,
    pub old_items: BTreeMap<Bytes, (Bytes, Bytes)>,
}
pub(super) struct Category {
    pub id: Bytes,
    pub label: Bytes,
    pub price: Bytes,
    pub rarity: i32,
    pub shop: bool,
    pub offhand: bool,
    pub hands: i32,
    pub sheathe: bool,
    pub skins: Vec<Skin>,
}
pub(super) struct Skin {
    pub id: Bytes,
    pub label: Bytes,
    pub artwork: Bytes,
    pub path: Bytes,
    pub rarity: i32,
}
fn id(v: &[u8]) -> bool {
    (1..=80).contains(&v.len())
        && v.iter()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(b))
}
impl Category {
    fn new(node: &Element) -> Option<Self> {
        let label = node.get(b"label");
        let price = node.get(b"price");
        let hand = node.get(b"hand");
        let rarity = node.number(b"rarity").unwrap_or_default();
        if label.is_empty()
            || !price_family(price)
            || !matches!(hand, b"main" | b"off")
            || !(0..=4).contains(&rarity)
        {
            return None;
        }
        Some(Self {
            id: node.get(b"id").into(),
            label: label.into(),
            price: price.into(),
            rarity,
            shop: node.get(b"shop") != b"false",
            offhand: hand == b"off",
            hands: 1,
            sheathe: false,
            skins: Vec::new(),
        })
    }
}
impl Skin {
    fn new(node: &Element) -> Option<Self> {
        let key = node.get(b"id");
        let label = node.get(b"label");
        let path = node.get(b"path");
        let art = node.get(b"artwork");
        let rarity = node.number(b"rarity").unwrap_or_default();
        if !id(key)
            || label.is_empty()
            || !asset(path)
            || (!art.is_empty() && !asset(art))
            || !(0..=4).contains(&rarity)
        {
            return None;
        }
        Some(Self {
            id: key.into(),
            label: label.into(),
            artwork: art.into(),
            path: path.into(),
            rarity,
        })
    }
}

pub(super) struct Builder<'a, S> {
    data: Catalog,
    reference: BTreeMap<Bytes, Mechanics>,
    used: BTreeSet<Bytes>,
    assets: mechanics::Files<'a, S>,
}
impl<'a, S: Source> Builder<'a, S> {
    pub fn new(source: &'a S) -> Self {
        Self {
            data: Catalog::default(),
            reference: BTreeMap::new(),
            used: BTreeSet::new(),
            assets: mechanics::Files::new(source),
        }
    }

    pub fn build(mut self, stock: Option<Element>, mods: BTreeMap<Bytes, Element>) -> Catalog {
        if let Some(stock) = stock {
            self.load(&stock, b"", false);
        }
        // Register every mod's categories before processing extensions.
        // Mod ID order breaks ties, even when two mods extend one another.
        for extend in [false, true] {
            for (owner, xml) in &mods {
                self.load(xml, owner, extend);
            }
        }
        for (index, cat) in self.data.rows.iter_mut().enumerate() {
            // Leave the mundane item in front, then preserve XML order
            // for skins within a rarity, including extensions.
            cat.skins[1..].sort_by_key(|s| s.rarity);
            for (slot, skin) in cat.skins.iter().enumerate() {
                self.data
                    .index
                    .paths
                    .insert(skin.path.clone(), (index, slot));
            }
        }
        self.data
    }

    fn load(&mut self, xml: &Element, owner: &[u8], extend: bool) {
        let stock = owner.is_empty();
        for node in &xml.children {
            let tag = if extend {
                b"Extend".as_slice()
            } else {
                b"Category"
            };
            if node.name != tag {
                continue;
            }
            let key = node.get(b"id");
            if !id(key) {
                continue;
            }
            let mut fresh = None;
            let cat = if extend {
                let Some(&index) = self.data.index.category.get(key) else {
                    continue;
                };
                &mut self.data.rows[index]
            } else {
                if !stock && (!key.starts_with(owner) || key.get(owner.len()) != Some(&b'.')) {
                    continue;
                }
                if self.data.index.category.contains_key(key) {
                    continue;
                }
                let Some(value) = Category::new(node) else {
                    continue;
                };
                fresh = Some(value);
                fresh.as_mut().unwrap()
            };
            for entry in node.named(b"Skin") {
                let Some(mut skin) = Skin::new(entry) else {
                    continue;
                };
                // Old saves can refer to missing stock files. Reserve the
                // alias before the duplicate and availability checks.
                if stock && let Some(old @ 0..=35) = entry.number(b"legacy") {
                    self.data.index.legacy.insert(old, key.into());
                    self.data.index.selection.entry(key.into()).or_insert(old);
                    self.data
                        .index
                        .old_items
                        .insert(skin.id.clone(), (key.into(), skin.path.clone()));
                }
                if self.used.contains(&skin.path) || cat.skins.iter().any(|s| s.id == skin.id) {
                    continue;
                }
                let Some(info) = self.assets.inspect(&skin.path) else {
                    self.assets.source.warn(&skin.path, None);
                    if cat.skins.is_empty() {
                        break;
                    }
                    continue;
                };
                if let Some(base) = cat.skins.first() {
                    if info != self.reference[key] {
                        self.assets.source.warn(&skin.path, Some(&base.path));
                        continue;
                    }
                } else {
                    skin.rarity = 0;
                    cat.shop &= info.attack;
                    cat.hands = info.hands;
                    cat.sheathe = info.sheathe;
                    self.reference.insert(key.into(), info);
                }
                self.used.insert(skin.path.clone());
                cat.skins.push(skin);
            }
            if let Some(fresh) = fresh
                && !fresh.skins.is_empty()
            {
                self.data
                    .index
                    .category
                    .insert(key.into(), self.data.rows.len());
                self.data.rows.push(fresh);
            }
        }
    }
}
