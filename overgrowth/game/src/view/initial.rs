//! Default construction of records shared with script bindings, renderer
//! callbacks and saved games. The companion SDK units check destination
//! sizes and field offsets. Passing the final, pinned destination matters:
//! empty strings point into themselves, as do empty tree headers.
//!
//! Begin with value initialization. This also initializes unused padding
//! and empty vector triplets. Then install self references and nonzero
//! defaults without ever copying a partially constructed owner.
use super::owners::tree;
use crate::{NULL, Ptr, text};

#[inline]
unsafe fn string(dst: Ptr) {
    unsafe { text::from_bytes(dst, NULL, 0) }
}

#[inline]
unsafe fn set<T: Copy>(dst: Ptr, value: T) {
    unsafe { dst.cast::<T>().write_unaligned(value) }
}

// Each armament starts with the short empty category string and no purchase.
unsafe fn weapon_slots(dst: Ptr) {
    unsafe {
        for i in 0..4 {
            let slot = dst.add(i * 40);
            string(slot);
            set(slot.add(32), u32::MAX);
        }
    }
}

unsafe fn tint(dst: Ptr) {
    unsafe { set(dst.add(12), 1.0_f32) }
}

macro_rules! initial{
    ($name:ident, $bytes:literal $(, $field:ident @ $offset:literal => $write:ident $(($value:expr))?)* $(,)?)=>{
        pub(crate) unsafe extern "C" fn $name(dst:Ptr){
            unsafe{
                dst.write_bytes(0,$bytes);
                $(
                    const $field:usize=$offset;
                    $write(dst.add($field) $(, $value)?);
                )*
            }
        }
    }
}

initial!(anim_output, 376, OLD_PATH @ 240 => string, WEAP_ANIM_INFO_MAP @ 288 => tree);
initial!(as_expected_function, 48, DEFINITION @ 0 => string);
initial!(attribute, 290);
initial!(binding, 24, TYPE @ 4 => set(1_i32), VIEW @ 16 => set(1_i32));
initial!(blade, 60,
    ID @ 24 => set(-1_i32),
    CARRIER @ 32 => set(-1_i32),
    TARGET @ 36 => set(-1_i32),
    PLANTED_BY @ 40 => set(-1_i32),
);
initial!(blas, 248, PATH @ 0 => string, COMPACT_QUERY @ 220 => set(-1_i32));
initial!(block, 64, NAME @ 0 => string);
initial!(build, 256, WEAPONS @ 80 => weapon_slots, OWNER @ 248 => set(u32::MAX));
initial!(builder, 104,
    TYPE_PATTERN_RE @ 8 => string,
    PATH_ENDING @ 40 => string,
    BUILDER @ 72 => string,
);
initial!(canvas_text_style, 8, FONT_FACE_ID @ 0 => set(-1_i32), ALIGNMENT @ 4 => set(1_i32));
initial!(carried_weapon, 56, KEY @ 24 => string);
initial!(catalog_builder, 192,
    IDS @ 0 => tree,
    PATHS @ 48 => tree,
    REFERENCE @ 96 => tree,
    AVAILABLE @ 144 => tree,
);
initial!(category, 136,
    ID @ 0 => string,
    LABEL @ 32 => string,
    PRICE_FAMILY @ 64 => string,
    SHOP @ 100 => set(1_u8),
    GRIP_HANDS @ 104 => set(1_i32),
);
initial!(client, 24, ORDER @ 4 => set([-1_i32;4]));
initial!(context, 28, WIDTH @ 16 => set(1_i32), HEIGHT @ 20 => set(1_i32));
initial!(csg_model_info, 96);
initial!(csg_result_combined, 384);
initial!(cutscene_player_state, 56, VISIBLE @ 0 => set(1_u8));
initial!(detail_map_info, 96,
    COLORPATH @ 0 => string,
    NORMALPATH @ 32 => string,
    MATERIALPATH @ 64 => string,
);
initial!(device_profile, 80, NAME @ 0 => string, SETTINGS @ 32 => tree);
initial!(digest, 56, NAME @ 0 => string);
initial!(draw_state, 76,
    BLEND_SRC @ 4 => set(0x0001_u32),
    BLEND_ALPHA_SRC @ 12 => set(0x0001_u32),
    DEPTH_WRITE @ 21 => set(1_u8),
    DEPTH_FUNC @ 24 => set(0x0201_u32),
    COLOR_MASK @ 31 => set(15_u8),
    LINE_WIDTH @ 36 => set(1.0_f32),
);
initial!(entry, 40, BYTES @ 8 => string);
initial!(error_display, 112,
    TITLE @ 8 => string,
    PRETEXT @ 40 => string,
    CONTENTS @ 72 => string,
);
initial!(factors, 16,
    VITALITY @ 0 => set(1.0_f32),
    DAMAGE @ 4 => set(1.0_f32),
    ARMOR @ 8 => set(1.0_f32),
);
initial!(frame, 328, AO_RANGE @ 276 => set(1.5_f32), DENOISING_RANGE @ 288 => set(100000.0_f32));
initial!(generator, 40, GENERATOR @ 8 => string);
initial!(hud_context, 48, HUMANS @ 16 => set(1_i32), AI_RATE @ 24 => set(2_i32));
initial!(image_info, 48, SAMPLES @ 40 => set(1_i32));
initial!(injected_key, 8, DEPTH @ 0 => set(1.0_f32), STEPS_LEFT @ 4 => set(-1_i32));
initial!(input, 40, NAME @ 0 => string);
initial!(item_connection_data, 48, ATTACHMENT_STR @ 8 => string);
initial!(job_item, 112, TYPE @ 8 => string, PATH @ 40 => string, PATH_ENDING @ 80 => string);
initial!(labeled_color, 48, LABEL @ 0 => string);
initial!(language_data, 112,
    LANGUAGE @ 0 => string,
    LOCAL_LANGUAGE @ 32 => string,
    PER_LEVEL_DATA @ 64 => tree,
);
initial!(lich_particle_sample, 36, COLOR @ 16 => tint);
initial!(lich_particle_state, 104,
    CURRENT @ 0 => lich_particle_sample,
    PREVIOUS @ 36 => lich_particle_sample,
);
initial!(lobby_authority, 56, HOST @ 0 => set(255_u32), LEADERS @ 8 => tree);
initial!(lobby_player, 120,
    NAME @ 8 => string,
    TEAM @ 56 => set(1_i32),
    LOBBY_TEAM @ 60 => set(1_i32),
    CONNECTED @ 72 => set(1_u8),
    SLOT_UID @ 80 => string,
);
initial!(lobby_setting, 280,
    KEY @ 0 => string,
    LABEL @ 32 => string,
    DESCRIPTION @ 64 => string,
    MODES @ 96 => string,
    DEPENDS_ON @ 128 => string,
    PLACEMENT @ 160 => string,
    EVEN_TEAM_DEFAULT @ 228 => set(-1_i32),
    PATH @ 240 => string,
);
initial!(lobby_slot, 104,
    UID @ 8 => string,
    NAME @ 40 => string,
    TEAM @ 72 => set(1_i32),
    SWITCHING_BODY @ 84 => set(-1_i32),
    IS_BOT @ 89 => set(1_u8),
);
initial!(local_lobby_profile, 40, NAME @ 0 => string, SCREEN @ 32 => set(1_i32));
initial!(material_decal, 96,
    COLOR_PATH @ 0 => string,
    NORMAL_PATH @ 32 => string,
    SHADER @ 64 => string,
);
initial!(material_event, 48, SOUNDGROUP @ 8 => string);
initial!(material_particle, 32, PARTICLE_PATH @ 0 => string);
initial!(mechanics, 104,
    MODEL @ 0 => string,
    SHARPNESS @ 32 => string,
    GRIP_HANDS @ 68 => set(1_i32),
);
initial!(menu_item, 612);
initial!(mod_dependency, 56, ID @ 0 => string);
initial!(mod_item, 772);
initial!(morph_target, 496, NAME @ 0 => string);
initial!(objective_zone, 32, RADIUS @ 24 => set(4.0_f32));
initial!(offer, 160,
    ID @ 0 => string,
    LABEL @ 32 => string,
    DESCRIPTION @ 64 => string,
    RECIPIENT @ 108 => set(-1_i32),
    NEXT_RACE @ 124 => set(-1_i32),
);
initial!(online_adapter, 72, MOD_ID @ 0 => string, VERSION @ 32 => string);
initial!(opponent, 64, AVATAR @ 0 => set(-1_i32), TARGET @ 24 => set(-1_i32));
initial!(owner_override_entry, 32, SETTLED_MS @ 24 => set(-1.0_f64));
initial!(plant_blas, 168);
initial!(pose, 323);
initial!(preprocessor_directive, 40, DATA @ 8 => string);
initial!(reinforcement, 40, ACTOR @ 0 => set(-1_i32));
initial!(ribbon_point, 32, COLOR @ 12 => tint);
initial!(run, 576,
    MAP_UPGRADES @ 8 => tree,
    PROFILE_RUN_ID @ 56 => string,
    PROFILE_EVENT @ 88 => string,
    PLAYERS @ 128 => tree,
    TEAMS @ 176 => tree,
    PURCHASE_KEY @ 240 => string,
    PURCHASE_LABEL @ 272 => string,
    CHECKPOINTS @ 312 => tree,
    SURVIVAL_CLEARS @ 376 => tree,
    READY @ 432 => tree,
    XP_SCALES @ 480 => tree,
    SOLD_AUTHORED @ 528 => tree,
);
initial!(sample, 24, BASE @ 12 => set(-1.0_f32), AI_RATE @ 20 => set(2_i32));
initial!(sampler_state, 36,
    MIN_FILTER @ 0 => set(0x2702_u32),
    MAG_FILTER @ 4 => set(0x2601_u32),
    WRAP_S @ 8 => set(0x2901_u32),
    WRAP_T @ 12 => set(0x2901_u32),
    WRAP_R @ 16 => set(0x2901_u32),
    COMPARE_FUNC @ 24 => set(0x0203_u32),
    MAX_ANISOTROPY @ 32 => set(1.0_f32),
);
initial!(saved_level, 256,
    CAMPAIGN_ID_ @ 0 => string,
    SAVE_CATEGORY_ @ 32 => string,
    SAVE_NAME_ @ 64 => string,
    DATA_ @ 96 => tree,
    ARRAY_DATA_ @ 144 => tree,
    DATA_INT32_ @ 192 => tree,
);
initial!(saved_vitals, 16,
    KNOCKED_OUT @ 0 => set(-1_i32),
    TEMP_HEALTH @ 4 => set(1.0_f32),
    BLOOD_HEALTH @ 8 => set(1.0_f32),
    PERMANENT_HEALTH @ 12 => set(1.0_f32),
);
initial!(scaling_snapshot, 160,
    COMPLETIONS @ 16 => tree,
    WIPES @ 64 => tree,
    ENCOUNTERS @ 112 => tree,
);
initial!(scaling_state, 160, SNAPSHOT_ @ 0 => scaling_snapshot);
initial!(searcher, 104,
    TYPE_PATTERN_RE @ 8 => string,
    PATH_ENDING @ 40 => string,
    SEARCHER @ 72 => string,
);
initial!(session_contract, 192,
    NETWORK_VERSION @ 0 => string,
    SAVE_VERSION @ 32 => string,
    FEATURE @ 64 => string,
    RULES @ 144 => tree,
);
initial!(settings, 64, PERFORMANCE_RATE @ 60 => set(2_i32));
initial!(shader, 248,
    NAME @ 8 => string,
    FULL_NAME @ 40 => string,
    TEXT @ 72 => string,
    DUMP_NAME @ 216 => string,
);
initial!(simplify_model, 144);
initial!(simplify_model_input, 96);
initial!(skin, 136,
    ID @ 0 => string,
    LABEL @ 32 => string,
    ARTWORK @ 64 => string,
    PATH @ 96 => string,
);
initial!(skinned_blas, 296, PATH @ 0 => string);
initial!(slide_joint, 144);
initial!(sound_data_copy, 280,
    CURRENT_SEGMENT @ 0 => string,
    CURRENT_SONG_NAME @ 32 => string,
    CURRENT_SONG_TYPE @ 64 => string,
    NEXT_SONG_NAME @ 96 => string,
    NEXT_SONG_TYPE @ 128 => string,
    CURRENT_LAYER_GAINS @ 184 => tree,
);
initial!(sound_source_info, 140);
initial!(team_tier, 16, RECIPIENT @ 12 => set(-1_i32));
initial!(temp_model, 256);
initial!(terrain_bins, 1728);
initial!(terrain_info, 216,
    HEIGHTMAP @ 8 => string,
    COLORMAP @ 40 => string,
    WEIGHTMAP @ 72 => string,
    MODEL_OVERRIDE @ 104 => string,
    SHADER_EXTRA @ 136 => string,
);
initial!(thread, 8);
initial!(timer_snapshot, 96);
initial!(timer_zone, 72, PATH @ 0 => string);
initial!(uniform_ring_buffer, 24, GL_ID @ 4 => set(-1_i32), FILL_FRAME @ 16 => set(u64::MAX));
initial!(zone_time, 104, NAME @ 0 => string);
