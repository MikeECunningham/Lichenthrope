//! Host-side party sampling and deterministic enemy plans. Port of
//! Online/{campaign_difficulty,campaign_equipment,difficulty_director}.
//! Save files store seven rank nibbles and a separate word with five tactical ranks.
//! SPDX-License-Identifier: Apache-2.0

#![cfg_attr(not(lich_reference), forbid(unsafe_code))]

#[cfg(test)]
mod comparison;
pub(crate) mod rates;
pub(crate) mod survival;

// Five consecutive script integers per planned actor. Neither the director
// nor the roster borrows script memory or keeps handles to live actors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, bytemuck::NoUninit)]
#[repr(C)]
pub struct WaveRaider {
    pub kind: i32,
    pub item: i32,
    pub upgrades: i32,
    pub squad: i32,
    pub drills: i32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct WaveRequest {
    pub seed: i32,
    pub battery: i32,
    pub wave: i32,
    pub budget: i32,
    pub options: i32,
    pub prices: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct Sample {
    pub(crate) humans: i32,
    pub(crate) bots: i32,
    pub(crate) pressure: f32,
    pub(crate) base: f32,
    pub(crate) stats: bool,
    pub(crate) ai: bool,
    pub(crate) armor: bool,
    pub(crate) weapons: bool,
    pub(crate) rates: i32,
}

impl Sample {
    pub(crate) fn apply_order(&mut self, plan: i64) {
        self.pressure = 0.;
        self.armor = full_rank(plan, PROTECTION) > 0;
        self.weapons = full_rank(plan, ARMAMENT) > 0;
        self.ai = full_rank(plan, TRAINING) > 0 || drills(plan) != 0;
    }
    pub(crate) fn rate(&self, field: usize) -> i32 {
        rates::get(self.rates, field)
    }
    pub(crate) fn set_rates(&mut self, word: i32) {
        self.rates = word;
        self.stats = self.rate(rates::STATS) != 0;
        self.ai = self.rate(rates::AI) != 0;
        self.armor = self.rate(rates::ARMOR) != 0;
        self.weapons = self.rate(rates::WEAPONS) != 0;
    }
}

impl Default for Sample {
    fn default() -> Self {
        Self {
            // No sample yet. Read the ordinary live preset until the first capture.
            humans: 0,
            bots: 0,
            pressure: 0.,
            base: -1.,
            stats: false,
            ai: false,
            armor: false,
            weapons: false,
            rates: 0,
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
pub(crate) struct Factors {
    pub(crate) vitality: f32,
    pub(crate) damage: f32,
    pub(crate) armor: f32,
    pub(crate) ai: f32,
}
#[derive(Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct Plan {
    armor_regions: i32,
    weapon: i32,
}
#[repr(C)]
pub(crate) struct Budget {
    recruits: i32,
    remaining: i32,
    originals: i32,
}
const _: () =
    assert!(size_of::<Sample>() == 24 && size_of::<Factors>() == 16 && size_of::<Plan>() == 8);
const UNARMED: i32 = 0;
const DAGGER: i32 = 1;
const SWORD: i32 = 3;
const SPEAR: i32 = 4;
const WOLF: i32 = 4;
const BIG_DOG: i32 = 3;

fn taper(allies: f32) -> f32 {
    if allies <= 3. {
        allies
    } else {
        3. + libm::sqrtf(allies - 3.)
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_PartyAllyUnits"))]
pub(crate) extern "C" fn ally_units(humans: i32, bots: i32) -> i32 {
    ((humans.clamp(1, 64) - 1) * 28 + bots.clamp(0, 64) * 7).min(63 * 20)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_EffectivePartySize"))]
pub(crate) extern "C" fn party_size(humans: i32, bots: i32) -> f32 {
    1. + ally_units(humans, bots) as f32 / 20.
}
#[cfg_attr(
    lich_reference,
    unsafe(export_name = "lich_party_ExtraPlayersForParty")
)]
pub(crate) extern "C" fn extra_party(humans: i32, bots: i32) -> f32 {
    taper(ally_units(humans, bots) as f32 / 20.)
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_Mix"))]
pub extern "C" fn mix(mut value: u32) -> u32 {
    value = (value ^ (value >> 16)).wrapping_mul(0x7feb352d);
    value = (value ^ (value >> 15)).wrapping_mul(0x846ca68b);
    value ^ (value >> 16)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_Roll"))]
pub(crate) extern "C" fn roll(seed: u32, stream: u32) -> f64 {
    f64::from(mix(seed ^ mix(stream.wrapping_add(1)))) / 4294967296.
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_Ease"))]
pub(crate) extern "C" fn ease(amount: f64, delay: f64, softness: f64) -> f64 {
    let x = (amount - delay).max(0.);
    let log = libm::log1p(x * x * x);
    log / (softness + log)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_ArmoredFraction"))]
pub(crate) extern "C" fn armored(level: f64) -> f64 {
    ease(level, 0.30, 0.65)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_ArmorTier"))]
pub(crate) extern "C" fn armor_tier(seed: u32, slot: u32, level: f64) -> i32 {
    let first = if slot < 3 { 2 } else { 1 };
    let strength = 0.65 * armored(level) + 0.35 * roll(seed, slot.wrapping_add(60));
    (first + (strength * f64::from(5 - first)) as i32).min(4)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_RetargetAnchor"))]
pub(crate) extern "C" fn anchor(
    position: f32,
    bind: f32,
    com: f32,
    scale: f32,
    target_bind: f32,
    target_com: f32,
    target_scale: f32,
    model_scale: f32,
) -> f32 {
    let normalized = com + (position - com) / scale;
    target_com + (target_bind - target_com) * model_scale + (normalized - bind) * target_scale
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_Pieces"))]
pub(crate) extern "C" fn pieces(mask: i32) -> i32 {
    (mask & 511).count_ones() as i32
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_ExtraSeed"))]
pub(crate) extern "C" fn extra_seed(source: u32, hotspot: u32, goal: i32, slot: i32) -> u32 {
    mix(source
        ^ mix(hotspot)
        ^ mix((goal as u32).wrapping_add(17))
        ^ mix((slot as u32).wrapping_add(101)))
}
const ENDURANCE: i32 = 0;
const POWER: i32 = 1;
const TRAINING: i32 = 2;
const PROTECTION: i32 = 3;
const ARMAMENT: i32 = 4;
const JUDGMENT: i32 = 7;
const FEINTS: i32 = 8;
const JUMP_KICKS: i32 = 9;
const AERIAL: i32 = 10;
const THROWS: i32 = 11;
pub(crate) const ARCHETYPE: i32 = 12;
pub(crate) const FIXED: i32 = -1;
pub(crate) const INSANE: i32 = 3;
const BASE_MASK: i64 = 0x3fff_ffff;

pub(crate) fn constrain(plan: i64, ceiling: i32, insane: bool) -> i64 {
    let rank = full_rank(plan, ARCHETYPE).min(ceiling.max(0));
    let keep_drills = insane && (ceiling == FIXED || rank == INSANE);
    let plan = if keep_drills { plan } else { plan & BASE_MASK };
    (plan & !(3_i64 << 28)) | (i64::from(rank) << 28)
}

pub(crate) fn base_for(original: f32, rank: i32) -> f32 {
    if rank == FIXED {
        original
    } else {
        (0.5 * rank as f32).min(1.0)
    }
}
const DRILL_LIMIT: i32 = 5;

// Ordinary training is below the first tactical option and remains available
// on every preset. The upper five options refine an existing Insane brain.
pub(crate) const fn allowed_options(insane: bool) -> i32 {
    let end = if insane { THROWS + 1 } else { JUDGMENT };
    (1 << end) - 1
}

#[test]
fn expert_retains_training_without_buying_insane_drills() {
    let ordinary = allowed_options(false);
    let insane = allowed_options(true);
    let ai = (1 << TRAINING) | (insane & !ordinary);
    let expert = buy(100, ai & ordinary, 99, -1);
    assert_eq!(full_rank(expert, TRAINING), LIMITS[TRAINING as usize]);
    assert_eq!(drills(expert), 0);
    let trained = buy(100, ai & insane, 99, -1);
    assert_ne!(drills(trained), 0);
    for i in 0..LIMITS.len() as i32 {
        let plan = with_rank(0, i, 1);
        assert_eq!(valid(plan, ordinary), i < JUDGMENT);
        assert_eq!(valid(plan, insane), i != ARCHETYPE);
    }
}

#[test]
fn promotions_are_paid_before_drills_and_respect_the_room() {
    let prices = |rate| rates::pack([2, 2, 2, 2, 2, 2, 0, rate]);
    let promotions = 1 << ARCHETYPE;
    let tactical = promotions - (1 << JUDGMENT);
    for ceiling in 0..=INSANE {
        let trained = purchase(100, promotions | tactical, 17, prices(2), ceiling);
        assert_eq!(full_rank(trained, ARCHETYPE), ceiling);
        assert_eq!(drills(trained) != 0, ceiling == INSANE);
        assert_eq!(
            constrain(trained, 2, false),
            with_rank(0, ARCHETYPE, ceiling.min(2))
        );
        assert_eq!(constrain(trained, FIXED, false), 0);
        assert_eq!(purchase(100, tactical, 17, prices(2), ceiling), 0);
        let total = [0, 4, 13, 36][ceiling as usize];
        let plan = purchase(100, promotions, 17, prices(2), ceiling);
        assert_eq!(cost(plan, prices(2)), total);
        assert_eq!(from_words(plan as i32, 0), plan);
        if ceiling > 0 {
            assert_eq!(
                full_rank(
                    purchase(total - 1, promotions, 17, prices(2), ceiling),
                    ARCHETYPE
                ),
                ceiling - 1
            );
        }
    }
    assert_eq!(purchase(100, promotions, 17, prices(2), FIXED), 0);
    assert_eq!(
        purchase(100, promotions | tactical, 17, prices(0), INSANE),
        0
    );
    assert_eq!(cost(with_rank(0, ARCHETYPE, 3), prices(4)), 18);
    assert_eq!(cost(with_rank(0, ARCHETYPE, 3), prices(1)), 72);
    assert!(!valid(1 << 30, -1));
    assert!(!rates::valid(5 << 21));
    assert!(!rates::valid(1 << 24));
}

pub(crate) const LIMITS: [i32; 13] = [
    12,
    8,
    6,
    9,
    3,
    6,
    6,
    DRILL_LIMIT,
    DRILL_LIMIT,
    DRILL_LIMIT,
    DRILL_LIMIT,
    DRILL_LIMIT,
    INSANE,
];

// The low word stays compatible with map/script equipment ranks. Three
// bits per drill keep all five tactical preferences in a single wire u16.
fn shift(option: i32) -> i32 {
    if option == ARCHETYPE {
        28
    } else if option < JUDGMENT {
        option * 4
    } else {
        32 + 3 * (option - JUDGMENT)
    }
}
pub(crate) fn drills(plan: i64) -> u16 {
    (plan >> 32) as u16
}
pub(crate) fn valid_drills(bits: i32) -> bool {
    (0..32768).contains(&bits) && (0..5).all(|i| ((bits >> (3 * i)) & 7) <= DRILL_LIMIT)
}
pub(crate) fn from_words(base: i32, bits: i32) -> i64 {
    let ranks = if valid_drills(bits) {
        i64::from(bits)
    } else {
        0
    };
    (i64::from(base) & BASE_MASK) | (ranks << 32)
}
pub(crate) extern "C" fn full_rank(plan: i64, option: i32) -> i32 {
    if !(0..LIMITS.len() as i32).contains(&option) {
        return 0;
    }
    (plan >> shift(option)) as i32
        & if option == ARCHETYPE {
            3
        } else if option < JUDGMENT {
            15
        } else {
            7
        }
}
pub(crate) extern "C" fn valid(plan: i64, options: i32) -> bool {
    plan >= 0
        && from_words(plan as i32, i32::from(drills(plan))) == plan
        && LIMITS.iter().enumerate().all(|(option, &cap)| {
            let n = full_rank(plan, option as i32);
            n <= cap && (n == 0 || options & (1 << option) != 0)
        })
}
pub(crate) extern "C" fn with_rank(plan: i64, option: i32, rank: i32) -> i64 {
    let Some(&cap) = LIMITS.get(option as usize) else {
        return -1;
    };
    if !(0..=cap).contains(&rank) || !valid(plan, -1) {
        return -1;
    }
    plan + (i64::from(rank - full_rank(plan, option)) << shift(option))
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Rank"))]
pub(crate) extern "C" fn rank(plan: i32, option: i32) -> i32 {
    full_rank(i64::from(plan), option)
}
// Exact subdivisions for every buying rate and premium. Script budgets
// and bounties stay in whole credits. Round once per complete loadout.
const CREDIT: i32 = 120;
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_RankPrice"))]
pub(crate) extern "C" fn price(option: i32, level: i32) -> i32 {
    match option {
        // Cumulative cost from Casual is 3.5, 12.5 and 36 credits.
        ARCHETYPE => match level {
            1 => 7 * CREDIT / 2,
            2 => 9 * CREDIT,
            3 => 47 * CREDIT / 2,
            _ => 0,
        },
        ARMAMENT if level != 1 => 4 * CREDIT,
        TRAINING | PROTECTION => 2 * CREDIT,
        _ => CREDIT,
    }
}
fn category(option: i32) -> usize {
    match option {
        ARCHETYPE => rates::ARCHETYPE,
        ARMAMENT => rates::WEAPONS,
        PROTECTION => rates::ARMOR,
        TRAINING | JUDGMENT..=THROWS => rates::AI,
        _ => rates::STATS,
    }
}
fn marginal(option: i32, rank: i32, previous: i32, prices: i32) -> i32 {
    if prices == -1 {
        return price(option, rank);
    }
    let rate = rates::get(prices, category(option));
    if !(1..=4).contains(&rate) {
        return -1;
    }
    if option == ARCHETYPE {
        return price(option, rank) * rates::STANDARD / rate;
    }
    if option == ARMAMENT {
        let total = |r| {
            if r == 0 {
                0
            } else {
                rates::tier(1 + 4 * (r - 1), rate)
            }
        };
        return CREDIT * (total(rank) - total(rank - 1));
    }
    price(option, rank) + rates::premium(previous + 1, rate) - rates::premium(previous, rate)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Cost"))]
pub extern "C" fn cost(plan: i64, prices: i32) -> i32 {
    let mut total = 0;
    let mut counts = [0; rates::ARCHETYPE + 1];
    for i in 0..LIMITS.len() as i32 {
        let previous = &mut counts[category(i)];
        for rank in 1..=full_rank(plan, i) {
            let price = marginal(i, rank, *previous, prices);
            if price < 0 {
                return -1;
            }
            total += price;
            *previous += 1;
        }
    }
    (total + CREDIT - 1) / CREDIT
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Options"))]
pub(crate) extern "C" fn options(s: &Sample) -> i32 {
    let mut mask = if s.stats { 0b1100011 } else { 0 };
    for (on, index) in [
        (s.rate(rates::ARCHETYPE) != 0, ARCHETYPE),
        (s.ai, TRAINING),
        (s.ai, JUDGMENT),
        (s.ai, FEINTS),
        (s.ai, JUMP_KICKS),
        (s.ai, AERIAL),
        (s.ai, THROWS),
        (s.armor, PROTECTION),
        (s.weapons, ARMAMENT),
    ] {
        if on {
            mask |= 1 << index;
        }
    }
    mask
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Credits"))]
pub(crate) extern "C" fn credits(s: &Sample) -> i32 {
    let party = s.rate(rates::PARTY) as f32 * extra_party(s.humans, s.bots);
    (libm::roundf(s.pressure * 10. + party) as i32).clamp(-4, 60)
}

#[test]
fn budget_does_not_round_twice_below_a_half_credit() {
    // Some Windows runtimes return 1 for the float immediately below
    // 0.5. Even a single extra credit can change the director's draws.
    for sign in [-1.0, 1.0] {
        let mut sample = Sample {
            pressure: sign * 0.05_f32.next_down(),
            ..Sample::default()
        };
        assert_eq!(sample.pressure * 10., sign * 0.5_f32.next_down());
        assert_eq!(credits(&sample), 0);
        sample.pressure = sign * 0.05;
        assert_eq!(credits(&sample), sign as i32);
    }
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Buy"))]
pub extern "C" fn buy(budget: i32, mask: i32, seed: u32, prices: i32) -> i64 {
    purchase(budget, mask, seed, prices, FIXED)
}

pub(crate) fn purchase(
    budget: i32,
    mask: i32,
    mut seed: u32,
    prices: i32,
    ceiling: i32,
) -> i64 {
    let mut plan = 0;
    let mut counts = [0; rates::ARCHETYPE + 1];
    let mut budget = i64::from(budget) * i64::from(CREDIT);
    while budget > 0 {
        let mut choices = [(0, 0); LIMITS.len()];
        let mut n = 0;
        for (index, &limit) in LIMITS.iter().enumerate() {
            let i = index as i32;
            let next = full_rank(plan, i) + 1;
            if mask & (1 << i) == 0 || next > limit {
                continue;
            }
            if i == ARCHETYPE && next > ceiling {
                continue;
            }
            if (JUDGMENT..=THROWS).contains(&i)
                && ceiling != FIXED
                && full_rank(plan, ARCHETYPE) != INSANE
            {
                continue;
            }
            let price = i64::from(marginal(i, next, counts[category(i)], prices));
            if price > 0 && price <= budget {
                choices[n] = (i, price);
                n += 1;
            }
        }
        if n == 0 {
            break;
        }
        seed = mix(seed.wrapping_add(1));
        let (chosen, price) = choices[seed as usize % n];
        plan += 1 << shift(chosen);
        counts[category(chosen)] += 1;
        budget -= price;
    }
    plan
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Factors"))]
pub(crate) extern "C" fn factors(plan: i32) -> Factors {
    Factors {
        vitality: 1. + 0.22 * rank(plan, ENDURANCE) as f32,
        damage: 1. + 0.025 * rank(plan, POWER) as f32,
        armor: 1.,
        ai: (0.012 * rank(plan, TRAINING) as f32).min(0.06),
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Equipment"))]
pub(crate) extern "C" fn equipment(plan: i32, seed: u32, reserved: i32) -> Plan {
    let mut pieces = rank(plan, PROTECTION);
    let mut slot = mix(seed) % 9;
    let mut mask = 0;
    for _ in 0..9 {
        if pieces == 0 {
            break;
        }
        if reserved & (1 << slot) == 0 {
            mask |= 1 << slot;
            pieces -= 1;
        }
        slot = (slot + 5) % 9;
    }
    Plan {
        armor_regions: mask,
        weapon: [UNARMED, DAGGER, SWORD, SPEAR][rank(plan, ARMAMENT).min(3) as usize],
    }
}

#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_encounter_budget(
    s: &Sample,
    originals: i32,
    boss: bool,
    strength: i32,
    hotspot: u32,
    goal: i32,
    spawned: i32,
) -> Budget {
    let rate = s.rate(rates::COUNT);
    const MAX_RECRUITS: i32 = 6;
    let cap = match (rate, originals, boss, strength) {
        (0 | 5.., _, _, _) | (_, ..=0, _, _) => 0,
        (_, _, false, _) => MAX_RECRUITS,
        (_, _, true, BIG_DOG..) => 1,
        _ => 2,
    };
    let funds = credits(s).max(0).saturating_mul(originals.max(0));
    let mut pool = funds;
    let mut spent = 0;
    let base = 3 + strength.clamp(0, WOLF);
    let mut seed = mix(hotspot ^ mix(goal as u32));
    let mut recruits = 0;
    for _ in 0..cap {
        let price = base + rates::crowding(recruits, rate, 1);
        if price > pool {
            break;
        }
        pool -= price;
        seed = mix(seed.wrapping_add(1));
        if options(s) != 0 && seed.is_multiple_of(3) {
            continue;
        }
        spent += price;
        recruits += 1;
    }
    if spawned > MAX_RECRUITS {
        return Budget {
            originals,
            recruits: spawned,
            remaining: 0,
        };
    }
    // Disabling new hires still leaves the existing guards in the party's
    // way. Charge their Standard cost and leave the balance for upgrades.
    let retained = if (1..=4).contains(&rate) {
        rate
    } else {
        rates::STANDARD
    };
    while recruits < spawned {
        spent += base + rates::crowding(recruits, retained, 1);
        recruits += 1;
    }
    Budget {
        originals,
        recruits,
        remaining: (funds - spent).max(0),
    }
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_encounter_share(b: &Budget, slot: i32) -> i32 {
    let n = b.originals.saturating_add(b.recruits);
    if n > 0 {
        b.remaining / n + i32::from(slot < b.remaining % n)
    } else {
        0
    }
}

#[test]
fn disabling_recruits_preserves_the_unspent_credits() {
    let mut s = Sample {
        pressure: 1.0,
        ..Sample::default()
    };
    s.set_rates(rates::pack([2, 2, 2, 2, 0, 0, 2, 0]));
    let plan = lich_encounter_budget(&s, 2, false, 1, 8, 0, 2);
    assert_eq!(
        (plan.recruits, plan.remaining),
        (2, 2 * credits(&s) - 4 - 5)
    );
}

#[test]
fn strategic_drills_share_the_budget_and_preserve_existing_ranks() {
    let mut sample = Sample {
        stats: true,
        weapons: true,
        armor: true,
        ..Sample::default()
    };
    let classic = options(&sample);
    sample.ai = true;
    let all = options(&sample);
    let training = all & !classic;
    assert_eq!(training, (1 << TRAINING) | (31 << JUDGMENT));
    for option in JUDGMENT..=THROWS {
        for credits in 0..=8 {
            let plan = buy(credits, 1 << option, 5, -1);
            assert_eq!(full_rank(plan, option), credits.min(DRILL_LIMIT));
            assert_eq!(cost(plan, -1), credits.min(DRILL_LIMIT));
            assert_eq!(from_words(0, drills(plan).into()), plan);
        }
        assert!(!valid_drills(6 << (3 * (option - JUDGMENT))));
    }
    assert!(!valid_drills(32768));
    assert_eq!(cost(buy(40, 31 << JUDGMENT, 5, -1), -1), 25);
    for seed in 0..512 {
        let budget = seed as i32 % 61;
        let plan = buy(budget, all, seed, -1);
        assert!(plan >= 0 && cost(plan, -1) <= budget);
        assert_eq!(drills(buy(budget, classic, seed, -1)), 0);
        for (index, cap) in LIMITS.iter().enumerate() {
            assert!(full_rank(plan, index as i32) <= *cap);
        }
    }
}
