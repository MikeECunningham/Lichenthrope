//! Session economy. Quotes, wallets, leases, rolls and decisions live on the
//! simulation timeline. No profile, device, wall clock or disk access here.
use crate::{model::*, modes::Mode, mods};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
mod equipment;
mod rewards;
use Action::*;
use Order::*;
pub use equipment::{floor_value, price, serial};
pub(crate) use rewards::{Milestone, after, begin, damage, intermission, register_wave};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub shared: bool,
    pub shop: bool,
    pub healing: bool,
    pub free_choices: bool,
    pub gain_damage: bool,
    pub gain_kill: bool,
    pub gain_checkpoint: bool,
    pub gain_round: bool,
    pub gain_match: bool,
    pub lose_damage: bool,
    pub lose_death: bool,
    pub handicaps: BTreeSet<Id>,
    pub timer_seconds: Option<u16>,
    /// None means unrestricted. An empty set means no profile has unlocked an upgrade.
    pub unlocked: Option<BTreeSet<String>>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            shared: true,
            shop: true,
            healing: false,
            free_choices: false,
            gain_damage: true,
            gain_kill: false,
            gain_checkpoint: false,
            gain_round: true,
            gain_match: true,
            lose_damage: false,
            lose_death: false,
            handicaps: Default::default(),
            timer_seconds: Some(20),
            unlocked: None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Order {
    Stat(u8),
    Armor(u8),
    Weapon(Gear),
    RaceUp,
    Train,
    HealAll,
    Heal(Id),
    Sell(Id, u8),
    SellFloor,
    Assign(u32, Id, u8),
    Clear(Id, u8),
    Choose(u8),
    Ready,
    Force,
    Companion(Id, Upgrade),
}
/// Only these purchases can be directed to a companion. The payer and
/// recipient must be rechecked when the order commits, including on rollback.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Upgrade {
    Stat(u8),
    Armor(u8),
    Weapon(Gear),
    Race,
    Training,
}
impl Upgrade {
    fn order(self) -> Order {
        match self {
            Self::Stat(i) => Stat(i),
            Self::Armor(i) => Armor(i),
            Self::Weapon(g) => Weapon(g),
            Self::Race => RaceUp,
            Self::Training => Train,
        }
    }
    fn from_action(a: Action) -> Option<Self> {
        Some(match a {
            Shop(Stat(i)) => Self::Stat(i),
            Shop(Armor(i)) => Self::Armor(i),
            Shop(Weapon(g)) => Self::Weapon(g),
            Shop(RaceUp) => Self::Race,
            Shop(Train) => Self::Training,
            _ => return None,
        })
    }
}
fn target(buyer: Id, a: Action) -> Id {
    if let Shop(Companion(id, _)) = a {
        id
    } else {
        buyer
    }
}
pub fn recipients(s: &State, id: Id) -> Vec<Id> {
    if !permission(s, id) {
        return vec![];
    }
    let mut list = vec![id];
    if !s.rules.economy.shared && s.rules.economy.shop {
        list.extend(
            group(s, id)
                .into_iter()
                .filter(|&i| i != id && s.actors[&i].bot),
        );
    }
    list
}
fn upgrading(s: &State, id: Id) -> Vec<Id> {
    if s.rules.economy.shared {
        group(s, id)
    } else {
        vec![id]
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Build {
    pub rank: [u8; 10],
    pub armor: [u8; 9],
    pub ai: u8,
    pub race: Option<Race>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runtime {
    pub builds: BTreeMap<Id, Build>,
    pub pooled: BTreeMap<Id, u32>,
    pub fractions: BTreeMap<Id, i64>,
    pub rounds: u32,
    pub stages: BTreeMap<Id, u32>,
    pub recruits: BTreeMap<Team, u8>,
    pub free: BTreeMap<Id, Vec<Action>>,
    pub ready: BTreeSet<Id>,
    pub until: Option<Tick>,
    pub wave_members: BTreeMap<(Team, u32), Vec<Id>>,
    pub weapons: Vec<equipment::Weapon>,
    pub floor: BTreeMap<usize, u32>,
    /// Surviving prefix of the ground items present at the previous clear.
    pub abandoned: usize,
    pub last: Option<(Tick, Id, String)>,
}
pub fn enabled(s: &State) -> bool {
    s.rules.progression && mods::pve(s)
}
fn eligible(s: &State, id: Id) -> bool {
    s.actors.get(&id).is_some_and(|a| match s.mode {
        Mode::Survival => s.game.fronts.get(&a.team).is_some_and(|f| !f.out),
        Mode::Campaign => a.team == 1 && (!a.bot || id <= 32 || (id >> 24) == 0x60),
        Mode::Arena => s.actors.values().any(|b| !b.bot && b.team == a.team),
        _ => false,
    })
}
fn party(s: &State, id: Id) -> Vec<Id> {
    let Some(a) = s.actors.get(&id) else {
        return vec![];
    };
    s.actors
        .iter()
        .filter_map(|(&i, b)| (a.team == b.team && eligible(s, i)).then_some(i))
        .collect()
}
pub fn leader(s: &State, id: Id) -> Id {
    if let Some(owner) = s.rules.host
        && let Some(host) = s.actors.get(&owner)
        && !host.bot
        && s.actors.get(&id).is_some_and(|a| a.team == host.team)
    {
        return owner;
    }
    s.actors
        .get(&id)
        .and_then(|a| s.actors.iter().find(|(_, b)| !b.bot && b.team == a.team))
        .map_or(id, |(&i, _)| i)
}
pub fn wallet(s: &State, id: Id) -> Id {
    if s.rules.economy.shared || s.actors.get(&id).is_some_and(|a| a.bot) {
        leader(s, id)
    } else {
        id
    }
}
pub fn balance(s: &State, id: Id) -> (u32, u32) {
    let w = wallet(s, id);
    (
        s.actors.get(&w).map_or(0, |a| a.xp),
        s.progression.pooled.get(&w).copied().unwrap_or_default(),
    )
}
fn group(s: &State, id: Id) -> Vec<Id> {
    party(s, id)
        .into_iter()
        .filter(|&j| wallet(s, j) == id)
        .collect()
}
pub fn permission(s: &State, id: Id) -> bool {
    enabled(s) && eligible(s, id) && !s.actors[&id].bot && wallet(s, id) == id
}
fn build(s: &State, id: Id) -> Build {
    s.progression.builds.get(&id).cloned().unwrap_or_default()
}
pub const STATS: [&str; 10] = [
    "Bone health",
    "Bleed health",
    "Damage",
    "Speed",
    "Fall resistance",
    "Throw range",
    "Throw speed",
    "Stealth",
    "Crouched stealth",
    "Luck",
];
const GAINS: [(i32, i32); 10] = [
    (1600, 400),
    (1600, 400),
    (1200, 300),
    (600, 150),
    (1200, 300),
    (350, 100),
    (250, 75),
    (700, 25),
    (700, 25),
    (400, 100),
];
/// Cumulative upgrade in basis points, exactly linear taper over the first 20 ranks.
pub fn gain(stat: usize, rank: u8) -> i32 {
    let (high, low) = GAINS[stat];
    let n = i32::from(rank.min(50));
    let k = n.min(20);
    n * low + (high - low) * k * (39 - k) / 38
}
pub(crate) fn scale(s: &State, id: Id, stat: usize, v: i32) -> i32 {
    let Some(b) = s.progression.builds.get(&id) else {
        return v;
    };
    let n = gain(stat, b.rank[stat]);
    let (mul, div) = match stat {
        4 => (10000, 10000 + n),
        7 | 8 => ((10000 - n).max(0), 10000),
        _ => (10000 + n, 10000),
    };
    (i64::from(v) * i64::from(mul) / i64::from(div)).min(i64::from(i32::MAX)) as i32
}
pub(crate) fn stealth(s: &State, id: Id, v: i32) -> i32 {
    scale(s, id, if s.actors[&id].action == Crouch { 8 } else { 7 }, v)
}
pub(crate) fn training(s: &State, id: Id) -> u8 {
    s.actors[&id]
        .training
        .max(s.progression.builds.get(&id).map_or(0, |b| b.ai))
        .min(3)
}
pub(crate) fn modify(s: &State, id: Id, r: &mut crate::traits::Resolved) {
    let level = training(s, id);
    r.sight += i32::from(level) * 10;
    r.hearing += i32::from(level) * 10;
    r.recognition = r.recognition.saturating_sub(u16::from(level) * 20);
    if !enabled(s) {
        return;
    }
    for (idx, val) in [
        (0, &mut r.bone),
        (1, &mut r.bleed),
        (2, &mut r.damage),
        (3, &mut r.speed),
        (5, &mut r.throw_distance),
        (6, &mut r.throw_speed),
    ] {
        *val = scale(s, id, idx, *val).min(600)
    }
}
fn milli(s: &State, key: &str, fallback: u32) -> u32 {
    mods::manifest::milli(&s.rules, "og-online-progression", key, fallback)
}
fn amount(s: &State, key: &str, fallback: u32) -> u32 {
    milli(s, key, fallback * 1000).div_ceil(1000)
}
fn stat_price(s: &State, id: Id, k: usize) -> u32 {
    let n = u32::from(build(s, id).rank[k]);
    if n >= 50 {
        return 0;
    }
    amount(s, "stat_base", 16)
        + amount(s, "stat_linear", 5) * n
        + amount(s, "stat_quadratic", 2) * n * n
}
const ARMOR: [&str; 9] = [
    "chest",
    "back",
    "helmet",
    "left forearm",
    "right forearm",
    "left shoulder",
    "right shoulder",
    "left thigh",
    "right thigh",
];
const MATERIAL: [&str; 5] = ["", "Wood", "Chitin", "Dog", "Therium grey"];
const RACES: [Race; 5] = [Race::Mouse, Race::Rabbit, Race::Cat, Race::Dog, Race::Wolf];
fn next_armor(s: &State, id: Id, k: usize) -> u8 {
    (build(s, id).armor[k].saturating_add(1)).max(if k < 3 { 2 } else { 1 })
}
fn recipient(s: &State, ids: &[Id], op: Order) -> Option<(Id, u8)> {
    ids.iter()
        .filter_map(|&j| {
            let a = &s.actors[&j];
            let level = match op {
                Armor(k) => next_armor(s, j, k.into()),
                RaceUp => a.race as u8 + 1,
                Train if a.bot => training(s, j) + 1,
                _ => return None,
            };
            (level <= if op == Train { 3 } else { 4 }).then_some((level, a.bot, j))
        })
        .min()
        .map(|(level, _, j)| (j, level))
}
pub fn health(a: &Actor) -> u32 {
    (a.hp * 1000 / a.max_hp.max(1)).min(a.bleed).clamp(0, 1000) as u32
}
pub fn heal_max(s: &State) -> u32 {
    amount(s, "restore_base", 10)
        + (s.progression.rounds.min(10000) * milli(s, "restore_per_round", 2500)).div_ceil(1000)
}
fn heal_cost(s: &State, id: Id) -> u32 {
    ((1000 - health(&s.actors[&id])) * heal_max(s)).div_ceil(1000)
}
fn recruit_price(s: &State, id: Id) -> u32 {
    let n = *s
        .progression
        .recruits
        .get(&s.actors[&id].team)
        .unwrap_or(&0);
    let mut price = u64::from(amount(s, "recruit_base", 2400));
    let factor = u64::from(milli(s, "recruit_growth", 2250));
    for _ in 0..n.min(15) {
        price = ((price * factor + 500) / 1000).min(50_000_000)
    }
    price.min(50_000_000) as u32
}
fn unlock(a: Action) -> String {
    match a {
        Shop(Stat(i)) => STATS[i as usize].to_owned(),
        Shop(Armor(k)) => ARMOR[k as usize].to_owned(),
        Shop(Weapon(g)) => format!("{g:?}"),
        Shop(RaceUp) => "Race".into(),
        Shop(Train) => "Training".into(),
        BuyAlly => "Companion".into(),
        _ => String::new(),
    }
}
pub fn unlocks() -> Vec<(&'static str, u8)> {
    let mut v: Vec<_> = STATS
        .iter()
        .map(|&n| (n, 0))
        .chain(ARMOR.iter().map(|&n| (n, 1)))
        .collect();
    v.extend([
        ("Dagger", 1),
        ("Staff", 2),
        ("Sword", 3),
        ("Spear", 3),
        ("Race", 3),
        ("Training", 2),
        ("Companion", 4),
    ]);
    v
}
pub type Offer = (Action, String, u32);
fn catalog(s: &State, id: Id) -> Vec<Offer> {
    let mut v = vec![];
    let ids = upgrading(s, id);
    for (k, name) in STATS.into_iter().enumerate() {
        if k == 9 && !s.rules.economy.free_choices {
            continue;
        }
        let cost = ids.iter().map(|&i| stat_price(s, i, k)).sum();
        if cost > 0 {
            v.push((
                Shop(Stat(k as u8)),
                format!("{name}  +{}", build(s, id).rank[k] + 1),
                cost,
            ))
        }
    }
    for k in [3, 4, 5, 6, 7, 8, 2, 0, 1] {
        let op = Armor(k);
        if let Some((j, n)) = recipient(s, &ids, op) {
            let cost = [300, 245, 215, 80, 80, 125, 125, 100, 100][k as usize]
                * [0, 1, 2, 3, 5][n as usize];
            let covered = ids
                .iter()
                .filter(|&&i| build(s, i).armor[k as usize] >= n)
                .count();
            v.push((
                Shop(op),
                format!(
                    "{} {}  {}/{}  #{}",
                    MATERIAL[n as usize],
                    ARMOR[k as usize],
                    covered,
                    ids.len(),
                    j
                ),
                cost,
            ));
        }
    }
    for g in [Gear::Dagger, Gear::Staff, Gear::Sword, Gear::Spear] {
        if equipment::destination(s, &ids, g).is_some() {
            v.push((Shop(Weapon(g)), format!("{g:?}"), equipment::cost(s, g)))
        }
    }
    if let Some((j, n)) = recipient(s, &ids, RaceUp) {
        let r = RACES[n as usize];
        let cost = [0, 1200, 2400, 9600, 38400][n as usize];
        v.push((
            Shop(RaceUp),
            format!("#{j}  {:?} to {r:?}", s.actors[&j].race),
            cost,
        ))
    }
    if let Some((j, n)) = recipient(s, &ids, Train) {
        v.push((
            Shop(Train),
            format!(
                "Train #{j}  {}",
                ["", "Hardcore", "Expert", "Nightmare"][n as usize]
            ),
            amount(
                s,
                ["", "ai_hardcore", "ai_expert", "ai_nightmare"][n as usize],
                [0, 1800, 3400, 8600][n as usize],
            ),
        ))
    }
    if party(s, id).iter().filter(|&&i| s.actors[&i].bot).count() < 8 {
        v.push((BuyAlly, "Recruit companion".into(), recruit_price(s, id)))
    }
    if let Some(unlocked) = &s.rules.economy.unlocked {
        v.retain(|o| unlocked.contains(&unlock(o.0)))
    }
    if s.rules.economy.healing && heal_cost(s, id) > 0 {
        v.push((BuyHeal, "Heal".into(), heal_cost(s, id)))
    }
    v
}
pub fn offers(s: &State, id: Id) -> Vec<Offer> {
    offers_for(s, id, id)
}
pub fn offers_for(s: &State, id: Id, focus: Id) -> Vec<Offer> {
    if !recipients(s, id).contains(&focus) {
        return vec![];
    }
    let mut v = vec![];
    if let Some(roll) = s.progression.free.get(&id) {
        let available = catalog(s, id);
        for (k, &a) in roll.iter().enumerate() {
            if let Some(o) = available.iter().find(|o| o.0 == a) {
                v.push((Shop(Choose(k as u8)), format!("Free   {}", o.1), 0))
            }
        }
    }
    if s.rules.economy.shop {
        if s.rules.economy.healing {
            let cost = party(s, id).iter().map(|&i| heal_cost(s, i)).sum();
            v.push((Shop(HealAll), "Heal team".into(), cost));
            for j in party(s, id) {
                v.push((
                    Shop(Heal(j)),
                    format!("Heal #{j}  {}%", health(&s.actors[&j]) / 10),
                    heal_cost(s, j),
                ))
            }
        }
        if focus == id {
            v.extend(catalog(s, id).into_iter().filter(|x| x.0 != BuyHeal));
        } else {
            v.extend(
                catalog(s, focus)
                    .into_iter()
                    .filter_map(|(a, label, cost)| {
                        let op = Upgrade::from_action(a)?;
                        Some((Shop(Companion(focus, op)), label, cost))
                    }),
            );
        }
        equipment::list(s, id, &mut v);
    }
    if s.progression.until.is_some() {
        v.push((Shop(Ready), "Ready".into(), 0));
        if host(s) == Some(id) {
            v.push((Shop(Force), "Start now".into(), 0))
        }
    }
    v
}
fn host(s: &State) -> Option<Id> {
    s.rules
        .host
        .filter(|id| s.actors.get(id).is_some_and(|a| !a.bot))
        .or_else(|| s.actors.iter().find(|(_, a)| !a.bot).map(|(&i, _)| i))
}
pub fn purchase(action: Action) -> bool {
    matches!(
        action,
        BuyHeal | BuyArmor | BuyPower | BuySpeed | BuyGear | BuyAlly | Shop(_)
    )
}
pub fn shortcut(s: &State, id: Id, n: usize) -> Action {
    if n < 4
        && let Some(o) = offers(s, id)
            .into_iter()
            .filter(|o| matches!(o.0, Shop(Choose(_))))
            .nth(n)
    {
        return o.0;
    }
    [BuyHeal, BuyArmor, BuyPower, BuySpeed, BuyGear, BuyAlly]
        .get(n)
        .copied()
        .unwrap_or_default()
}
fn canonical(s: &State, id: Id, a: Action) -> Action {
    match a {
        BuyArmor => Shop(Armor(3)),
        BuyPower => Shop(Stat(2)),
        BuySpeed => Shop(Stat(3)),
        BuyHeal => Shop(Heal(id)),
        BuyGear => Shop(Weapon(match s.actors[&id].gear {
            Gear::Empty => Gear::Dagger,
            Gear::Dagger => Gear::Staff,
            Gear::Staff => Gear::Sword,
            _ => Gear::Spear,
        })),
        _ => a,
    }
}
pub fn affordable(s: &State, id: Id, o: &Offer) -> bool {
    let xp = balance(s, id).0;
    match o.0 {
        Shop(Choose(_) | Force | Ready | Clear(..) | Assign(..)) => true,
        Shop(Sell(..) | SellFloor) => o.2 > 0,
        Shop(HealAll | Heal(_)) => xp > 0 && o.2 > 0,
        _ => o.2 > 0 && xp >= o.2,
    }
}
pub(crate) type Orders = Vec<(Id, Offer)>;
pub(crate) fn reduce(s: &State, v: &Commands) -> Orders {
    let mut orders = vec![];
    for (&id, i) in v {
        if !purchase(i.action)
            || !permission(s, id)
            || !s.actors[&id].alive() && s.progression.until.is_none()
        {
            continue;
        }
        let action = canonical(s, id, i.action);
        if let Some(o) = offers_for(s, id, target(id, action))
            .into_iter()
            .find(|o| o.0 == action && affordable(s, id, o))
        {
            orders.push((id, o))
        }
    }
    orders.sort_by_key(|o| (rng(s.seed, s.tick, o.0, 932), o.0));
    orders
}
fn heal(s: &mut State, ids: Vec<Id>, paid: u32, cost: u32) {
    let mut levels: Vec<_> = ids.iter().map(|&i| health(&s.actors[&i])).collect();
    let missing = levels.iter().map(|n| 1000 - n).sum::<u32>();
    let mut points = if paid == cost {
        missing
    } else {
        (u64::from(paid) * 1000 / u64::from(heal_max(s))).clamp(1, u64::from(missing.max(1))) as u32
    };
    let mut low = 0;
    let mut high = 1001;
    let needed = |m: u32| levels.iter().map(|&n| m.saturating_sub(n)).sum::<u32>();
    while low + 1 < high {
        let mid = (low + high) / 2;
        if needed(mid) <= points {
            low = mid
        } else {
            high = mid
        }
    }
    points -= needed(low);
    for (j, n) in ids.into_iter().zip(levels.drain(..)) {
        let target = if n <= low && points > 0 {
            points -= 1;
            low + 1
        } else {
            low
        };
        if target <= n {
            continue;
        }
        if n == 0 {
            crate::modes::revive(s, j);
            let a = s.actors.get_mut(&j).unwrap();
            a.hp = (a.max_hp * target as i32 / 1000).max(1);
            a.bleed = target as i32;
        } else {
            let a = &s.actors[&j];
            let restored = |value: i32, max: i32| {
                ((max - value) * (target - n) as i32 + (999 - n) as i32) / (1000 - n) as i32
            };
            crate::combat::heal(s, j, restored(a.hp, a.max_hp), restored(a.bleed, 1000));
        }
    }
}
fn recruit(s: &mut State, id: Id) {
    let a = &s.actors[&id];
    let team = a.team;
    let mut next = 0x60000000 | ((rng(s.seed, s.tick, id, 930) as u32) & 0xffffff);
    while s.actors.contains_key(&next) {
        next += 1
    }
    let pos = a.pos;
    let mut p = pos + V::new(M, 0, 0);
    if let Some(y) = s.arena.floor(p).filter(|y| y.abs_diff(pos.y) < M as u32) {
        p.y = y
    } else {
        p = pos
    }
    s.actors
        .insert(next, Actor::new(team, true, p, Race::Rabbit));
    *s.progression.recruits.entry(team).or_default() += 1;
}
pub(crate) fn buy(s: &mut State, orders: Orders) {
    for (id, quote) in orders {
        // A concurrent heal, pickup, sale or death can invalidate a quote.
        // Never charge against a changed target or a different balance.
        if !offers_for(s, id, target(id, quote.0)).contains(&quote) || !affordable(s, id, &quote) {
            continue;
        }
        if quote.0 == Shop(Ready) {
            if !s.progression.ready.insert(id) {
                s.progression.ready.remove(&id);
            }
            continue;
        }
        if quote.0 == Shop(Force) {
            s.progression.until = Some(s.tick);
            continue;
        }
        let ids = upgrading(s, target(id, quote.0));
        let (action, cost) = if let Shop(Companion(_, op)) = quote.0 {
            (Shop(op.order()), quote.2)
        } else if let Shop(Choose(k)) = quote.0 {
            let a = s.progression.free.remove(&id).unwrap()[k as usize];
            (canonical(s, id, a), 0)
        } else {
            (quote.0, quote.2)
        };
        s.progression.ready.remove(&id);
        s.progression.last = Some((s.tick, id, quote.1.clone()));
        if matches!(action, Shop(Sell(..) | SellFloor | Clear(..) | Assign(..))) {
            equipment::manage(s, id, &quote);
            continue;
        }
        let a = s.actors.get_mut(&id).unwrap();
        let paid = a.xp.min(cost);
        a.xp -= paid;
        match action {
            Shop(Heal(j)) => heal(s, vec![j], paid, cost),
            Shop(HealAll) => heal(s, party(s, id), paid, cost),
            Shop(Stat(k)) => {
                for j in ids {
                    let rank = &mut s.progression.builds.entry(j).or_default().rank[k as usize];
                    *rank = (*rank + 1).min(50)
                }
            }
            Shop(op @ (Armor(_) | RaceUp | Train)) => {
                let (j, n) = recipient(s, &ids, op).unwrap();
                let build = s.progression.builds.entry(j).or_default();
                let a = s.actors.get_mut(&j).unwrap();
                match op {
                    Armor(k) => {
                        build.armor[k as usize] = n;
                        // Coverage weights from armor_protection.h, with diminishing protection.
                        let rating: u32 = build
                            .armor
                            .iter()
                            .zip([280, 200, 300, 65, 65, 90, 90, 95, 95])
                            .map(|(&m, r)| r * [0, 50, 85, 130, 175][m as usize])
                            .sum();
                        a.armor = (100 * rating / (29000 + rating)).min(85) as u16
                    }
                    Train => build.ai = n,
                    RaceUp => {
                        let race = RACES[n as usize];
                        build.race = Some(race);
                        change_race(a, race);
                        if race == Race::Wolf {
                            s.progression.death(j, a, Some(s.items.len()));
                            a.drop_all(&mut s.items);
                        }
                    }
                    _ => unreachable!(),
                }
            }
            Shop(Weapon(g)) => equipment::grant(s, id, &ids, g),
            BuyAlly => recruit(s, id),
            _ => unreachable!(),
        }
    }
}
fn change_race(a: &mut Actor, r: Race) {
    let max = Actor::new(a.team, a.bot, a.pos, r).max_hp;
    a.hp = (a.hp * max / a.max_hp.max(1)).max(i32::from(a.alive()));
    a.max_hp = max;
    a.race = r;
}
