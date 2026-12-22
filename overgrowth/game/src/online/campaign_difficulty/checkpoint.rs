//! The campaign director and the equipment it has already placed. Preserve
//! deferred decisions and key order, including the plans of defeated actors.
use super::*;
use crate::online::checkpoint::{
    Archive, Byte, Flag, IntegerPair, List, Map, Name, NumberName, Result, Set, Unsigned, Wide,
    Word, Words, optional, record, scene_record,
};

record!(Reinforcement(40,8) {
    REINFORCEMENT_ACTOR => Word,
    REINFORCEMENT_EQUIPMENT => List<Word>,
    REINFORCEMENT_SEED => Word, REINFORCEMENT_SLOT => Word,
});
record!(Encounter(168,8) {
    ENCOUNTER_HOTSPOT => Word, ENCOUNTER_GOAL => Word,
    ENCOUNTER_ORIGINALS => List<Word>, ENCOUNTER_BOSSES => Set<Word>,
    ENCOUNTER_EXTRAS => List<Reinforcement>, ENCOUNTER_OPPOSING_SEATS => Set<Unsigned>,
    ENCOUNTER_SPAWNED => Word, ENCOUNTER_REINFORCEMENT_TARGET => Word,
    ENCOUNTER_REINFORCEMENTS_DEFERRED => Flag, ENCOUNTER_REINFORCEMENTS_RECHECK => Flag,
});
record!(Plan(8,4) { PLAN_ARMOR_REGIONS => Word, PLAN_WEAPON => Word });
record!(AppliedScale(24,4) { APPLIED_SCALE_FACTORS => Words<5>, APPLIED_SCALE_THROW_RANKS => Byte, APPLIED_SCALE_DRILLS => Byte });
record!(Equipment(96,8) {
    EQUIPMENT_PLAN => Plan, EQUIPMENT_SEED => Word, EQUIPMENT_INTENSITY => Wide,
    EQUIPMENT_ARMOR => List<Word>, EQUIPMENT_WEAPONS => List<Word>,
    EQUIPMENT_PURCHASES => Word, EQUIPMENT_RESERVED_REGIONS => Word,
    EQUIPMENT_APPLIED_REGIONS => Word, EQUIPMENT_WEAPONS_GIVEN => Word,
    EQUIPMENT_WEAPON_DONE => Flag, EQUIPMENT_ARMOR_ENABLED => Flag,
    EQUIPMENT_WEAPONS_ENABLED => Flag,
});
record!(Opponent(64,8) {
    OPPONENT_AVATAR => Word, OPPONENT_TEAM => Word, OPPONENT_DEPLOYMENT => Wide,
    OPPONENT_NOTICE_UNTIL => Wide, OPPONENT_TARGET => Word,
    OPPONENT_PLACEMENT_PENDING => Flag,
    OPPONENT_PENDING_POSITION => Words<3>, OPPONENT_PENDING_FACING => Words<3>,
    OPPONENT_QUEUED_AT => Wide,
});
record!(Director(464,8) {
    CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS => Map<IntegerPair,Encounter>,
    CAMPAIGN_DIFFICULTY_STATE_APPLIED => Map<Word,AppliedScale>,
    CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS => Map<Word,Word>,
    CAMPAIGN_DIFFICULTY_STATE_GEAR => Map<Word,Equipment>,
    CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR => Word,
    CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH => Word,
    CAMPAIGN_DIFFICULTY_STATE_RESET => Flag,
    CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE => Wide,
    CAMPAIGN_DIFFICULTY_STATE_OPPONENTS => Map<Unsigned,Opponent>,
    CAMPAIGN_DIFFICULTY_STATE_ENGAGED => Set<IntegerPair>,
    CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT => Wide,
    CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET => Word,
    CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS => Set<Unsigned>,
    CAMPAIGN_DIFFICULTY_STATE_COMBAT => Flag,
    CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT => Wide,
    CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT => Wide,
    CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT => Map<Word,Wide>,
    CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER => IntegerPair,
});

record!(Weapon(40,8) {
    WEAPON_ITEM => Word, WEAPON_ISSUING_AVATAR => Word, WEAPON_PATH => Name,
});
record!(Seat(40,8) {
    SEAT_AVATAR => Word, SEAT_ISSUED => Word, SEAT_RECALLING => Word,
    SEAT_PREPARED => Flag, SEAT_REPLACED => List<Weapon>,
});
record!(Purchases(160,8) {
    PROGRESSION_EQUIPMENT_STATE_SEATS => Map<Unsigned,Seat>,
    PROGRESSION_EQUIPMENT_STATE_PURCHASES => Map<NumberName,Weapon>,
    PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR => Set<Word>,
    PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK => Wide,
    PROGRESSION_EQUIPMENT_STATE_ARENA_ARMED => Flag,
});

/// # Safety
/// Run from the owning simulation thread with a live online service and,
/// on restore, the active scene. No outstanding references to table entries.
pub unsafe fn director(archive: &mut impl Archive, scene: *mut std::ffi::c_void) -> Result<()> {
    unsafe {
        let online = crate::services::online_instance();
        let campaign = online.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE);
        scene_record::<Director>(
            campaign,
            scene.cast(),
            CAMPAIGN_DIFFICULTY_STATE_GRAPH,
            || {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
                ffi::shared_ptr_assign(campaign, tmp.create(|p| ffi::std_make_shared(p)));
            },
            archive,
        )?;
        let equipment = online.add(ONLINE_PROGRESSION_EQUIPMENT);
        optional::<Purchases>(
            equipment,
            || {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr_3)));
                ffi::shared_ptr_assign_3(equipment, tmp.create(|p| ffi::std_make_shared_3(p)));
            },
            archive,
        )?;
        Ok(())
    }
}
