//! Preserve every seat's XP, equipment ownership, unlock order and pending
//! purchases. Receipts from local profiles and presentation caches belong
//! in a local restore point, outside the shared gameplay witness.
use super::*;
use crate::json::jsonhelper::checkpoint::Root;
use crate::online::checkpoint::{
    Archive, Flag, Format, IntegerPair, List, Map, Name, Result, Set, Unsigned, Wide, Word, Words,
    record,
};

// Keep the archive's existing byte representation, including fractional
// clock values. The visitor never has a pointer to live simulation state.
fn counter<T: bytemuck::Pod>(
    cell: &'static std::thread::LocalKey<std::cell::Cell<T>>,
    archive: &mut impl Archive,
) -> Result<()> {
    let mut value = cell.get();
    let bytes = bytemuck::bytes_of_mut(&mut value);
    // SAFETY: Pod has no padding, pointers or invalid bit patterns.
    unsafe { archive.region(bytes.as_mut_ptr(), bytes.len())? };
    if archive.reading() {
        cell.set(value);
    }
    Ok(())
}

record!(Wallet(32,8) {
    WALLET_HELD => Wide, WALLET_POOLED => Wide,
    WALLET_COMMIT_AMOUNT => Wide, WALLET_COMMIT_SERIAL => Word,
});
// StatRanks contains ten consecutive int ranks, from bone health to luck.
type Ranks = Words<10>;
record!(Weapon(40,8) { ASSIGNED_WEAPON_CATEGORY => Name, ASSIGNED_WEAPON_PURCHASE => Word });
record!(Build(256,8) {
    0 => Ranks, BUILD_ARMOR => Words<9>,
    BUILD_WEAPONS => Weapon, BUILD_WEAPONS + 40 => Weapon,
    BUILD_WEAPONS + 80 => Weapon, BUILD_WEAPONS + 120 => Weapon,
    BUILD_AI => Word, BUILD_RECRUITED => Flag, BUILD_TRAINED => Flag, BUILD_OWNER => Word,
});
record!(RewardHand(32,8) { REWARD_HAND_ORDER => List<Name>, REWARD_HAND_TEAM => Word, REWARD_HAND_CHOICES => Word });
record!(Account(424,8) {
    ACCOUNT_WALLET => Wallet, ACCOUNT_BUILD => Build,
    ACCOUNT_RACE => Word, ACCOUNT_FIRST_RACE => Word, ACCOUNT_EQUIPPED_RACE => Word, ACCOUNT_UNLOCKED_RACES => Word,
    ACCOUNT_WEAPONS => Set<Name>, ACCOUNT_HANDICAP => Flag,
    ACCOUNT_REWARD_HANDS => Map<Unsigned,RewardHand>, state::ACCOUNT_LEVELS => Words<4>,
});
record!(Team(144,8) {
    0 => Ranks, TEAM_WALLET => Wallet, TEAM_LAST_RECIPIENT => Word, TEAM_RECRUITS => Word,
    state::TEAM_LEVELS => Words<4>, state::TEAM_LEVEL_RECIPIENT => Word, state::TEAM_BATTERY_COST => Word,
    state::TEAM_LAST_BOSS => Word, state::TEAM_CHEST_RECIPIENT => Word,
    state::TEAM_CHEST => Root, state::TEAM_CHEST_UNTIL => Wide,
});
record!(PendingRestore(32,8) {
    PENDING_RESTORE_BUYER => Word, PENDING_RESTORE_TEAM_WALLET => Word,
    PENDING_RESTORE_OBJECT => Word, PENDING_RESTORE_COST => Wide,
    PENDING_RESTORE_HAND => Word, PENDING_RESTORE_PHASE => Flag, PENDING_RESTORE_ROTATE => Flag,
});
record!(Spawn(32,8) {
    SPAWN_EQUIPMENT => Wide, SPAWN_SAMPLE_UNTIL => Wide,
    SPAWN_ENGAGED => Flag, SPAWN_DEFEATED => Flag,
});
record!(CacheEntry(32,8) {0 => Wide, 8 => Root});
type Spawns = Map<Word, Spawn>;

// The checkpoint stores the actor ID in the key. Never copy an address
// across a seek. A former actor can be missing or its ID reused by a prop.
unsafe fn rebind(scene: Ptr) -> Result<()> {
    if scene.is_null() {
        return Err("missing progression scene");
    }
    unsafe {
        Spawns::entries(ffi::global_spawns(), |key, row| {
            let id = key.cast::<i32>().read();
            let mut actor = NULL;
            if id >= 0 && ffi::scene_graph_does_object_with_id_exist(scene, id) {
                let p = ffi::scene_graph_get_object_from_id(scene, id);
                if !p.is_null() && ffi::object_get_type(p) == MOVEMENT_OBJECT {
                    actor = p;
                }
            }
            row.add(SPAWN_ACTOR).cast::<Ptr>().write(actor);
        });
    }
    Ok(())
}

unsafe fn visit(archive: &mut impl Archive, full: bool) -> Result<()> {
    unsafe {
        let p = ffi::global_run();
        macro_rules! field {
            ($at:ident, $ty:ty) => {
                <$ty as Format>::visit(p.add($at), archive)?;
            };
        }
        field!(RUN_RESTRICT_UPGRADES, Flag);
        field!(RUN_MAP_UPGRADES, Set<Name>);
        if full {
            field!(RUN_PROFILE_RUN_ID, Name);
            field!(RUN_PROFILE_EVENT, Name);
            field!(RUN_PROFILE_COMPLETION, Word);
        }
        field!(RUN_PLAYERS,Map<Unsigned,Account>);
        field!(RUN_TEAMS,Map<Word,Team>);
        field!(RUN_SHOP_GENERATION, Word);
        field!(RUN_REWARD_GENERATION, Word);
        field!(RUN_ATTEMPT, Word);
        field!(RUN_PURCHASE_SERIAL, Word);
        if full {
            field!(RUN_PURCHASE_KEY, Name);
            field!(RUN_PURCHASE_LABEL, Name);
        }
        field!(RUN_COMPLETED_ROUNDS, Word);
        field!(RUN_CHECKPOINTS,Map<Word,Word>);
        field!(RUN_OPEN, Flag);
        field!(RUN_FINAL, Flag);
        field!(RUN_LOOP, Flag);
        field!(RUN_COMPETITIVE_FREE_ONLY, Flag);
        field!(RUN_ROUND_COMPLETED, Flag);
        field!(RUN_MATCH_COMPLETED, Flag);
        field!(RUN_SURVIVAL_BATTERY, Word);
        field!(RUN_ARENA_SPEND, Word);
        field!(RUN_SURVIVAL_CLEARS, Set<IntegerPair>);
        field!(RUN_DEADLINE_MS, Wide);
        field!(RUN_READY, Set<Unsigned>);
        field!(RUN_XP_SCALES,Map<Unsigned,Root>);
        field!(RUN_SOLD_AUTHORED,Map<Word,Name>);
        Flag::switch(&ffi::RESTORE_SALES, archive)?;
        Map::<Unsigned, PendingRestore>::visit(ffi::global_pending_restores(), archive)?;
        if full {
            levels::ANCHOR.with_borrow_mut(|anchor| {
                Root::visit((anchor as *mut crate::json::jsoncpp::Value).cast(), archive)
            })?;
            Map::<Unsigned, Word>::visit(ffi::global_last_action(), archive)?;
            counter(&NEXT_ACTION, archive)?;
            Flag::switch(&ffi::DIRTY, archive)?;
            counter(&NEXT_SEND, archive)?;
            counter(&NEXT_SAMPLE, archive)?;
            Map::<Unsigned, CacheEntry>::visit(ffi::global_stats_cache(), archive)?;
        }
        Spawns::visit(ffi::global_spawns(), archive)
    }
}

/// # Safety
/// The active scene and its progression account tables must be exclusively
/// accessible on the engine thread. Restore the actor roster first.
pub unsafe fn progression(archive: &mut impl Archive, scene: *mut std::ffi::c_void) -> Result<()> {
    unsafe {
        visit(archive, true)?;
        if archive.reading() {
            rebind(scene.cast())?;
        }
    }
    Ok(())
}

/// # Safety
/// Same barrier as `progression`. Only reads shared gameplay state.
pub unsafe fn accounts(archive: &mut impl Archive) -> Result<()> {
    if archive.reading() {
        return Err("cannot restore from an account witness");
    }
    unsafe { visit(archive, false) }
}
