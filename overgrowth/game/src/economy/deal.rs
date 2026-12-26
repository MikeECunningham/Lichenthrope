//! Roll the eligible progression cards from the match's checkpointed MT stream.
//! SPDX-License-Identifier: Apache-2.0

#[cfg(lich_reference)]
use crate::economy::reward_chance;
use crate::economy::reward_ratio;
use crate::random::Twister;

struct Tier {
    price: f64,
    cards: Vec<usize>,
}

// Preserve the order inside each price tier, including swap-removal. C++'s
// discrete distribution skips the probability draw for a single tier.
fn deal(prices: &[f64], budget: f64, automatic: bool, random: &mut Twister) -> Vec<usize> {
    let mut indices: Vec<_> = (0..prices.len())
        .filter(|&i| prices[i].is_finite())
        .collect();
    indices.sort_by(|&i, &j| prices[i].total_cmp(&prices[j]));
    let mut tiers: Vec<_> = indices
        .chunk_by(|&a, &b| prices[a] == prices[b])
        .map(|group| Tier {
            price: prices[group[0]],
            cards: group.to_vec(),
        })
        .collect();
    let mut order = Vec::with_capacity(indices.len());
    let mut weights = Vec::with_capacity(tiers.len());
    while !tiers.is_empty() {
        // Rebase on the cheapest remaining tier, even after underflow.
        let tier = if tiers.len() == 1 {
            0
        } else {
            weights.clear();
            weights.push(1.);
            let mut weight = 1.;
            for pair in tiers.windows(2) {
                weight *= reward_ratio(pair[1].price - pair[0].price, budget);
                weights.push(weight);
            }
            let total: f64 = weights.iter().sum();
            let p = random.probability();
            let mut cumulative = 0.;
            weights
                .iter()
                .position(|&w| {
                    cumulative += w / total;
                    cumulative >= p
                })
                .unwrap_or(tiers.len() - 1)
        };
        let cards = &mut tiers[tier].cards;
        let selection = random.index(cards.len() as u32);
        order.push(cards.swap_remove(selection));
        if automatic {
            break;
        }
        if cards.is_empty() {
            tiers.remove(tier);
        }
    }
    order
}
#[cfg(lich_reference)]
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_deal(
    prices: *const f64,
    n: usize,
    budget: f64,
    automatic: bool,
    random: &mut Twister,
    out: *mut usize,
) -> usize {
    if n == 0 || n > u32::MAX as usize {
        return 0;
    }
    // SAFETY: input and output are distinct vectors, each with n entries.
    let result = deal(
        unsafe { std::slice::from_raw_parts(prices, n) },
        budget,
        automatic,
        random,
    );
    unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), out, result.len()) };
    result.len()
}
#[cfg(lich_reference)]
#[unsafe(export_name = "lich_reward_roll")]
extern "C" fn reward_roll(luck: i32, random: &mut Twister) -> bool {
    random.probability() < reward_chance(luck)
}
#[cfg(lich_reference)]
#[unsafe(export_name = "lich_reward_winner")]
extern "C" fn reward_winner(count: u32, random: &mut Twister) -> usize {
    if count == 0 { 0 } else { random.index(count) }
}

// Lock one complete transaction. The game computes Luck and the list of
// eligible upgrades before borrowing the stream, so no script executes
// while the generator is held.
pub(crate) fn session_deal(prices: &[f64], budget: f64, automatic: bool) -> Vec<usize> {
    if prices.is_empty() || prices.len() > u32::MAX as usize {
        return Vec::new();
    }
    crate::random::games::rewards(|random| deal(prices, budget, automatic, random))
}

#[cfg(lich_reference)]
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_session_deal(
    prices: *const f64,
    n: usize,
    budget: f64,
    automatic: bool,
    out: *mut usize,
) -> usize {
    crate::random::games::rewards(|random| unsafe {
        lich_deal(prices, n, budget, automatic, random, out)
    })
}
#[cfg(lich_reference)]
#[unsafe(export_name = "lich_session_reward_roll")]
pub(crate) extern "C" fn session_reward_roll(luck: i32) -> bool {
    crate::random::games::rewards(|random| reward_roll(luck, random))
}
#[cfg(lich_reference)]
#[unsafe(export_name = "lich_session_reward_winner")]
pub(crate) extern "C" fn session_reward_winner(count: u32) -> usize {
    crate::random::games::rewards(|random| reward_winner(count, random))
}

pub use tests::CHECKS;
mod tests {
    use crate::economy::{
        Injury, MAX_XP, Wallet, allocate, commit, earn, heal_price, lose, reward_budget,
    };
    crate::diagnostics::suite!(
        "FriendlyProgression",
        complete_hands_and_following_rng_word_match_the_game,
        pooled_first_then_bank_and_commits_are_idempotent,
        team_healing_prioritizes_revival_then_levels_out,
        fractional_quotes_never_spend_more_than_available,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn complete_hands_and_following_rng_word_match_the_game() {
        // Recorded with the checkout's original DealReward loop and mt19937,
        // including equal-price swap removal and a tier that underflows.
        let expected: [[usize; 13]; 16] = [
            [10, 5, 7, 1, 3, 0, 9, 6, 11, 2, 4, 8, 3576074995],
            [7, 9, 3, 10, 5, 1, 2, 0, 6, 4, 11, 8, 1392175012],
            [5, 7, 6, 10, 0, 1, 9, 3, 2, 11, 4, 8, 4245033284],
            [5, 7, 3, 1, 10, 9, 11, 2, 6, 0, 4, 8, 4174471984],
            [1, 5, 7, 10, 3, 9, 0, 11, 6, 2, 4, 8, 432233301],
            [9, 10, 1, 5, 7, 3, 11, 0, 6, 2, 4, 8, 863542364],
            [6, 3, 9, 7, 10, 1, 0, 5, 11, 4, 2, 8, 842834909],
            [7, 5, 10, 3, 9, 1, 0, 6, 4, 11, 2, 8, 1547820203],
            [3, 5, 7, 10, 1, 9, 6, 0, 2, 11, 4, 8, 2474051762],
            [5, 10, 7, 1, 6, 9, 0, 11, 3, 2, 4, 8, 3791347639],
            [7, 3, 1, 11, 2, 5, 9, 4, 6, 10, 0, 8, 1482999202],
            [5, 7, 3, 10, 9, 6, 0, 11, 1, 4, 2, 8, 3306317916],
            [10, 7, 1, 9, 5, 3, 6, 0, 11, 2, 4, 8, 2104043380],
            [5, 3, 7, 4, 1, 10, 11, 0, 6, 2, 9, 8, 385367630],
            [7, 3, 9, 5, 11, 6, 1, 0, 10, 2, 4, 8, 3425636399],
            [10, 3, 5, 1, 7, 11, 9, 0, 6, 2, 4, 8, 3508956127],
        ];
        let mut reference = expected.iter();
        for seed in [0, 57, 81111, u32::MAX] {
            let mut rng = Twister::seeded(seed);
            for luck in [0, 7, 20, 50] {
                let prices = [
                    250., 15., 320., 100., 500., 15., 250., 19., 10000000., 102., 15., 300.,
                ];
                let mut bot = rng.clone();
                let budget = reward_budget(luck, 2400.);
                let mut hand = deal(&prices, budget, false, &mut rng);
                assert_eq!(deal(&prices, budget, true, &mut bot), &hand[..1]);
                hand.push(crate::random::lich_mt_draw(&mut rng) as usize);
                assert_eq!(&hand[..], reference.next().unwrap());
            }
        }
    }

    #[cfg_attr(test, test)]
    fn pooled_first_then_bank_and_commits_are_idempotent() {
        let mut w = Wallet {
            held: 300.,
            pooled: 50.,
            ..Default::default()
        };
        lose(&mut w, 75., true);
        assert_eq!((w.held, w.pooled), (275., 0.));
        lose(&mut w, 50., false);
        earn(&mut w, f64::INFINITY, true);
        earn(&mut w, 0.875, false);
        commit(&mut w);
        commit(&mut w);
        assert_eq!(
            (w.held, w.pooled, w.commit_amount, w.serial),
            (275.875, 0., 0.875, 1)
        );
        earn(&mut w, MAX_XP, true);
        assert_eq!(w.held, MAX_XP);
    }
    fn injury(seat: u32, missing: f64) -> Injury {
        Injury {
            seat,
            missing,
            quote: heal_price(missing as f32, true, 100),
            cost: 0.,
        }
    }
    #[cfg_attr(test, test)]
    fn team_healing_prioritizes_revival_then_levels_out() {
        let mut team = [injury(4, 0.5), injury(3, 1.), injury(1, 1.), injury(2, 0.)];
        allocate(&mut team, 50.);
        assert_eq!(
            team.map(|i| (i.seat, i.cost)),
            [(1, 25.), (3, 25.), (4, 0.), (2, 0.)]
        );
        allocate(&mut team, 175.);
        assert_eq!(team.map(|i| i.cost), [75., 75., 25., 0.]);
        allocate(&mut team, 300.);
        assert_eq!(team.map(|i| i.cost), [100., 100., 50., 1.]);
    }
    #[cfg_attr(test, test)]
    fn fractional_quotes_never_spend_more_than_available() {
        for cents in 0..2500 {
            let balance = cents as f64 / 100.;
            let mut team = [
                injury(9, 0.122),
                injury(8, 0.025),
                injury(7, 0.033),
                injury(0, 0.),
            ];
            allocate(&mut team, balance);
            let sum: f64 = team.iter().map(|i| i.cost).sum();
            let total: f64 = team.iter().map(|i| i.quote as f64).sum();
            assert!((sum - total.min(balance)).abs() < 1e-10);
        }
    }
}
