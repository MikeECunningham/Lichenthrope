// SPDX-License-Identifier: Apache-2.0
//! Cosmetic catalog and the profile wallet. These are host-local actions:
//! only completed choices and unlocked items are sent into a running match.
use super::*;
use std::hash::{BuildHasher, RandomState};

// Same MT19937 stream as the native lobby. Keep this entropy outside the
// simulation RNG. A cosmetic roll must never alter a future gameplay roll.
pub(super) struct Draws {
    state: [u32; 624],
    cursor: usize,
}
impl Draws {
    pub(super) fn new() -> Self {
        Self::seeded(RandomState::new().hash_one(new_id()) as u32)
    }
    fn seeded(seed: u32) -> Self {
        let mut state = [0u32; 624];
        state[0] = seed;
        for i in 1..624 {
            let prev = state[i - 1];
            state[i] = (prev ^ (prev >> 30))
                .wrapping_mul(1812433253)
                .wrapping_add(i as u32);
        }
        Self { state, cursor: 624 }
    }
    pub(super) fn next(&mut self) -> u32 {
        if self.cursor == 624 {
            for i in 0..624 {
                let pair = (self.state[i] & 0x80000000) | (self.state[(i + 1) % 624] & 0x7fffffff);
                let twist = if pair & 1 == 0 { 0 } else { 0x9908b0df };
                self.state[i] = self.state[(i + 397) % 624] ^ (pair >> 1) ^ twist;
            }
            self.cursor = 0;
        }
        let mut y = self.state[self.cursor];
        self.cursor += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^ (y >> 18)
    }
    fn weighted(&mut self, weights: &[u32]) -> Option<usize> {
        let total = weights.iter().map(|&n| u64::from(n)).sum::<u64>();
        if total == 0 {
            return None;
        }
        if weights.len() == 1 {
            return Some(0);
        }
        // Two words in low/high order like generate_canonical<double>.
        // Compare the fraction by cross multiplication to avoid FP ties.
        let sample = u64::from(self.next()) | (u64::from(self.next()) << 32);
        let target = u128::from(sample) * u128::from(total);
        let mut sum = 0u128;
        weights.iter().position(|&weight| {
            sum += u128::from(weight);
            target < (sum << 64)
        })
    }
    fn uniform(&mut self, length: usize) -> Option<usize> {
        let n = u32::try_from(length).ok()?;
        if n == 0 {
            return None;
        }
        let threshold = n.wrapping_neg() % n;
        loop {
            let result = u64::from(self.next()) * u64::from(n);
            if result as u32 >= threshold {
                return Some((result >> 32) as usize);
            }
        }
    }
}
const OUTFITS: &[(&str, &str, &str, &str, i32)] = &[
    ("rabbit", "turner", "Turner", "turner", 0),
    ("rabbit", "civ", "Village clothes", "rabbitcivilian", 0),
    ("rabbit", "guard", "Guard", "rabbitguard", 1),
    ("rabbit", "guard2", "Veteran guard", "rabbitguard2", 2),
    (
        "rabbit",
        "pale_turner",
        "Pale Turner",
        "pale_turner_actor",
        3,
    ),
    (
        "rabbit",
        "raider_rabbit",
        "Raider",
        "raider_rabbit_actor",
        4,
    ),
    ("rat", "rat", "Field mouse", "rat_actor", 0),
    ("rat", "female_rat", "Scout", "female_rat_actor", 1),
    ("rat", "hooded_rat", "Hooded scout", "Hooded_rat_actor", 3),
    ("cat", "male_cat", "Traveler", "male_cat_actor", 0),
    ("cat", "female_cat", "Skirmisher", "female_cat_actor", 1),
    (
        "cat",
        "fancy_striped_cat",
        "Striped duelist",
        "fancy_striped_cat_actor",
        2,
    ),
    (
        "cat",
        "ouranian_hand",
        "Ouranian Hand",
        "ouranian_hand_actor",
        4,
    ),
    ("dog", "dog_soldier", "Soldier", "dog", 0),
    (
        "dog",
        "lt_dog_male_1",
        "Light infantry",
        "light_armored_dog_male_1_actor",
        1,
    ),
    (
        "dog",
        "lt_dog_female",
        "Light guard",
        "light_armored_dog_female_actor",
        2,
    ),
    (
        "dog",
        "lt_dog_male_2",
        "Veteran infantry",
        "light_armored_dog_male_2_actor",
        3,
    ),
    ("wolf", "male_wolf", "Timber wolf", "male_wolf_actor", 0),
    ("wolf", "wolf", "Lugaru wolf", "IGF_wolfActor", 4),
];
pub(super) fn outfit(race: &str, choice: &str) -> Option<String> {
    OUTFITS
        .iter()
        .find(|o| o.0 == race && (choice.is_empty() || o.1 == choice))
        .map(|o| format!("Data/Characters/{}.xml", o.1))
}
pub(super) fn catalog(a: &J) -> Vec<J> {
    let mut list = vec![];
    for (race, label) in [
        ("rabbit", "Rabbit"),
        ("rat", "Mouse"),
        ("cat", "Cat"),
        ("dog", "Dog"),
        ("wolf", "Wolf"),
    ] {
        let options=OUTFITS.iter().filter(|o|o.0==race).map(|o|
            json!({"id":o.1,"label":o.2,"image":format!("Data/UI/spawner/thumbs/Character/{}.png",o.3),"rarity":o.4})).collect::<Vec<_>>();
        list.push(
            json!({"id":format!("outfit.{race}"),"label":label,"kind":"outfit","options":options}),
        );
    }
    for weapon in rows(&a["weapons"]) {
        if rows(&weapon["options"]).len() < 2 {
            continue;
        }
        list.push(
            json!({"id":format!("weapon.{}",text(&weapon["id"])),"kind":"weapon",
            "label":weapon["label"],"options":weapon["options"]}),
        );
    }
    list
}

pub(super) fn allowed(cats: &[J], state: &J, key: &str, value: &str, meta: bool) -> bool {
    cats.iter().find(|cat| cat["id"] == key).is_some_and(|cat| {
        rows(&cat["options"]).iter().enumerate().any(|(i, o)| {
            o["id"] == value && (!meta || i == 0 || flag(&state["owned"][key][value]))
        })
    })
}
fn cosmetics<'a>(cats: &'a [J], wallet: &J) -> Vec<(&'a str, &'a J)> {
    let mut choices = vec![];
    for cat in cats {
        let key = text(&cat["id"]);
        for option in rows(&cat["options"]).iter().skip(1) {
            if !flag(&wallet["owned"][key][text(&option["id"])]) {
                choices.push((key, option));
            }
        }
    }
    choices
}
fn tiers<'a>(a: &'a J, record: &J) -> [Vec<&'a J>; 5] {
    let mut pool: [Vec<&J>; 5] = Default::default();
    let owned = &read(record, UPGRADES)["owned"];
    for item in rows(&a["upgrades"]) {
        let key = text(&item["id"]);
        let requires = text(&item["requires"]);
        if flag(&owned[key]) || (!requires.is_empty() && !flag(&owned[requires])) {
            continue;
        }
        if let Some(t) = pool.get_mut(num(&item["rarity"]) as usize) {
            t.push(item);
        }
    }
    pool
}
fn roll(a: &J, record: &mut J, rng: &mut Draws) -> Option<J> {
    let tokens = num(&read(record, WALLET)["tokens"]).checked_sub(1)?;
    let mut win;
    if a["action"] == "roll_upgrade" {
        // Choose the rarity before counting items so additional mod packs
        // cannot dilute the chance of an early common stat unlock.
        let pool = tiers(a, record);
        let mut weights = [65536, 512, 64, 8, 1];
        for (weight, tier) in weights.iter_mut().zip(&pool) {
            if tier.is_empty() {
                *weight = 0;
            }
        }
        let items = &pool[rng.weighted(&weights)?];
        win = items[rng.uniform(items.len())?].clone();
        win.as_object_mut()?.remove("requires");
        win["kind"] = json!("upgrade");
        *field(field(record, UPGRADES), &["owned", text(&win["id"])]) = json!(true);
    } else {
        let cats = catalog(a);
        let wallet = field(record, WALLET);
        let choices = cosmetics(&cats, wallet);
        let weights = choices
            .iter()
            .map(|(_, o)| [32, 16, 8, 3, 1][num(&o["rarity"]).min(4) as usize])
            .collect::<Vec<_>>();
        let (key, item) = choices[rng.weighted(&weights)?];
        win = item.clone();
        win["kind"] = json!("cosmetic");
        win["category"] = json!(key);
        win["option"] = item["id"].clone();
        *field(wallet, &["owned", key, text(&item["id"])]) = json!(true);
    }
    let wallet = field(record, WALLET);
    *field(wallet, &["tokens"]) = json!(tokens);
    *field(wallet, &["last_roll"]) = win.clone();
    Some(win)
}

fn clear(record: &mut J, counter: &str, run: &str, completion: u32) -> bool {
    let wallet = field(record, WALLET);
    if num(&wallet["clears"][run]) >= completion {
        return false;
    }
    *field(wallet, &["clears", run]) = json!(completion);
    let previous = wallet["clear_counts"][counter].as_u64().unwrap_or_default();
    if let Some(total) = previous.checked_add(1) {
        *field(wallet, &["clear_counts", counter]) = json!(total);
        if total % 10 == 0 {
            let tokens = num(&wallet["tokens"]).saturating_add(1);
            *field(wallet, &["tokens"]) = json!(tokens);
        }
    }
    true
}
// The rollback window owns each tick's receipts along with its command
// delta. Dropping a mispredicted row must drop the reward too. Retain the
// identity at completion, not the name occupying this slot at commit time.
struct Receipt {
    counter: &'static str,
    run: String,
    completion: u32,
    recipients: Vec<(u32, String)>,
}

#[derive(Default)]
pub struct PendingAwards(Vec<Receipt>);

thread_local! {
    static PENDING: std::cell::RefCell<Option<PendingAwards>> = const { std::cell::RefCell::new(None) };
}

impl PendingAwards {
    pub fn begin() {
        PENDING.set(Some(Self::default()));
    }

    pub fn take() -> Self {
        PENDING.take().unwrap_or_default()
    }

    pub fn commit(self) {
        if !self.0.is_empty() {
            let mut store = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
            self.apply(&mut store);
        }
    }

    pub(super) fn apply(self, store: &mut Store) {
        for receipt in self.0 {
            store.apply_receipt(receipt);
        }
    }
}

impl Store {
    pub(super) fn projection(&self, name: &str, record: &J, layer: &Layer) -> J {
        let state = layer.get(record);
        let mut unlocked = json!({});
        for (key, options) in entries(&state["owned"]) {
            let ids = entries(options)
                .filter(|(_, v)| flag(v))
                .map(|(k, _)| json!(k))
                .collect::<Vec<_>>();
            if !ids.is_empty() {
                unlocked[key] = J::Array(ids)
            }
        }
        let selected = state
            .get("selected")
            .filter(|s| s.is_object())
            .cloned()
            .unwrap_or_else(|| json!({}));
        json!({"name":name,"guest":name.is_empty(),"meta":layer.meta(),"tokens":num(&state["tokens"]),
            "selected":selected,"unlocked":unlocked})
    }
    pub(super) fn controls(&self, a: &J, view: &mut J, record: &J, cats: &[J]) {
        let wallet = read(record, WALLET);
        let tokens = num(&wallet["tokens"]);
        let upgrades = self.upgrades(a);
        view["tokens"] = json!(tokens);
        view["roll_cost"] = json!(1);
        view["upgrade_progression"] = json!(upgrades);
        view["can_roll"] =
            json!(tokens > 0 && flag(&view["meta"]) && !cosmetics(cats, wallet).is_empty());
        view["can_roll_upgrade"] =
            json!(tokens > 0 && upgrades && tiers(a, record).iter().any(|t| !t.is_empty()));
    }
    pub(super) fn view(&self, a: &J, name: &str) -> J {
        let record = &self.records()[name];
        let mut out = self.projection(name, record, &self.layer(a));
        out["upgrades"] = read(record, UPGRADES)["owned"].clone();
        out["win"] = read(record, WALLET)["last_roll"].clone();
        self.controls(a, &mut out, record, &catalog(a));
        out
    }
    pub(super) fn spend(&mut self, a: &J, name: &str, seat: Option<u32>) -> Option<String> {
        let enabled = if a["action"] == "roll_upgrade" {
            self.upgrades(a)
        } else {
            self.layer(a).meta()
        };
        if !enabled {
            return None;
        }
        let mut record = if name.is_empty() {
            self.seats.get(&seat?)?.temporary.clone()
        } else {
            self.records().get(name)?.clone()
        };
        let mut win = roll(a, &mut record, &mut self.draws)?;
        let profile = text(&record["id"]).to_string();
        if name.is_empty() {
            self.seats.get_mut(&seat?)?.temporary = record;
        } else {
            let mut next = self.archive.clone();
            next["profiles"][name] = record;
            if !self.commit(next) {
                return None;
            }
        }
        self.serial = self.serial.wrapping_add(1);
        win["serial"] = json!(self.serial);
        for (&id, row) in &mut self.seats {
            if seat.map_or(!profile.is_empty() && row.profile == profile, |x| x == id) {
                row.win = win.clone();
            }
        }
        self.bump();
        success()
    }
    pub(super) fn award(&mut self, a: &J, access: crate::timeline::Access) {
        use crate::timeline::Access;
        // Ordinary lobbies commit immediately. A command host may only stage
        // receipts for the current tick. Rollback discards that tick's batch.
        match access {
            Access::Live => {}
            Access::Host if PENDING.with_borrow(Option::is_some) => {}
            _ => return,
        }
        let run = text(&a["run"]);
        let completion = num(&a["completion"]);
        if completion == 0
            || run.is_empty()
            || (!self.upgrades(a) && self.value(a, PROGRESSION, "meta_progression") == 0)
        {
            return;
        }
        let counter = match num(&a["kind"]) {
            0 => "campaign_levels",
            1 => "arena_matches",
            2 => "survival_batteries",
            _ => return,
        };
        // A command match simulates public seats while receipts belong
        // to the host's real lobby profile for that seat.
        let seats = self
            .suspended
            .as_ref()
            .map_or(&self.seats, |live| &live.seats);
        let recipients = members(a)
            .filter(|p| !a["winners"].is_array() || rows(&a["winners"]).contains(&p["object"]))
            .filter_map(|p| {
                let id = num(&p["id"]);
                seats.get(&id).map(|row| (id, row.profile.clone()))
            })
            .collect::<Vec<_>>();
        if recipients.is_empty() {
            return;
        }
        let receipt = Receipt {
            counter,
            run: run.into(),
            completion,
            recipients,
        };
        PENDING.with_borrow_mut(|pending| {
            if let Some(pending) = pending {
                pending.0.push(receipt);
            } else {
                self.apply_receipt(receipt);
            }
        });
    }

    fn apply_receipt(&mut self, receipt: Receipt) {
        let Receipt {
            counter,
            run,
            completion,
            recipients,
        } = receipt;
        let mut next = self.archive.clone();
        let mut changed = false;
        for (id, profile) in recipients {
            if profile.is_empty() {
                let seats = self
                    .suspended
                    .as_mut()
                    .map_or(&mut self.seats, |live| &mut live.seats);
                if let Some(seat) = seats.get_mut(&id).filter(|row| row.profile.is_empty()) {
                    clear(&mut seat.temporary, counter, &run, completion);
                }
            } else {
                let name = self.name(&profile);
                if !name.is_empty() {
                    changed |= clear(&mut next["profiles"][name], counter, &run, completion);
                }
            }
        }
        if changed {
            self.commit(next);
        }
    }
    pub(super) fn pool(&self, a: &J) -> J {
        let enabled = self.upgrades(a);
        let mut pool = BTreeSet::new();
        if enabled {
            for p in members(a) {
                let Some(seat) = self.seats.get(&num(&p["id"])) else {
                    continue;
                };
                let record = self
                    .records()
                    .get(self.name(&seat.profile))
                    .unwrap_or(&seat.temporary);
                for (id, owned) in entries(&read(record, UPGRADES)["owned"]) {
                    if flag(owned) {
                        pool.insert(id);
                    }
                }
            }
        }
        json!({"enabled":enabled,"pool":pool})
    }
}
fn members(a: &J) -> impl Iterator<Item = &J> {
    rows(&a["players"])
        .iter()
        .filter(|p| flag(&p["connected"]) && !flag(&p["bot"]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seed_matches_the_native_mt19937_stream() {
        let mut rng = Draws::seeded(5489);
        assert_eq!(rng.next(), 3499211612);
        assert_eq!(rng.next(), 581869302);
        assert_eq!(rng.next(), 3890346734);
        let mut rng = Draws::seeded(5489);
        assert_eq!((0..10000).map(|_| rng.next()).last(), Some(4123659995));
    }
    #[test]
    fn upgrades_roll_once_each_and_require_the_previous_tier() {
        let a = json!({"action":"roll_upgrade","upgrades":[
            {"id":"armor2","requires":"armor1","rarity":0},
            {"id":"armor1","rarity":4}]});
        let mut rng = Draws::seeded(5);
        let mut record = J::Null;
        field(&mut record, WALLET)["tokens"] = json!(3);
        assert_eq!(roll(&a, &mut record, &mut rng).unwrap()["id"], "armor1");
        assert_eq!(roll(&a, &mut record, &mut rng).unwrap()["id"], "armor2");
        assert!(roll(&a, &mut record, &mut rng).is_none());
        assert_eq!(read(&record, WALLET)["tokens"], 1);
        assert_eq!(read(&record, WALLET)["last_roll"]["kind"], "upgrade");
    }
    #[test]
    fn all_outfits_except_defaults_can_be_rolled_exactly_once() {
        let a = json!({"action":"roll","weapons":[
            {"id":"single","options":[{"id":"only"}]},
            {"id":"pair","options":[{"id":"common"},{"id":"painted","rarity":2}]}]});
        let cats = catalog(&a);
        assert_eq!(cats.len(), 6);
        let mut rng = Draws::seeded(310);
        let mut record = J::Null;
        field(&mut record, WALLET)["tokens"] = json!(100);
        let mut unlocked = BTreeSet::new();
        while let Some(win) = roll(&a, &mut record, &mut rng) {
            let key = text(&win["category"]);
            let option = text(&win["option"]);
            assert!(allowed(&cats, read(&record, WALLET), key, option, true));
            assert!(unlocked.insert((key.to_owned(), option.to_owned())));
        }
        assert_eq!(unlocked.len(), OUTFITS.len() - 5 + 1);
        assert!(unlocked.contains(&("weapon.pair".to_owned(), "painted".to_owned())));
        assert!(!unlocked.contains(&("outfit.rabbit".to_owned(), "turner".to_owned())));
    }
}
