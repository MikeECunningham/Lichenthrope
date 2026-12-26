//! The run belongs to one session. Loading a save builds a fresh run
//! off to the side. Once validation succeeds, ownership of every map
//! moves to the live slot, leaving the temporary safe to destroy.
use crate::{
    Ptr,
    json::jsoncpp::Value,
    view::nodes::{
        Array, Byte, Field, Int, Ordered, Pair, Plain, Strings, Text, Two, Unassigned, Word, record,
    },
};

type Ranks = Plain<[u32; 10]>;
type Wallet = Plain<[u64; 4]>;
type Weapon = Pair<Text, Unassigned>;
record!(Carried,56,{item:Word,catalog:Word,skin:Word,key:Text});
pub(crate) unsafe fn take_carried(dst: Ptr, src: Ptr) {
    unsafe {
        Carried::take(dst, src);
    }
}
pub(crate) unsafe fn copy_loadout(dst: Ptr, src: Ptr) {
    unsafe {
        Loadout::copy(dst, src);
    }
}
pub(crate) unsafe fn take_loadout(dst: Ptr, src: Ptr) {
    unsafe {
        Loadout::take(dst, src);
    }
}

record!(Loadout,256,{
    ranks:Ranks,armor:Plain<[u32;9]>,
    left:Weapon,right:Weapon,left_belt:Weapon,right_belt:Weapon,
    ai:Int,recruited:Byte,trained:Byte,owner:Unassigned,
});
record!(RewardHand,32,{order:Strings,team:Int,choices:Int});
record!(Account,424,{
    wallet:Wallet,build:Loadout,race:Unassigned,first_race:Unassigned,equipped_race:Unassigned,unlocked_races:Int,
    weapons:Ordered<Text>,handicap:Byte,rewards:Ordered<Int,RewardHand>,levels:Plain<super::levels::Meter>,
});
record!(Team,144,{
    ranks:Ranks,wallet:Wallet,last:Unassigned,recruits:Int,
    levels:Plain<super::levels::Meter>,level_recipient:Unassigned,battery_cost:Int,
    last_boss:Int,chest_recipient:Unassigned,chest:Value,chest_until:Word,
});

pub(super) const ACCOUNT_LEVELS: usize = std::mem::offset_of!(Account, levels);
pub(super) const TEAM_LEVELS: usize = std::mem::offset_of!(Team, levels);
pub(super) const TEAM_LEVEL_RECIPIENT: usize = std::mem::offset_of!(Team, level_recipient);
pub(super) const TEAM_BATTERY_COST: usize = std::mem::offset_of!(Team, battery_cost);
pub(super) const TEAM_LAST_BOSS: usize = std::mem::offset_of!(Team, last_boss);
pub(super) const TEAM_CHEST_RECIPIENT: usize = std::mem::offset_of!(Team, chest_recipient);
pub(super) const TEAM_CHEST: usize = std::mem::offset_of!(Team, chest);
pub(super) const TEAM_CHEST_UNTIL: usize = std::mem::offset_of!(Team, chest_until);
record!(Run,576,{
    restrict_upgrades:Byte,upgrades:Ordered<Text>,profile_run_id:Text,profile_event:Text,
    completion:Int,players:Ordered<Int,Account>,teams:Ordered<Int,Team>,
    shop_generation:Int,reward_generation:Int,attempt:Int,serial:Int,
    purchase_key:Text,purchase_label:Text,completed_rounds:Int,checkpoints:Ordered<Int,Int>,
    open:Byte,final_shop:Byte,starting_loop:Byte,competitive_free_only:Byte,
    round_completed:Byte,match_completed:Byte,battery:Int,arena_spend:Int,clears:Ordered<Two>,
    deadline:Word,ready:Ordered<Int>,xp:Ordered<Int,Value>,sold:Ordered<Int,Text>,
});
record!(Offer,160,{
    id:Text,label:Text,description:Text,cost:Word,rarity:Int,recipient:Unassigned,
    material:Int,full_cost:Int,heal_quote:Int,next_race:Unassigned,
    recipients:Array<4>,tier_owned:Int,tier_total:Int,
});
record!(Definition,136,{id:Text,label:Text,artwork:Text,prerequisite:Text,rarity:Int});
pub(crate) type Restore = Plain<[u64; 4]>;
pub(crate) type Spawn = Plain<[u64; 4]>;
pub(crate) type Prices = Pair<Word, Value>;

const _: () = {
    use std::mem::offset_of;
    assert!(offset_of!(Loadout, left) == 80 && offset_of!(Loadout, owner) == 248);
    assert!(
        offset_of!(Account, race) == 288
            && offset_of!(Account, unlocked_races) == 300
            && offset_of!(Account, weapons) == 304
    );
    assert!(offset_of!(Account, rewards) == 360 && offset_of!(Team, last) == 72);
    assert!(offset_of!(Run, players) == 128 && offset_of!(Run, teams) == 176);
    assert!(offset_of!(Run, open) == 360 && offset_of!(Run, clears) == 376);
    assert!(offset_of!(Run, arena_spend) == super::RUN_ARENA_SPEND);
    assert!(offset_of!(Run, ready) == 432 && offset_of!(Run, xp) == 480);
    assert!(offset_of!(Run, sold) == 528 && offset_of!(Offer, recipients) == 128);
};

pub(crate) unsafe extern "C" fn destroy(p: Ptr) {
    unsafe { Run::release(p) }
}
pub(crate) unsafe extern "C" fn replace(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            Run::release(dst);
            Run::take(dst, src);
        }
    }
    dst
}

use crate::view::{element::Ops, nodes::elements};
pub(crate) const OFFERS: Ops = elements::<Offer>();
pub(crate) const DEFINITIONS: Ops = elements::<Definition>();
pub(crate) const MEMBERS: Ops = Ops::plain(8);
pub(crate) const RECIPIENTS: Ops = Ops::plain(12);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        text,
        view::{
            initial,
            tree::lookup::{Key, bytes},
        },
    };
    #[test]
    fn replacing_a_run_moves_weapons_wallets_and_unclaimed_hands() {
        let mut raw = [[0u64; 72]; 3];
        let [active, next, copy] = raw.each_mut().map(|r| r.as_mut_ptr().cast::<u8>());
        let mut seat = 3u32;
        let key = (&raw mut seat).cast();
        let mut name = [0u64; 4];
        let weapon = name.as_mut_ptr().cast();
        unsafe {
            initial::run(active);
            initial::run(next);
            text::empty(weapon);
            text::assign_c(weapon, c"one-handed test weapon".as_ptr().cast_mut().cast());
            let player =
                |run: Ptr| Pair::<Int, Account>::ACCESS.access(Key::Unsigned, run.add(128), key);
            let old = player(active);
            text::assign(old.add(112), weapon);
            let buyer = player(next);
            for i in [144, 184, 224, 264, 280, 288, 292, 296] {
                assert_eq!(buyer.add(i).cast::<u32>().read(), u32::MAX);
            }
            buyer.cast::<f64>().write(185.5);
            text::assign(buyer.add(192), weapon);
            Pair::<Text>::ACCESS.access(Key::Text, buyer.add(304), weapon);
            let hand = Pair::<Int, RewardHand>::ACCESS.access(Key::Unsigned, buyer.add(360), key);
            hand.add(24).cast::<i32>().write(5);
            let team = Pair::<Int, Team>::ACCESS.access(Key::Signed, next.add(176), key);
            assert_eq!(team.add(72).cast::<u32>().read(), u32::MAX);
            let scale = Pair::<Int, Value>::ACCESS.access(Key::Unsigned, next.add(480), key);
            crate::json::jsoncpp::api::destroy(scale);
            crate::json::jsoncpp::api::from_int(scale, 70);
            Run::copy(copy, next);
            replace(active, next);
            replace(active, active);
            destroy(next);
            text::destroy(weapon);
            for live in [active, copy] {
                let p = player(live);
                assert_eq!(p.cast::<f64>().read(), 185.5);
                assert_eq!(bytes(p.add(192)), b"one-handed test weapon");
                assert!(Key::Text.pair(p.add(304), p.add(192)).is_some());
                let rolled = Pair::<Int, RewardHand>::ACCESS.at(Key::Unsigned, p.add(360), key);
                assert_eq!(rolled.add(24).cast::<i32>().read(), 5);
                destroy(live);
            }
        }
    }
}
