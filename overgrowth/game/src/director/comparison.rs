//! Cross-check the production purchase functions without C++ ABI shims.
//! The reference records inputs alongside its decisions, so the RNG library
//! used for test case generation cannot affect the comparison.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use std::io::Read;

#[test]
#[ignore = "Run overgrowth/director_check.py with an Overdone checkout"]
fn overdone_trace() {
    let path = std::env::var_os("LICH_DIRECTOR_TRACE").expect("Run overgrowth/director_check.py");
    let trace = std::fs::read(path).unwrap();
    let mut input = trace.as_slice();
    macro_rules! read {
        ($t:ty) => {{
            let mut word = [0; size_of::<$t>()];
            input.read_exact(&mut word).unwrap();
            <$t>::from_ne_bytes(word)
        }};
    }
    for i in 0..32768 {
        macro_rules! check {
            ($value:expr) => {{
                let value = $value;
                let bytes = value.to_ne_bytes();
                assert_eq!(
                    input.split_off(..bytes.len()).unwrap(),
                    bytes,
                    "sample {i}, {} = {:?}",
                    stringify!($value),
                    value
                );
            }};
        }
        macro_rules! compare_factors {
            ($value:expr) => {{
                let f = $value;
                check!(f.vitality);
                check!(f.damage);
                check!(f.armor);
                check!(f.ai);
            }};
        }
        macro_rules! compare_equipment {
            ($value:expr) => {{
                let p = $value;
                check!(p.armor_regions);
                check!(p.weapon);
            }};
        }
        let seed = read!(u32);
        let reserved = read!(i32);
        let pressure = read!(f32);
        let humans = read!(i32);
        let bots = read!(i32);
        let prices = read!(i32);
        let slot = read!(i32);
        let count = read!(i32);
        let boss = i & 16 != 0;
        let strength = i / 32 % 5;
        let mut sample = Sample {
            humans,
            bots,
            pressure,
            ..Default::default()
        };
        sample.set_rates(prices);
        let extra = extra_party(humans, bots);
        check!(extra);
        check!(party_size(humans, bots));
        let recruitment = lich_encounter_budget(&sample, count, boss, strength, seed, i, slot);
        check!(recruitment.recruits);
        check!(recruitment.remaining);
        let budget = credits(&sample);
        let mask = options(&sample);
        let purchase = buy(budget, mask, seed, prices);
        check!(budget);
        check!(mask);
        check!(purchase);
        check!(cost(purchase, prices));
        compare_factors!(factors(purchase as i32));
        compare_equipment!(equipment(purchase as i32, seed, reserved));
        check!(pieces(reserved));
        let quality = 0.32 * f64::from(full_rank(purchase, PROTECTION));
        check!(armor_tier(seed, slot as u32, quality));
        check!(extra_seed(seed, reserved as u32, i - 2, slot));
        check!(anchor(0.75, 0.2, 0.1, 1., pressure, extra, 2., 0.6));
        if i % 8 == i / 8 % 8 {
            let battery = read!(i32);
            let wave = read!(i32);
            let total = read!(i32);
            let bonus = read!(i32);
            let budget = (survival::lich_wave_budget(battery, wave, total) + bonus).max(1);
            check!(budget);
            let request = WaveRequest {
                seed: seed as i32,
                battery,
                wave,
                budget,
                options: mask,
                prices,
            };
            let rows = survival::plan(request);
            check!(rows.len() as i32);
            for unit in rows {
                check!(unit.kind);
                check!(unit.item);
                check!(from_words(unit.upgrades, unit.drills));
                check!(unit.squad);
            }
        }
    }
    assert!(input.is_empty(), "unread reference decisions");
}
