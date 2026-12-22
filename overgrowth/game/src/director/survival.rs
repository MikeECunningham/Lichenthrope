//! Seeded Survival formations, ported from og-online-survival's survival.as.
//! Each team runs the same optimizer against its own roster and wave index.
//! Only the script layer creates actors, changes tags or awards progression.
#![cfg_attr(not(lich_reference), forbid(unsafe_code))]
use super::{WaveRaider as Raider, WaveRequest as Request, buy, cost, mix};
const ESCORT_COST: usize = 2;
const SPECIES: [usize; 6] = [2, 1, 2, 5, 11, 22];
const ITEMS: [usize; 4] = [1, 3, 5, 9];
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_waves(battery: i32) -> i32 {
    battery.max(1).ilog2().min(6) as i32 + 1
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_wave_budget(
    battery: i32,
    wave: i32,
    members: i32,
    total: i32,
) -> i32 {
    let base = battery.max(1) as i64;
    let step = 1 + ((base - 1) / 10).min(3);
    let extra = if total > 0 {
        total
    } else {
        lich_waves(battery)
    } as i64
        - 1;
    let growth = 4 * (base - 11).max(0);
    (base + growth - extra + (wave as i64 - 1) * step + (members as i64 - 1).max(0) * base.min(4))
        .clamp(1, i32::MAX as i64) as i32
}
#[cfg_attr(lich_reference, unsafe(no_mangle))]
pub(crate) extern "C" fn lich_crowding(planned: i32, members: i32, battery: i32) -> i32 {
    // Interpolate between powers of two with one rounding at the end.
    let width = 23 + 3 * (battery.clamp(11, 34) - 11) as u128;
    let exponent = planned.max(0) as u128 * 23;
    if exponent / width >= 62 {
        return i32::MAX;
    }
    let power = 1u128 << (exponent / width);
    let price = (power - 1) * width + power * (exponent % width);
    price
        .div_ceil(width * members.max(1) as u128)
        .min(i32::MAX as u128) as i32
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
fn offers(r: Request, state: u32, budget: usize) -> Vec<Offer> {
    let mut stock = Vec::new();
    let armed = r.battery >= 4;
    for (kind, base) in SPECIES.into_iter().enumerate() {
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
            let price = base + if item < 0 { 0 } else { ITEMS[item as usize] };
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
            for (idx, points) in [1, 2, 4, 7, 12].into_iter().enumerate() {
                let allowance = remaining.min(points);
                let seed = mix(state
                    .wrapping_add((kind as i32 * 31 + item + 1) as u32)
                    .wrapping_add(idx as u32));
                let plan = buy(allowance as i32, mask, seed);
                if !seen.contains(&plan) {
                    seen[idx] = plan;
                    stock.push(Offer {
                        raider: Raider {
                            upgrades: plan as i32,
                            drills: i32::from(super::drills(plan)),
                            ..raider
                        },
                        price: price + cost(plan) as usize,
                        weight: if item < 0 { 3 } else { 1 },
                    });
                }
                if allowance == remaining {
                    break;
                }
            }
        }
    }
    stock
}
pub(crate) fn plan(mut r: Request) -> Vec<Raider> {
    r.members = r.members.max(1);
    let mut budget = lich_wave_budget(r.battery, r.wave, r.members, r.total)
        .saturating_add(r.credits)
        .max(1) as usize;
    let mut state = lich_wave_seed(r.seed, r.battery, r.wave).wrapping_add(r.members as u32);
    let stock = offers(r, state, budget);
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
        let extra = lich_crowding(surcharge.len() as i32, r.members, r.battery) as usize;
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
    fn request(battery: i32) -> Request {
        Request {
            seed: -231,
            battery,
            wave: 1,
            members: 1,
            credits: 0,
            options: 4095,
            total: 0,
        }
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
                    members: 5,
                    credits: 20,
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
            for members in [1, 2, 4, 9, 12] {
                let wave = lich_waves(battery);
                let request = Request {
                    wave,
                    members,
                    ..request(battery)
                };
                let r = plan(request);
                assert_eq!(r, plan(request));
                let mut points = lich_wave_budget(battery, wave, members, 0);
                for (i, actor) in r.iter().enumerate() {
                    points -= SPECIES[actor.kind as usize] as i32
                        + cost(crate::director::from_words(actor.upgrades, actor.drills))
                        + lich_crowding(i as i32, members, battery);
                    if actor.squad >= 0 && actor.squad != i as i32 {
                        assert!(i > actor.squad as usize);
                        assert_eq!(r[i - 1].squad, actor.squad);
                        points -= ESCORT_COST as i32;
                    }
                    if actor.item >= 0 {
                        points -= ITEMS[actor.item as usize] as i32
                    }
                }
                assert!(points >= 0 && points <= lich_crowding(r.len() as i32, members, battery));
            }
        }
    }
    #[cfg_attr(test, test)]
    fn midgame_fields_a_full_formation_and_spends_on_coordination() {
        assert_eq!(lich_crowding(4, 1, 11), 15);
        assert_eq!(lich_crowding(4, 9, 11), 2);
        assert_eq!(lich_crowding(12, 1, 34), 7);
        let mut largest = 0;
        let mut squads = 0;
        let mut smallest = usize::MAX;
        let mut total = 0;
        for seed in 0..128 {
            let plan = plan(Request {
                wave: 1 + seed % 6,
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
            members: 12,
            wave: 7,
            ..request(120)
        });
        assert!(late.len() > 20);
        assert_eq!(lich_crowding(i32::MAX, 1, 1), i32::MAX);
        assert_eq!(lich_wave_budget(i32::MAX, 1, 1, 0), i32::MAX);
        println!("battery 34, 128 waves: {smallest}..{largest}, total {total}, grouped {squads}");
    }

    #[cfg_attr(test, test)]
    fn no_phantom_clears_from_despawning_or_an_empty_team() {
        assert!(!lich_defeated_clear(0, 0));
        assert!(!lich_defeated_clear(3, 2));
        assert!(lich_defeated_clear(3, 3));
    }
}
