//! Boss rewards are immediate. Only their rotation and the last paid
//! milestone survive a normal save. The live receipt also follows rollback.
use super::*;
use crate::json::jsoncpp::Value;
use crate::view::tree::lookup::Key;
use std::collections::BTreeMap;

const PAGE_MS: f64 = 6000.;
const PAGE: usize = 5;
const MAX_PARTY: usize = 4096;

pub(super) unsafe fn enabled() -> bool {
    unsafe {
        ffi::online_is_survival_mode(ffi::online_instance())
            && levels::setting(b"og-online-survival.boss_frequency")
            && levels::setting(b"progression_boss_chests")
    }
}

pub(crate) unsafe extern "C" fn survival_boss_chest(team: i32, milestone: i32) {
    unsafe {
        if team <= 0
            || milestone <= 0
            || !ffi::online_is_hosting(ffi::online_instance())
            || !friendly_progression_enabled()
            || !enabled()
        {
            return;
        }
        let p = levels::group(team);
        let paid = p.add(state::TEAM_LAST_BOSS).cast::<i32>();
        if milestone <= paid.read() {
            return;
        }
        paid.write(milestone);
        let mut last = p.add(state::TEAM_CHEST_RECIPIENT).cast::<u32>().read();
        ffi::DIRTY.set(true);

        // A recruit can join during an award. Use one roster for this chest
        // but reacquire the seat and rebuild eligible upgrades on each draw.
        let roster = levels::members(team);
        let shared = levels::shared_choices();
        let mut counts = BTreeMap::new();
        let mut rows = Value::array();
        let mut award = |id| {
            let seat = friendly_progression_anonymous_namespace_seat(id);
            if !participating(seat) {
                return false;
            }
            let viewer = if shared {
                u32::MAX
            } else {
                levels::chooser(seat)
            };
            if !deal_reward(seat, Draw::Chest(&mut rows)) {
                return false;
            }
            *counts.entry(viewer).or_insert(0usize) += 1;
            true
        };
        for &id in &roster {
            let seat = friendly_progression_anonymous_namespace_seat(id);
            if !participating(seat) {
                continue;
            }
            let size = economy::chest_size(levels::luck(seat));
            for _ in 0..size {
                if !shared {
                    if !award(id) {
                        break;
                    }
                    continue;
                }
                let at = roster.partition_point(|x| *x <= last);
                let Some(&target) = roster[at..]
                    .iter()
                    .chain(&roster[..at])
                    .find(|&&x| award(x))
                else {
                    break;
                };
                last = target;
            }
            if shared {
                break;
            }
        }
        let p = levels::group(team);
        let pages = counts.into_values().max().unwrap_or(0).div_ceil(PAGE);
        p.add(state::TEAM_CHEST_RECIPIENT).cast::<u32>().write(last);
        *p.add(state::TEAM_CHEST).cast::<Value>() = rows;
        p.add(state::TEAM_CHEST_UNTIL)
            .cast::<f64>()
            .write(ffi::online_clock_ms() + PAGE_MS * pages as f64);
        ffi::map_clear(ffi::global_stats_cache());
        levels::requeue_exhausted();
    }
}

pub(super) unsafe fn write(p: Ptr, row: &mut Value, live: bool) {
    unsafe {
        let paid = p.add(state::TEAM_LAST_BOSS).cast::<i32>().read();
        if paid <= 0 {
            return;
        }
        *row.member(b"last_boss") = Value::integer(paid);
        *row.member(b"chest_recipient") = Value::unsigned(
            p.add(state::TEAM_CHEST_RECIPIENT)
                .cast::<u32>()
                .read()
                .into(),
        );
        if live {
            let left = p.add(state::TEAM_CHEST_UNTIL).cast::<f64>().read() - ffi::online_clock_ms();
            if left > 0. {
                *row.member(b"chest") = (*p.add(state::TEAM_CHEST).cast::<Value>()).clone();
                *row.member(b"chest_ms") = Value::real(left);
            }
        }
    }
}

fn receipt(row: &Value, paid: i32) -> Option<(Value, f64)> {
    let Some(list) = row.lookup(b"chest") else {
        return Some((Value::default(), 0.));
    };
    let left = row.field(b"chest_ms").number()?;
    let items = list.elements()?;
    if paid <= 0
        || items.len() > MAX_PARTY * PAGE
        || !(0. ..=PAGE_MS * MAX_PARTY as f64).contains(&left)
    {
        return None;
    }
    for item in items {
        item.field(b"player").uint()?;
        if item.field(b"label").bytes()?.len() > 192 || item.field(b"rarity").uint()? > 4 {
            return None;
        }
    }
    Some((list.clone(), left))
}

pub(super) unsafe fn read(p: Ptr, row: &Value) -> Option<()> {
    let paid = match row.lookup(b"last_boss") {
        Some(v) => i32::try_from(v.uint()?).ok()?,
        None => 0,
    };
    let last = match row.lookup(b"chest_recipient") {
        Some(v) => v.uint()?,
        None => u32::MAX,
    };
    let (items, left) = receipt(row, paid)?;
    unsafe {
        p.add(state::TEAM_LAST_BOSS).cast::<i32>().write(paid);
        p.add(state::TEAM_CHEST_RECIPIENT).cast::<u32>().write(last);
        *p.add(state::TEAM_CHEST).cast::<Value>() = items;
        p.add(state::TEAM_CHEST_UNTIL)
            .cast::<f64>()
            .write(if left > 0. {
                ffi::online_clock_ms() + left
            } else {
                0.
            });
    }
    Some(())
}

pub(super) unsafe fn notice(seat: Ptr, v: &mut Value) {
    unsafe {
        if !ffi::online_is_survival_mode(ffi::online_instance()) {
            return;
        }
        let mut team = friendly_progression_anonymous_namespace_shop_team(seat);
        let run = ffi::global_run();
        let Some(pair) = Key::Signed.pair(run.add(RUN_TEAMS), (&raw mut team).cast()) else {
            return;
        };
        let p = pair.add(PAIR_SECOND);
        let left = p.add(state::TEAM_CHEST_UNTIL).cast::<f64>().read() - ffi::online_clock_ms();
        if left <= 0. {
            return;
        }
        let Some(items) = (*p.add(state::TEAM_CHEST).cast::<Value>()).elements() else {
            return;
        };
        let buyer = seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
        let shared = levels::shared_choices();
        let cards: Vec<_> = items
            .filter_map(|item| {
                let mut id = item.field(b"player").uint()?;
                let pair = Key::Unsigned.pair(run.add(RUN_PLAYERS), (&raw mut id).cast())?;
                if !shared && !levels::handles(buyer, id, pair.add(PAIR_SECOND)) {
                    return None;
                }
                Some((id, item))
            })
            .collect();
        if cards.is_empty() {
            return;
        }
        let page = cards
            .len()
            .div_ceil(PAGE)
            .saturating_sub((left / PAGE_MS).ceil() as usize);
        *v.member(b"boss_chest_count") = Value::integer(cards.len() as i32);
        let mut display = Value::array();
        for (id, item) in cards.into_iter().skip(page * PAGE).take(PAGE) {
            let mut card = item.clone();
            let subject = friendly_progression_anonymous_namespace_seat(id);
            if buyer != id && !subject.is_null() {
                *card.member(b"recipient") =
                    Value::string(crate::text::bytes(subject.add(PLAYER_STATE_PLAYERNAME)));
            }
            display.push(card);
        }
        *v.member(b"boss_chest") = display;
    }
}
