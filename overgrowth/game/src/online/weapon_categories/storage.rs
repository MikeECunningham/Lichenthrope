// SPDX-License-Identifier: Apache-2.0
//! Construct the SDK's read-only category and skin ranges from an owned
//! catalog. No bytewise moves of inline strings or pointers into XML nodes.
use super::catalog::{Catalog, Category, Index, Skin};
use crate::{Ptr, text, view};

pub(super) const SKINS: usize = 112;
pub(super) const WIDTH: usize = 136;

pub(super) struct Published {
    rows: [std::mem::MaybeUninit<usize>; 3],
    pub(super) index: Index,
    pub(super) choices: Option<serde_json::Value>,
}

pub(super) unsafe fn string(dst: Ptr, bytes: &[u8]) -> Ptr {
    unsafe {
        text::from_bytes(dst, bytes.as_ptr().cast_mut(), bytes.len() as u64);
    }
    dst
}
unsafe fn skin(dst: Ptr, value: &Skin) {
    unsafe {
        string(dst, &value.id);
        string(dst.add(32), &value.label);
        string(dst.add(64), &value.artwork);
        string(dst.add(96), &value.path);
        dst.add(128).cast::<i32>().write(value.rarity);
    }
}
unsafe fn category(dst: Ptr, value: &Category) {
    unsafe {
        string(dst, &value.id);
        string(dst.add(32), &value.label);
        string(dst.add(64), &value.price);
        dst.add(96).cast::<i32>().write(value.rarity);
        dst.add(100).cast::<bool>().write(value.shop);
        dst.add(101).cast::<bool>().write(value.offhand);
        dst.add(104).cast::<i32>().write(value.hands);
        dst.add(108).cast::<bool>().write(value.sheathe);
        view::vector::collect::<WIDTH, _>(dst.add(SKINS), &value.skins, |place, v| skin(place, v));
    }
}

// Project both readers from the same immutable generation before the
// loader releases the source rows. Profiles never read placed records.
fn profile_choices(categories: &[Category]) -> Option<serde_json::Value> {
    use serde_json::{Value, json};
    use std::str::from_utf8;
    let mut rows = Vec::with_capacity(categories.len());
    for category in categories {
        let mut skins = Vec::with_capacity(category.skins.len());
        for skin in &category.skins {
            skins.push(json!({
                "id":from_utf8(&skin.id).ok()?, "label":from_utf8(&skin.label).ok()?,
                "image":from_utf8(&skin.artwork).ok()?, "rarity":skin.rarity
            }));
        }
        rows.push(json!({
            "id":from_utf8(&category.id).ok()?, "label":from_utf8(&category.label).ok()?,
            "options": skins
        }));
    }
    Some(Value::Array(rows))
}

impl Published {
    pub fn new(data: Catalog) -> Self {
        let choices = profile_choices(&data.rows);
        let mut rows = [std::mem::MaybeUninit::uninit(); 3];
        // SAFETY: each record is constructed once, at its final address.
        // The outer vector header is movable and retains no self references.
        unsafe {
            view::vector::collect::<WIDTH, _>(rows.as_mut_ptr().cast(), &data.rows, |dst, v| {
                category(dst, v)
            });
        }
        Self {
            index: data.index,
            rows,
            choices,
        }
    }
    pub fn rows(&self) -> Ptr {
        self.rows.as_ptr().cast_mut().cast()
    }
    pub fn category(&self, index: usize) -> Ptr {
        unsafe { view::elements::<WIDTH>(self.rows()).get(index as u64) }
    }
}
impl Drop for Published {
    fn drop(&mut self) {
        // The catalog and reader pins released the last reference.
        unsafe {
            let rows = self.rows.as_mut_ptr().cast();
            for category in view::elements::<WIDTH>(rows).iter() {
                let skins = category.add(SKINS);
                for item in view::elements::<WIDTH>(skins).iter() {
                    for off in [96, 64, 32, 0] {
                        text::destroy(item.add(off));
                    }
                }
                view::owners::free(skins);
                for off in [64, 32, 0] {
                    text::destroy(category.add(off));
                }
            }
            view::owners::free(rows);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_keep_all_skins_when_catalog_is_published() {
        let mut data = Catalog::default();
        let skins = ["plain", "painted"]
            .into_iter()
            .enumerate()
            .map(|(i, id)| Skin {
                id: id.into(),
                label: id.into(),
                artwork: format!("{id}.png").into(),
                path: format!("{id}.xml").into(),
                rarity: i as i32,
            })
            .collect();
        data.index.category.insert(b"weapon_test".to_vec(), 0);
        data.rows.push(Category {
            id: b"weapon_test".to_vec(),
            label: b"Test weapon".to_vec(),
            price: b"sword".to_vec(),
            rarity: 0,
            shop: true,
            offhand: false,
            hands: 1,
            sheathe: true,
            skins,
        });
        let published = Published::new(data);
        let category = &published.choices.as_ref().unwrap()
            [published.index.category[b"weapon_test".as_slice()]];
        assert_eq!(category["id"], "weapon_test");
        assert_eq!(category["options"][0]["id"], "plain");
        assert_eq!(
            category["options"][1],
            serde_json::json!({
                "id":"painted","label":"painted","image":"painted.png","rarity":1,
            })
        );
    }
}
