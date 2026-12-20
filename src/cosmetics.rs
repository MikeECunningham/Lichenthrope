//! Stable presentation IDs. A recording contains choices for every race, so
//! a role change or an upgrade can use the right outfit after seeking. Only
//! this local catalogue may resolve a choice to art. File paths never travel.
use crate::model::{Gear, Race};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Wardrobe(BTreeMap<String, String>);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Category {
    Outfit(Race),
    Finish(Gear),
}
#[derive(Clone, Copy)]
pub struct Look {
    pub id: &'static str,
    pub name: &'static str,
    pub thumb: &'static str,
    pub rarity: u8,
}
const fn look(id: &'static str, name: &'static str, thumb: &'static str, rarity: u8) -> Look {
    Look {
        id,
        name,
        thumb,
        rarity,
    }
}

pub struct Collection {
    pub category: Category,
    pub key: &'static str,
    pub name: &'static str,
    /// First entry is always available.
    pub looks: &'static [Look],
}

use Category::*;
pub const COLLECTIONS: &[Collection] = &[
    Collection {
        category: Outfit(Race::Rabbit),
        key: "rabbit",
        name: "Rabbit",
        looks: &[
            look("turner", "Turner", "Character/turner", 0),
            look("civ", "Village clothes", "Character/rabbitcivilian", 0),
            look("guard", "Guard", "Character/rabbitguard", 1),
            look("guard2", "Veteran guard", "Character/rabbitguard2", 2),
            look(
                "pale_turner",
                "Pale Turner",
                "Character/pale_turner_actor",
                3,
            ),
            look(
                "raider_rabbit",
                "Raider",
                "Character/raider_rabbit_actor",
                4,
            ),
        ],
    },
    Collection {
        category: Outfit(Race::Mouse),
        key: "mouse",
        name: "Mouse",
        looks: &[
            look("rat", "Field mouse", "Character/rat_actor", 0),
            look("female_rat", "Scout", "Character/female_rat_actor", 1),
            look(
                "hooded_rat",
                "Hooded scout",
                "Character/Hooded_rat_actor",
                3,
            ),
        ],
    },
    Collection {
        category: Outfit(Race::Cat),
        key: "cat",
        name: "Cat",
        looks: &[
            look("male_cat", "Traveler", "Character/male_cat_actor", 0),
            look("female_cat", "Skirmisher", "Character/female_cat_actor", 1),
            look(
                "fancy_striped_cat",
                "Striped duelist",
                "Character/fancy_striped_cat_actor",
                2,
            ),
            look(
                "ouranian_hand",
                "Ouranian Hand",
                "Character/ouranian_hand_actor",
                4,
            ),
        ],
    },
    Collection {
        category: Outfit(Race::Dog),
        key: "dog",
        name: "Dog",
        looks: &[
            look("dog_soldier", "Soldier", "Character/dog", 0),
            look(
                "lt_dog_male_1",
                "Light infantry",
                "Character/light_armored_dog_male_1_actor",
                1,
            ),
            look(
                "lt_dog_female",
                "Light guard",
                "Character/light_armored_dog_female_actor",
                2,
            ),
            look(
                "lt_dog_male_2",
                "Veteran infantry",
                "Character/light_armored_dog_male_2_actor",
                3,
            ),
        ],
    },
    Collection {
        category: Outfit(Race::Wolf),
        key: "wolf",
        name: "Wolf",
        looks: &[
            look("male_wolf", "Timber wolf", "Character/male_wolf_actor", 0),
            look("wolf", "Lugaru wolf", "Character/IGF_wolfActor", 4),
        ],
    },
    Collection {
        category: Finish(Gear::Dagger),
        key: "dagger",
        name: "Dagger",
        looks: &[
            look("flint_knife", "Flint", "Object/flint_knife", 0),
            look(
                "flint_knife_c2",
                "Painted flint",
                "Object/flint_knife_c2",
                2,
            ),
            look("flint_hand", "Handprint", "Object/flint_knife_c2", 3),
        ],
    },
    Collection {
        category: Finish(Gear::Staff),
        key: "staff",
        name: "Staff",
        looks: &[
            look("staff", "Natural", "Old & Nonworking/staffbasic", 0),
            look("redwood", "Redwood", "Old & Nonworking/staffbasic", 1),
            look("ebony", "Ebony", "Old & Nonworking/staffbasic", 2),
        ],
    },
    Collection {
        category: Finish(Gear::Sword),
        key: "sword",
        name: "Sword",
        looks: &[
            look("bastard_sword", "Bastard", "O2/Bastard", 0),
            look("blue_steel", "Blued steel", "O2/Bastard", 1),
            look("bronze", "Bronze", "O2/Bastard", 3),
        ],
    },
    Collection {
        category: Finish(Gear::Spear),
        key: "spear",
        name: "Spear",
        looks: &[
            look("spear", "Soldier", "Object/DogSpear", 0),
            look("cinder_spear", "Cinderbreathe", "Object/DogSpear", 3),
        ],
    },
];

impl Wardrobe {
    pub fn valid(&self) -> bool {
        self.0.len() <= COLLECTIONS.len()
            && self.0.iter().all(|(key, value)| {
                COLLECTIONS
                    .iter()
                    .any(|c| c.key == key && c.looks.iter().any(|l| l.id == value))
            })
    }
    pub fn selected(&self, c: &Collection) -> &'static Look {
        self.0
            .get(c.key)
            .and_then(|key| c.looks.iter().find(|l| l.id == key))
            .unwrap_or(&c.looks[0])
    }
    pub fn set(&mut self, c: &Collection, look: &Look) {
        if c.looks.iter().any(|l| l.id == look.id) {
            self.0.insert(c.key.to_owned(), look.id.to_owned());
        }
    }
    pub fn costume(&self, race: Race) -> Option<&'static str> {
        let c = COLLECTIONS.iter().find(|c| c.category == Outfit(race))?;
        Some(self.selected(c).id)
    }
    pub fn finish(&self, gear: Gear) -> Option<&'static str> {
        let c = COLLECTIONS.iter().find(|c| c.category == Finish(gear))?;
        let selected = self.selected(c).id;
        (selected != c.looks[0].id).then_some(selected)
    }
}
