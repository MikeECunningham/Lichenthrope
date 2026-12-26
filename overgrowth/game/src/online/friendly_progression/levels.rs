//! Levels and coins have separate lifetimes. Debit whole thresholds on earning
//! XP and defer the random draw until a player can see the next choice.
//! Only the visible hand, pending count and fixed-point balance enter a save.
use super::*;
use crate::json::jsoncpp::Value;
use crate::view::tree::{self, lookup::Key};

const LIMIT: i32 = 100_000;
const MAX_PARTY: i32 = 4096;
pub(super) const BASIC_GAIN: f64 = 0.0025;
pub(super) const STARTING_LUCK: i32 = 6;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
#[repr(C)]
pub(super) struct Meter {
    earned: i32,
    pending: i32,
    milli: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pace {
    Standard,
    Continuous,
}

impl Pace {
    fn target(self, earned: i32, players: i32) -> i64 {
        let price = match self {
            Self::Standard => 75 + 25 * i64::from(earned),
            Self::Continuous => 20 * (i64::from(earned) + 1),
        };
        price * i64::from(players.max(1)) * 1000
    }
}

impl Meter {
    fn cost(&self, count: i32, players: i32, pace: Pace) -> i64 {
        let first = pace.target(self.earned, players);
        let last = pace.target(self.earned + count - 1, players);
        (first + last) * i64::from(count) / 2
    }
    fn add(&mut self, mut amount: f64, players: i32, pace: Pace, kill: bool) -> i32 {
        if !amount.is_finite() || amount == 0. || self.earned >= LIMIT {
            return 0;
        }
        if kill && amount > 0. && pace == Pace::Continuous {
            // One point pays 20 kill XP. For a pooled party the opening
            // bounty covers the party target too. Hit XP still carries over.
            amount *= 2.;
            if self.earned == 0 {
                amount = amount.max(pace.target(0, players) as f64 / 1000.);
            }
        }
        let delta = (amount.clamp(-1e12, 1e12) * 1000.).round() as i64;
        self.milli = (self.milli + delta).max(0);
        if delta <= 0 || self.milli < pace.target(self.earned, players) {
            return 0;
        }
        let (mut lo, mut hi) = (1, LIMIT - self.earned);
        while lo < hi {
            let n = (lo + hi + 1) / 2;
            if self.cost(n, players, pace) <= self.milli {
                lo = n;
            } else {
                hi = n - 1;
            }
        }
        self.milli -= self.cost(lo, players, pace);
        self.earned += lo;
        self.pending += lo;
        if self.earned == LIMIT {
            self.milli = 0;
        }
        lo
    }

    pub(super) fn write(self, row: &mut Value) {
        *row.member(b"earned_levels") = Value::integer(self.earned);
        *row.member(b"pending_levels") = Value::integer(self.pending);
        *row.member(b"level_xp_milli") = Value::unsigned(self.milli as u64);
    }
    pub(super) fn read(row: &Value) -> Option<Self> {
        let earned = count(row, b"earned_levels")?;
        let pending = count(row, b"pending_levels")?;
        let milli = match row.lookup(b"level_xp_milli") {
            Some(v) => i64::try_from(v.uint64()?).ok()?,
            None => 0,
        };
        (earned <= LIMIT && pending <= earned && milli < Pace::Standard.target(earned, MAX_PARTY))
            .then_some(Self {
                earned,
                pending,
                milli,
            })
    }
}

fn count(row: &Value, key: &[u8]) -> Option<i32> {
    match row.lookup(key) {
        Some(v) => i32::try_from(v.uint()?).ok(),
        None => Some(0),
    }
}

// Account and team maps are owned by the current engine session. Their
// node types include Meter as a plain tail field. Accessors never let a
// reference survive a script callback, seat change, or map replacement.
pub(super) unsafe fn account(p: Ptr) -> *mut Meter {
    unsafe { p.add(state::ACCOUNT_LEVELS).cast() }
}
pub(super) unsafe fn pool(p: Ptr) -> *mut Meter {
    unsafe { p.add(state::TEAM_LEVELS).cast() }
}
unsafe fn player(mut id: u32) -> Ptr {
    unsafe { ffi::map_at_2(ffi::global_run().add(RUN_PLAYERS), (&raw mut id).cast()) }
}
pub(super) unsafe fn group(mut team: i32) -> Ptr {
    unsafe { ffi::map_at(ffi::global_run().add(RUN_TEAMS), (&raw mut team).cast()) }
}
pub(super) unsafe fn write_group(team: Ptr, row: &mut Value) {
    unsafe {
        (*pool(team)).write(row);
        *row.member(b"level_recipient") = Value::unsigned(
            team.add(state::TEAM_LEVEL_RECIPIENT)
                .cast::<u32>()
                .read()
                .into(),
        );
        *row.member(b"battery_cost") =
            Value::integer(team.add(state::TEAM_BATTERY_COST).cast::<i32>().read());
    }
}
pub(super) unsafe fn read_group(team: Ptr, row: &Value) -> Option<()> {
    let recipient = match row.lookup(b"level_recipient") {
        Some(v) => v.uint()?,
        None => u32::MAX,
    };
    unsafe {
        pool(team).write(Meter::read(row)?);
        team.add(state::TEAM_LEVEL_RECIPIENT)
            .cast::<u32>()
            .write(recipient);
        team.add(state::TEAM_BATTERY_COST)
            .cast::<i32>()
            .write(count(row, b"battery_cost")?);
    }
    Some(())
}
pub(super) unsafe fn setting(key: &[u8]) -> bool {
    unsafe { crate::online::lobby_settings::get(ffi::online_instance(), key) != 0 }
}
pub(super) unsafe fn enabled() -> bool {
    unsafe { setting(b"progression_levels") }
}
pub(super) unsafe fn continuous() -> bool {
    unsafe {
        ffi::online_is_survival_mode(ffi::online_instance())
            && setting(b"og-online-survival.continuous")
    }
}
unsafe fn current_pace() -> Pace {
    if unsafe { continuous() } {
        Pace::Continuous
    } else {
        Pace::Standard
    }
}
pub(super) unsafe fn campaign() -> bool {
    unsafe {
        let net = ffi::online_instance();
        ffi::online_is_campaign_play_mode(net)
            && !ffi::online_is_survival_mode(net)
            && !ffi::friendly_progression_anonymous_namespace_arena()
            && !ffi::online_is_competitive(net)
    }
}
pub(super) unsafe fn shop_mode() -> bool {
    unsafe {
        campaign()
            || ffi::friendly_progression_anonymous_namespace_arena()
            || ffi::online_is_survival_mode(ffi::online_instance())
    }
}
pub(super) unsafe fn shared_choices() -> bool {
    unsafe { enabled() && setting(b"progression_shared_choices") }
}
pub(super) unsafe fn shared_xp() -> bool {
    unsafe { shared_choices() || setting(b"progression_shared_xp") }
}
pub(super) unsafe fn members(team: i32) -> Vec<u32> {
    unsafe {
        let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let v = tmp.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_members(dst, team, true);
        });
        view::elements::<4>(v)
            .iter()
            .map(|p| p.cast::<u32>().read())
            .collect()
    }
}
pub(super) unsafe fn return_hand(team: i32) {
    unsafe {
        let bar = &mut *pool(group(team));
        bar.pending = (bar.pending + 1).min(bar.earned);
    }
}
pub(super) unsafe fn credit(seat: Ptr, amount: f64) {
    unsafe { credit_reward(seat, amount, false) }
}
pub(super) unsafe fn credit_reward(seat: Ptr, amount: f64, kill: bool) {
    unsafe {
        if !enabled() {
            return;
        }
        let pace = current_pace();
        let id = seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
        if shared_xp() {
            let team = ffi::friendly_progression_anonymous_namespace_shop_team(seat);
            let meter = pool(group(team));
            if shared_choices() {
                (*meter).add(amount, 1, pace, kill);
            } else {
                let seats = members(team);
                let gains = (*meter).add(amount, seats.len() as i32, pace, kill);
                if gains > 0 {
                    (*meter).pending = 0;
                    for recipient in seats {
                        let personal = &mut *account(player(recipient));
                        personal.earned = (*meter).earned;
                        personal.pending = (personal.pending + gains).min(personal.earned);
                    }
                }
            }
        } else {
            (*account(player(id))).add(amount, 1, pace, kill);
        }
        ffi::DIRTY.set(true);
    }
}
pub(super) unsafe fn luck(seat: Ptr) -> i32 {
    unsafe {
        let bonus = if shared_choices() {
            members(ffi::friendly_progression_anonymous_namespace_shop_team(
                seat,
            ))
            .into_iter()
            .map(|id| player_luck(ffi::friendly_progression_anonymous_namespace_seat(id)))
            .sum()
        } else {
            player_luck(seat)
        };
        (STARTING_LUCK + bonus).min(50)
    }
}
pub(crate) unsafe fn earned(mut id: u32) -> i32 {
    unsafe {
        if !enabled() {
            return 0;
        }
        if shared_xp() {
            let seat = ffi::friendly_progression_anonymous_namespace_seat(id);
            if seat.is_null() {
                return 0;
            }
            let mut team = ffi::friendly_progression_anonymous_namespace_shop_team(seat);
            Key::Signed
                .pair(ffi::global_run().add(RUN_TEAMS), (&raw mut team).cast())
                .map_or(0, |p| (*pool(p.add(PAIR_SECOND))).earned)
        } else {
            Key::Unsigned
                .pair(ffi::global_run().add(RUN_PLAYERS), (&raw mut id).cast())
                .map_or(0, |p| (*account(p.add(PAIR_SECOND))).earned)
        }
    }
}
// The grant remains on the bot. Only its human controller gets to choose.
// Resolve the assignment on the host and keep it in the existing owner slot,
// so clients never need to predict an escort target from local animation.
pub(super) unsafe fn chooser(seat: Ptr) -> u32 {
    unsafe {
        let id = seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
        if !seat.add(PLAYER_STATE_IS_BOT).cast::<bool>().read() {
            return id;
        }
        let team = friendly_progression_anonymous_namespace_shop_team(seat);
        let slot = player(id).add(ACCOUNT_BUILD + BUILD_OWNER).cast::<u32>();
        let old = slot.read();
        let owner = friendly_progression_anonymous_namespace_seat(old);
        if participating(owner)
            && !owner.add(PLAYER_STATE_IS_BOT).cast::<bool>().read()
            && friendly_progression_anonymous_namespace_shop_team(owner) == team
        {
            return old;
        }
        let mut humans = Vec::new();
        let mut prior_bots = 0usize;
        for ally in members(team) {
            let p = friendly_progression_anonymous_namespace_seat(ally);
            if p.add(PLAYER_STATE_IS_BOT).cast::<bool>().read() {
                prior_bots += usize::from(ally < id);
            } else {
                humans.push((ally, p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read()));
            }
        }
        let next = if humans.is_empty() {
            u32::MAX
        } else {
            let actor = friendly_progression_anonymous_namespace_actor(
                seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read(),
            );
            let escort = crate::calls::with_text(b"lobby_escort_player_id", |key| {
                if !actor.is_null()
                    && ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT))
                    && ffi::movement_object_as_has_var(actor, key)
                {
                    ffi::movement_object_as_get_int_var(actor, key)
                } else {
                    -1
                }
            });
            humans
                .iter()
                .find(|(_, avatar)| escort >= 0 && *avatar == escort)
                .unwrap_or(&humans[prior_bots % humans.len()])
                .0
        };
        if next != old {
            slot.write(next);
            ffi::DIRTY.set(true);
        }
        next
    }
}

pub(super) unsafe fn handles(buyer: u32, subject: u32, account: Ptr) -> bool {
    if buyer == subject {
        return true;
    }
    unsafe {
        if account
            .add(ACCOUNT_BUILD + BUILD_OWNER)
            .cast::<u32>()
            .read()
            != buyer
        {
            return false;
        }
        let bot = friendly_progression_anonymous_namespace_seat(subject);
        let player = friendly_progression_anonymous_namespace_seat(buyer);
        participating(bot)
            && bot.add(PLAYER_STATE_IS_BOT).cast::<bool>().read()
            && participating(player)
            && !player.add(PLAYER_STATE_IS_BOT).cast::<bool>().read()
            && friendly_progression_anonymous_namespace_shop_team(player)
                == friendly_progression_anonymous_namespace_shop_team(bot)
    }
}

pub(super) unsafe fn show_queue(buyer: Ptr, recipient: u32, row: &mut Value) {
    unsafe {
        let subject = friendly_progression_anonymous_namespace_seat(recipient);
        if subject.is_null() {
            return;
        }
        let actor = buyer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
        let shared = shared_choices();
        if shared || recipient != actor {
            *row.member(b"level_recipient") =
                Value::string(crate::text::bytes(subject.add(PLAYER_STATE_PLAYERNAME)));
        }
        *row.member(b"level_recipient_id") = Value::unsigned(recipient.into());
        let pending = if shared {
            let team = friendly_progression_anonymous_namespace_shop_team(subject);
            (*pool(group(team))).pending
        } else {
            let mut queued = 0;
            tree::visit(ffi::global_run().add(RUN_PLAYERS), |pair| {
                let a = pair.add(PAIR_SECOND);
                if handles(actor, pair.cast::<u32>().read(), a) {
                    queued += (*account(a)).pending;
                }
            });
            queued
        };
        *row.member(b"level_queue") = Value::integer(pending);
    }
}

thread_local! {
    pub(super) static ANCHOR: std::cell::RefCell<Value> = std::cell::RefCell::default();
}

pub(super) fn clear_anchor() {
    ANCHOR.replace(Value::default());
}

pub(super) unsafe fn anchor() {
    let mut snapshot = std::mem::MaybeUninit::<Value>::uninit();
    unsafe {
        friendly_progression_snapshot(snapshot.as_mut_ptr().cast(), false);
        ANCHOR.replace(snapshot.assume_init());
    }
}

pub(super) unsafe fn rewind() -> bool {
    let Some(mut snapshot) = ANCHOR.with_borrow(|v| v.is_object().then(|| v.clone())) else {
        return false;
    };
    unsafe {
        let generation = ffi::global_run().add(RUN_REWARD_GENERATION).cast::<u32>();
        let previous = generation.read();
        if !friendly_progression_restore((&raw mut snapshot).cast(), false) {
            return false;
        }
        generation.write(generation.read().max(previous));
        true
    }
}
pub(super) unsafe fn view(seat: Ptr, v: &mut Value) {
    unsafe {
        chests::notice(seat, v);
        *v.member(b"xp_enabled") = Value::boolean(enabled());
        if !enabled() {
            return;
        }
        let team = ffi::friendly_progression_anonymous_namespace_shop_team(seat);
        let id = seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
        let party = *pool(group(team));
        let personal = *account(player(id));
        let bar = if shared_xp() { party } else { personal };
        let n = if shared_xp() && !shared_choices() {
            members(team).len() as i32
        } else {
            1
        };
        *v.member(b"level") = Value::integer(bar.earned + 1);
        *v.member(b"level_xp") = Value::real(bar.milli as f64 / 1000.);
        *v.member(b"level_target") =
            Value::real(current_pace().target(bar.earned, n) as f64 / 1000.);
        *v.member(b"level_queue") = Value::integer(if shared_choices() {
            party.pending
        } else {
            personal.pending
        });
        *v.member(b"shared_choices") = Value::boolean(shared_choices());
    }
}

pub(super) unsafe fn cancel_choices() {
    unsafe {
        let run = ffi::global_run();
        view::tree::visit(run.add(RUN_PLAYERS), |p| {
            let a = p.add(PAIR_SECOND);
            ffi::map_clear_2(a.add(ACCOUNT_REWARD_HANDS));
            (*account(a)).pending = 0;
        });
        view::tree::visit(run.add(RUN_TEAMS), |p| {
            (*pool(p.add(PAIR_SECOND))).pending = 0;
        });
    }
}

// A chest or a purchase can invalidate every item in an outstanding
// hand, even its reserve. Return just those levels to the queue. Drawing
// stays in present(), never in a HUD query or during the chest itself.
pub(super) unsafe fn requeue_exhausted() {
    unsafe {
        if !enabled() {
            return;
        }
        let mut owners = Vec::new();
        tree::visit(ffi::global_run().add(RUN_PLAYERS), |pair| {
            if !tree::empty(pair.add(PAIR_SECOND).add(ACCOUNT_REWARD_HANDS)) {
                owners.push(pair.cast::<u32>().read());
            }
        });
        for id in owners {
            let seat = friendly_progression_anonymous_namespace_seat(id);
            if !participating(seat) {
                continue;
            }
            let pool = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let offers = pool.create(|dst| {
                friendly_progression_anonymous_namespace_reward_pool(dst, seat);
            });
            let available: std::collections::BTreeSet<Vec<u8>> = view::elements::<160>(offers)
                .iter()
                .map(|offer| {
                    let key = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let value = key.create(|dst| {
                        friendly_progression_anonymous_namespace_reward_key(dst, offer);
                    });
                    crate::text::bytes(value).to_vec()
                })
                .collect();
            let a = player(id);
            let mut exhausted = Vec::new();
            tree::visit(a.add(ACCOUNT_REWARD_HANDS), |entry| {
                let hand = entry.add(PAIR_SECOND_8);
                if !view::elements::<32>(hand.add(REWARD_HAND_ORDER))
                    .iter()
                    .any(|key| available.contains(crate::text::bytes(key)))
                {
                    exhausted.push((
                        entry.cast::<u32>().read(),
                        hand.add(REWARD_HAND_TEAM).cast::<i32>().read(),
                    ));
                }
            });
            for (generation, team) in exhausted {
                friendly_progression_anonymous_namespace_consume_reward(id, generation);
                if team > 0 {
                    return_hand(team);
                } else {
                    let bar = &mut *account(a);
                    bar.pending = (bar.pending + 1).min(bar.earned);
                }
                ffi::DIRTY.set(true);
            }
        }
    }
}

// Snapshot IDs before granting anything. Recruits, class changes and
// script hooks can change the roster during an award.
pub(super) unsafe fn present() {
    unsafe {
        let run = ffi::global_run();
        if !enabled()
            || *run.add(RUN_OPEN).cast::<bool>()
            || run.add(RUN_REWARD_GENERATION).cast::<u32>().read() == u32::MAX
        {
            return;
        }
        let shared = shared_choices();
        let mut ids = Vec::new();
        if *run.add(RUN_RESTRICT_UPGRADES).cast::<bool>() && tree::empty(run.add(RUN_MAP_UPGRADES))
        {
            return;
        }
        let mut active = false;
        let mut stranded = Vec::new();
        tree::visit(run.add(RUN_PLAYERS), |pair| {
            let a = pair.add(PAIR_SECOND);
            let has = !tree::empty(a.add(ACCOUNT_REWARD_HANDS));
            let id = pair.cast::<u32>().read();
            if !shared && (has || (*account(a)).pending > 0) {
                ids.push((id, has));
            }
            if shared && has {
                let seat = ffi::friendly_progression_anonymous_namespace_seat(id);
                let present = participating(seat);
                tree::visit(a.add(ACCOUNT_REWARD_HANDS), |entry| {
                    let team = entry
                        .add(PAIR_SECOND_8)
                        .add(REWARD_HAND_TEAM)
                        .cast::<i32>()
                        .read();
                    if present
                        && (team == 0
                            || team
                                == ffi::friendly_progression_anonymous_namespace_shop_team(seat))
                    {
                        active = true;
                    } else {
                        stranded.push((id, entry.cast::<u32>().read(), team));
                    }
                });
            }
        });
        if shared {
            // Changing teams need not remove a seat. Return its previous
            // team's hand after visiting the tree, before dealing another.
            for (id, generation, team) in stranded {
                friendly_progression_anonymous_namespace_consume_reward(id, generation);
                if team > 0 {
                    return_hand(team);
                }
                ffi::DIRTY.set(true);
            }
            if active {
                return;
            }
            let mut teams = Vec::new();
            tree::visit(run.add(RUN_TEAMS), |pair| {
                let t = pair.add(PAIR_SECOND);
                if (*pool(t)).pending > 0 {
                    teams.push((
                        pair.cast::<i32>().read(),
                        t.add(state::TEAM_LEVEL_RECIPIENT).cast::<u32>().read(),
                    ));
                }
            });
            for (team, last) in teams {
                let mut rotation = members(team);
                let split = rotation.partition_point(|id| *id <= last);
                rotation.rotate_left(split);
                for id in rotation {
                    let seat = ffi::friendly_progression_anonymous_namespace_seat(id);
                    if !seat.is_null() && deal_reward(seat, Draw::Level) {
                        let t = group(team);
                        (*pool(t)).pending -= 1;
                        t.add(state::TEAM_LEVEL_RECIPIENT).cast::<u32>().write(id);
                        ffi::DIRTY.set(true);
                        return;
                    }
                }
            }
        } else {
            let mut busy = std::collections::BTreeSet::new();
            let mut turns = Vec::new();
            for (id, has) in ids {
                let seat = friendly_progression_anonymous_namespace_seat(id);
                if !participating(seat) {
                    continue;
                }
                let owner = chooser(seat);
                let p = player(id);
                let meter = account(p);
                if has {
                    if owner != u32::MAX {
                        busy.insert(owner);
                        continue;
                    }
                    // No human left. Move the outstanding hand back to the
                    // bot's queue before resuming autonomous training.
                    let hands = p.add(ACCOUNT_REWARD_HANDS);
                    let mut count = 0;
                    tree::visit(hands, |_| count += 1);
                    ffi::map_clear_2(hands);
                    (*meter).pending = ((*meter).pending + count).min((*meter).earned);
                    ffi::DIRTY.set(true);
                }
                if (*meter).pending > 0 {
                    turns.push((
                        -(*meter).pending,
                        seat.add(PLAYER_STATE_IS_BOT).cast::<bool>().read(),
                        id,
                        owner,
                    ));
                }
            }
            // One visible hand per human. Ties favour their own character.
            turns.sort_unstable();
            for (_, _, id, owner) in turns {
                if busy.contains(&owner) {
                    continue;
                }
                let draw = if owner == u32::MAX {
                    Draw::Training
                } else {
                    Draw::Level
                };
                if deal_reward(friendly_progression_anonymous_namespace_seat(id), draw) {
                    (*account(player(id))).pending -= 1;
                    if owner != u32::MAX {
                        busy.insert(owner);
                    }
                    ffi::DIRTY.set(true);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn awards_cash_in_once_and_cannot_be_clawed_back() {
        let mut meter = Meter::default();
        assert_eq!(meter.add(380.375, 2, Pace::Standard, false), 2);
        assert_eq!(meter.milli, 30375);
        assert_eq!(meter.add(-400., 2, Pace::Standard, false), 0);
        assert_eq!(
            meter,
            Meter {
                earned: 2,
                pending: 2,
                milli: 0
            }
        );
        assert_eq!(meter.add(249.999, 2, Pace::Standard, false), 0);
        assert_eq!(meter.add(0.001, 2, Pace::Standard, false), 1);
        assert_eq!(meter.add(f64::NAN, 2, Pace::Standard, false), 0);
        let mut row = Value::object();
        meter.write(&mut row);
        assert_eq!(Meter::read(&row), Some(meter));
        *row.member(b"pending_levels") = Value::integer(4);
        assert!(Meter::read(&row).is_none());
    }
    #[test]
    fn continuous_kills_cover_the_opener_then_scale_with_spend() {
        let pace = Pace::Continuous;
        let mut meter = Meter::default();
        assert_eq!(pace.target(0, 1), 20_000);
        assert_eq!(meter.add(10., 1, pace, true), 1);
        assert_eq!(meter.milli, 0);
        assert_eq!(meter.add(10., 1, pace, false), 0);
        assert_eq!(meter.add(10., 1, pace, true), 0);
        assert_eq!(meter.milli, 30_000);
        assert_eq!(meter.add(10., 1, pace, false), 1);
        assert_eq!(meter.add(60. + 80. + 100. + 0.125, 1, pace, false), 3);
        assert_eq!(meter.pending, 5);
        assert_eq!(meter.milli, 125);

        let mut pool = Meter::default();
        assert_eq!(pool.add(10., 3, pace, false), 0);
        assert_eq!(pool.add(10., 3, pace, true), 1);
        assert_eq!(pool.milli, 10_000);
        assert_eq!(pool.add(10., 3, pace, true), 0);
        assert_eq!(pool.milli, 30_000);
        assert_eq!(pool.add(89.999, 3, pace, false), 0);
        assert_eq!(pool.add(0.001, 3, pace, false), 1);
        assert_eq!(pool.add(-300., 3, pace, false), 0);
        assert_eq!(pool.pending, 2);
        assert_eq!(pool.milli, 0);
    }

    #[test]
    fn a_large_grant_queues_without_sampling_or_overflow() {
        let mut meter = Meter::default();
        assert_eq!(meter.add(f64::MAX, 1, Pace::Standard, false), LIMIT);
        assert_eq!(meter.add(500., 1, Pace::Standard, false), 0);
        assert_eq!(meter.pending, LIMIT);
        assert_eq!(meter.milli, 0);
    }
}
