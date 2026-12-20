//! End SDK record lifetimes in place, including pinned temporaries in script
//! bindings. The storage itself belongs to the caller. Fields and fixed arrays
//! unwind backwards, but libstdc++ walks live vector elements forwards. A
//! vector's unused capacity never contains live elements.
//!
//! The matching class bindings check sizes, offsets and element types. These
//! operations require a live object of the named type in its final location.
//! A destructor must never be called twice, even for empty strings.
use super::owners::{Vector, free as vector};
use crate::online::online::destroy_online_message_ref_online_message_ref as message;
use crate::{Ptr, text::destroy as string};

// mat3 and mat4 have user-provided empty destructors. Records that only
// embed those matrices and plain data also have no work at end of life.
pub(crate) unsafe extern "C" fn trivial(_: Ptr) {}

// The complete (in-place) destructor precedes the deleting destructor in
// each pair. In particular, a stack object must never be passed to the
// deleting entry. Use the live vptr, including overrides in derived classes.
pub(super) unsafe fn dispatch(object: Ptr, index: usize) {
    unsafe {
        let table = object.cast::<*const *const ()>().read();
        let entry = table.add(index).read();
        let call: unsafe extern "C" fn(Ptr) = std::mem::transmute(entry);
        call(object);
    }
}
pub(crate) unsafe extern "C" fn virtual_first(object: Ptr) {
    unsafe { dispatch(object, 0) }
}
pub(crate) unsafe extern "C" fn virtual_third(object: Ptr) {
    unsafe { dispatch(object, 2) }
}

unsafe fn elements(object: Ptr, stride: usize, release: unsafe extern "C" fn(Ptr)) {
    unsafe {
        let owner = object.cast::<Vector>();
        let mut item = (*owner).begin;
        let end = (*owner).end;
        while item != end {
            release(item);
            item = item.add(stride);
        }
        vector(object);
    }
}

unsafe fn strings(owner: Ptr) {
    unsafe { elements(owner, 32, string) }
}
unsafe fn zones(owner: Ptr) {
    unsafe { elements(owner, 72, string) }
}
unsafe fn uniforms(owner: Ptr) {
    unsafe { elements(owner, 40, string) }
}
unsafe fn edits(owner: Ptr) {
    unsafe { elements(owner, 40, edit_entry) }
}
unsafe fn slots(owner: Ptr) {
    unsafe { elements(owner, 104, lobby_slot) }
}

unsafe fn assignments(base: Ptr) {
    // The category is the first field of each AssignedWeapon.
    for slot in (0..4).rev() {
        unsafe { string(base.add(slot * 40)) }
    }
}

unsafe fn bins(base: Ptr) {
    for item in (0..36).rev() {
        unsafe { vector(base.add(item * 24)) }
    }
}

macro_rules! record{
    ($name:ident, $($field:ident @ $offset:literal => $release:path),+ $(,)?)=>{
        pub(crate) unsafe extern "C" fn $name(object:Ptr) {
            unsafe { $(
                const $field:usize=$offset;
                $release(object.add($field));
            )+ }
        }
    };
}

record!(angel_script_update, DATA @ 8 => vector);
record!(anim_input, RETARGET_NEW @ 24 => string);
record!(as_err_report, FILE_NAME @ 48 => string, MESSAGE @ 16 => string);
record!(attach_message, WEARABLE_SOCKET @ 24 => string);
record!(block, MEMBERS @ 40 => uniforms, NAME @ 0 => string);
record!(build, WEAPONS @ 80 => assignments);
record!(builder,
    BUILDER @ 72 => string,
    PATH_ENDING @ 40 => string,
    TYPE_PATTERN_RE @ 8 => string,
);
record!(button,
    BADGE @ 96 => string,
    DETAIL @ 64 => string,
    TITLE @ 32 => string,
    ID @ 0 => string,
);
record!(carried_weapon, KEY @ 24 => string);
record!(chat_message, MESSAGE @ 8 => string);
record!(csg_model_info,
    TEX_COORDS2 @ 72 => vector,
    TEX_COORDS @ 48 => vector,
    VERTS @ 24 => vector,
    FACES @ 0 => vector,
);
record!(cutscene_player_state, BONES @ 32 => vector);
record!(delayed_send, DATA @ 8 => vector);
record!(detail_map_info,
    MATERIALPATH @ 64 => string,
    NORMALPATH @ 32 => string,
    COLORPATH @ 0 => string,
);
record!(detail_object_layer, WEIGHT_PATH @ 32 => string, OBJ_PATH @ 0 => string);
record!(edit_entry, BYTES @ 8 => string);
record!(error_display, CONTENTS @ 72 => string, PRETEXT @ 40 => string, TITLE @ 8 => string);
record!(generator, GENERATOR @ 8 => string);
record!(generator_result,
    TYPE @ 128 => string,
    GENERATOR_VERSION @ 96 => string,
    GENERATOR @ 64 => string,
    DEST_HASH @ 32 => string,
    DEST @ 0 => string,
);
record!(item_connection_data, ATTACHMENT_STR @ 8 => string);
record!(job_item, PATH_ENDING @ 80 => string, PATH @ 40 => string, TYPE @ 8 => string);
record!(level_asset, LEVEL_NAME @ 32 => string, PATH @ 0 => string);
record!(lobby_output, ROWS @ 8 => slots);
record!(lobby_player, SLOT_UID @ 80 => string, NAME @ 8 => string);
record!(lobby_setting,
    PATH @ 240 => string,
    CHOICES @ 192 => strings,
    PLACEMENT @ 160 => string,
    DEPENDS_ON @ 128 => string,
    MODES @ 96 => string,
    DESCRIPTION @ 64 => string,
    LABEL @ 32 => string,
    KEY @ 0 => string,
);
record!(lobby_slot, NAME @ 40 => string, UID @ 8 => string);
record!(manifest_asset, PATH @ 40 => string);
record!(manifest_item, HASH @ 64 => string, TYPE @ 32 => string, PATH @ 0 => string);
record!(material_decal,
    SHADER @ 64 => string,
    NORMAL_PATH @ 32 => string,
    COLOR_PATH @ 0 => string,
);
record!(material_event, SOUNDGROUP @ 8 => string);
record!(mechanics, FIELDS @ 80 => strings, SHARPNESS @ 32 => string, MODEL @ 0 => string);
record!(mod_dependency, VERSIONS @ 32 => strings, ID @ 0 => string);
record!(nav_path, FLAGS @ 24 => vector, WAYPOINTS @ 0 => vector);
record!(objective_sites, SAMPLES @ 72 => vector);
record!(offer,
    STAT_RECIPIENTS @ 128 => vector,
    DESCRIPTION @ 64 => string,
    LABEL @ 32 => string,
    ID @ 0 => string,
);
record!(online_adapter, VERSION @ 32 => string, MOD_ID @ 0 => string);
record!(pending, BLOB @ 8 => string);
record!(player_state, PLAYERNAME @ 24 => string);
record!(preprocessor_directive, DATA @ 8 => string);
record!(queued_message, MESSAGE @ 4 => message);
record!(reinforcement, EQUIPMENT @ 8 => vector);
record!(reward_hand, ORDER @ 0 => strings);
record!(roster_snapshot, PLAYERS @ 24 => vector, SLOTS @ 0 => vector);
record!(script_api_delivery, TEXT @ 40 => string, CHANNEL @ 8 => string);
record!(script_api_outgoing, TEXT @ 40 => string, CHANNEL @ 8 => string);
record!(script_object_instance, VAR @ 24 => var_storage);
record!(searcher,
    SEARCHER @ 72 => string,
    PATH_ENDING @ 40 => string,
    TYPE_PATTERN_RE @ 8 => string,
);
record!(selected_variant, DESCRIPTION @ 32 => string, NAME @ 0 => string);
record!(simplify_model_input,
    OLD_TEX_ID @ 72 => vector,
    OLD_VERT_ID @ 48 => vector,
    TEX_COORDS @ 24 => vector,
    VERTICES @ 0 => vector,
);
record!(skin,
    PATH @ 96 => string,
    ARTWORK @ 64 => string,
    LABEL @ 32 => string,
    ID @ 0 => string,
);
record!(song, SONGREFS @ 376 => vector, SEGMENTS @ 352 => vector);
record!(spawner_item,
    THUMBNAIL_PATH @ 96 => string,
    PATH @ 64 => string,
    DISPLAY_NAME @ 32 => string,
    MOD_SOURCE_TITLE @ 0 => string,
);
record!(step, FORTH @ 24 => edits, BACK @ 0 => edits);
record!(terrain_bins, EDGE @ 864 => bins, REGULAR @ 0 => bins);
record!(timer_snapshot, ZONES @ 72 => zones, FRAME_LIST @ 48 => vector);
record!(tri_neighbor_info,
    TRI_NEIGHBOR_INDEX @ 48 => vector,
    NUM_TRI_NEIGHBORS @ 24 => vector,
    TRI_NEIGHBORS @ 0 => vector,
);
record!(upgrade_definition,
    PREREQUISITE @ 96 => string,
    ARTWORK @ 64 => string,
    LABEL @ 32 => string,
    ID @ 0 => string,
);
record!(var_storage, TYPE_NAME @ 40 => string, NAME @ 8 => string);
record!(vert_tris,
    VERT_TRIS_INDEX @ 48 => vector,
    VERT_TRIS @ 24 => vector,
    NUM_VERT_TRIS @ 0 => vector,
);
record!(weapon, PATH @ 8 => string);
record!(zone_time, CHILDREN @ 72 => vector, TIMES @ 32 => vector, NAME @ 0 => string);

/// The progression menu groups seven vectors of borrowed shop entries.
pub(crate) unsafe extern "C" fn offer_groups(base: Ptr) {
    for i in (0..7).rev() {
        unsafe {
            vector(base.add(i * 24));
        }
    }
}
