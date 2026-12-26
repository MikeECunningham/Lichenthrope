//! Progression rewards, wallets, stat curves and shop healing.
//! Port of Overdone's Online/progression_economy.h and friendly_progression.cpp.
//! SPDX-License-Identifier: Apache-2.0

#![cfg_attr(not(lich_reference), forbid(unsafe_code))]

mod deal;
pub use deal::CHECKS;
pub(crate) use deal::session_deal;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Gains {
    first: f64,
    minimum: f64,
}

const TAPER: i32 = 20;
pub(crate) const DURABILITY: Gains = Gains {
    first: 0.16,
    minimum: 0.04,
};
pub(crate) const DAMAGE: Gains = Gains {
    first: 0.12,
    minimum: 0.03,
};
pub(crate) const SPEED: Gains = Gains {
    first: 0.06,
    minimum: 0.015,
};
pub(crate) const THROW_DISTANCE: Gains = Gains {
    first: 0.035,
    minimum: 0.01,
};
pub(crate) const THROW_SPEED: Gains = Gains {
    first: 0.025,
    minimum: 0.0075,
};
pub(crate) const STEALTH: Gains = Gains {
    first: 0.07,
    minimum: 0.0025,
};
pub(crate) const PASSIVE_STEALTH: Gains = Gains {
    first: STEALTH.first * 0.5,
    minimum: STEALTH.minimum * 0.5,
};
pub(crate) const EARNED_XP: f64 = 1.25;
// Use the same whole-XP quote in the shop and the wallet, including mod prices.
pub(crate) fn held_sale_price(price: i32) -> f64 {
    (f64::from(price) / 4.0).ceil()
}

pub(crate) fn floor_sale_price(total: f64) -> f64 {
    (total / 10.0).ceil()
}

pub(crate) fn chest_size(luck: i32) -> usize {
    crate::random::games::rewards(|random| chest_roll(luck, random.index(10_000)))
}

fn chest_roll(luck: i32, roll: usize) -> usize {
    let bonus = (luck.clamp(6, 50) - 6) as usize;
    if roll < 100 + 6 * bonus {
        5
    } else if roll < 850 + 31 * bonus {
        3
    } else {
        1
    }
}

pub(crate) fn reward_choices(luck: i32) -> i32 {
    match luck {
        ..6 => 1,
        6..20 => 2,
        20..40 => 3,
        _ => 4,
    }
}

pub(crate) fn weapon_rarity(price: i32) -> i32 {
    match price {
        ..800 => 0,
        800..1000 => 1,
        1000..1900 => 2,
        1900..3000 => 3,
        _ => 4,
    }
}

pub(crate) const LUCK: Gains = Gains {
    first: 0.04,
    minimum: 0.01,
};

impl Gains {
    pub(crate) fn next(self, owned: i32) -> f64 {
        let remaining = (TAPER - 1 - owned.max(0)).max(0);
        self.minimum + (self.first - self.minimum) * remaining as f64 / (TAPER - 1) as f64
    }

    pub(crate) fn total(self, rank: i32) -> f64 {
        let rank = rank.max(0);
        let n = rank.min(TAPER);
        let mean = (self.first + self.next(n - 1)) * 0.5;
        n as f64 * mean + (rank - n) as f64 * self.minimum
    }
}

#[cfg(lich_reference)]
#[unsafe(export_name = "lich_gain_next")]
pub(crate) extern "C" fn gain_next(g: Gains, rank: i32) -> f64 {
    g.next(rank)
}
#[cfg(lich_reference)]
#[unsafe(export_name = "lich_gain_total")]
pub(crate) extern "C" fn gain_total(g: Gains, rank: i32) -> f64 {
    g.total(rank)
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_gain_factor"))]
pub(crate) extern "C" fn gain_factor(g: Gains, rank: i32, reduction: bool) -> f32 {
    if reduction {
        (1.0 - g.total(rank)).max(0.) as f32
    } else {
        (1.0 + g.total(rank)) as f32
    }
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_fall_factor"))]
pub(crate) extern "C" fn fall_factor(g: Gains, rank: i32) -> f32 {
    1.0 / gain_factor(g, rank, false)
}

// AngelScript binds these exact scalar entry points. Native systems call
// them directly so the HUD, bonuses and scripts always agree on each curve.
pub(crate) extern "C" fn durability_multiplier(rank: i32) -> f32 {
    gain_factor(DURABILITY, rank, false)
}
pub(crate) extern "C" fn damage_multiplier(rank: i32) -> f32 {
    gain_factor(DAMAGE, rank, false)
}
pub(crate) extern "C" fn fall_damage_multiplier(rank: i32) -> f32 {
    fall_factor(DAMAGE, rank)
}
pub(crate) extern "C" fn throw_distance_multiplier(rank: i32) -> f32 {
    gain_factor(THROW_DISTANCE, rank, false)
}
pub(crate) extern "C" fn throw_speed_multiplier(rank: i32) -> f32 {
    gain_factor(THROW_SPEED, rank, false)
}
pub(crate) extern "C" fn speed_multiplier(rank: i32) -> f32 {
    gain_factor(SPEED, rank, false)
}
pub(crate) extern "C" fn stealth_range_multiplier(rank: i32) -> f32 {
    gain_factor(STEALTH, rank, true)
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_stat_price"))]
pub extern "C" fn stat_price(rank: i32, base: f64, linear: f64, quadratic: f64) -> i32 {
    let r = f64::from(rank);
    libm::round(base + linear * r + quadratic * r * r) as i32
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_armor_price"))]
pub extern "C" fn armor_price(region: u32, material: i32) -> i32 {
    const BASE: [i32; 9] = [300, 245, 215, 80, 80, 125, 125, 100, 100];
    BASE.get(region as usize).copied().unwrap_or(0) * [0, 1, 2, 3, 5][material.clamp(0, 4) as usize]
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_recruit_price"))]
pub extern "C" fn recruit_price(bought: i32, base: f64, growth: f64) -> i32 {
    libm::round(base * libm::pow(growth, bought.min(15) as f64)).min(50_000_000.) as i32
}

#[cfg(lich_reference)]
#[unsafe(export_name = "lich_reward_chance")]
pub extern "C" fn reward_chance(luck: i32) -> f64 {
    0.20 + LUCK.total(luck.min(50))
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_reward_budget"))]
pub extern "C" fn reward_budget(luck: i32, first_price: f64) -> f64 {
    100. + (first_price - 100.).max(0.) * (LUCK.total(luck.min(50)) / LUCK.total(20))
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_reward_ratio"))]
pub extern "C" fn reward_ratio(gap: f64, budget: f64) -> f64 {
    libm::exp2(-1. - 2. * gap / budget)
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_reward"))]
pub extern "C" fn reward(
    bounty: f64,
    difficulty: f64,
    equipment: f64,
    durability: f64,
    damage: f64,
    pressure: f64,
) -> f64 {
    let mut xp = bounty * (0.85 + 0.30 * difficulty.clamp(0., 1.));
    xp *= 1. + equipment.clamp(0., 2.5);
    xp *= libm::sqrt((durability * damage).clamp(0.35, 12.))
        * (1. + 0.20 * pressure.clamp(-0.25, 1.5));
    libm::round(xp)
}

mod wallet;
pub use wallet::MAXIMUM as MAX_XP;
pub use wallet::Wallet;

#[cfg_attr(lich_reference, unsafe(export_name = "lich_earn"))]
pub extern "C" fn earn(wallet: &mut Wallet, amount: f64, bank: bool) {
    wallet.earn(amount, bank);
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_lose"))]
pub extern "C" fn lose(wallet: &mut Wallet, cost: f64, committed: bool) {
    wallet.lose(cost, committed);
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_commit"))]
pub extern "C" fn commit(wallet: &mut Wallet) {
    wallet.commit();
}

#[cfg_attr(lich_reference, unsafe(export_name = "lich_heal_ceiling"))]
pub extern "C" fn heal_ceiling(rounds: u32, base: f64, per_round: f64) -> i32 {
    libm::round(base + per_round * f64::from(rounds)).clamp(1., 50_000_000.) as i32
}
#[cfg_attr(lich_reference, unsafe(export_name = "lich_heal_price"))]
pub extern "C" fn heal_price(missing: f32, ongoing: bool, ceiling: i32) -> i32 {
    if missing > 0. || ongoing {
        libm::round(f64::from(missing) * ceiling as f64).max(1.) as i32
    } else {
        0
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Injury {
    pub seat: u32,
    pub quote: i32,
    pub missing: f64,
    pub cost: f64,
}

// Each grant pays its own rounded quote. Raise the lowest group until it
// catches the next fighter, then continue with both at once. Wound-only
// requests use what remains after closing all actual health deficits.
pub fn allocate(injuries: &mut [Injury], balance: f64) {
    if injuries.is_empty() {
        return;
    }
    injuries.sort_by(|a, b| b.missing.total_cmp(&a.missing).then(a.seat.cmp(&b.seat)));
    let mut funds = balance
        .max(0.)
        .min(injuries.iter().map(|i| f64::from(i.quote)).sum());
    let mut level = injuries[0].missing;
    let mut rate = 0.;
    let mut wounds = 0.;
    for (i, injury) in injuries.iter().enumerate() {
        if injury.missing == 0. {
            wounds += injury.quote as f64;
            continue;
        }
        rate += injury.quote as f64 / injury.missing;
        let next = injuries.get(i + 1).map_or(0., |i| i.missing);
        let step = (level - next) * rate;
        if funds < step {
            level -= funds / rate;
            funds = 0.;
            break;
        }
        funds -= step;
        level = next;
    }
    for i in injuries {
        let fraction = if i.missing > 0. {
            (1. - level / i.missing).max(0.)
        } else if wounds > 0. {
            (funds / wounds).min(1.)
        } else {
            0.
        };
        i.cost = fraction * i.quote as f64;
    }
}

#[cfg(lich_reference)]
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_heal_all(injuries: *mut Injury, n: usize, balance: f64) {
    if n != 0 {
        // SAFETY: the caller exclusively lends the vector until grants start.
        allocate(
            unsafe { std::slice::from_raw_parts_mut(injuries, n) },
            balance,
        );
    }
}

#[cfg(test)]
mod shop_tests {
    use super::*;

    #[test]
    fn mod_prices_respect_the_half_unit_threshold() {
        for (price, expected) in [(0.5_f64.next_down(), 0), (0.5, 1), (0.5_f64.next_up(), 1)] {
            assert_eq!(stat_price(0, price, 0., 0.), expected);
            assert_eq!(recruit_price(0, price, 1.), expected);
        }
    }

    #[test]
    fn larger_chests_are_rare_and_gain_from_luck() {
        let mut start = [0; 6];
        let mut best = [0; 6];
        for roll in 0..10_000 {
            let n = chest_roll(6, roll);
            let m = chest_roll(50, roll);
            assert!(m >= n);
            start[n] += 1;
            best[m] += 1;
        }
        assert_eq!(start, [0, 9150, 0, 750, 0, 100]);
        assert_eq!(best, [0, 7786, 0, 1850, 0, 364]);
    }

    #[test]
    fn luck_and_passive_stealth_are_rank_sensitive() {
        for rank in 0..=50 {
            let count = 1 + [6, 20, 40].iter().filter(|&&at| rank >= at).count() as i32;
            assert_eq!(reward_choices(rank), count);
            assert_eq!(PASSIVE_STEALTH.total(rank) * 2., STEALTH.total(rank));
        }
    }

    #[test]
    fn rarity_uses_the_price_and_sales_are_not_xp_rewards() {
        for (price, rarity) in [(400, 0), (800, 1), (1000, 2), (1900, 3), (3000, 4)] {
            assert_eq!(weapon_rarity(price), rarity);
        }
        assert_eq!(held_sale_price(1250), 313.);
        assert_eq!(held_sale_price(1900), 475.);
        assert_eq!(floor_sale_price(1901.), 191.);
        assert_eq!(floor_sale_price(3000.), 300.);
        assert_eq!(16. * EARNED_XP, 20.);
    }
}
