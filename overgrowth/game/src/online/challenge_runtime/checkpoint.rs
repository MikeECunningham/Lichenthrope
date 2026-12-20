//! Restore the exact encounter counters without repricing them against
//! whatever enemy settings are currently selected in the menus.
use super::*;
use crate::online::checkpoint::{
    Archive, Flag, Map, Name, Result, Set, Wide, Word, record, scene_record,
};

record!(Encounter(32, 8) {
    0 => Word, // wipe count
    8 => Wide, // accumulated relief
    ENCOUNTER_RECORD_WON => Flag,
    24 => Wide, // award frozen on completion
});
record!(Snapshot(160, 8) {
    SNAPSHOT_ACTIVE_SECONDS => Wide,
    SNAPSHOT_PRESSURE => Wide,
    SNAPSHOT_COMPLETIONS => Set<Name>,
    SNAPSHOT_WIPES => Set<Name>,
    SNAPSHOT_ENCOUNTERS => Map<Name, Encounter>,
});
record!(Enemy(24, 4) {
    SAMPLE_HUMANS => Word, SAMPLE_BOTS => Word,
    SAMPLE_PRESSURE => Word, SAMPLE_BASE => Word,
    SAMPLE_STATS => Flag, SAMPLE_AI => Flag, SAMPLE_ARMOR => Flag, SAMPLE_WEAPONS => Flag,
    SAMPLE_AI_RATE => Word,
});
record!(WipeTracker(16, 8) {
    WIPE_TRACKER_LATCHED => Flag,
    WIPE_TRACKER_ALL_AWAKE_SINCE => Wide,
});
record!(Runtime(440, 8) {
    CHALLENGE_RUNTIME_STATE_PROGRESS => Snapshot,
    CHALLENGE_RUNTIME_STATE_ENEMY => Enemy,
    CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL => Name,
    CHALLENGE_RUNTIME_STATE_LEVEL => Name,
    CHALLENGE_RUNTIME_STATE_ENCOUNTER => Name,
    CHALLENGE_RUNTIME_STATE_FOES => Set<Word>,
    CHALLENGE_RUNTIME_STATE_RESTORED_FOES => Set<Word>,
    CHALLENGE_RUNTIME_STATE_WIPE_SERIAL => Wide,
    CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL => Wide,
    CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP => Word,
    CHALLENGE_RUNTIME_STATE_WIPE_TRACKER => WipeTracker,
    CHALLENGE_RUNTIME_STATE_LAST_TICK => Wide,
    CHALLENGE_RUNTIME_STATE_LAST_PUBLISH => Wide,
});

/// # Safety
/// Visit the current online session at the simulation barrier, with a
/// live scene for restores and no script or encounter callbacks in flight.
pub unsafe fn challenge(archive: &mut impl Archive, scene: *mut std::ffi::c_void) -> Result<()> {
    unsafe {
        let online = crate::services::online_instance();
        scene_record::<Runtime>(
            online.add(ONLINE_MODE_CHALLENGE_STATE),
            scene.cast(),
            CHALLENGE_RUNTIME_STATE_GRAPH,
            || online_reset_mode_challenge(online),
            archive,
        )
    }
}
