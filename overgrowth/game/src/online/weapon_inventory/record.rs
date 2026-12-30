//! The four inventory sockets and the floor share one set of map item IDs.
//! Preserve empty sockets, including gaps between weapons. The floor also
//! records the body's transform and in-flight motion.
#![forbid(unsafe_code)]

use crate::{
    inventory::lich_inventory_transform, json::jsoncpp::Value, online::online_utility::discovery,
};
use bevy_platform::collections::HashSet;

pub(super) const FIELDS: [(&[u8], &[u8]); 4] = [
    (b"Survival Weapon Team", b"loot_team"),
    (b"Survival Loose Since", b"loose_since"),
    (b"Survival Weapon", b"wave_weapon"),
    (b"Survival Ground Battery", b"ground_battery"),
];

pub(super) struct Tags {
    pub purchase: Option<u32>,
    pub party: bool,
    pub round: bool,
    pub fields: [Option<i32>; FIELDS.len()],
}

impl Tags {
    pub(super) fn read(row: &Value) -> Self {
        Self {
            purchase: row.field(b"purchase").uint(),
            party: row.lookup(b"recall").is_some() || row.field_bool(b"party_loot"),
            round: row.field_bool(b"round_item"),
            fields: FIELDS.map(|(_, field)| row.field(field).int()),
        }
    }
}

fn vector<const N: usize>(row: &Value, key: &[u8], optional: bool) -> Option<[f32; N]> {
    let Some(value) = row.lookup(key) else {
        return optional.then_some([0.; N]);
    };
    let items = value.elements()?;
    if items.len() != N || value.size() as usize != N {
        return None;
    }
    let mut numbers = [0.; 4];
    for (dst, part) in numbers.iter_mut().zip(items) {
        *dst = part.number()?;
    }
    (lich_inventory_transform(&numbers, N == 4) != 0)
        .then(|| std::array::from_fn(|i| numbers[i] as f32))
}

pub(super) struct Pose {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub velocity: [f32; 3],
    pub spin: [f32; 3],
}

impl Pose {
    fn read(row: &Value) -> Option<Self> {
        Some(Self {
            position: vector(row, b"position", false)?,
            rotation: vector(row, b"rotation", false)?,
            velocity: vector(row, b"velocity", true)?,
            spin: vector(row, b"spin", true)?,
        })
    }
}

/// No references to the pending save survive a call to the editor or scripts.
pub(super) struct Weapon {
    pub file: Box<[u8]>,
    pub original: Option<i32>,
    pub tags: Tags,
}

impl Weapon {
    pub(super) fn read(row: &Value) -> Option<Self> {
        Some(Self {
            file: row.field(b"path").bytes()?.into(),
            original: row.field(b"map_item").int(),
            tags: Tags::read(row),
        })
    }
}

pub(super) struct DropItem {
    pub weapon: Weapon,
    pub pose: Pose,
}

pub(super) fn drops(world: &Value) -> Vec<DropItem> {
    let Some(rows) = world.field(b"survival_floor").elements() else {
        return Vec::new();
    };
    rows.filter_map(|row| {
        Some(DropItem {
            weapon: Weapon::read(row)?,
            pose: Pose::read(row)?,
        })
    })
    .collect()
}

/// A path is checked against the mounted XML once per load, even when
/// the same kind of weapon belongs to many characters. Never cache across
/// mod changes. These sets are lookup-only and cannot affect restore order.
pub(super) fn valid(world: &Value, mut mounted: impl FnMut(&[u8]) -> bool) -> bool {
    let mut files = HashSet::new();
    let mut claimed = HashSet::new();
    fn check<'a>(
        item: &'a Value,
        files: &mut HashSet<&'a [u8]>,
        claimed: &mut HashSet<u32>,
        mounted: &mut impl FnMut(&[u8]) -> bool,
    ) -> bool {
        let Some(path) = item.field(b"path").bytes() else {
            return false;
        };
        if !discovery::asset(path) || !path.ends_with(b".xml") {
            return false;
        }
        for key in [b"map_item".as_slice(), b"purchase", b"recall"]
            .into_iter()
            .chain(FIELDS.map(|(_, key)| key))
        {
            if let Some(value) = item.lookup(key)
                && value.uint().is_none_or(|n| n > i32::MAX as u32)
            {
                return false;
            }
        }
        if let Some(id) = item.field(b"map_item").uint()
            && !claimed.insert(id)
        {
            return false;
        }
        for key in [b"party_loot".as_slice(), b"round_item"] {
            if item
                .lookup(key)
                .is_some_and(|v| v.boolean_value().is_none())
            {
                return false;
            }
        }
        !files.insert(path) || mounted(path)
    }
    for (_, actor) in world.field(b"actors").entries() {
        let Some(inventory) = actor.lookup(b"inventory") else {
            continue;
        };
        let Some(slots) = inventory.elements() else {
            return false;
        };
        if inventory.size() != 4 || slots.len() != 4 {
            return false;
        }
        for entry in slots {
            if !entry.null() && !check(entry, &mut files, &mut claimed, &mut mounted) {
                return false;
            }
        }
    }
    let floor = world.field(b"survival_floor");
    if floor.null() {
        return true;
    }
    let Some(mut items) = floor.elements() else {
        return false;
    };
    floor.size() <= 8192
        && items.all(|row| {
            Pose::read(row).is_some() && check(row, &mut files, &mut claimed, &mut mounted)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value as Json, json};

    fn world() -> Json {
        let weapon = "Data/Items/test.xml";
        json!({
            "actors":{"seat0":{"inventory":[null, {"path":weapon, "map_item":1}, null, null]}},
            "survival_floor":[{"path":weapon, "map_item":2, "position":[1,2,3],
                "rotation":[0,0,0,1], "spin":[5.5,8,-3], "loot_team":0, "recall":0,
                "wave_weapon":3, "purchase":0}]
        })
    }
    fn accepts(data: &Json) -> bool {
        valid(&Value::from_serde(data), |_| true)
    }

    #[test]
    fn shared_path_is_checked_once_and_floor_owns_the_tags_and_motion() {
        let mut visits = 0;
        let source = Value::from_serde(&world());
        assert!(valid(&source, |p| {
            visits += 1;
            p == b"Data/Items/test.xml"
        }));
        assert_eq!(visits, 1);
        assert!(!valid(&source, |_| false));
        let rows = drops(&source);
        drop(source);
        let [blade] = rows.as_slice() else {
            panic!("missing blade")
        };
        assert_eq!(blade.weapon.original, Some(2));
        assert_eq!(blade.pose.velocity, [0.; 3]);
        assert_eq!(blade.pose.spin, [5.5, 8., -3.]);
        assert_eq!(blade.weapon.tags.fields, [Some(0), None, Some(3), None]);
        assert_eq!(blade.weapon.tags.purchase, Some(0));
        assert!(blade.weapon.tags.party);
    }

    #[test]
    fn cannot_restore_one_map_item_to_a_hand_and_the_floor() {
        let mut input = world();
        input["survival_floor"][0]["map_item"] = json!(1);
        assert!(!accepts(&input));
        input["survival_floor"] = Json::Null;
        assert!(accepts(&input));
        input["actors"]["seat0"]["inventory"]
            .as_array_mut()
            .unwrap()
            .push(Json::Null);
        assert!(!accepts(&input));
    }

    #[test]
    fn rejects_bad_tags_unsafe_paths_and_incomplete_or_invalid_poses() {
        for (name, bad) in [
            ("path", json!("Data/../test.xml")),
            ("path", json!("Data/Items/test.obj")),
            ("purchase", json!(-1)),
            ("ground_battery", json!(1u64 << 31)),
            ("party_loot", json!(0)),
            ("position", json!([0, 1])),
            ("rotation", json!([0, 0, 0, 0])),
            ("velocity", json!([1e9, 1, 1])),
            ("spin", Json::Null),
        ] {
            let mut input = world();
            input["survival_floor"][0][name] = bad;
            assert!(!accepts(&input), "{name}");
        }
    }
}
