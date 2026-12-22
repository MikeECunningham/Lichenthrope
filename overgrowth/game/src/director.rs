//! Host-side party sampling and deterministic enemy plans. Port of
//! Online/{campaign_difficulty,campaign_equipment,difficulty_director}.
//! Save files store seven rank nibbles and a separate word with five tactical ranks.
//! SPDX-License-Identifier: Apache-2.0

#![cfg_attr(not(lich_reference), forbid(unsafe_code))]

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
    pub members: i32,
    pub credits: i32,
    pub options: i32,
    pub total: i32,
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
    pub(crate) ai_rate: i32,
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
            ai_rate: 2,
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
pub(crate) struct Factors {
    vitality: f32,
    damage: f32,
    armor: f32,
    ai: f32,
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

#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_TweakForUnit"))]
pub(crate) extern "C" fn tweak(id: u32) -> i32 {
    let key = id.wrapping_mul(1664525).wrapping_add(1013904223);
    if id == u32::MAX || key & 7 != 0 {
        0
    } else {
        1 + ((key >> 3) % 3) as i32
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_HumanAIAmount"))]
pub(crate) extern "C" fn human_ai(humans: i32) -> f32 {
    match humans {
        ..=3 => 0.,
        4..=7 => 0.01,
        8..=15 => 0.02,
        _ => 0.03,
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_AIAmount"))]
pub(crate) extern "C" fn ai_amount(humans: i32, pressure: f64, rate: i32) -> f32 {
    let pressure_ai = if pressure < 0.6 {
        0.
    } else if pressure < 1.1 {
        0.01
    } else if pressure < 1.5 {
        0.02
    } else {
        0.03
    };
    human_ai(humans).max(pressure_ai) * (rate.clamp(0, 4) as f32 * 0.5)
}
fn taper(allies: f32) -> f32 {
    if allies <= 3. {
        allies
    } else {
        3. + libm::sqrtf(allies - 3.)
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_ExtraPlayers"))]
pub(crate) extern "C" fn extra_players(humans: i32) -> f32 {
    taper((humans.clamp(1, 64) - 1) as f32)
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

#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_ForExtraPlayers"))]
pub(crate) extern "C" fn extra_factors(
    extra: f32,
    humans: i32,
    boss: bool,
    strength: i32,
    stats: bool,
    ai: bool,
    id: u32,
) -> Factors {
    let rank = strength.clamp(0, WOLF) as f32;
    let mut out = Factors {
        vitality: 1.,
        damage: 1.,
        armor: 1.,
        ai: 0.,
    };
    if stats {
        let step = if boss {
            0.65 + 0.08 * rank
        } else {
            0.18 + 0.035 * rank
        } * 0.85;
        out.vitality = (1. + step * extra).min(if boss { 6. } else { 3. });
        out.damage =
            (1. + if boss { 0.025 } else { 0.015 } * extra).min(if boss { 1.225 } else { 1.15 });
    }
    if ai && tweak(id) != 0 {
        out.ai = human_ai(humans);
    }
    out
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_ForPlayers"))]
pub(crate) extern "C" fn for_players(
    n: i32,
    boss: bool,
    strength: i32,
    stats: bool,
    ai: bool,
    id: u32,
) -> Factors {
    extra_factors(extra_players(n), n, boss, strength, stats, ai, id)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_party_ForParty"))]
pub(crate) extern "C" fn for_party(
    humans: i32,
    bots: i32,
    boss: bool,
    strength: i32,
    stats: bool,
    ai: bool,
    id: u32,
) -> Factors {
    extra_factors(
        extra_party(humans, bots),
        humans,
        boss,
        strength,
        stats,
        ai,
        id,
    )
}
#[cfg_attr(
    lich_reference,
    unsafe(export_name = "lich_party_ExtraEnemiesForParty")
)]
pub(crate) extern "C" fn extras(
    humans: i32,
    bots: i32,
    count: i32,
    boss: bool,
    strength: i32,
) -> i32 {
    if count <= 0 {
        return 0;
    }
    // Spawn count weighs a bot as half an ally, independently of stat boosts.
    let allies = f64::from(humans.clamp(1, 64) - 1) + f64::from(bots.clamp(0, 64)) * 0.5;
    let growth = 2. * libm::log2(1. + allies * 0.5);
    let (rate, cap) = match (boss, strength.clamp(0, WOLF)) {
        (true, WOLF) => (0.25, 1),
        (true, BIG_DOG) => (0.30, 1),
        (true, _) => (0.4, 2),
        (false, 0..=1) => (1., 6),
        _ => (0.85, 6),
    };
    cap.min((growth * rate).round() as i32)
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
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_Intensity"))]
pub(crate) extern "C" fn intensity(pressure: f64, allies: f32) -> f64 {
    (pressure + 0.10 * f64::from(allies.max(0.))).max(0.)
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
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_ArmedFraction"))]
pub(crate) extern "C" fn armed(level: f64) -> f64 {
    ease(level, 0.10, 0.45)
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

fn arm(seed: u32, level: f64) -> i32 {
    if roll(seed, 42) < ease(level, 1.15, 0.45) {
        if roll(seed, 43) < 0.5 { SWORD } else { SPEAR }
    } else {
        DAGGER
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_ForUnit"))]
pub(crate) extern "C" fn for_unit(
    seed: u32,
    level: f64,
    armor: bool,
    weapons: bool,
    wolf: bool,
) -> Plan {
    let mut result = Plan::default();
    let maturity = armored(level);
    if armor && roll(seed, 0) < maturity {
        let first = mix(seed ^ 0x9e3779b9) % 9;
        for slot in 0..9 {
            if slot == first || roll(seed, 10 + slot) < maturity {
                result.armor_regions |= 1 << slot;
            }
        }
    }
    if weapons && !wolf && roll(seed, 40) < armed(level) {
        result.weapon = arm(seed, level);
    }
    result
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
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_ArmedCount"))]
pub(crate) extern "C" fn armed_count(count: i32, level: f64) -> i32 {
    if count <= 0 {
        return 0;
    }
    let floor = if level >= 0.75 {
        2
    } else if level >= 0.35 {
        1
    } else {
        0
    };
    ((f64::from(count) * armed(level)).round() as i32)
        .max(floor)
        .min(count)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_loadout_WaveWeapon"))]
pub(crate) extern "C" fn wave_weapon(
    base: u32,
    slot: i32,
    count: i32,
    level: f64,
    wolf: bool,
) -> i32 {
    if wolf || !(0..count).contains(&slot) {
        return UNARMED;
    }
    let score = roll(base, 100 + slot as u32);
    let rank = (0..count)
        .filter(|&i| {
            let other = roll(base, 100 + i as u32);
            other < score || (other == score && i < slot)
        })
        .count();
    if rank >= armed_count(count, level) as usize {
        UNARMED
    } else {
        arm(mix(base ^ mix(101 + slot as u32)), level)
    }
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
const DRILL_LIMIT: i32 = 5;
pub(crate) const LIMITS: [i32; 12] = [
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
];

// The low word stays compatible with map/script equipment ranks. Three
// bits per drill keep all five tactical preferences in a single wire u16.
fn shift(option: i32) -> i32 {
    if option < JUDGMENT {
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
    i64::from(base & 0x0fff_ffff) | (ranks << 32)
}
fn full_rank(plan: i64, option: i32) -> i32 {
    if !(0..LIMITS.len() as i32).contains(&option) {
        return 0;
    }
    (plan >> shift(option)) as i32 & if option < JUDGMENT { 15 } else { 7 }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Rank"))]
pub(crate) extern "C" fn rank(plan: i32, option: i32) -> i32 {
    full_rank(i64::from(plan), option)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_RankPrice"))]
pub(crate) extern "C" fn price(option: i32, level: i32) -> i32 {
    match option {
        ARMAMENT if level != 1 => 4,
        TRAINING | PROTECTION => 2,
        _ => 1,
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Cost"))]
pub extern "C" fn cost(plan: i64) -> i32 {
    (0..LIMITS.len() as i32)
        .map(|i| (1..=full_rank(plan, i)).map(|n| price(i, n)).sum::<i32>())
        .sum()
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Options"))]
pub(crate) extern "C" fn options(s: &Sample) -> i32 {
    let mut mask = if s.stats || s.pressure > 0. {
        0b1100011
    } else {
        0
    };
    for (on, index) in [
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
    let mut party = if s.stats {
        2. * extra_party(s.humans, s.bots)
    } else {
        0.
    };
    if s.ai {
        party = party.max(200. * human_ai(s.humans));
    }
    ((s.pressure * 10. + party).round() as i32).clamp(-4, 60)
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Buy"))]
pub extern "C" fn buy(mut budget: i32, mask: i32, mut seed: u32) -> i64 {
    let mut plan = 0;
    while budget > 0 {
        let mut choices = [0; LIMITS.len()];
        let mut n = 0;
        for (index, &limit) in LIMITS.iter().enumerate() {
            let i = index as i32;
            let next = full_rank(plan, i) + 1;
            if mask & (1 << i) != 0 && next <= limit && price(i, next) <= budget {
                choices[n] = i;
                n += 1;
            }
        }
        if n == 0 {
            break;
        }
        seed = mix(seed.wrapping_add(1));
        let chosen = choices[seed as usize % n];
        plan += 1 << shift(chosen);
        budget -= price(chosen, full_rank(plan, chosen));
    }
    plan
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_director_Factors"))]
pub(crate) extern "C" fn factors(plan: i32, pressure: f32, rate: i32) -> Factors {
    let relief = pressure.min(0.);
    Factors {
        vitality: (1. + relief + 0.22 * rank(plan, ENDURANCE) as f32).max(0.75),
        damage: (1. + 0.15 * relief + 0.025 * rank(plan, POWER) as f32).max(0.9625),
        armor: 1.,
        ai: (0.006 * rate as f32 * rank(plan, TRAINING) as f32).min(0.06),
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
    let mut remaining = credits(s).max(0).saturating_mul(originals);
    let cap = if s.stats {
        extras(s.humans, s.bots, originals, boss, strength)
    } else {
        0
    };
    let price = 3 + strength.clamp(0, WOLF);
    let mut seed = mix(hotspot ^ mix(goal as u32));
    let mut recruits = 0;
    for _ in 0..remaining / price {
        if recruits >= cap {
            break;
        }
        seed = mix(seed.wrapping_add(1));
        if !seed.is_multiple_of(3) {
            recruits += 1;
        }
    }
    recruits = recruits.max(spawned);
    remaining = remaining
        .saturating_sub(price.saturating_mul(recruits))
        .max(0);
    Budget {
        originals,
        recruits,
        remaining,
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
            let plan = buy(credits, 1 << option, 5);
            assert_eq!(full_rank(plan, option), credits.min(DRILL_LIMIT));
            assert_eq!(cost(plan), credits.min(DRILL_LIMIT));
            assert_eq!(from_words(0, drills(plan).into()), plan);
        }
        assert!(!valid_drills(6 << (3 * (option - JUDGMENT))));
    }
    assert!(!valid_drills(32768));
    assert_eq!(cost(buy(40, 31 << JUDGMENT, 5)), 25);
    for seed in 0..512 {
        let budget = seed as i32 % 61;
        let plan = buy(budget, all, seed);
        assert!(plan >= 0 && cost(plan) <= budget);
        assert_eq!(drills(buy(budget, classic, seed)), 0);
        for (index, cap) in LIMITS.iter().enumerate() {
            assert!(full_rank(plan, index as i32) <= *cap);
        }
    }
}
