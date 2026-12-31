//! Deterministic encounter shop shared by level scripts, including Survival.
//! Each team runs the same optimizer against its own roster and wave index.
//! Only the script layer creates actors, changes tags or awards progression.
#![cfg_attr(not(lich_reference), forbid(unsafe_code))]
use super::{WaveRaider as Raider, WaveRequest as Request, cost, mix, rates};
const ESCORT_COST: usize = 2;
const SPECIES: [usize; 6] = [2, 1, 2, 5, 11, 22];
const ITEMS: [usize; 4] = [1, 3, 5, 9];
pub(crate) extern "C" fn unit_price(kind: i32, item: i32, prices: i32) -> i32 {
    let Some(&base) = SPECIES.get(kind as usize) else {
        return -1;
    };
    let unit = if kind == 1 {
        1
    } else {
        rates::tier(base as i32, rates::get(prices, rates::SPECIES))
    };
    if item == -1 || unit < 0 {
        return unit;
    }
    let Some(&base) = ITEMS.get(item as usize) else {
        return -1;
    };
    let weapon = rates::tier(base as i32, rates::get(prices, rates::WEAPONS));
    if kind == 5 || weapon < 0 {
        -1
    } else {
        unit + weapon
    }
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_waves(battery: i32) -> i32 {
    battery.max(1).ilog2().min(6) as i32 + 1
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_wave_budget(battery: i32, wave: i32, total: i32) -> i32 {
    let base = battery.max(1) as i64;
    let step = 1 + ((base - 1) / 10).min(3);
    let extra = if total > 0 {
        total
    } else {
        lich_waves(battery)
    } as i64
        - 1;
    let growth = 4 * (base - 11).max(0);
    (base + growth - extra + (wave as i64 - 1) * step).clamp(1, i32::MAX as i64) as i32
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_crowding(planned: i32, rate: i32, battery: i32) -> i32 {
    rates::crowding(planned, rate, battery)
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_wave_seed(seed: i32, battery: i32, wave: i32) -> u32 {
    mix(mix(mix(seed as u32).wrapping_add(battery as u32)).wrapping_add(wave as u32))
}
#[derive(Clone, Copy)]
struct Offer {
    raider: Raider,
    price: usize,
    weight: u32,
}
fn offers(r: Request, state: u32, budget: usize, ceiling: i32) -> Vec<Offer> {
    let mut stock = Vec::new();
    let armed = r.battery >= 4;
    let maximum = if rates::get(r.prices, rates::COUNT) == 0 {
        budget
    } else {
        12
    };
    for kind in 0..SPECIES.len() {
        if kind == 2
            || (kind == 3 && !armed)
            || (kind == 4 && r.battery < 8)
            || (kind == 5 && r.battery < 16)
        {
            continue;
        }
        for item in -1..ITEMS.len() as i32 {
            if item >= 0 && (!armed || kind == 5) {
                break;
            }
            let price = unit_price(kind as i32, item, r.prices) as usize;
            if price > budget {
                continue;
            }
            let raider = Raider {
                kind: kind as i32,
                item,
                upgrades: 0,
                drills: 0,
                squad: -1,
            };
            stock.push(Offer {
                raider,
                price,
                weight: if item < 0 { 6 } else { 1 },
            });
            let mut mask = r.options;
            if item >= 0 || kind == 5 || !armed {
                mask &= !(1 << 4);
            }
            let remaining = budget - price;
            if mask == 0 || remaining == 0 {
                continue;
            }
            let mut seen = [0; 5];
            for (idx, points) in [1, 2, 4, 7, maximum].into_iter().enumerate() {
                let allowance = remaining.min(points);
                let seed = mix(state
                    .wrapping_add((kind as i32 * 31 + item + 1) as u32)
                    .wrapping_add(idx as u32));
                let plan = super::purchase(allowance as i32, mask, seed, r.prices, ceiling);
                if !seen.contains(&plan) {
                    seen[idx] = plan;
                    stock.push(Offer {
                        raider: Raider {
                            upgrades: plan as i32,
                            drills: i32::from(super::drills(plan)),
                            ..raider
                        },
                        price: price + cost(plan, r.prices) as usize,
                        weight: if item < 0 { 3 } else { 1 },
                    });
                }
                if allowance == remaining {
                    break;
                }
            }
            // Include promotion-only offers alongside mixed purchases.
            // A Gentle Insane promotion exceeds the normal sample cap.
            if mask & (1 << super::ARCHETYPE) != 0 {
                for rank in 1..=ceiling.min(super::INSANE) {
                    let plan = i64::from(rank) << super::shift(super::ARCHETYPE);
                    let charge = cost(plan, r.prices);
                    if charge < 0 || charge as usize > remaining {
                        break;
                    }
                    if !seen.contains(&plan) {
                        stock.push(Offer {
                            raider: Raider {
                                upgrades: plan as i32,
                                ..raider
                            },
                            price: price + charge as usize,
                            weight: if item < 0 { 2 } else { 1 },
                        });
                    }
                }
            }
        }
    }
    stock
}
pub(crate) fn plan(r: Request) -> Vec<Raider> {
    plan_with_ceiling(r, super::FIXED)
}
pub(crate) fn plan_with_ceiling(r: Request, ceiling: i32) -> Vec<Raider> {
    if r.budget < 1 || (r.prices != -1 && !rates::valid(r.prices)) {
        return Vec::new();
    }
    let mut budget = r.budget as usize;
    let count = rates::get(r.prices, rates::COUNT);
    let mut state = lich_wave_seed(r.seed, r.battery, r.wave).wrapping_add(1);
    let stock = offers(r, state, budget, ceiling);
    let mut prices: Vec<_> = stock.iter().map(|o| o.price).collect();
    prices.sort_unstable();
    prices.dedup();
    // Score each distinct price once per recruit. Loadouts that differ in
    // appearance or attributes often tie. The random draw still walks the
    // original offer order and uses each offer's own weight.
    let max_price = *prices.last().expect("every wave can afford a mouse");
    let mut eligible = vec![false; max_price + 1];
    // Never allocate a table the size of a save's budget. Even an
    // untrained rat pays one point plus the current crowding surcharge.
    let mut surcharge = Vec::new();
    let mut left = budget;
    while left > 0 {
        let extra = lich_crowding(surcharge.len() as i32, count, r.battery) as usize;
        if extra >= left {
            break;
        }
        surcharge.push(extra);
        left -= 1 + extra;
    }
    // Row n lists the best item spend for exactly n fighters at each
    // price. Crowding is added at the actual position in the formation.
    let mut payable = vec![vec![0]];
    for n in 1..=surcharge.len() {
        let limit = budget.min(max_price * n);
        let prev = &payable[n - 1];
        let mut row = vec![0; limit + 1];
        for (points, best) in row.iter_mut().enumerate().skip(n) {
            for &price in &prices {
                if price > points - n + 1 {
                    break;
                }
                *best = (*best).max(price + prev[(points - price).min(prev.len() - 1)]);
                if *best == points {
                    break;
                }
            }
        }
        payable.push(row);
    }
    let spend = |first, points| {
        let mut best = 0usize;
        let mut charges = 0;
        for (i, extra) in surcharge[first..].iter().enumerate() {
            let n = i + 1;
            if extra + charges + n > points {
                break;
            }
            charges += extra;
            let row = &payable[n];
            best = best.max(charges + row[(points - charges).min(row.len() - 1)]);
            if best == points {
                break;
            }
        }
        best
    };
    let mut next = || {
        state = state.wrapping_add(0x9e3779b9);
        mix(state)
    };
    let mut roster = Vec::<Raider>::with_capacity(surcharge.len());
    for (i, &extra) in surcharge.iter().enumerate() {
        let mut target = spend(i, budget);
        if target == 0 {
            break;
        }
        let mut join = -1;
        if r.battery >= 6 && i > 0 && budget > ESCORT_COST {
            let after = spend(i, budget - ESCORT_COST);
            if after > 0 && after + ESCORT_COST >= target && next().is_multiple_of(3) {
                let prior = roster[i - 1].squad;
                join = if prior < 0 { i as i32 - 1 } else { prior };
                target = after;
                budget -= ESCORT_COST;
            }
        }
        for &price in &prices {
            let charge = price + extra;
            eligible[price] = charge <= budget && charge + spend(i + 1, budget - charge) == target;
        }
        let mut candidates = stock.iter().filter(|o| eligible[o.price]);
        let weight: u32 = candidates.clone().map(|o| o.weight).sum();
        if weight == 0 {
            break;
        }
        let mut draw = next() % weight;
        let Some(chosen) = candidates.find(|o| {
            if draw < o.weight {
                return true;
            }
            draw -= o.weight;
            false
        }) else {
            break;
        };
        let mut actor = chosen.raider;
        if actor.kind == 0 && next() & 1 != 0 {
            actor.kind = 2
        }
        if join >= 0 {
            roster[i - 1].squad = join;
            actor.squad = join;
        }
        roster.push(actor);
        budget -= chosen.price + extra;
    }
    roster
}
// On defeat, a cancelled formation must not grant a wave. The host can
// observe the last knockout and elimination in the same 200 ms poll.
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_defeated_clear(remaining: u32, knocked_out: u32) -> bool {
    remaining > 0 && remaining == knocked_out
}
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Survival",
        one_mouse_and_no_early_armament,
        layouts_fill_the_budget_and_are_reproducible,
        midgame_fields_a_full_formation_and_spends_on_coordination,
        no_phantom_clears_from_despawning_or_an_empty_team,
    );
    use super::*;
    /// The Overdone CampaignDifficulty test uses the same quote and row order.
    #[cfg(test)]
    #[test]
    fn native_shop_parity() {
        let mut digest = 0_u64;
        let mut word = |v: i32| {
            digest = digest.wrapping_mul(1_000_003).wrapping_add(v as u32 as u64);
        };
        for battery in [1, 2, 3, 4, 6, 11, 15, 16, 34, 64, 90] {
            for wave in 1..=lich_waves(battery) {
                for rate in 0..=4 {
                    let prices = rates::pack([rate, rate, rate, rate, rate, rate, 0, rate]);
                    for options in [0, 31, 3968, 4095, 8191] {
                        let ceiling = if options == 8191 {
                            super::super::INSANE
                        } else {
                            super::super::FIXED
                        };
                        for credits in [-4, 0, 7] {
                            let seed = -257 * wave + battery * rate + credits;
                            let total = lich_waves(battery) + i32::from(credits > 0);
                            let budget = (lich_wave_budget(battery, wave, total) + credits).max(1);
                            let units = plan_with_ceiling(
                                Request {
                                    seed,
                                    battery,
                                    wave,
                                    budget,
                                    options,
                                    prices,
                                },
                                ceiling,
                            );
                            word(budget);
                            word(units.len() as i32);
                            for u in units {
                                for field in [u.kind, u.item, u.upgrades, u.squad, u.drills] {
                                    word(field);
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(digest, 14_660_062_245_134_947_124);
    }

    fn request(battery: i32) -> Request {
        Request {
            seed: -231,
            battery,
            wave: 1,
            budget: lich_wave_budget(battery, 1, 0),
            options: 4095,
            prices: -1,
        }
    }
    #[test]
    fn full_promotion_can_cost_more_than_a_random_basket() {
        let r = Request {
            prices: rates::pack([2, 2, 2, 2, 2, 2, 0, 1]),
            options: (1 << 13) - 1,
            budget: 73,
            ..request(12)
        };
        assert!(
            offers(r, 23, 73, super::super::INSANE)
                .iter()
                .any(|o| { o.price == 73 && o.raider.upgrades >> 28 == super::super::INSANE })
        );
    }

    #[cfg_attr(test, test)]
    fn one_mouse_and_no_early_armament() {
        assert_eq!(
            plan(request(1)),
            [Raider {
                kind: 1,
                item: -1,
                upgrades: 0,
                drills: 0,
                squad: -1,
            }]
        );
        for seed in -24..24 {
            for n in 1..=3 {
                for r in plan(Request {
                    seed,
                    budget: 50,
                    ..request(n)
                }) {
                    assert!(r.kind <= 2 && r.item < 0 && (r.upgrades & (15 << 16)) == 0);
                }
            }
        }
    }
    #[cfg_attr(test, test)]
    fn layouts_fill_the_budget_and_are_reproducible() {
        for battery in [1, 2, 3, 4, 8, 11, 16, 31, 64, 80] {
            for rate in 0..=4 {
                let wave = lich_waves(battery);
                let request = Request {
                    wave,
                    budget: lich_wave_budget(battery, wave, 0),
                    prices: rates::pack([rate, rate, rate, rate, rate, rate, 0, 0]),
                    ..request(battery)
                };
                let r = plan(request);
                assert_eq!(r, plan(request));
                let mut points = request.budget;
                for (i, actor) in r.iter().enumerate() {
                    let unit = unit_price(actor.kind, actor.item, request.prices);
                    let upgrades = cost(
                        crate::director::from_words(actor.upgrades, actor.drills),
                        request.prices,
                    );
                    assert!(unit >= 1 && upgrades >= 0);
                    points -= unit + upgrades + lich_crowding(i as i32, rate, battery);
                    if actor.squad >= 0 && actor.squad != i as i32 {
                        assert!(i > actor.squad as usize);
                        assert_eq!(r[i - 1].squad, actor.squad);
                        points -= ESCORT_COST as i32;
                    }
                }
                assert!(points >= 0 && points <= lich_crowding(r.len() as i32, rate, battery));
            }
        }
    }
    #[cfg_attr(test, test)]
    fn midgame_fields_a_full_formation_and_spends_on_coordination() {
        assert_eq!(lich_crowding(4, 2, 11), 15);
        assert_eq!(lich_crowding(4, 4, 11), 3);
        assert_eq!(lich_crowding(12, 2, 34), 7);
        let mut largest = 0;
        let mut squads = 0;
        let mut smallest = usize::MAX;
        let mut total = 0;
        for seed in 0..128 {
            let plan = plan(Request {
                wave: 1 + seed % 6,
                budget: lich_wave_budget(34, 1 + seed % 6, 0),
                seed,
                options: if seed % 3 == 0 { 0 } else { 127 },
                ..request(34)
            });
            largest = largest.max(plan.len());
            smallest = smallest.min(plan.len());
            total += plan.len();
            squads += plan.iter().filter(|r| r.squad >= 0).count();
            for (i, r) in plan.iter().enumerate() {
                if r.squad == i as i32 {
                    assert_eq!(plan[i + 1].squad, r.squad);
                }
            }
        }
        assert!(largest > 10 && squads > 0);
        assert!(total >= 128 * 10);
        // Later waves can pass both previous limits. Availability is
        // determined by what the budget can actually pay.
        let late = plan(Request {
            budget: lich_wave_budget(120, 7, 0),
            prices: rates::pack([2, 2, 2, 2, 4, 2, 0, 0]),
            wave: 7,
            ..request(120)
        });
        assert!(late.len() > 20);
        assert_eq!(lich_crowding(i32::MAX, 1, 1), i32::MAX);
        assert_eq!(lich_wave_budget(i32::MAX, 1, 0), i32::MAX);
        println!("battery 34, 128 waves: {smallest}..{largest}, total {total}, grouped {squads}");
    }

    #[cfg_attr(test, test)]
    fn no_phantom_clears_from_despawning_or_an_empty_team() {
        assert!(!lich_defeated_clear(0, 0));
        assert!(!lich_defeated_clear(3, 2));
        assert!(lich_defeated_clear(3, 3));
    }
}
