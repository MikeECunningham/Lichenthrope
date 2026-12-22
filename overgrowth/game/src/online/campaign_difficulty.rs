//! Online/campaign_difficulty from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

mod armor;
#[path = "campaign_difficulty/checkpoint.rs"]
pub(crate) mod checkpoint;
pub(crate) mod equipment;
pub(crate) mod runtime;
#[rustfmt::skip]
#[path = "bindings/campaign_difficulty.rs"]
mod ffi;
const ARMOR_SLOT_SUPPRESSED: &std::ffi::CStr = c"Armor Slot Suppressed";
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND: usize = 8;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_IS_BOT: usize = 21;
const MOVEMENT_OBJECT_CHARACTER_PATH: usize = 856;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const ENCOUNTER_ORIGINALS: usize = 8;
const ENCOUNTER_BOSSES: usize = 32;
const ENCOUNTER_HOTSPOT: usize = 0;
const ENCOUNTER_GOAL: usize = 4;
const ENCOUNTER_SPAWNED: usize = 152;
const MOVEMENT_OBJECT_STATIC_CHAR: usize = 795;
const REINFORCEMENT_EQUIPMENT: usize = 8;
const REINFORCEMENT_ACTOR: usize = 0;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const NAV_PATH_SUCCESS: usize = 48;
const OBJECT_OBJ_FILE: usize = 144;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const SCENE_GRAPH_LEVEL: usize = 40;
const PAIR_SECOND_2: usize = 32;
const LOBBY_SLOT_ORDER: usize = 4;
const ONLINE_CAMPAIGN_DIFFICULTY_STATE: usize = 5800;
const CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS: usize = 104;
const PAIR_SECOND_3: usize = 4;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const ARMOR_TEMPLATE_REGION: usize = 0;
const ARMOR_TEMPLATE_DESCRIPTION: usize = 8;
const ARMOR_TEMPLATE_ATTACHMENT: usize = 56;
const ATTACHED_ENV_OBJECT_DIRECT_PTR: usize = 8;
const ARMOR_TEMPLATE_PATH: usize = 368;
const ARMOR_TEMPLATE_SCALE: usize = 400;
const VEC3_ENTRIES: usize = 0;
const ATTACHED_ENV_OBJECT_BONE_CONNECTS: usize = 20;
const BONE_CONNECT_BONE_ID: usize = 0;
const BONE_CONNECT_NUM_CONNECTIONS: usize = 4;
const BONE_CONNECT_REL_MAT: usize = 8;
const ARMOR_TEMPLATE_WEARABLE_SLOT: usize = 416;
const ARMOR_TEMPLATE_MIRROR: usize = 436;
const ATTACHMENT_MIRROR_ALLOWED: usize = 124;
const SKELETON_SIMPLE_IK_BONES: usize = 272;
const ATTACHMENT_IK_CHAIN_LABEL: usize = 88;
const PAIR_SECOND_4: usize = 32;
const SIMPLE_IK_BONE_BONE_ID: usize = 0;
const ATTACHMENT_IK_CHAIN_BONE: usize = 120;
const SKELETON_PARENTS: usize = 88;
const SKELETON_SKELETON_ASSET_REF: usize = 344;
const SKELETON_FILE_DATA_SYMMETRY: usize = 296;
const SKELETON_PHYSICS_BONES: usize = 112;
const ATTACHMENT_ANIM: usize = 56;
const PHYSICS_BONE_INITIAL_ROTATION: usize = 40;
const PHYSICS_BONE_INITIAL_POSITION: usize = 28;
const ARMOR_TEMPLATE_REFERENCE_RIG: usize = 424;
const ARMOR_TEMPLATE_REFERENCE_SCALE: usize = 432;
const SKELETON_FILE_DATA_BONE_MATS: usize = 168;
const RIGGED_OBJECT_SKELETON: usize = 2744;
const MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER: usize = 968;
const ASSET_PATH: usize = 16;
const ITEM_OBJECT_SCRIPT_READER_HOLDING: usize = 89;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE: usize = 96;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF: usize = 104;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR: usize = 120;
const RIGGED_OBJECT_ATTACHED_ITEMS: usize = 2512;
const ATTACHED_ITEMS_ITEMS: usize = 0;
const ATTACHED_ITEM_ITEM: usize = 8;
const RIGGED_OBJECT_CHILDREN: usize = 6120;
const PAIR_SECOND_5: usize = 8;
const CAMPAIGN_DIFFICULTY_STATE_APPLIED: usize = 56;
const PAIR_SECOND_6: usize = 4;
const APPLIED_SCALE_THROW_RANKS: usize = 20;
const APPLIED_SCALE_DRILLS: usize = 21;
const RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS: usize = 2472;
const SKELETON_FILE_DATA_SIMPLE_IK_BONES: usize = 216;
const ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID: usize = 16;
const ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY: usize = 0;
const CAMPAIGN_DIFFICULTY_STATE_GEAR: usize = 152;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_7: usize = 8;
const EQUIPMENT_ARMOR: usize = 24;
const SAMPLE_ARMOR: usize = 18;
const SAMPLE_WEAPONS: usize = 19;
const CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS: usize = 8;
const PAIR_SECOND_8: usize = 8;
const ENCOUNTER_EXTRAS: usize = 80;
const EQUIPMENT_ARMOR_ENABLED: usize = 89;
const EQUIPMENT_WEAPONS_ENABLED: usize = 90;
const EQUIPMENT_SEED: usize = 8;
const EQUIPMENT_WEAPONS: usize = 48;
const EQUIPMENT_WEAPONS_GIVEN: usize = 84;
const EQUIPMENT_WEAPON_DONE: usize = 88;
const EQUIPMENT_PURCHASES: usize = 72;
const EQUIPMENT_RESERVED_REGIONS: usize = 76;
const EQUIPMENT_PLAN: usize = 0;
const EQUIPMENT_INTENSITY: usize = 16;
const PLAN_ARMOR_REGIONS: usize = 0;
const PLAN_WEAPON: usize = 4;
const EQUIPMENT_APPLIED_REGIONS: usize = 80;
const CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR: usize = 200;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH: usize = 204;
const REINFORCEMENT_SLOT: usize = 36;
const REINFORCEMENT_SEED: usize = 32;
const ENCOUNTER_REINFORCEMENT_TARGET: usize = 156;
const ENCOUNTER_REINFORCEMENTS_RECHECK: usize = 161;
const CAMPAIGN_DIFFICULTY_STATE_OPPONENTS: usize = 224;
const OPPONENT_AVATAR: usize = 0;
const OPPONENT_TEAM: usize = 4;
const PLAYER_STATE_TEAM: usize = 12;
const OPPONENT_DEPLOYMENT: usize = 8;
const OPPONENT_PLACEMENT_PENDING: usize = 28;
const MOVEMENT_OBJECT_NET_BUFFER: usize = 1592;
const OPPONENT_PENDING_POSITION: usize = 32;
const OPPONENT_NOTICE_UNTIL: usize = 16;
const OPPONENT_QUEUED_AT: usize = 56;
const OPPONENT_PENDING_FACING: usize = 44;
const OPPONENT_TARGET: usize = 24;
const PAIR_FIRST_2: usize = 0;
const CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT: usize = 392;
const CAMPAIGN_DIFFICULTY_STATE_COMBAT: usize = 384;
const CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET: usize = 328;
const CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT: usize = 408;
const PAIR_SECOND_9: usize = 8;
const PAIR_FIRST_3: usize = 0;
const PAIR_FIRST_4: usize = 0;
const PAIR_SECOND_10: usize = 4;
const CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER: usize = 456;
const CAMPAIGN_DIFFICULTY_STATE_ENGAGED: usize = 272;
const PAIR_SECOND_11: usize = 8;
const CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT: usize = 400;
const CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT: usize = 320;
const CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS: usize = 336;
const ENCOUNTER_OPPOSING_SEATS: usize = 104;
const PAIR_SECOND_12: usize = 8;
const ONLINE_OWNER_OVERRIDES: usize = 2440;
const PAIR_FIRST_5: usize = 0;
const PLAYER_STATE_CAMERA_ID: usize = 68;
const SAMPLE_BOTS: usize = 4;
const SAMPLE_HUMANS: usize = 0;
const PLAYER_STATE_CONNECTED: usize = 20;
const SAMPLE_PRESSURE: usize = 8;
const SAMPLE_AI: usize = 17;
const SAMPLE_AI_RATE: usize = 20;
const SAMPLE_STATS: usize = 16;
const SAMPLE_BASE: usize = 12;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const CAMPAIGN_DIFFICULTY_STATE_RESET: usize = 208;
const ENCOUNTER_REINFORCEMENTS_DEFERRED: usize = 160;
const ENCOUNTER_BUDGET_RECRUITS: usize = 0;
const LEVEL_AS_CONTEXTS: usize = 24;
const HOOKED_AS_CONTEXT_CTX: usize = 4224;
const AS_CONTEXT_MODULE: usize = 4488;
const CAMPAIGN_DIFFICULTY_STATE_GRAPH: usize = 0;
const ENCOUNTER_BUDGET_ORIGINALS: usize = 8;
const FACTORS_VITALITY: usize = 0;
const FACTORS_DAMAGE: usize = 4;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const ONLINE_LOADING: usize = 4036;
const PAIR_FIRST_6: usize = 0;
const CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE: usize = 216;
const ONLINE_COOP_CUTSCENE: usize = 6041;
const SCENE_GRAPH_HOTSPOTS: usize = 13432;
const PAIR_FIRST_7: usize = 0;
const ARRAY_M_ELEMS: usize = 0;
const FACTORS_ARMOR: usize = 8;
const FACTORS_AI: usize = 12;
const APPLIED_SCALE_FACTORS: usize = 0;
const ARRAY_M_ELEMS_2: usize = 0;
const HUD_CONTEXT_ONLINE: usize = 0;
const HUD_CONTEXT_HUMANS: usize = 16;
const HUD_CONTEXT_BOTS: usize = 20;
const HUD_CONTEXT_NEXT_PRESSURE: usize = 40;
const HUD_CONTEXT_STATS: usize = 29;
const HUD_CONTEXT_AI_ENABLED: usize = 30;
const HUD_CONTEXT_AI_RATE: usize = 24;
const HUD_CONTEXT_GRAPH: usize = 8;
const ONLINE_DIFFICULTY_HUD_STATE: usize = 5944;
const DIFFICULTY_HUD_STATE_GRAPH: usize = 0;
const DIFFICULTY_HUD_STATE_LEVEL: usize = 8;
const ONLINE_LEVEL_NAME: usize = 2624;
const DIFFICULTY_HUD_STATE_NEXT_UPDATE: usize = 72;
const DIFFICULTY_HUD_STATE_PAYLOAD: usize = 40;
const MAP_EDITOR_STATE: usize = 0;
const HUD_CONTEXT_CAMPAIGN: usize = 28;
const HUD_CONTEXT_PRESSURE: usize = 32;
const LEVEL_SHOWING_RESULTS: usize = 48;
const WEAPON_ITEM: usize = 0;
const WEAPON_PATH: usize = 8;
const WEAPON_ISSUING_AVATAR: usize = 4;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const SEAT_PREPARED: usize = 12;
const BUILD_WEAPONS: usize = 80;
const ASSIGNED_WEAPON_CATEGORY: usize = 0;
const CATEGORY_OFFHAND: usize = 101;
const CATEGORY_GRIP_HANDS: usize = 104;
const SEAT_REPLACED: usize = 16;
const WEAPON_INVENTORY_SLOTS: usize = 0;
const CATEGORY_SHOP: usize = 100;
const PROGRESSION_EQUIPMENT_STATE_PURCHASES: usize = 48;
const ASSIGNED_WEAPON_PURCHASE: usize = 32;
const CATEGORY_ID: usize = 0;
const SKIN_PATH: usize = 96;
const ONLINE_PROGRESSION_EQUIPMENT: usize = 5928;
const PROGRESSION_EQUIPMENT_STATE_SEATS: usize = 0;
const SEAT_ISSUED: usize = 4;
const SEAT_RECALLING: usize = 8;
const PAIR_SECOND_13: usize = 40;
const SEAT_AVATAR: usize = 0;
const PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK: usize = 144;
const PAIR_SECOND_14: usize = 8;
const PROGRESSION_EQUIPMENT_STATE_ARENA_ARMED: usize = 152;
const BUILD_TRAINED: usize = 245;
const BUILD_AI: usize = 240;
const STAT_RANKS_THROW_DISTANCE: usize = 20;
const STAT_RANKS_THROW_SPEED: usize = 24;
const STAT_RANKS_BONE_HEALTH: usize = 0;
const STAT_RANKS_FLESH_HEALTH: usize = 4;
const STAT_RANKS_DAMAGE: usize = 8;
const STAT_RANKS_FALL_RESISTANCE: usize = 16;
const STAT_RANKS_SPEED: usize = 12;
const STAT_RANKS_STEALTH_PASSIVE: usize = 28;
const STAT_RANKS_STEALTH_ACTIVE: usize = 32;
const BUILD_ARMOR: usize = 40;
const PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR: usize = 96;
const MOVEMENT_OBJECT: u32 = 21u32;
const RABBIT: u32 = 1u32;
const WOLF: u32 = 4u32;
const BIG_DOG: u32 = 3u32;
const CAT_OR_DOG: u32 = 2u32;
const RAT: u32 = 0u32;
const ITEM_OBJECT: u32 = 32u32;
const EDF_TRANSLATION: u32 = 2u32;
const EDF_IS_PLAYER: u32 = 20u32;
const EDF_CONNECTIONS: u32 = 12u32;
const EDF_CONNECTIONS_FROM: u32 = 40u32;
const EDF_ITEM_CONNECTIONS: u32 = 13u32;
const EDF_ENV_OBJECT_ATTACH: u32 = 27u32;
const ARMAMENT: u32 = 4u32;
const ENV_OBJECT: u32 = 20u32;
const EDF_FILE_PATH: u32 = 9u32;
const EDF_SCALE: u32 = 3u32;
const HEAD: u32 = 4u32;
const LEFT_FOREARM: u32 = 8u32;
const WOOD: u32 = 1u32;
const CHITIN: u32 = 2u32;
const GREY: u32 = 4u32;
const FRONT: u32 = 1u32;
const BACK: u32 = 2u32;
const RIGHT_FOREARM: u32 = 16u32;
const LEFT_SHOULDER: u32 = 32u32;
const RIGHT_SHOULDER: u32 = 64u32;
const LEFT_THIGH: u32 = 128u32;
const RIGHT_THIGH: u32 = 256u32;
const AT_ATTACHMENT: u32 = 2u32;
const DOG: u32 = 3u32;
const EDF_ROTATION: u32 = 4u32;
const EDF_NO_NAVMESH: u32 = 31u32;
const PROTECTION: u32 = 3u32;
const UNARMED: u32 = 0u32;
const DAGGER: u32 = 1u32;
const SWORD: u32 = 3u32;
const AT_GRIP: u32 = 0u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const INFO: u32 = 4u32;
const TRAINING: u32 = 2u32;
const THROW_DISTANCE: u32 = 5u32;
const THROW_SPEED: u32 = 6u32;
const OBJECT_VALUE: u32 = 7u32;
const ARRAY_VALUE: u32 = 6u32;
const SPEAR: u32 = 4u32;
const WEAPON: u32 = 1u32;
const K_IN_GAME: u32 = 0u32;

// CampaignDifficulty::AIAmount
pub(crate) unsafe extern "C" fn campaign_difficulty_ai_amount(
    humans: i32,
    pressure: f64,
    rate: i32,
) -> f32 {
    ffi::campaign_difficulty_lich_party_ai_amount(humans, pressure, rate)
}

// CampaignDifficulty::EffectivePartySize
pub(crate) unsafe extern "C" fn campaign_difficulty_effective_party_size(
    humans: i32,
    bots: i32,
) -> f32 {
    ffi::campaign_difficulty_lich_party_effective_party_size(humans, bots)
}

// CampaignEquipment::ArmorTier
pub(crate) unsafe extern "C" fn campaign_equipment_armor_tier(
    seed: u32,
    slot_2: u32,
    intensity: f64,
) -> i32 {
    ffi::campaign_equipment_lich_loadout_armor_tier(seed, slot_2, intensity)
}

// CampaignEquipment::RetargetAnchor
pub(crate) unsafe extern "C" fn campaign_equipment_retarget_anchor(
    position: f32,
    reference_bind: f32,
    reference_com: f32,
    reference_scale: f32,
    target_bind: f32,
    target_com: f32,
    target_scale: f32,
    target_model_scale: f32,
) -> f32 {
    ffi::campaign_equipment_lich_loadout_retarget_anchor(
        position,
        reference_bind,
        reference_com,
        reference_scale,
        target_bind,
        target_com,
        target_scale,
        target_model_scale,
    )
}

// CampaignEquipment::Pieces
pub(crate) unsafe extern "C" fn campaign_equipment_pieces(mask: i32) -> i32 {
    ffi::campaign_equipment_lich_loadout_pieces(mask)
}

// CampaignEquipment::ExtraSeed
pub(crate) unsafe extern "C" fn campaign_equipment_extra_seed(
    source: u32,
    hotspot: u32,
    goal: i32,
    slot_2: i32,
) -> u32 {
    ffi::campaign_equipment_lich_loadout_extra_seed(source, hotspot, goal, slot_2)
}

// DifficultyDirector::Rank
pub(crate) unsafe extern "C" fn difficulty_director_rank(plan: i32, option: u32) -> i32 {
    unsafe { ffi::difficulty_director_lich_director_rank(plan, option) }
}

// DifficultyDirector::Options
pub(crate) unsafe extern "C" fn difficulty_director_options(s: Ptr) -> i32 {
    unsafe { ffi::difficulty_director_lich_director_options(s) }
}

// DifficultyDirector::Credits
pub(crate) unsafe extern "C" fn difficulty_director_credits(s: Ptr) -> i32 {
    unsafe { ffi::difficulty_director_lich_director_credits(s) }
}

// DifficultyDirector::Factors
pub(crate) unsafe extern "C" fn difficulty_director_factors(
    output: Ptr,
    plan: i32,
    pressure: f32,
    ai_rate: i32,
) -> Ptr {
    unsafe {
        ffi::difficulty_director_lich_director_factors(output, plan, pressure, ai_rate);
        output
    }
}

// DifficultyDirector::Equipment
pub(crate) unsafe extern "C" fn difficulty_director_equipment(
    output: Ptr,
    plan: i32,
    seed: u32,
    reserved: i32,
) -> Ptr {
    unsafe {
        ffi::difficulty_director_lich_director_equipment(output, plan, seed, reserved);
        output
    }
}

// ArmorProtection::Rating
pub(crate) unsafe extern "C" fn armor_protection_rating(row: Ptr) -> f32 {
    unsafe { ffi::armor_protection_lich_armor_rating(row) }
}

// ArmorProtection::MaterialTier
pub(crate) unsafe extern "C" fn armor_protection_material_tier(name: Ptr, fallback: i32) -> i32 {
    unsafe {
        ffi::armor_protection_lich_material(
            view::characters(name).first,
            view::characters(name).len(),
            fallback,
        )
    }
}

// ArmorProtection::ApplyMaterial
pub(crate) unsafe extern "C" fn armor_protection_apply_material(mesh: Ptr, tier: i32) {
    unsafe {
        let material_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let material = material_storage.create(|dst| {
            ffi::init_script_param(dst);
        });
        ffi::script_param_set_int(material, tier);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            ffi::script_params_insert_script_param(
                ffi::object_get_script_params(mesh),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Armor Material Tier"));
                }),
                tmp_2.create(|dst| {
                    ffi::init_script_param_2(dst, material);
                }),
            );
        }
    }
}

// (anonymous namespace)::Actor
pub(crate) unsafe extern "C" fn anonymous_namespace_actor(graph: Ptr, id: i32) -> Ptr {
    unsafe {
        let object: Ptr = if !graph.is_null() {
            ffi::scene_graph_get_object_from_id(graph, id)
        } else {
            NULL
        };
        if !object.is_null() && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
        {
            object
        } else {
            NULL
        }
    }
}

// (anonymous namespace)::Awake
pub(crate) unsafe extern "C" fn anonymous_namespace_awake(actor: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (!actor.is_null()
                && ffi::movement_object_as_has_var(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                    }),
                ))
                && (ffi::movement_object_as_get_int_var(
                    actor,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"knocked_out"));
                    }),
                ) == 0i32)
        }
    }
}

// (anonymous namespace)::LobbyBot
pub(crate) unsafe extern "C" fn anonymous_namespace_lobby_bot(online: Ptr, id: i32) -> bool {
    unsafe {
        if !(*online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end(dst, range2);
                });
                while ffi::std_detail_different(begin2, end2) {
                    {
                        let player: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if *player
                                .add(PAIR_SECOND)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>()
                                == id
                            {
                                return *player
                                    .add(PAIR_SECOND)
                                    .add(PLAYER_STATE_IS_BOT)
                                    .cast::<bool>();
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        false
    }
}

// (anonymous namespace)::Strength
pub(crate) unsafe extern "C" fn anonymous_namespace_strength(actor: Ptr) -> i32 {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            actor.is_null()
                || !(ffi::movement_object_as_has_var(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"species"));
                    }),
                ))
        } {
            return RABBIT as i32;
        }
        {
            match {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_get_int_var(
                    actor,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"species"));
                    }),
                )
            } {
                1i32 => WOLF as i32,
                2i32 => {
                    (if ffi::basic_string_find(
                        actor.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                        c_text(c"dog_big"),
                    ) != u64::MAX
                    {
                        BIG_DOG
                    } else {
                        CAT_OR_DOG
                    }) as i32
                }
                3i32 => RAT as i32,
                4i32 => CAT_OR_DOG as i32,
                _ => RABBIT as i32,
            }
        }
    }
}

// (anonymous namespace)::OpposesMain
pub(crate) unsafe extern "C" fn anonymous_namespace_opposes_main(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
) -> bool {
    unsafe {
        if actor.is_null() {
            return false;
        }
        if !ffi::online_coop_campaign(online) {
            let reference: Ptr = ffi::anonymous_namespace_actor(
                graph,
                ffi::online_challenge_reference_avatar(online),
            );
            return !reference.is_null() && !ffi::movement_object_as_on_same_team(actor, reference);
        }
        let mut member: bool = false;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if !(ffi::online_campaign_player_on_main_team(
                            online,
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        )) {
                            break 'body_1;
                        }
                        let avatar: Ptr = ffi::anonymous_namespace_actor(
                            graph,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if avatar.is_null() {
                            break 'body_1;
                        }
                        member = true;
                        if ffi::movement_object_as_on_same_team(actor, avatar) {
                            return false;
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        member
    }
}

// (anonymous namespace)::DifficultyTarget
pub(crate) unsafe extern "C" fn anonymous_namespace_difficulty_target(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
) -> bool {
    unsafe {
        if actor.is_null() || *actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() {
            return false;
        }
        let params: Ptr = ffi::object_get_script_params(actor);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Exempt"));
                }),
            ) && (ffi::script_params_as_get_int(
                params,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Exempt"));
                }),
            ) != 0i32)
        } {
            return false;
        }
        if ffi::online_is_competitive(online) {
            return ffi::anonymous_namespace_lobby_bot(online, ffi::object_get_id(actor));
        }
        if ffi::online_is_survival_mode(online) {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return ffi::script_params_has_param(
                    params,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Team"));
                    }),
                );
            }
        }
        ffi::anonymous_namespace_opposes_main(online, graph, actor)
    }
}

// (anonymous namespace)::Hostile
pub(crate) unsafe extern "C" fn anonymous_namespace_hostile(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((!actor.is_null()
                && ffi::movement_object_has_function(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"void SetCampaignScaling(float, float, float, float)"),
                        );
                    }),
                ))
                && (!(ffi::online_is_player_character(online, ffi::object_get_id(actor)))
                    || ffi::anonymous_namespace_lobby_bot(online, ffi::object_get_id(actor))))
                && ffi::anonymous_namespace_difficulty_target(online, graph, actor)
        }
    }
}

// (anonymous namespace)::ExplicitBoss
pub(crate) unsafe extern "C" fn anonymous_namespace_explicit_boss(
    actor: Ptr,
    inferred: bool,
) -> bool {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(actor);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Campaign Boss"));
                }),
            ) {
                ffi::script_params_as_get_int(
                    params,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Campaign Boss"));
                    }),
                ) != 0i32
            } else {
                inferred
            }
        }
    }
}

// (anonymous namespace)::Elite
pub(crate) unsafe extern "C" fn anonymous_namespace_elite(actor: Ptr) -> bool {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(actor);
        // Ordinary story guards also have large scripted knockout shields. That
        // protection alone does not make an encounter a boss fight.
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Damage Resistance"));
                }),
            ) && (ffi::script_params_as_get_float(
                params,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Damage Resistance"));
                }),
            ) >= 1.5f32)
        }
    }
}

// (anonymous namespace)::NearestMainParty
pub(crate) unsafe extern "C" fn anonymous_namespace_nearest_main_party(
    online: Ptr,
    graph: Ptr,
    position: Ptr,
    humans_only: bool,
) -> f32 {
    unsafe {
        let mut nearest: f32 = 1E30_f32;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if !(ffi::online_campaign_player_on_main_team(
                            online,
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        )) || (humans_only && *player.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                        {
                            break 'body_1;
                        }
                        {
                            let actor: Ptr = ffi::anonymous_namespace_actor(
                                graph,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            );
                            if !actor.is_null() {
                                if *actor.add(OBJECT_ENABLED).cast::<bool>()
                                    && ffi::anonymous_namespace_awake(actor)
                                {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                        nearest = *(ffi::std_min(
                                            (&raw mut nearest).cast::<u8>(),
                                            tmp_2.put(ffi::distance(
                                                actor.add(MOVEMENT_OBJECT_POSITION),
                                                position,
                                            )),
                                        ))
                                        .cast::<f32>();
                                    }
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        nearest
    }
}

// (anonymous namespace)::EncounterBudget::Share
pub(crate) unsafe extern "C" fn encounter_budget_share(this: Ptr, slot_2: i32) -> i32 {
    unsafe { ffi::anonymous_namespace_lich_encounter_share(this, slot_2) }
}

// (anonymous namespace)::BudgetEncounter
pub(crate) unsafe extern "C" fn anonymous_namespace_budget_encounter(
    output: Ptr,
    graph: Ptr,
    encounter: Ptr,
    sample: Ptr,
) -> Ptr {
    unsafe {
        let mut rank: i32 = 0i32;
        {
            let range1: Ptr = encounter.add(ENCOUNTER_ORIGINALS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            rank = *(ffi::std_max(
                                (&raw mut rank).cast::<u8>(),
                                tmp.put(ffi::anonymous_namespace_strength(
                                    ffi::anonymous_namespace_actor(graph, id),
                                )),
                            ))
                            .cast::<i32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        ffi::anonymous_namespace_lich_encounter_budget(
            output,
            sample,
            view::elements::<4>(encounter.add(ENCOUNTER_ORIGINALS)).len() as i32,
            !(ffi::set_empty(encounter.add(ENCOUNTER_BOSSES))),
            rank,
            ffi::online_get_original_id(
                ffi::online_instance(),
                *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
            ) as u32,
            *encounter.add(ENCOUNTER_GOAL).cast::<i32>(),
            *encounter.add(ENCOUNTER_SPAWNED).cast::<i32>(),
        );
        output
    }
}

// (anonymous namespace)::ReadyForReinforcements
pub(crate) unsafe extern "C" fn anonymous_namespace_ready_for_reinforcements(actor: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((!actor.is_null() && *actor.add(OBJECT_ENABLED).cast::<bool>())
                && !(*actor.add(MOVEMENT_OBJECT_STATIC_CHAR).cast::<bool>()))
                && !(ffi::movement_object_as_has_var(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"dialogue_control"));
                    }),
                ) && ffi::movement_object_as_get_bool_var(
                    actor,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"dialogue_control"));
                    }),
                ))
        }
    }
}

// (anonymous namespace)::RemoveReinforcement
pub(crate) unsafe extern "C" fn anonymous_namespace_remove_reinforcement(graph: Ptr, extra: Ptr) {
    unsafe {
        {
            let range1: Ptr = extra.add(REINFORCEMENT_EQUIPMENT);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        let object: Ptr = ffi::scene_graph_get_object_from_id(graph, id);
                        if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (ITEM_OBJECT as i32))
                        {
                            let holder: i32 = ffi::item_object_held_by_whom(object);
                            // Loot taken by another character belongs to that character now.
                            if (holder == 1i32.wrapping_neg())
                                || (holder == *extra.add(REINFORCEMENT_ACTOR).cast::<i32>())
                            {
                                ffi::map_editor_delete_id(
                                    *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                    id,
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        if !(ffi::anonymous_namespace_actor(graph, *extra.add(REINFORCEMENT_ACTOR).cast::<i32>()))
            .is_null()
        {
            ffi::map_editor_delete_id(
                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                *extra.add(REINFORCEMENT_ACTOR).cast::<i32>(),
            );
        }
    }
}

// (anonymous namespace)::ReinforcementPosition
pub(crate) unsafe extern "C" fn anonymous_namespace_reinforcement_position(
    online: Ptr,
    graph: Ptr,
    source: Ptr,
    index: i32,
    position: Ptr,
) -> bool {
    unsafe {
        if (*graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null() {
            return false;
        }
        let up_storage = std::pin::pin!(Storage::<12>::new(None));
        let up = up_storage.create(|dst| {
            (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)])).store(dst);
        });
        let navmesh: Ptr = ffi::scene_graph_get_nav_mesh(graph);
        let source_nav_storage = std::pin::pin!(Storage::<16>::new(None));
        let source_nav = source_nav_storage.create(|dst| {
            ffi::init_nav_point(dst);
        });
        if !navmesh.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::nav_point_assign(
                    source_nav,
                    tmp.create(|dst| {
                        ffi::nav_mesh_get_nav_point(
                            dst,
                            navmesh,
                            source.add(MOVEMENT_OBJECT_POSITION),
                        );
                    }),
                );
            }
        }
        let on_navmesh: bool = {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::nav_point_is_success(source_nav)
                && (view::Components::<3>::load(tmp_2.create(|dst| {
                    ffi::nav_point_get_point(dst, source_nav);
                }))
                .sub(view::Components::<3>::load(
                    source.add(MOVEMENT_OBJECT_POSITION),
                ))
                .length_squared()
                    < 4.0f32)
        };
        // FindSafeSpot returns the first world-safe candidate, even if another
        // character occupies it. Rotating its index alone keeps returning the same
        // eight inner-ring positions. Alternate bases also reach the outer space.
        {
            let mut attempt: i32 = 0i32;
            while attempt < 32i32 {
                'body_1: {
                    let base_storage = std::pin::pin!(Storage::<12>::new(None));
                    let base = base_storage.create(|dst| {
                        copy_bytes(source.add(MOVEMENT_OBJECT_POSITION), dst, 12);
                    });
                    if attempt >= 8i32 {
                        let radius: f32 = 1.8_f32
                            + (1.4_f32 * (attempt.wrapping_sub(8i32).wrapping_div(8i32) as f32));
                        let angle: f32 = (attempt.wrapping_add(index).wrapping_rem(8i32) as f32)
                            * 0.785_398_2_f32;
                        {
                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                            {
                                let target = base;
                                view::Components::<3>::load(target)
                                    .add(view::Components::<3>::load(tmp_3.create(|dst| {
                                        (view::Components::<3>([
                                            (ffi::std_cos(angle) * radius),
                                            (0i32 as f32),
                                            (ffi::std_sin(angle) * radius),
                                        ]))
                                        .store(dst);
                                    })))
                                    .store(target)
                            };
                        }
                    }
                    let candidate_storage = std::pin::pin!(Storage::<12>::new(None));
                    let candidate = candidate_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    if {
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        !(ffi::online_find_safe_spot(
                            online,
                            base,
                            tmp_4.create(|dst| {
                                ffi::movement_object_get_facing(source).store(dst);
                            }),
                            if attempt < 8i32 {
                                index.wrapping_add(attempt).wrapping_add(1i32)
                            } else {
                                0i32
                            },
                            candidate,
                            ffi::object_get_id(source),
                        ))
                    } {
                        break 'body_1;
                    }
                    // Alternate bases must remain on this side of walls and ledges, not
                    // find an unrelated safe floor through a wall or on the storey below.
                    if {
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        ((ffi::std_fabs(
                            *candidate.wrapping_add(4).cast::<f32>()
                                - *source
                                    .add(MOVEMENT_OBJECT_POSITION)
                                    .wrapping_add(4)
                                    .cast::<f32>(),
                        ) > 0.6_f32)
                            || !(ffi::bullet_world_check_ray_collision(
                                *graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                                source.add(MOVEMENT_OBJECT_POSITION),
                                candidate,
                            ))
                            .is_null())
                            || !(ffi::bullet_world_check_ray_collision(
                                *graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                                tmp_6.create(|dst| {
                                    view::Components::<3>::load(
                                        source.add(MOVEMENT_OBJECT_POSITION),
                                    )
                                    .add(view::Components::<3>::load(tmp_5.create(|dst| {
                                        ffi::star(dst, up, 0.6_f32);
                                    })))
                                    .store(dst);
                                }),
                                tmp_8.create(|dst| {
                                    view::Components::<3>::load(candidate)
                                        .add(view::Components::<3>::load(tmp_7.create(|dst| {
                                            ffi::star(dst, up, 0.6_f32);
                                        })))
                                        .store(dst);
                                }),
                            ))
                            .is_null()
                    } {
                        break 'body_1;
                    }
                    let mut occupied: bool = false;
                    {
                        let range2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range2).first);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range2).last);
                        });
                        'cycle_2: while view::cursor(begin2) != view::cursor(end2) {
                            'body_2: {
                                let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                                {
                                    let actor: Ptr = object;
                                    if !(*actor.add(OBJECT_ENABLED).cast::<bool>()) {
                                        break 'body_2;
                                    }
                                    let offset_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let offset = offset_storage.create(|dst| {
                                        view::Components::<3>::load(
                                            actor.add(MOVEMENT_OBJECT_POSITION),
                                        )
                                        .sub(view::Components::<3>::load(candidate))
                                        .store(dst);
                                    });
                                    if (ffi::std_fabs(*offset.wrapping_add(4).cast::<f32>())
                                        < 1.8_f32)
                                        && (((*offset.wrapping_add(0).cast::<f32>()
                                            * *offset.wrapping_add(0).cast::<f32>())
                                            + (*offset.wrapping_add(8).cast::<f32>()
                                                * *offset.wrapping_add(8).cast::<f32>()))
                                            < 1.4_f32)
                                    {
                                        occupied = true;
                                        break 'cycle_2;
                                    }
                                }
                            }
                            view::advance_cursor(begin2, 8);
                        }
                    }
                    if occupied {
                        break 'body_1;
                    }
                    if on_navmesh {
                        let candidate_nav_storage = std::pin::pin!(Storage::<16>::new(None));
                        let candidate_nav = candidate_nav_storage.create(|dst| {
                            ffi::nav_mesh_get_nav_point(dst, navmesh, candidate);
                        });
                        if {
                            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_12 =
                                std::pin::pin!(Storage::<56>::new(Some(ffi::drop_nav_path)));
                            (!ffi::nav_point_is_success(candidate_nav)
                                || (view::Components::<3>::load(tmp_9.create(|dst| {
                                    ffi::nav_point_get_point(dst, candidate_nav);
                                }))
                                .sub(view::Components::<3>::load(candidate))
                                .length_squared()
                                    >= 4.0f32))
                                || !(*((tmp_12.create(|dst| {
                                    ffi::nav_mesh_find_path(
                                        dst,
                                        navmesh,
                                        tmp_10.create(|dst| {
                                            ffi::nav_point_get_point(dst, source_nav);
                                        }),
                                        tmp_11.create(|dst| {
                                            ffi::nav_point_get_point(dst, candidate_nav);
                                        }),
                                        65535i32 as u16,
                                        0i32 as u16,
                                    );
                                }))
                                .add(NAV_PATH_SUCCESS))
                                .cast::<bool>())
                        } {
                            break 'body_1;
                        }
                    }
                    view::Components::<3>::load(candidate).store(position);
                    return true;
                }
                attempt = attempt.wrapping_add(1i32);
            }
        }
        false
    }
}

// (anonymous namespace)::CopyParameter
pub(crate) unsafe extern "C" fn anonymous_namespace_copy_parameter(
    online: Ptr,
    dest: Ptr,
    key_value: Ptr,
    param: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            ffi::script_params_insert_script_param(
                dest,
                key_value,
                tmp.create(|dst| {
                    ffi::init_script_param_2(dst, param);
                }),
            );
        }
        if ffi::script_param_is_string(param) {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send(
                    online,
                    ffi::script_params_get_object_id(dest),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, key_value);
                    }),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, ffi::script_param_get_string(param));
                    }),
                    ffi::editor_type(ffi::script_param_editor(param)),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_2(
                            dst,
                            ffi::editor_get_details(ffi::script_param_editor(param)),
                        );
                    }),
                );
            }
        } else {
            if ffi::script_param_is_int(param) || ffi::script_param_is_float(param) {
                ffi::online_send_int_float_script_param(
                    online,
                    ffi::script_params_get_object_id(dest),
                    key_value,
                    param,
                );
            }
        }
    }
}

// (anonymous namespace)::Spawn
pub(crate) unsafe extern "C" fn anonymous_namespace_spawn(
    output: Ptr,
    online: Ptr,
    graph: Ptr,
    source: Ptr,
    index: i32,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_reinforcement)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_reinforcement(dst);
        });
        if !(ffi::online_utility_is_safe_asset_path(source.add(OBJECT_OBJ_FILE)))
            || !(ffi::online_utility_is_safe_character_path(
                source.add(MOVEMENT_OBJECT_CHARACTER_PATH),
            ))
        {
            ffi::init_reinforcement_2(output, result_2);
            return output;
        }
        let position_storage = std::pin::pin!(Storage::<12>::new(None));
        let position = position_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if !ffi::anonymous_namespace_reinforcement_position(online, graph, source, index, position)
        {
            ffi::init_reinforcement_2(output, result_2);
            return output;
        }
        let descriptions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let descriptions = descriptions_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let type_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let type_value = type_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let path = path_storage.create(|dst| {
            ffi::init_path(dst);
        });
        ffi::actors_editor_load_entities_from_file(
            source.add(OBJECT_OBJ_FILE),
            descriptions,
            type_value,
            path,
        );
        {
            let range1: Ptr = descriptions;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let desc: Ptr = view::cursor(begin1);
                    {
                        if (ffi::get_type_from_desc(desc) as i32) != (MOVEMENT_OBJECT as i32) {
                            break 'body_1;
                        }
                        // Fresh actor template: no authored waypoint, hotspot, inventory or
                        // editor-child references may be duplicated from the story actor.
                        ffi::vector_clear(desc.add(ENTITY_DESCRIPTION_CHILDREN));
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_8.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    desc.add(ENTITY_DESCRIPTION_FIELDS),
                                    tmp_5.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::std_remove_if(
                                                    dst,
                                                    tmp.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<32>(
                                                                desc.add(ENTITY_DESCRIPTION_FIELDS),
                                                            )
                                                            .first,
                                                        );
                                                    }),
                                                    tmp_2.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<32>(
                                                                desc.add(ENTITY_DESCRIPTION_FIELDS),
                                                            )
                                                            .last,
                                                        );
                                                    }),
                                                    tmp_3.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 1);
                                                        };
                                                    }),
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_7.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_6.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(
                                                        desc.add(ENTITY_DESCRIPTION_FIELDS),
                                                    )
                                                    .last,
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                        ffi::entity_description_add_vec3(desc, EDF_TRANSLATION, position);
                        {
                            let tmp_9 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::entity_description_add_bool(desc, EDF_IS_PLAYER, tmp_9.put(false));
                        }
                        let object: Ptr = ffi::map_editor_add_entity_from_desc(graph, desc, false);
                        let actor: Ptr = if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32))
                        {
                            object
                        } else {
                            NULL
                        };
                        if actor.is_null() {
                            ffi::init_reinforcement_2(output, result_2);
                            return output;
                        }
                        *result_2.add(REINFORCEMENT_ACTOR).cast::<i32>() =
                            ffi::object_get_id(actor);
                        *actor.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() = false;
                        *actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() = false;
                        *actor.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>() =
                            1i32.wrapping_neg();
                        *actor.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>() = 0i32;
                        *actor.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = true;
                        *actor.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
                        *actor.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
                        ffi::object_set_rotation(actor, ffi::object_get_rotation(source));
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_change_control_script(
                                actor,
                                tmp_10.create(|dst| {
                                    ffi::level_get_npc_script(
                                        dst,
                                        *graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        actor,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_2(
                                online,
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string_2(dst, source.add(OBJECT_OBJ_FILE));
                                }),
                                tmp_12.create(|dst| {
                                    copy_bytes(position, dst, 12);
                                }),
                                ffi::object_get_id(actor),
                                true,
                            );
                        }
                        ffi::movement_object_apply_network_character(
                            actor,
                            source.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                        );
                        ffi::online_send_avatar_character(
                            online,
                            ffi::object_get_id(actor),
                            source.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                        );
                        let keys_storage = std::pin::pin!(Storage::<312>::new(None));
                        let keys = keys_storage.create(|dst| {
                            {
                                zero_bytes(dst, 312);
                                *dst.add(0).cast::<Ptr>() = c_text(c"Teams");
                                *dst.add(8).cast::<Ptr>() = c_text(c"Aggression");
                                *dst.add(16).cast::<Ptr>() = c_text(c"Damage Resistance");
                                *dst.add(24).cast::<Ptr>() = c_text(c"Block Skill");
                                *dst.add(32).cast::<Ptr>() = c_text(c"Block Follow-up");
                                *dst.add(40).cast::<Ptr>() = c_text(c"Ground Aggression");
                                *dst.add(48).cast::<Ptr>() = c_text(c"Attack Speed");
                                *dst.add(56).cast::<Ptr>() = c_text(c"Attack Damage");
                                *dst.add(64).cast::<Ptr>() = c_text(c"Attack Knockback");
                                *dst.add(72).cast::<Ptr>() = c_text(c"Movement Speed");
                                *dst.add(80).cast::<Ptr>() = c_text(c"Character Scale");
                                *dst.add(88).cast::<Ptr>() = c_text(c"Knockout Shield");
                                *dst.add(96).cast::<Ptr>() = c_text(c"Left handed");
                                *dst.add(104).cast::<Ptr>() = c_text(c"Fat");
                                *dst.add(112).cast::<Ptr>() = c_text(c"Muscle");
                                *dst.add(120).cast::<Ptr>() = c_text(c"Ear Size");
                                *dst.add(128).cast::<Ptr>() = c_text(c"Weapon Catch Skill");
                                *dst.add(136).cast::<Ptr>() = c_text(c"Species");
                                *dst.add(144).cast::<Ptr>() = c_text(c"Throw Counter Probability");
                                *dst.add(152).cast::<Ptr>() = c_text(c"Throw Trainer");
                                *dst.add(160).cast::<Ptr>() = c_text(c"Cannot Be Disarmed");
                                *dst.add(168).cast::<Ptr>() = c_text(c"No Look Around");
                                *dst.add(176).cast::<Ptr>() = c_text(c"Stick To Nav Mesh");
                                *dst.add(184).cast::<Ptr>() =
                                    c_text(c"Fear - Causes Fear On Sight");
                                *dst.add(192).cast::<Ptr>() =
                                    c_text(c"Fear - Always Afraid On Sight");
                                *dst.add(200).cast::<Ptr>() =
                                    c_text(c"Fear - Never Afraid On Sight");
                                *dst.add(208).cast::<Ptr>() =
                                    c_text(c"Fear - Afraid At Health Level");
                                *dst.add(216).cast::<Ptr>() = c_text(c"Jump - Initial Velocity");
                                *dst.add(224).cast::<Ptr>() = c_text(c"Jump - Air Control");
                                *dst.add(232).cast::<Ptr>() = c_text(c"Jump - Jump Sustain");
                                *dst.add(240).cast::<Ptr>() = c_text(c"Jump - Jump Sustain Boost");
                                *dst.add(248).cast::<Ptr>() = c_text(c"Focus FOV horizontal");
                                *dst.add(256).cast::<Ptr>() = c_text(c"Focus FOV vertical");
                                *dst.add(264).cast::<Ptr>() = c_text(c"Focus FOV distance");
                                *dst.add(272).cast::<Ptr>() = c_text(c"Peripheral FOV horizontal");
                                *dst.add(280).cast::<Ptr>() = c_text(c"Peripheral FOV vertical");
                                *dst.add(288).cast::<Ptr>() = c_text(c"Peripheral FOV distance");
                                *dst.add(296).cast::<Ptr>() = c_text(c"Fall Damage Multiplier");
                                *dst.add(304).cast::<Ptr>() = c_text(c"Unarmed Stance Override");
                            };
                        });
                        {
                            let range2: Ptr = keys;
                            let mut begin2: Ptr = range2;
                            let end2: Ptr = range2.wrapping_offset((39i64 as isize) * 8);
                            while begin2 != end2 {
                                {
                                    let key_value: Ptr = *begin2.cast::<Ptr>();
                                    {
                                        let params: Ptr = ffi::script_params_get_parameter_map(
                                            ffi::object_get_script_params(source),
                                        );
                                        let it_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let it = {
                                            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            it_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    params,
                                                    tmp_13.create(|dst| {
                                                        ffi::init_basic_string(dst, key_value);
                                                    }),
                                                );
                                            })
                                        };
                                        if {
                                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::std_different(
                                                it,
                                                tmp_14.create(|dst| {
                                                    ffi::map_end(dst, params);
                                                }),
                                            )
                                        } {
                                            {
                                                let tmp_15 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::anonymous_namespace_copy_parameter(
                                                    online,
                                                    ffi::object_get_script_params(actor),
                                                    tmp_15.create(|dst| {
                                                        ffi::init_basic_string(dst, key_value);
                                                    }),
                                                    ffi::rb_tree_const_iterator_get(it)
                                                        .add(PAIR_SECOND_2),
                                                );
                                            }
                                        }
                                    }
                                }
                                begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                        {
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_int(
                                ffi::object_get_script_params(actor),
                                tmp_16.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Source"));
                                }),
                                ffi::online_get_original_id(online, ffi::object_get_id(source)),
                            );
                        }
                        {
                            let tmp_17 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_int(
                                ffi::object_get_script_params(actor),
                                tmp_17.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Boss"));
                                }),
                                0i32,
                            );
                        }
                        {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_int(
                                ffi::object_get_script_params(actor),
                                tmp_18.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Wearing Metal Armor"));
                                }),
                                0i32,
                            );
                        }
                        {
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_add_int_checkbox(
                                ffi::object_get_script_params(actor),
                                tmp_19.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"No Save"));
                                }),
                                true,
                            );
                        }
                        ffi::movement_object_update_script_params(actor);
                        ffi::movement_object_apply_palette(
                            actor,
                            ffi::movement_object_get_palette(source),
                        );
                        // Generated units begin unarmed. Their separate equipment plan, not
                        // the template's late-story inventory, decides if/when they get arms.
                        // Join an ongoing fight without revealing an unaware patrol's targets.
                        if {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                source,
                                tmp_20.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"target_id"));
                                }),
                            )
                        } {
                            let target: i32 = {
                                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_get_int_var(
                                    source,
                                    tmp_21.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"target_id"));
                                    }),
                                )
                            };
                            if ffi::anonymous_namespace_awake(ffi::anonymous_namespace_actor(
                                graph, target,
                            )) {
                                {
                                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::object_receive_script_message(
                                        actor,
                                        tmp_23.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"notice "),
                                                tmp_22.create(|dst| {
                                                    ffi::std_to_string(dst, target);
                                                }),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                        ffi::init_reinforcement_2(output, result_2);
                        return output;
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        ffi::init_reinforcement_2(output, result_2);
        output
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_spawn_callback(
    _environment: Ptr,
    field: Ptr,
) -> bool {
    unsafe {
        {
            (((((*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                == (EDF_TRANSLATION as i32))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_IS_PLAYER as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_CONNECTIONS as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_CONNECTIONS_FROM as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_ITEM_CONNECTIONS as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_ENV_OBJECT_ATTACH as i32))
        }
    }
}

// (anonymous namespace)::LoadoutSeed
pub(crate) unsafe extern "C" fn anonymous_namespace_loadout_seed(online: Ptr, actor: Ptr) -> u32 {
    unsafe {
        let p: Ptr = ffi::object_get_script_params(actor);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                p,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Loadout Seed"));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return ffi::script_params_as_get_int(
                    p,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Loadout Seed"));
                    }),
                ) as u32;
            }
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                p,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Seed"));
                }),
            )
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return ffi::script_params_as_get_int(
                    p,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Campaign Scaling Seed"));
                    }),
                ) as u32;
            }
        }
        if ffi::online_is_competitive(online) {
            let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let seat = seat_storage.create(|dst| {
                ffi::init_player_state(dst);
            });
            if ffi::online_try_get_player_state(online, seat, ffi::object_get_id(actor)) {
                {
                    let slot_2: Ptr = ffi::online_get_lobby_slot(
                        online,
                        *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    );
                    if !slot_2.is_null() {
                        return *slot_2.add(LOBBY_SLOT_ORDER).cast::<u32>();
                    }
                }
            }
        }
        ffi::online_get_original_id(online, ffi::object_get_id(actor)) as u32
    }
}

// (anonymous namespace)::Loadout
pub(crate) unsafe extern "C" fn anonymous_namespace_loadout(
    online: Ptr,
    actor: Ptr,
    unit: Ptr,
) -> i32 {
    unsafe {
        let p: Ptr = ffi::object_get_script_params(actor);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_is_survival_mode(online)
                && ffi::script_params_has_param(
                    p,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Loadout"));
                    }),
                )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return ffi::script_params_as_get_int(
                    p,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Survival Loadout"));
                    }),
                );
            }
        }
        let mut credits: i32 = ffi::difficulty_director_credits(unit);
        if ffi::shared_ptr_as_bool(online.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)) {
            let shares: Ptr =
                (ffi::shared_ptr_access_get(online.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                    .add(CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS);
            let share_storage = std::pin::pin!(Storage::<8>::new(None));
            let share = {
                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                share_storage.create(|dst| {
                    ffi::map_find_2(dst, shares, tmp_3.put(ffi::object_get_id(actor)));
                })
            };
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    share,
                    tmp_4.create(|dst| {
                        ffi::map_end_2(dst, shares);
                    }),
                )
            } {
                credits = *ffi::rb_tree_const_iterator_get_2(share)
                    .add(PAIR_SECOND_3)
                    .cast::<i32>();
            }
        }
        let mut options: i32 = ffi::difficulty_director_options(unit);
        if ffi::anonymous_namespace_strength(actor) == (WOLF as i32) {
            options = options & !(1i32.wrapping_shl((ARMAMENT as i32) as u32));
        }
        crate::director::buy(
            credits,
            options,
            ffi::anonymous_namespace_loadout_seed(online, actor),
        )
    }
}

// (anonymous namespace)::ArmorTemplates
pub(crate) unsafe extern "C" fn anonymous_namespace_armor_templates() -> Ptr {
    unsafe {
        static ONCE_TEMPLATES: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_3));
        let templates = ONCE_TEMPLATES.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                anonymous_namespace_armor_templates_callback(
                    dst,
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                )
            };
        });
        templates
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_armor_templates_callback(
    output: Ptr,
    _environment: Ptr,
) -> Ptr {
    unsafe {
        {
            let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let result_2 = result_2_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            let descriptions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let descriptions = descriptions_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            let type_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let type_value = type_value_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            let file_storage = std::pin::pin!(Storage::<4108>::new(None));
            let file = file_storage.create(|dst| {
                ffi::init_path(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::actors_editor_load_entities_from_file(
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"Data/Objects/lugaru_campaign/turner_armored.xml"),
                        );
                    }),
                    descriptions,
                    type_value,
                    file,
                );
            }
            {
                let range2: Ptr = descriptions;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let actor: Ptr = view::cursor(begin2);
                        {
                            if (ffi::get_type_from_desc(actor) as i32) != (MOVEMENT_OBJECT as i32) {
                                break 'body_1;
                            }
                            let field: Ptr =
                                ffi::entity_description_get_field(actor, EDF_ENV_OBJECT_ATTACH);
                            if field.is_null() {
                                break 'body_1;
                            }
                            let attachments_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let attachments = attachments_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            ffi::deserialize(field.add(ENTITY_DESCRIPTION_FIELD_DATA), attachments);
                            let indices_storage = std::pin::pin!(Storage::<32>::new(None));
                            let indices = indices_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 32);
                                    *dst.add(0).cast::<i32>() = 0i32;
                                    *dst.add(4).cast::<i32>() = 1i32;
                                    *dst.add(8).cast::<i32>() = 2i32;
                                    *dst.add(12).cast::<i32>() = 3i32;
                                    *dst.add(16).cast::<i32>() = 5i32;
                                    *dst.add(20).cast::<i32>() = 7i32;
                                    *dst.add(24).cast::<i32>() = 10i32;
                                    *dst.add(28).cast::<i32>() = 11i32;
                                };
                            });
                            let regions_storage = std::pin::pin!(Storage::<32>::new(None));
                            let regions = regions_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 32);
                                    *dst.add(0).cast::<i32>() = 1i32;
                                    *dst.add(4).cast::<i32>() = 2i32;
                                    *dst.add(8).cast::<i32>() = 8i32;
                                    *dst.add(12).cast::<i32>() = 16i32;
                                    *dst.add(16).cast::<i32>() = 32i32;
                                    *dst.add(20).cast::<i32>() = 64i32;
                                    *dst.add(24).cast::<i32>() = 128i32;
                                    *dst.add(28).cast::<i32>() = 256i32;
                                };
                            });
                            {
                                let mut n: i32 = 0i32;
                                while n < 8i32 {
                                    'body_2: {
                                        let i: u32 = *(array_element::<4>(indices, n as isize))
                                            .cast::<i32>()
                                            as u32;
                                        if (((i as u64)
                                            >= view::elements::<48>(
                                                actor.add(ENTITY_DESCRIPTION_CHILDREN),
                                            )
                                            .len())
                                            || ((i as u64)
                                                >= view::elements::<312>(attachments).len()))
                                            || ((ffi::get_type_from_desc(
                                                view::elements::<48>(
                                                    actor.add(ENTITY_DESCRIPTION_CHILDREN),
                                                )
                                                .get(i as u64),
                                            )
                                                as i32)
                                                != (ENV_OBJECT as i32))
                                        {
                                            break 'body_2;
                                        }
                                        let entry_storage = std::pin::pin!(Storage::<440>::new(
                                            Some(ffi::drop_armor_template)
                                        ));
                                        let entry = entry_storage.create(|dst| {
                                            ffi::init_armor_template(dst);
                                        });
                                        *entry.add(ARMOR_TEMPLATE_REGION).cast::<i32>() =
                                            *(array_element::<4>(regions, n as isize))
                                                .cast::<i32>();
                                        ffi::entity_description_assign(
                                            entry.add(ARMOR_TEMPLATE_DESCRIPTION),
                                            view::elements::<48>(
                                                actor.add(ENTITY_DESCRIPTION_CHILDREN),
                                            )
                                            .get(i as u64),
                                        );
                                        ffi::attached_env_object_assign(
                                            entry.add(ARMOR_TEMPLATE_ATTACHMENT),
                                            view::elements::<312>(attachments).get(i as u64),
                                        );
                                        *entry
                                            .add(ARMOR_TEMPLATE_ATTACHMENT)
                                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                            .cast::<Ptr>() = NULL;
                                        {
                                            let path_field: Ptr =
                                                ffi::entity_description_get_field_2(
                                                    entry.add(ARMOR_TEMPLATE_DESCRIPTION),
                                                    EDF_FILE_PATH,
                                                );
                                            if !path_field.is_null() {
                                                let path_storage =
                                                    std::pin::pin!(Storage::<4108>::new(None));
                                                let path = path_storage.create(|dst| {
                                                    ffi::init_path(dst);
                                                });
                                                ffi::entity_description_field_read_path(
                                                    path_field, path,
                                                );
                                                {
                                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::basic_string_assign(
                                                        entry.add(ARMOR_TEMPLATE_PATH),
                                                        tmp_2.create(|dst| {
                                                            ffi::path_get_original_path_str(
                                                                dst, path,
                                                            );
                                                        }),
                                                    );
                                                }
                                            }
                                        }
                                        {
                                            let scale: Ptr = ffi::entity_description_get_field_2(
                                                entry.add(ARMOR_TEMPLATE_DESCRIPTION),
                                                EDF_SCALE,
                                            );
                                            if !scale.is_null() {
                                                ffi::memread(
                                                    entry
                                                        .add(ARMOR_TEMPLATE_SCALE)
                                                        .add(VEC3_ENTRIES),
                                                    4u64,
                                                    3i32 as u64,
                                                    scale.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                                );
                                            }
                                        }
                                        if !(view::characters(entry.add(ARMOR_TEMPLATE_PATH))
                                            .is_empty())
                                        {
                                            ffi::vector_push_back(result_2, entry);
                                        }
                                    }
                                    n = n.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
            // Stock helmet's calibrated head-bone fit (the same biped rig family).
            ffi::vector_clear(descriptions);
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::actors_editor_load_entities_from_file(
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"Data/Objects/Gear/dog_armor/dog_armor_helmet.xml"),
                        );
                    }),
                    descriptions,
                    type_value,
                    file,
                );
            }
            if !(view::elements::<48>(descriptions).is_empty()) {
                let helmet_storage =
                    std::pin::pin!(Storage::<440>::new(Some(ffi::drop_armor_template)));
                let helmet = helmet_storage.create(|dst| {
                    ffi::init_armor_template(dst);
                });
                *helmet.add(ARMOR_TEMPLATE_REGION).cast::<i32>() = HEAD as i32;
                ffi::entity_description_assign(
                    helmet.add(ARMOR_TEMPLATE_DESCRIPTION),
                    view::elements::<48>(descriptions).first,
                );
                ffi::basic_string_assign_2(
                    helmet.add(ARMOR_TEMPLATE_PATH),
                    c_text(c"Data/Objects/Gear/dog_armor/dog_armor_helmet.xml"),
                );
                {
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_4.create(|dst| {
                        (view::Components::<3>::splat(1.269_37_f32)).store(dst);
                    }))
                    .store(helmet.add(ARMOR_TEMPLATE_SCALE));
                }
                {
                    let range3: Ptr = helmet
                        .add(ARMOR_TEMPLATE_ATTACHMENT)
                        .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                    let mut begin3: Ptr = range3;
                    let end3: Ptr = range3.wrapping_offset((4i64 as isize) * 72);
                    while begin3 != end3 {
                        {
                            let bone: Ptr = begin3;
                            {
                                *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() = 1i32.wrapping_neg();
                                *bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() = 0i32;
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                                    ffi::mat4_assign(
                                        bone.add(BONE_CONNECT_REL_MAT),
                                        tmp_5.create(|dst| {
                                            ffi::init_mat4(dst, 1.0f32);
                                        }),
                                    );
                                }
                            }
                        }
                        begin3 = begin3.wrapping_offset((1i32 as isize) * 72);
                    }
                }
                let head: Ptr = helmet
                    .add(ARMOR_TEMPLATE_ATTACHMENT)
                    .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                *head.add(BONE_CONNECT_BONE_ID).cast::<i32>() = 31i32;
                *head.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() = 1i32;
                let fit_storage = std::pin::pin!(Storage::<64>::new(None));
                let fit = fit_storage.create(|dst| {
                    {
                        zero_bytes(dst, 64);
                        *dst.add(0).cast::<f32>() = 0.995_96_f32;
                        *dst.add(4).cast::<f32>() = -0.038_971_7_f32;
                        *dst.add(8).cast::<f32>() = -0.080_908_6_f32;
                        *dst.add(12).cast::<f32>() = 0i32 as f32;
                        *dst.add(16).cast::<f32>() = 0.057_344_f32;
                        *dst.add(20).cast::<f32>() = 0.969_329_f32;
                        *dst.add(24).cast::<f32>() = 0.238_984_f32;
                        *dst.add(28).cast::<f32>() = 0i32 as f32;
                        *dst.add(32).cast::<f32>() = 0.069_113_4_f32;
                        *dst.add(36).cast::<f32>() = -0.242_658_f32;
                        *dst.add(40).cast::<f32>() = 0.967_647_f32;
                        *dst.add(44).cast::<f32>() = 0i32 as f32;
                        *dst.add(48).cast::<f32>() = 0.007_827_76_f32;
                        *dst.add(52).cast::<f32>() = 0.626_611_f32;
                        *dst.add(56).cast::<f32>() = 0.348_953_f32;
                        *dst.add(60).cast::<f32>() = 1_f32;
                    };
                });
                {
                    let mut i_2: i32 = 0i32;
                    while i_2 < 16i32 {
                        {
                            *(ffi::mat4_at(head.add(BONE_CONNECT_REL_MAT), i_2)).cast::<f32>() =
                                *(array_element::<4>(fit, i_2 as isize)).cast::<f32>();
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                ffi::vector_push_back(result_2, helmet);
            }
            ffi::init_vector_4(output, result_2);
            output
        }
    }
}

// (anonymous namespace)::WoodenGuardTemplates

// The rabbit plate has real item attachment poses for arms, shoulders and
// legs. Reuse them on each rig, including the wearable's authored mirror.
pub(crate) unsafe extern "C" fn anonymous_namespace_wooden_guard_templates() -> Ptr {
    unsafe {
        static ONCE_TEMPLATES: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_3));
        let templates = ONCE_TEMPLATES.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                anonymous_namespace_wooden_guard_templates_callback(
                    dst,
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                )
            };
        });
        templates
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_wooden_guard_templates_callback(
    output: Ptr,
    _environment: Ptr,
) -> Ptr {
    unsafe {
        {
            let pieces_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let pieces = pieces_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path = path_storage.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    c_text(c"Data/Objects/Gear/rabbit_gear/large_wood_plate.xml"),
                );
            });
            let descriptions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let descriptions = descriptions_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            let type_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let type_value = type_value_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            let file_storage = std::pin::pin!(Storage::<4108>::new(None));
            let file = file_storage.create(|dst| {
                ffi::init_path(dst);
            });
            ffi::actors_editor_load_entities_from_file(path, descriptions, type_value, file);
            if view::elements::<48>(descriptions).is_empty() {
                ffi::init_vector_4(output, pieces);
                return output;
            }
            let slots_storage = std::pin::pin!(Storage::<24>::new(None));
            let slots = slots_storage.create(|dst| {
                {
                    zero_bytes(dst, 24);
                    *dst.add(0).cast::<Ptr>() = c_text(c"Data/Items/attachments/rightlowerarm.xml");
                    *dst.add(8).cast::<Ptr>() = c_text(c"Data/Items/attachments/rightshoulder.xml");
                    *dst.add(16).cast::<Ptr>() = c_text(c"Data/Items/attachments/rightthigh.xml");
                };
            });
            {
                let mut region: u32 = 3i32 as u32;
                while region < (9i32 as u32) {
                    {
                        let piece_storage =
                            std::pin::pin!(Storage::<440>::new(Some(ffi::drop_armor_template)));
                        let piece = piece_storage.create(|dst| {
                            ffi::init_armor_template(dst);
                        });
                        *piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>() = 1i32.wrapping_shl(region);
                        ffi::basic_string_assign_3(piece.add(ARMOR_TEMPLATE_PATH), path);
                        ffi::entity_description_assign(
                            piece.add(ARMOR_TEMPLATE_DESCRIPTION),
                            view::elements::<48>(descriptions).first,
                        );
                        *piece.add(ARMOR_TEMPLATE_WEARABLE_SLOT).cast::<Ptr>() = *(array_element::<
                            8,
                        >(
                            slots,
                            (region.wrapping_sub(3i32 as u32)).wrapping_div(2i32 as u32) as isize,
                        ))
                        .cast::<Ptr>();
                        *piece.add(ARMOR_TEMPLATE_MIRROR).cast::<bool>() =
                            region.wrapping_rem(2i32 as u32) == (1i32 as u32);
                        ffi::vector_push_back(pieces, piece);
                    }
                    region = region.wrapping_add(1u32);
                }
            }
            ffi::init_vector_4(output, pieces);
            output
        }
    }
}

// (anonymous namespace)::FitWearableGuard
pub(crate) unsafe extern "C" fn anonymous_namespace_fit_wearable_guard(
    piece: Ptr,
    skeleton: Ptr,
    model_scale: f32,
    fit: Ptr,
) -> bool {
    unsafe {
        let slot_2_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let slot_2 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            slot_2_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            *piece.add(ARMOR_TEMPLATE_WEARABLE_SLOT).cast::<Ptr>(),
                        );
                    }),
                );
            })
        };
        if !ffi::asset_ref_valid(slot_2)
            || (*piece.add(ARMOR_TEMPLATE_MIRROR).cast::<bool>()
                && !(*ffi::asset_ref_get(slot_2)
                    .add(ATTACHMENT_MIRROR_ALLOWED)
                    .cast::<bool>()))
        {
            return false;
        }
        let chain_storage = std::pin::pin!(Storage::<8>::new(None));
        let chain = chain_storage.create(|dst| {
            ffi::sherwood_v3_table_find(
                dst,
                skeleton.add(SKELETON_SIMPLE_IK_BONES),
                ffi::asset_ref_get(slot_2).add(ATTACHMENT_IK_CHAIN_LABEL),
            );
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                chain,
                tmp_2.create(|dst| {
                    ffi::sherwood_v3_table_end(dst, skeleton.add(SKELETON_SIMPLE_IK_BONES));
                }),
            )
        } {
            return false;
        }
        let mut bone: i32 = *ffi::templated_iterator_get(chain)
            .add(PAIR_SECOND_4)
            .add(SIMPLE_IK_BONE_BONE_ID)
            .cast::<i32>();
        {
            let mut depth: i32 = 0i32;
            while depth
                < *ffi::asset_ref_get(slot_2)
                    .add(ATTACHMENT_IK_CHAIN_BONE)
                    .cast::<i32>()
            {
                {
                    if ((bone as u32) as u64)
                        >= view::elements::<4>(skeleton.add(SKELETON_PARENTS)).len()
                    {
                        return false;
                    }
                    bone = *(view::elements::<4>(skeleton.add(SKELETON_PARENTS)).get(bone as u64))
                        .cast::<i32>();
                }
                depth = depth.wrapping_add(1i32);
            }
        }
        let symmetry: Ptr = (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(
            skeleton.add(SKELETON_SKELETON_ASSET_REF),
        )))
        .add(SKELETON_FILE_DATA_SYMMETRY);
        if *piece.add(ARMOR_TEMPLATE_MIRROR).cast::<bool>() {
            if ((bone as u32) as u64) >= view::elements::<4>(symmetry).len() {
                return false;
            }
            bone = *(view::elements::<4>(symmetry).get(bone as u64)).cast::<i32>();
        }
        if ((bone as u32) as u64)
            >= view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).len()
        {
            return false;
        }
        let local_storage = std::pin::pin!(Storage::<64>::new(None));
        let local = local_storage.create(|dst| {
            ffi::load_attach_pose(
                dst,
                ffi::asset_ref_get(slot_2).add(ATTACHMENT_ANIM),
                ffi::asset_ref_get(slot_2).add(ATTACHMENT_IK_CHAIN_LABEL),
                skeleton,
                (&raw mut bone).cast::<u8>(),
                *piece.add(ARMOR_TEMPLATE_MIRROR).cast::<bool>(),
                false,
                *ffi::asset_ref_get(slot_2)
                    .add(ATTACHMENT_IK_CHAIN_BONE)
                    .cast::<i32>(),
            );
        });
        if ((bone as u32) as u64)
            >= view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).len()
        {
            return false;
        }
        // Item attachment animations use weapon axes. UpdateAttachedItem performs
        // this same quarter-turn before displaying the item; an environment mesh
        // needs it too or the wooden plate crosses the limb instead of guarding it.
        let item_axes_storage = std::pin::pin!(Storage::<64>::new(None));
        let item_axes = item_axes_storage.create(|dst| {
            ffi::init_mat4_2(dst, local);
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_column(
                local,
                1i32,
                tmp_3.create(|dst| {
                    ffi::mat4_get_column_vec3(item_axes, 2i32).store(dst);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_column(
                local,
                2i32,
                tmp_5.create(|dst| {
                    ffi::star(
                        dst,
                        tmp_4.create(|dst| {
                            ffi::mat4_get_column_vec3(item_axes, 1i32).store(dst);
                        }),
                        -1.0f32,
                    );
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_translation_part(
                local,
                tmp_7.create(|dst| {
                    ffi::star(
                        dst,
                        tmp_6.create(|dst| {
                            ffi::mat4_get_translation_part(local).store(dst);
                        }),
                        model_scale,
                    );
                }),
            );
        }
        let physics_bone: Ptr =
            view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(bone as u64);
        // The display bone already includes inverse bind rotation/translation.
        // Convert the physical item socket into the corresponding skin-space fit.
        {
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                fit.add(BONE_CONNECT_REL_MAT),
                tmp_8.create(|dst| {
                    ffi::mat4_star(dst, physics_bone.add(PHYSICS_BONE_INITIAL_ROTATION), local);
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_add_translation(
                fit.add(BONE_CONNECT_REL_MAT),
                tmp_9.create(|dst| {
                    ffi::div(
                        dst,
                        physics_bone.add(PHYSICS_BONE_INITIAL_POSITION),
                        model_scale,
                    );
                }),
            );
        }
        *fit.add(BONE_CONNECT_BONE_ID).cast::<i32>() = bone;
        *fit.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() = 1i32;
        true
    }
}

// (anonymous namespace)::ChitinTemplates
pub(crate) unsafe extern "C" fn anonymous_namespace_chitin_templates() -> Ptr {
    unsafe {
        static ONCE_TEMPLATES: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_3));
        let templates = ONCE_TEMPLATES.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                anonymous_namespace_chitin_templates_callback(
                    dst,
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                )
            };
        });
        templates
    }
}
pub(crate) unsafe extern "C" fn invoke_callback(_environment: Ptr, t: Ptr) -> bool {
    unsafe { *t.add(ARMOR_TEMPLATE_REGION).cast::<i32>() == (LEFT_FOREARM as i32) }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_chitin_templates_callback(
    output: Ptr,
    _environment: Ptr,
) -> Ptr {
    unsafe {
        {
            let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let result_2 = result_2_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            let actors_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let actors = actors_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            let type_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let type_value = type_value_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            let file_storage = std::pin::pin!(Storage::<4108>::new(None));
            let file = file_storage.create(|dst| {
                ffi::init_path(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::actors_editor_load_entities_from_file(
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Data/Prefabs/handofouran.xml"));
                    }),
                    actors,
                    type_value,
                    file,
                );
            }
            {
                let range2: Ptr = actors;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let actor: Ptr = view::cursor(begin2);
                        {
                            if (ffi::get_type_from_desc(actor) as i32) != (MOVEMENT_OBJECT as i32) {
                                break 'body_1;
                            }
                            let field: Ptr =
                                ffi::entity_description_get_field(actor, EDF_ENV_OBJECT_ATTACH);
                            if field.is_null() {
                                break 'body_1;
                            }
                            let attachments_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let attachments = attachments_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            ffi::deserialize(field.add(ENTITY_DESCRIPTION_FIELD_DATA), attachments);
                            // Use the stock armored cat's fitted pieces, rather than applying
                            // dog mesh offsets to a different model. The other arm is mirrored.
                            let indices_storage = std::pin::pin!(Storage::<36>::new(None));
                            let indices = indices_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 36);
                                    *dst.add(0).cast::<i32>() = 3i32;
                                    *dst.add(4).cast::<i32>() = 4i32;
                                    *dst.add(8).cast::<i32>() = 0i32;
                                    *dst.add(12).cast::<i32>() = 7i32;
                                    *dst.add(16).cast::<i32>() = 7i32;
                                    *dst.add(20).cast::<i32>() = 1i32;
                                    *dst.add(24).cast::<i32>() = 2i32;
                                    *dst.add(28).cast::<i32>() = 9i32;
                                    *dst.add(32).cast::<i32>() = 10i32;
                                };
                            });
                            let reference_storage =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                            let reference = {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                reference_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_2(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_2.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Data/Skeletons/r_male_cat.xml"),
                                            );
                                        }),
                                    );
                                })
                            };
                            if !ffi::asset_ref_valid_2(reference) {
                                break 'body_1;
                            }
                            {
                                let mut region: u32 = 0i32 as u32;
                                while region < (9i32 as u32) {
                                    'body_2: {
                                        let index: u32 =
                                            *(array_element::<4>(indices, region as isize))
                                                .cast::<i32>()
                                                as u32;
                                        if ((index as u64)
                                            >= view::elements::<48>(
                                                actor.add(ENTITY_DESCRIPTION_CHILDREN),
                                            )
                                            .len())
                                            || ((index as u64)
                                                >= view::elements::<312>(attachments).len())
                                        {
                                            break 'body_2;
                                        }
                                        let piece_storage = std::pin::pin!(Storage::<440>::new(
                                            Some(ffi::drop_armor_template)
                                        ));
                                        let piece = piece_storage.create(|dst| {
                                            ffi::init_armor_template(dst);
                                        });
                                        *piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>() =
                                            1i32.wrapping_shl(region);
                                        ffi::entity_description_assign(
                                            piece.add(ARMOR_TEMPLATE_DESCRIPTION),
                                            view::elements::<48>(
                                                actor.add(ENTITY_DESCRIPTION_CHILDREN),
                                            )
                                            .get(index as u64),
                                        );
                                        ffi::attached_env_object_assign(
                                            piece.add(ARMOR_TEMPLATE_ATTACHMENT),
                                            view::elements::<312>(attachments).get(index as u64),
                                        );
                                        *piece
                                            .add(ARMOR_TEMPLATE_ATTACHMENT)
                                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                            .cast::<Ptr>() = NULL;
                                        *piece.add(ARMOR_TEMPLATE_REFERENCE_RIG).cast::<Ptr>() =
                                            c_text(c"Data/Skeletons/r_male_cat.xml");
                                        *piece.add(ARMOR_TEMPLATE_REFERENCE_SCALE).cast::<f32>() =
                                            0.960_78_f32;
                                        {
                                            let path_field: Ptr =
                                                ffi::entity_description_get_field_2(
                                                    piece.add(ARMOR_TEMPLATE_DESCRIPTION),
                                                    EDF_FILE_PATH,
                                                );
                                            if !path_field.is_null() {
                                                let path_storage =
                                                    std::pin::pin!(Storage::<4108>::new(None));
                                                let path = path_storage.create(|dst| {
                                                    ffi::init_path(dst);
                                                });
                                                ffi::entity_description_field_read_path(
                                                    path_field, path,
                                                );
                                                {
                                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(
                                                        Some(ffi::drop_basic_string,)
                                                    ));
                                                    ffi::basic_string_assign(
                                                        piece.add(ARMOR_TEMPLATE_PATH),
                                                        tmp_3.create(|dst| {
                                                            ffi::path_get_original_path_str(
                                                                dst, path,
                                                            );
                                                        }),
                                                    );
                                                }
                                            }
                                        }
                                        {
                                            let scale: Ptr = ffi::entity_description_get_field_2(
                                                piece.add(ARMOR_TEMPLATE_DESCRIPTION),
                                                EDF_SCALE,
                                            );
                                            if !scale.is_null() {
                                                ffi::memread(
                                                    piece
                                                        .add(ARMOR_TEMPLATE_SCALE)
                                                        .add(VEC3_ENTRIES),
                                                    4u64,
                                                    3i32 as u64,
                                                    scale.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                                );
                                            }
                                        }
                                        if (region == (3i32 as u32)) || (region == (4i32 as u32)) {
                                            // The prefab straps armchunk to the upper arm. Move its fitted
                                            // offset to the same forearm bone used by the stock bracer,
                                            // before mirroring and retargeting it to the wearer's rig.
                                            let guards: Ptr =
                                                ffi::anonymous_namespace_armor_templates();
                                            let guard_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let guard = {
                                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_6 = std::pin::pin!(Storage::<1>::new(None));
                                                guard_storage.create(|dst| {
                                                    ffi::std_find_if(
                                                        dst,
                                                        tmp_4.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<440>(guards).first,
                                                            );
                                                        }),
                                                        tmp_5.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<440>(guards).last,
                                                            );
                                                        }),
                                                        tmp_6.create(|dst| {
                                                            {
                                                                zero_bytes(dst, 1);
                                                            };
                                                        }),
                                                    );
                                                })
                                            };
                                            if {
                                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                                view::cursor(guard)
                                                    == view::cursor(tmp_7.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<440>(guards).last,
                                                        );
                                                    }))
                                            } {
                                                break 'body_2;
                                            }
                                            let wrist: i32 = *view::cursor(guard)
                                                .add(ARMOR_TEMPLATE_ATTACHMENT)
                                                .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)
                                                .add(BONE_CONNECT_BONE_ID)
                                                .cast::<i32>();
                                            let bind: Ptr = (ffi::skeleton_asset_get_data(
                                                ffi::asset_ref_get_2(reference),
                                            ))
                                            .add(SKELETON_FILE_DATA_BONE_MATS);
                                            if ((wrist as u32) as u64)
                                                >= view::elements::<64>(bind).len()
                                            {
                                                break 'body_2;
                                            }
                                            {
                                                let range5: Ptr = piece
                                                    .add(ARMOR_TEMPLATE_ATTACHMENT)
                                                    .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                                                let mut begin5: Ptr = range5;
                                                let end5: Ptr =
                                                    range5.wrapping_offset((4i64 as isize) * 72);
                                                while begin5 != end5 {
                                                    'body_3: {
                                                        let bone: Ptr = begin5;
                                                        {
                                                            if *bone
                                                                .add(BONE_CONNECT_NUM_CONNECTIONS)
                                                                .cast::<i32>()
                                                                != 0i32
                                                            {
                                                                if ((*bone
                                                                    .add(BONE_CONNECT_BONE_ID)
                                                                    .cast::<i32>()
                                                                    as u32)
                                                                    as u64)
                                                                    >= view::elements::<64>(bind)
                                                                        .len()
                                                                {
                                                                    *bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() = 0i32;
                                                                    break 'body_3;
                                                                }
                                                                {
                                                                    let tmp_8 = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    let tmp_9 = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    let tmp_10 = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    let tmp_11 = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    ffi::mat4_add_translation(
                                                                        bone.add(BONE_CONNECT_REL_MAT),
                                                                         tmp_11.create(|dst|{
                                                                            ffi::star(
                                                                                dst,
                                                                                 tmp_10.create(|dst|{
                                                                                    view::Components::<3>::load(
                                                                                        tmp_8.create(|dst|{
                                                                                            ffi::mat4_get_translation_part(view::elements::<64>(bind).get(wrist as u64)).store(dst);
                                                                                        })
                                                                                    ).sub(view::Components::<3>::load(
                                                                                        tmp_9.create(|dst|{
                                                                                            ffi::mat4_get_translation_part(view::elements::<64>(bind).get(*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64)).store(dst);
                                                                                        })
                                                                                    )).store(dst);
                                                                                }),
                                                                                 *piece.add(ARMOR_TEMPLATE_REFERENCE_SCALE).cast::<f32>()
                                                                            );
                                                                        })
                                                                    );
                                                                }
                                                                *bone
                                                                    .add(BONE_CONNECT_BONE_ID)
                                                                    .cast::<i32>() = wrist;
                                                            }
                                                        }
                                                    }
                                                    begin5 = begin5
                                                        .wrapping_offset((1i32 as isize) * 72);
                                                }
                                            }
                                        }
                                        if region == (4i32 as u32) {
                                            {
                                                let place =
                                                    piece.add(ARMOR_TEMPLATE_SCALE).wrapping_add(0);
                                                *place.cast::<f32>() = *place.cast::<f32>()
                                                    * (1i32.wrapping_neg() as f32);
                                            };
                                            {
                                                let range5_2: Ptr = piece
                                                    .add(ARMOR_TEMPLATE_ATTACHMENT)
                                                    .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                                                let mut begin5_2: Ptr = range5_2;
                                                let end5_2: Ptr =
                                                    range5_2.wrapping_offset((4i64 as isize) * 72);
                                                while begin5_2 != end5_2 {
                                                    'body_4: {
                                                        let bone_2: Ptr = begin5_2;
                                                        {
                                                            if *bone_2
                                                                .add(BONE_CONNECT_NUM_CONNECTIONS)
                                                                .cast::<i32>()
                                                                != 0i32
                                                            {
                                                                if ((*bone_2.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u32) as u64) >= view::elements::<4>(
                                                                    (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(reference))).add(SKELETON_FILE_DATA_SYMMETRY)
                                                                ).len() {
                                                                    *bone_2.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() = 0i32;
                                                                    break 'body_4;
                                                                }
                                                                *bone_2.add(BONE_CONNECT_BONE_ID).cast::<i32>() = *(view::elements::<4>(
                                                                    (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(reference))).add(SKELETON_FILE_DATA_SYMMETRY)
                                                                ).get(*bone_2.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64)).cast::<i32>();
                                                                {
                                                                    let tmp_12 = std::pin::pin!(
                                                                        Storage::<20>::new(None)
                                                                    );
                                                                    let tmp_13 = std::pin::pin!(
                                                                        Storage::<16>::new(None)
                                                                    );
                                                                    let range7:Ptr=tmp_13.create(|dst|{
                                                                        {
                                                                            let items=tmp_12.create(|dst|{
                                                                                {
                                                                                    zero_bytes(dst,20);
                                                                                    *dst.add(0).cast::<i32>() = 1i32;
                                                                                    *dst.add(4).cast::<i32>() = 2i32;
                                                                                    *dst.add(8).cast::<i32>() = 4i32;
                                                                                    *dst.add(12).cast::<i32>() = 8i32;
                                                                                    *dst.add(16).cast::<i32>() = 12i32;
                                                                                };
                                                                            });
                                                                            *dst.cast::<Ptr>() = items;
                                                                            *dst.add(8).cast::<usize>() = 5;
                                                                        };
                                                                    });
                                                                    let mut begin7: Ptr =
                                                                        ffi::initializer_list_begin(
                                                                            range7,
                                                                        );
                                                                    let end7: Ptr =
                                                                        ffi::initializer_list_end(
                                                                            range7,
                                                                        );
                                                                    while begin7 != end7 {
                                                                        {
                                                                            let k: i32 = *begin7
                                                                                .cast::<i32>();
                                                                            {
                                                                                {
                                                                                    let place=ffi::mat4_at(bone_2.add(BONE_CONNECT_REL_MAT), k);
                                                                                    *place.cast::<f32>() = *place.cast::<f32>() * (1i32.wrapping_neg() as f32);
                                                                                };
                                                                            }
                                                                        }
                                                                        begin7 = begin7
                                                                            .wrapping_offset(
                                                                                (1i32 as isize) * 4,
                                                                            );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    begin5_2 = begin5_2
                                                        .wrapping_offset((1i32 as isize) * 72);
                                                }
                                            }
                                        }
                                        {
                                            let target = piece.add(ARMOR_TEMPLATE_SCALE);
                                            view::Components::<3>::load(target)
                                                .div(view::Components::<3>::splat(
                                                    *piece
                                                        .add(ARMOR_TEMPLATE_REFERENCE_SCALE)
                                                        .cast::<f32>(),
                                                ))
                                                .store(target)
                                        };
                                        if !(view::characters(piece.add(ARMOR_TEMPLATE_PATH))
                                            .is_empty())
                                        {
                                            ffi::vector_push_back(result_2, piece);
                                        }
                                    }
                                    region = region.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
            ffi::init_vector_4(output, result_2);
            output
        }
    }
}

// (anonymous namespace)::GreyTemplates
pub(crate) unsafe extern "C" fn anonymous_namespace_grey_templates() -> Ptr {
    unsafe {
        static ONCE_TEMPLATES: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_3));
        let templates = ONCE_TEMPLATES.get(|dst| {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                anonymous_namespace_grey_templates_callback(
                    dst,
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                )
            };
        });
        templates
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_grey_templates_callback(
    output: Ptr,
    _environment: Ptr,
) -> Ptr {
    unsafe {
        {
            let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let result_2 = result_2_storage.create(|dst| {
                ffi::init_vector_5(dst, ffi::anonymous_namespace_armor_templates());
            });
            {
                let range2: Ptr = result_2;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<440>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<440>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let piece: Ptr = view::cursor(begin2);
                        {
                            let slash: u64 = ffi::basic_string_find_last_of(
                                piece.add(ARMOR_TEMPLATE_PATH),
                                47i8,
                            );
                            {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    piece.add(ARMOR_TEMPLATE_PATH),
                                    tmp_2.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"Data/Objects/therium/Gear/dog_armour_grey/"),
                                            tmp.create(|dst| {
                                                ffi::basic_string_substr(
                                                    dst,
                                                    piece.add(ARMOR_TEMPLATE_PATH),
                                                    slash.wrapping_add(1i32 as u64),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            let descriptions_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                            let descriptions = descriptions_storage.create(|dst| {
                                ffi::init_vector(dst);
                            });
                            let type_value_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let type_value = type_value_storage.create(|dst| {
                                ffi::init_basic_string_3(dst);
                            });
                            let file_storage = std::pin::pin!(Storage::<4108>::new(None));
                            let file = file_storage.create(|dst| {
                                ffi::init_path(dst);
                            });
                            ffi::actors_editor_load_entities_from_file(
                                piece.add(ARMOR_TEMPLATE_PATH),
                                descriptions,
                                type_value,
                                file,
                            );
                            if !(view::elements::<48>(descriptions).is_empty()) {
                                ffi::entity_description_assign(
                                    piece.add(ARMOR_TEMPLATE_DESCRIPTION),
                                    view::elements::<48>(descriptions).first,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 440);
                }
            }
            ffi::init_vector_4(output, result_2);
            output
        }
    }
}

// (anonymous namespace)::ShopArmorTemplates
pub(crate) unsafe extern "C" fn anonymous_namespace_shop_armor_templates(material: i32) -> Ptr {
    unsafe {
        if material == (WOOD as i32) {
            return ffi::anonymous_namespace_wooden_guard_templates();
        }
        if material == (CHITIN as i32) {
            return ffi::anonymous_namespace_chitin_templates();
        }
        if material == (GREY as i32) {
            ffi::anonymous_namespace_grey_templates()
        } else {
            ffi::anonymous_namespace_armor_templates()
        }
    }
}

// (anonymous namespace)::ChainDepth
pub(crate) unsafe extern "C" fn anonymous_namespace_chain_depth(
    actor: Ptr,
    chain: Ptr,
    target: i32,
) -> i32 {
    unsafe {
        let skeleton: Ptr = ffi::movement_object_rigged_object(actor).add(RIGGED_OBJECT_SKELETON);
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            found_storage.create(|dst| {
                ffi::sherwood_v3_table_find(
                    dst,
                    skeleton.add(SKELETON_SIMPLE_IK_BONES),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, chain);
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                found,
                tmp_2.create(|dst| {
                    ffi::sherwood_v3_table_end(dst, skeleton.add(SKELETON_SIMPLE_IK_BONES));
                }),
            )
        } {
            return 1i32.wrapping_neg();
        }
        let mut bone: i32 = *ffi::templated_iterator_get(found)
            .add(PAIR_SECOND_4)
            .add(SIMPLE_IK_BONE_BONE_ID)
            .cast::<i32>();
        {
            let mut n: i32 = 0i32;
            while ((n < 5i32) && (bone >= 0i32))
                && (((bone as u32) as u64)
                    < view::elements::<4>(skeleton.add(SKELETON_PARENTS)).len())
            {
                {
                    if bone == target {
                        return n;
                    }
                    bone = *(view::elements::<4>(skeleton.add(SKELETON_PARENTS)).get(bone as u64))
                        .cast::<i32>();
                }
                n = n.wrapping_add(1i32);
            }
        }
        1i32.wrapping_neg()
    }
}

// (anonymous namespace)::AuthoredPieceRegions
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_piece_regions(
    actor: Ptr,
    object: Ptr,
    attachment: Ptr,
    depth: i32,
    coverage: Ptr,
    include_inactive: bool,
) -> i32 {
    unsafe {
        if (object.is_null() || (depth > 5i32))
            || (!include_inactive && !(*object.add(OBJECT_ENABLED).cast::<bool>()))
        {
            return 0i32;
        }
        let params: Ptr = ffi::object_get_script_params(object);
        let added: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Campaign Armor Region"));
                }),
            ) || ffi::script_params_has_param(
                params,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Armor Region"));
                }),
            )
        };
        if added && coverage.is_null() {
            return 0i32;
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::init_basic_string_2(dst, object.add(OBJECT_OBJ_FILE));
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_replace(
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::characters(path).first);
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(dst, view::characters(path).last);
                }),
                tmp_5.put(92i8),
                tmp_6.put(47i8),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<1>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
            tmp_11.create(|dst| {
                ffi::std_transform(
                    dst,
                    tmp_7.create(|dst| {
                        view::set_pointer(dst, view::characters(path).first);
                    }),
                    tmp_8.create(|dst| {
                        view::set_pointer(dst, view::characters(path).last);
                    }),
                    tmp_9.create(|dst| {
                        view::set_pointer(dst, view::characters(path).first);
                    }),
                    tmp_10.create(|dst| {
                        {
                            zero_bytes(dst, 1);
                        };
                    }),
                );
            });
        }
        let mut region: i32 = 0i32;
        if ffi::basic_string_find(path, c_text(c"/dog_armor/dog_armor.xml")) != u64::MAX {
            region = 511i32;
        } else {
            if (ffi::basic_string_find(path, c_text(c"breastplate")) != u64::MAX)
                || (ffi::basic_string_find(path, c_text(c"chestplate")) != u64::MAX)
            {
                region = FRONT as i32;
            } else {
                if ffi::basic_string_find(path, c_text(c"backplate")) != u64::MAX {
                    region = BACK as i32;
                } else {
                    if ffi::basic_string_find(path, c_text(c"helmet")) != u64::MAX {
                        region = HEAD as i32;
                    } else {
                        let mut bone: Ptr = attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                        {
                            let range5: Ptr = attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                            let mut begin5: Ptr = range5;
                            let end5: Ptr = range5.wrapping_offset((4i64 as isize) * 72);
                            while begin5 != end5 {
                                {
                                    let candidate: Ptr = begin5;
                                    {
                                        if *candidate
                                            .add(BONE_CONNECT_NUM_CONNECTIONS)
                                            .cast::<i32>()
                                            > *bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>()
                                        {
                                            bone = candidate;
                                        }
                                    }
                                }
                                begin5 = begin5.wrapping_offset((1i32 as isize) * 72);
                            }
                        }
                        let la: i32 = ffi::anonymous_namespace_chain_depth(
                            actor,
                            c_text(c"leftarm"),
                            *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>(),
                        );
                        let ra: i32 = ffi::anonymous_namespace_chain_depth(
                            actor,
                            c_text(c"rightarm"),
                            *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>(),
                        );
                        let ll: i32 = ffi::anonymous_namespace_chain_depth(
                            actor,
                            c_text(c"left_leg"),
                            *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>(),
                        );
                        let rl: i32 = ffi::anonymous_namespace_chain_depth(
                            actor,
                            c_text(c"right_leg"),
                            *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>(),
                        );
                        let anchor_storage = std::pin::pin!(Storage::<12>::new(None));
                        let anchor = anchor_storage.create(|dst| {
                            ffi::mat4_get_translation_part(bone.add(BONE_CONNECT_REL_MAT))
                                .store(dst);
                        });
                        let left: bool = if ((la >= 0i32) as i32) != ((ra >= 0i32) as i32) {
                            la >= 0i32
                        } else {
                            if ((ll >= 0i32) as i32) != ((rl >= 0i32) as i32) {
                                ll >= 0i32
                            } else {
                                *anchor.wrapping_add(0).cast::<f32>() >= (0i32 as f32)
                            }
                        };
                        if ffi::basic_string_find(
                            path,
                            c_text(c"/rabbit_gear/large_wood_plate.xml"),
                        ) != u64::MAX
                        {
                            // A wooden plate can be mounted at several different sockets.
                            // Authored guards sometimes also wear it on the front or back.
                            let arm: i32 = crate::math::scalar::maximum::<i32>(la, ra);
                            if (arm >= 0i32) && (arm <= 2i32) {
                                region = (if left { LEFT_FOREARM } else { RIGHT_FOREARM }) as i32;
                            } else {
                                if arm >= 3i32 {
                                    region =
                                        (if left { LEFT_SHOULDER } else { RIGHT_SHOULDER }) as i32;
                                } else {
                                    if crate::math::scalar::maximum::<i32>(ll, rl) >= 3i32 {
                                        region =
                                            (if left { LEFT_THIGH } else { RIGHT_THIGH }) as i32;
                                    } else {
                                        if ffi::anonymous_namespace_chain_depth(
                                            actor,
                                            c_text(c"torso"),
                                            *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>(),
                                        ) >= 0i32
                                        {
                                            // The stock shoulder wearable uses torso bone zero. Match its
                                            // real socket before treating an untagged plate as body armor.
                                            let model_scale: f32 = ffi::rigged_object_get_char_scale(
                                                ffi::movement_object_rigged_object(actor),
                                            )
                                                / ffi::character_script_getter_get_model_scale(
                                                    actor.add(
                                                        MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER,
                                                    ),
                                                );
                                            let mut nearest: f32 = 0.08_f32 * 0.08_f32;
                                            {
                                                let range10: Ptr =
                                                    ffi::anonymous_namespace_wooden_guard_templates(
                                                    );
                                                let begin10_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin10 = begin10_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<440>(range10).first,
                                                    );
                                                });
                                                let end10_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end10 = end10_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<440>(range10).last,
                                                    );
                                                });
                                                while view::cursor(begin10) != view::cursor(end10) {
                                                    {
                                                        let piece: Ptr = view::cursor(begin10);
                                                        {
                                                            if (*piece
                                                                .add(ARMOR_TEMPLATE_REGION)
                                                                .cast::<i32>()
                                                                == (LEFT_SHOULDER as i32))
                                                                || (*piece
                                                                    .add(ARMOR_TEMPLATE_REGION)
                                                                    .cast::<i32>()
                                                                    == (RIGHT_SHOULDER as i32))
                                                            {
                                                                let fit_storage = std::pin::pin!(
                                                                    Storage::<72>::new(Some(
                                                                        ffi::drop_bone_connect,
                                                                    ))
                                                                );
                                                                let fit=fit_storage.create(|dst|{
                                                                    {
                                                                        zero_bytes(dst,72);
                                                                        ffi::init_mat4_3(dst.add(BONE_CONNECT_REL_MAT));
                                                                    };
                                                                });
                                                                if ffi::anonymous_namespace_fit_wearable_guard(
                                                                    piece,
                                                                     ffi::movement_object_rigged_object(actor).add(RIGGED_OBJECT_SKELETON),
                                                                     model_scale,
                                                                     fit
                                                                ) && (*fit.add(BONE_CONNECT_BONE_ID).cast::<i32>() == *bone.add(BONE_CONNECT_BONE_ID).cast::<i32>()) {
                                                                    let distance:f32={
                                                                        let tmp_12=std::pin::pin!(Storage::<12>::new(None));
                                                                        view::Components::<3>::load(anchor).sub(view::Components::<3>::load(
                                                                            tmp_12.create(|dst|{
                                                                                ffi::mat4_get_translation_part(fit.add(BONE_CONNECT_REL_MAT)).store(dst);
                                                                            })
                                                                        )).length_squared()
                                                                    };
                                                                    if distance < nearest {
                                                                        nearest = distance;
                                                                        region = *piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>();
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    view::advance_cursor(begin10, 440);
                                                }
                                            }
                                            if !(region != 0i32) {
                                                region = (if *anchor.wrapping_add(8).cast::<f32>()
                                                    >= (0i32 as f32)
                                                {
                                                    FRONT
                                                } else {
                                                    BACK
                                                })
                                                    as i32;
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            if (ffi::basic_string_find(path, c_text(c"lower_arm")) != u64::MAX)
                                || (ffi::basic_string_find(path, c_text(c"armchunk")) != u64::MAX)
                            {
                                region = (if left { LEFT_FOREARM } else { RIGHT_FOREARM }) as i32;
                            } else {
                                if (ffi::basic_string_find(path, c_text(c"shoulder")) != u64::MAX)
                                    && ((ffi::basic_string_find(path, c_text(c"armor"))
                                        != u64::MAX)
                                        || (ffi::basic_string_find(path, c_text(c"armour"))
                                            != u64::MAX))
                                {
                                    region =
                                        (if left { LEFT_SHOULDER } else { RIGHT_SHOULDER }) as i32;
                                } else {
                                    if (ffi::basic_string_find(path, c_text(c"hip_plate"))
                                        != u64::MAX)
                                        || (ffi::basic_string_find(path, c_text(c"thighpiece"))
                                            != u64::MAX)
                                    {
                                        region =
                                            (if left { LEFT_THIGH } else { RIGHT_THIGH }) as i32;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if !coverage.is_null() {
            if added {
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    region = ffi::script_params_as_get_int(
                        params,
                        tmp_14.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                if ffi::script_params_has_param(
                                    params,
                                    tmp_13.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Progression Armor Region"),
                                        );
                                    }),
                                ) {
                                    c_text(c"Progression Armor Region")
                                } else {
                                    c_text(c"Campaign Armor Region")
                                },
                            );
                        }),
                    );
                }
            }
            if region != 0i32 {
                let mut tier: i32 = {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    if ffi::script_params_has_param(
                        params,
                        tmp_15.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Armor Material Tier"));
                        }),
                    ) {
                        ffi::script_params_as_get_int(
                            params,
                            tmp_16.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Armor Material Tier"));
                            }),
                        )
                    } else {
                        ffi::armor_protection_material_tier(path, 0i32)
                    }
                };
                if !(tier != 0i32) {
                    // Custom plates may identify leather or cloth only through their surface.
                    let surface_storage =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                    let surface = surface_storage.create(|dst| {
                        (if (ffi::object_get_type(object) as i32) == (ENV_OBJECT as i32) {
                            ffi::env_object_get_material(
                                dst,
                                object,
                                ffi::object_get_translation(object),
                            )
                        } else {
                            ffi::init_asset_ref(dst)
                        });
                    });
                    let name_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let name = name_storage.create(|dst| {
                        (if ffi::asset_ref_valid_3(surface) {
                            ffi::init_basic_string_2(
                                dst,
                                ffi::asset_ref_get_3(surface).add(ASSET_PATH),
                            )
                        } else {
                            ffi::init_basic_string(dst, c_text(c""))
                        });
                    });
                    {
                        let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_20 = std::pin::pin!(Storage::<1>::new(None));
                        let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_21.create(|dst| {
                            ffi::std_transform_2(
                                dst,
                                tmp_17.create(|dst| {
                                    view::set_pointer(dst, view::characters(name).first);
                                }),
                                tmp_18.create(|dst| {
                                    view::set_pointer(dst, view::characters(name).last);
                                }),
                                tmp_19.create(|dst| {
                                    view::set_pointer(dst, view::characters(name).first);
                                }),
                                tmp_20.create(|dst| {
                                    {
                                        zero_bytes(dst, 1);
                                    };
                                }),
                            );
                        });
                    }
                    tier = ffi::armor_protection_material_tier_2(name);
                }
                {
                    let mut i: u32 = 0i32 as u32;
                    while (i as u64) < ffi::array_size(coverage) {
                        {
                            if (region & 1i32.wrapping_shl(i)) != 0i32 {
                                *(coverage.wrapping_add(((i as u64) as usize).wrapping_mul(4)))
                                    .cast::<i32>() = crate::math::scalar::maximum::<i32>(
                                    (coverage.wrapping_add(((i as u64) as usize).wrapping_mul(4)))
                                        .cast::<i32>()
                                        .read(),
                                    tier,
                                );
                            }
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
            }
        }
        if ffi::object_is_group_derived(object) {
            let children_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let children = children_storage.create(|dst| {
                ffi::init_vector_6(dst);
            });
            ffi::object_get_children(object, children);
            {
                let range2: Ptr = children;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let child: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            region = region
                                | ffi::anonymous_namespace_authored_piece_regions(
                                    actor,
                                    child,
                                    attachment,
                                    depth.wrapping_add(1i32),
                                    coverage,
                                    include_inactive,
                                );
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
        region
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_piece_regions_callback(
    _environment: Ptr,
    c: u8,
) -> i32 {
    unsafe { ffi::tolower(c as i32) }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_piece_regions_callback_2(
    _environment: Ptr,
    c: u8,
) -> i32 {
    unsafe { ffi::tolower(c as i32) }
}

// (anonymous namespace)::WearableItemRegions

// Authored gear can also be an ItemObject connected to a wearable socket,
// outside the rig's list of attached environment meshes.
pub(crate) unsafe extern "C" fn anonymous_namespace_wearable_item_regions(
    connection: Ptr,
    include_inactive: bool,
) -> i32 {
    unsafe {
        if ((((!(*connection
            .add(ITEM_OBJECT_SCRIPT_READER_HOLDING)
            .cast::<bool>())
            || ((*connection
                .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
                .cast::<u32>() as i32)
                != (AT_ATTACHMENT as i32)))
            || !ffi::item_object_script_reader_valid(connection))
            || (!include_inactive
                && !(*ffi::item_object_script_reader_get(connection)
                    .add(OBJECT_ENABLED)
                    .cast::<bool>())))
            || !(ffi::asset_ref_valid(connection.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF))))
            || (ffi::basic_string_find(
                ffi::item_get_obj_path(ffi::asset_ref_get_4(ffi::item_object_item_ref(
                    ffi::item_object_script_reader_get(connection),
                ))),
                c_text(c"/rabbit_gear/large_wood_plate.xml"),
            ) == u64::MAX)
        {
            return 0i32;
        }
        let socket: Ptr = connection.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF);
        let left: bool = *connection
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
            .cast::<bool>();
        let mut slot_2: i32 = 0i32;
        if ffi::basic_string_find(
            ffi::asset_ref_get(socket).add(ASSET_PATH),
            c_text(c"rightshoulder.xml"),
        ) != u64::MAX
        {
            slot_2 = if left { 5i32 } else { 6i32 };
        } else {
            if ffi::std_equal(
                ffi::asset_ref_get(socket).add(ATTACHMENT_IK_CHAIN_LABEL),
                c_text(c"rightarm"),
            ) {
                slot_2 = if *ffi::asset_ref_get(socket)
                    .add(ATTACHMENT_IK_CHAIN_BONE)
                    .cast::<i32>()
                    <= 2i32
                {
                    if left { 3i32 } else { 4i32 }
                } else {
                    if left { 5i32 } else { 6i32 }
                };
            } else {
                if ffi::std_equal(
                    ffi::asset_ref_get(socket).add(ATTACHMENT_IK_CHAIN_LABEL),
                    c_text(c"right_leg"),
                ) && (*ffi::asset_ref_get(socket)
                    .add(ATTACHMENT_IK_CHAIN_BONE)
                    .cast::<i32>()
                    >= 3i32)
                {
                    slot_2 = if left { 7i32 } else { 8i32 };
                } else {
                    return 0i32;
                }
            }
        }
        1i32.wrapping_shl(slot_2 as u32)
    }
}

// (anonymous namespace)::WornItemRegions
pub(crate) unsafe extern "C" fn anonymous_namespace_worn_item_regions(
    actor: Ptr,
    coverage: Ptr,
) -> i32 {
    unsafe {
        let mut mask: i32 = 0i32;
        {
            let range1: Ptr = ffi::movement_object_rigged_object(actor)
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let attachment: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let regions: i32 = ffi::anonymous_namespace_wearable_item_regions(
                            attachment.add(ATTACHED_ITEM_ITEM),
                        );
                        mask = mask | regions;
                        if !coverage.is_null() {
                            {
                                let mut slot_2: u32 = 0i32 as u32;
                                while (slot_2 as u64) < ffi::array_size(coverage) {
                                    {
                                        if (regions & 1i32.wrapping_shl(slot_2)) != 0i32 {
                                            {
                                                *(coverage.wrapping_add(
                                                    ((slot_2 as u64) as usize).wrapping_mul(4),
                                                ))
                                                .cast::<i32>() = crate::math::scalar::maximum::<i32>(
                                                    (coverage.wrapping_add(
                                                        ((slot_2 as u64) as usize).wrapping_mul(4),
                                                    ))
                                                    .cast::<i32>()
                                                    .read(),
                                                    WOOD as i32,
                                                );
                                            }
                                        }
                                    }
                                    slot_2 = slot_2.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        mask
    }
}

// (anonymous namespace)::ArmorSlotSuppressed
pub(crate) unsafe extern "C" fn anonymous_namespace_armor_slot_suppressed(object: Ptr) -> bool {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(object);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, crate::c_text(ARMOR_SLOT_SUPPRESSED));
                }),
            ) && (ffi::script_params_as_get_int(
                ffi::object_get_script_params(object),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, crate::c_text(ARMOR_SLOT_SUPPRESSED));
                }),
            ) > 0i32)
        }
    }
}

// (anonymous namespace)::PublishArmor
pub(crate) unsafe extern "C" fn anonymous_namespace_publish_armor(
    online: Ptr,
    actor: Ptr,
    mask: i32,
) {
    unsafe {
        let keys_storage = std::pin::pin!(Storage::<32>::new(None));
        let keys = keys_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = c_text(c"campaign_vitality_mult");
                *dst.add(8).cast::<Ptr>() = c_text(c"campaign_damage_mult");
                *dst.add(16).cast::<Ptr>() = c_text(c"campaign_armor_mult");
                *dst.add(24).cast::<Ptr>() = c_text(c"campaign_ai_bonus");
            };
        });
        let values_storage = std::pin::pin!(Storage::<16>::new(None));
        let values = values_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<f32>() = 1_f32;
                *dst.add(4).cast::<f32>() = 1_f32;
                *dst.add(8).cast::<f32>() = 1_f32;
                *dst.add(12).cast::<f32>() = 0i32 as f32;
            };
        });
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    if {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_as_has_var(
                            actor,
                            tmp.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    *(array_element::<8>(keys, i as isize)).cast::<Ptr>(),
                                );
                            }),
                        )
                    } {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *(array_element::<4>(values, i as isize)).cast::<f32>() =
                                ffi::movement_object_as_get_float_var(
                                    actor,
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            *(array_element::<8>(keys, i as isize)).cast::<Ptr>(),
                                        );
                                    }),
                                );
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if ffi::online_is_player_character(online, ffi::object_get_id(actor))
            && !(ffi::anonymous_namespace_lobby_bot(online, ffi::object_get_id(actor)))
        {
            *values.cast::<f32>() = {
                let place = values.wrapping_add(4);
                *place.cast::<f32>() = {
                    let place = values.wrapping_add(8);
                    *place.cast::<f32>() = 1_f32;
                    *place.cast::<f32>()
                };
                *place.cast::<f32>()
            };
            *values.wrapping_add(12).cast::<f32>() = 0i32 as f32;
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_has_var(
                actor,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                }),
            )
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_int_var(
                    actor,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                    }),
                    mask,
                );
            }
        }
        let base: f32 = {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ffi::movement_object_as_has_var(
                actor,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                }),
            ) {
                ffi::movement_object_as_get_float_var(
                    actor,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                    }),
                )
            } else {
                -1.0f32
            }
        };
        let scales: Ptr =
            (ffi::shared_ptr_access_get(online.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_APPLIED);
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            it_storage.create(|dst| {
                ffi::map_find_3(dst, scales, tmp_7.put(ffi::object_get_id(actor)));
            })
        };
        let (throws, drills) = {
            let end = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_equal_2(
                it,
                end.create(|dst| {
                    ffi::map_end_3(dst, scales);
                }),
            ) {
                (0, 0)
            } else {
                let applied = ffi::rb_tree_const_iterator_get_3(it).add(PAIR_SECOND_6);
                (
                    *applied.add(APPLIED_SCALE_THROW_RANKS),
                    *applied.add(APPLIED_SCALE_DRILLS),
                )
            }
        };
        ffi::online_receive_campaign_scale(
            online,
            ffi::online_get_original_id(online, ffi::object_get_id(actor)),
            *values.cast::<f32>(),
            *values.wrapping_add(4).cast::<f32>(),
            1_f32,
            *values.wrapping_add(12).cast::<f32>(),
            mask,
            base,
            throws,
            drills,
        );
        ffi::online_send_4(
            online,
            ffi::online_get_original_id(online, ffi::object_get_id(actor)),
            *values.cast::<f32>(),
            *values.wrapping_add(4).cast::<f32>(),
            1i32,
            *values.wrapping_add(12).cast::<f32>(),
            mask,
            base,
            throws,
            drills,
        );
    }
}

// The path selects a verified local template. A checkpoint carries the
// actor and region, never an entity description or a native rig pointer.
pub(crate) unsafe fn restore_armor(
    graph: Ptr,
    actor: Ptr,
    path: &[u8],
    region: i32,
    material: i32,
    request: crate::main::scenegraph::roster::Reservation<'_>,
) -> i32 {
    unsafe {
        for tier in 1..=4 {
            if material != 0 && tier != material {
                continue;
            }
            let pool = view::elements::<440>(ffi::anonymous_namespace_shop_armor_templates(tier));
            for i in 0..pool.len() {
                let piece = pool.get(i);
                if *piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>() == region
                    && crate::text::bytes(piece.add(ARMOR_TEMPLATE_PATH)) == path
                {
                    return fit_piece(
                        ffi::online_instance(),
                        graph,
                        actor,
                        piece,
                        material,
                        Some(request),
                    );
                }
            }
        }
        -1
    }
}

// (anonymous namespace)::AddArmorPiece
pub(crate) unsafe extern "C" fn anonymous_namespace_add_armor_piece(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
    piece: Ptr,
    material: i32,
) -> i32 {
    unsafe { fit_piece(online, graph, actor, piece, material, None) }
}

unsafe fn fit_piece(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
    piece: Ptr,
    material: i32,
    request: Option<crate::main::scenegraph::roster::Reservation<'_>>,
) -> i32 {
    use crate::main::scenegraph::roster::{self, Factory, Part};
    unsafe {
        let rigged: Ptr = ffi::movement_object_rigged_object(actor);
        let fixed = crate::main::scenegraph::placements::fixed_fitting();
        if rigged.is_null()
            || (!fixed
                && view::elements::<28>(rigged.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS))
                    .is_empty())
        {
            return 1i32.wrapping_neg();
        }
        let attachment_storage =
            std::pin::pin!(Storage::<312>::new(Some(ffi::drop_attached_env_object)));
        let attachment = attachment_storage.create(|dst| {
            ffi::init_attached_env_object(dst, piece.add(ARMOR_TEMPLATE_ATTACHMENT));
        });
        let mut count: i32 = 0i32;
        let scale: f32 = ffi::rigged_object_get_char_scale(rigged);
        let piece_scale_storage = std::pin::pin!(Storage::<12>::new(None));
        let piece_scale = piece_scale_storage.create(|dst| {
            copy_bytes(piece.add(ARMOR_TEMPLATE_SCALE), dst, 12);
        });
        if !(ffi::asset_ref_valid_2(
            rigged
                .add(RIGGED_OBJECT_SKELETON)
                .add(SKELETON_SKELETON_ASSET_REF),
        )) {
            return 1i32.wrapping_neg();
        }
        let target_data: Ptr = ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(
            rigged
                .add(RIGGED_OBJECT_SKELETON)
                .add(SKELETON_SKELETON_ASSET_REF),
        ));
        let model_scale: f32 = scale
            / ffi::character_script_getter_get_model_scale(
                actor.add(MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER),
            );
        if !ffi::std_isfinite(model_scale) || (model_scale <= (0i32 as f32)) {
            return 1i32.wrapping_neg();
        }
        let turner_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let turner = turner_storage.create(|dst| {
            ffi::init_asset_ref_2(dst);
        });
        if (*piece.add(ARMOR_TEMPLATE_WEARABLE_SLOT).cast::<Ptr>()).is_null()
            && ((*piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>() != (HEAD as i32))
                || !(*piece.add(ARMOR_TEMPLATE_REFERENCE_RIG).cast::<Ptr>()).is_null())
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                ffi::asset_ref_assign(
                    turner,
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if !(*piece.add(ARMOR_TEMPLATE_REFERENCE_RIG).cast::<Ptr>())
                                        .is_null()
                                    {
                                        *piece.add(ARMOR_TEMPLATE_REFERENCE_RIG).cast::<Ptr>()
                                    } else {
                                        c_text(c"Data/Skeletons/r_turner.xml")
                                    },
                                );
                            }),
                        );
                    }),
                );
            }
        }
        if !(*piece.add(ARMOR_TEMPLATE_WEARABLE_SLOT).cast::<Ptr>()).is_null() {
            if !(ffi::anonymous_namespace_fit_wearable_guard(
                piece,
                rigged.add(RIGGED_OBJECT_SKELETON),
                model_scale,
                attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS),
            )) {
                return 1i32.wrapping_neg();
            }
        } else {
            if (*piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>() == (HEAD as i32))
                && (*piece.add(ARMOR_TEMPLATE_REFERENCE_RIG).cast::<Ptr>()).is_null()
            {
                let head_storage = std::pin::pin!(Storage::<8>::new(None));
                let head = {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    head_storage.create(|dst| {
                        ffi::sherwood_v3_table_find_2(
                            dst,
                            rigged
                                .add(RIGGED_OBJECT_SKELETON)
                                .add(SKELETON_SIMPLE_IK_BONES),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"head"));
                            }),
                        );
                    })
                };
                if {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    (ffi::ska_detailv3_equal_2(
                        head,
                        tmp_4.create(|dst| {
                            ffi::sherwood_v3_table_end_2(
                                dst,
                                rigged
                                    .add(RIGGED_OBJECT_SKELETON)
                                    .add(SKELETON_SIMPLE_IK_BONES),
                            );
                        }),
                    ) || (*ffi::templated_iterator_get_2(head)
                        .add(PAIR_SECOND_4)
                        .add(SIMPLE_IK_BONE_BONE_ID)
                        .cast::<i32>()
                        < 0i32))
                        || (((*ffi::templated_iterator_get_2(head)
                            .add(PAIR_SECOND_4)
                            .add(SIMPLE_IK_BONE_BONE_ID)
                            .cast::<i32>() as u32) as u64)
                            >= view::elements::<64>(target_data.add(SKELETON_FILE_DATA_BONE_MATS))
                                .len())
                } {
                    return 1i32.wrapping_neg();
                }
                let fit: Ptr = attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                *fit.add(BONE_CONNECT_BONE_ID).cast::<i32>() = *ffi::templated_iterator_get_2(head)
                    .add(PAIR_SECOND_4)
                    .add(SIMPLE_IK_BONE_BONE_ID)
                    .cast::<i32>();
                let rabbit: bool = {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::movement_object_as_has_var(
                        actor,
                        tmp_5.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"species"));
                        }),
                    ) && ((ffi::movement_object_as_get_int_var(
                        actor,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"species"));
                        }),
                    ) == 0i32)
                        || (ffi::movement_object_as_get_int_var(
                            actor,
                            tmp_7.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"species"));
                            }),
                        ) == 3i32))
                };
                // Genuine stock-mesh fits on the rabbit and dog rig families. Only
                // numeric calibration is reused; the mesh always comes from base Data.
                let reference_rig_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                let reference_rig = {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    reference_rig_storage.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_8.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    if rabbit {
                                        c_text(c"Data/Skeletons/r_rig.xml")
                                    } else {
                                        c_text(c"Data/Skeletons/r_lt_dog.xml")
                                    },
                                );
                            }),
                        );
                    })
                };
                let reference_data: Ptr =
                    ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(reference_rig));
                let reference_head_storage = std::pin::pin!(Storage::<8>::new(None));
                let reference_head = {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    reference_head_storage.create(|dst| {
                        ffi::sherwood_v3_table_find(
                            dst,
                            reference_data.add(SKELETON_FILE_DATA_SIMPLE_IK_BONES),
                            tmp_9.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"head"));
                            }),
                        );
                    })
                };
                if {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    (ffi::ska_detailv3_equal(
                        reference_head,
                        tmp_10.create(|dst| {
                            ffi::sherwood_v3_table_end(
                                dst,
                                reference_data.add(SKELETON_FILE_DATA_SIMPLE_IK_BONES),
                            );
                        }),
                    ) || (*ffi::templated_iterator_get(reference_head)
                        .add(PAIR_SECOND_4)
                        .add(SIMPLE_IK_BONE_BONE_ID)
                        .cast::<i32>()
                        < 0i32))
                        || (((*ffi::templated_iterator_get(reference_head)
                            .add(PAIR_SECOND_4)
                            .add(SIMPLE_IK_BONE_BONE_ID)
                            .cast::<i32>() as u32) as u64)
                            >= view::elements::<64>(
                                reference_data.add(SKELETON_FILE_DATA_BONE_MATS),
                            )
                            .len())
                } {
                    return 1i32.wrapping_neg();
                }
                let reference_bind_storage = std::pin::pin!(Storage::<12>::new(None));
                let reference_bind = reference_bind_storage.create(|dst| {
                    ffi::mat4_get_translation_part(
                        view::elements::<64>(reference_data.add(SKELETON_FILE_DATA_BONE_MATS)).get(
                            *ffi::templated_iterator_get(reference_head)
                                .add(PAIR_SECOND_4)
                                .add(SIMPLE_IK_BONE_BONE_ID)
                                .cast::<i32>() as u64,
                        ),
                    )
                    .store(dst);
                });
                // Guard's FZX head sphere has a COM distinct from the bone midpoint.
                let reference_com_storage = std::pin::pin!(Storage::<12>::new(None));
                let reference_com = reference_com_storage.create(|dst| {
                    (if rabbit {
                        (view::Components::<3>([
                            -4.724_315E-4_f32,
                            0.505_546_f32,
                            0.053_362_124_f32,
                        ]))
                        .store(dst);
                    } else {
                        (view::Components::<3>([
                            -4.800_771E-4_f32,
                            0.637_060_05_f32,
                            0.253_126_9_f32,
                        ]))
                        .store(dst);
                    });
                });
                let reference_scale: f32 = if rabbit { 1.12f32 } else { 1.3_f32 };
                if rabbit {
                    let rabbit_fit_storage = std::pin::pin!(Storage::<64>::new(None));
                    let rabbit_fit = rabbit_fit_storage.create(|dst| {
                        {
                            zero_bytes(dst, 64);
                            *dst.add(0).cast::<f32>() = 0.994_659_f32;
                            *dst.add(4).cast::<f32>() = 0.010_567_8_f32;
                            *dst.add(8).cast::<f32>() = 0.102674f32;
                            *dst.add(12).cast::<f32>() = 0i32 as f32;
                            *dst.add(16).cast::<f32>() = 0.012_989_1_f32;
                            *dst.add(20).cast::<f32>() = 0.974_021_f32;
                            *dst.add(24).cast::<f32>() = -0.226_085_f32;
                            *dst.add(28).cast::<f32>() = 0i32 as f32;
                            *dst.add(32).cast::<f32>() = -0.102_396_f32;
                            *dst.add(36).cast::<f32>() = 0.226_211_f32;
                            *dst.add(40).cast::<f32>() = 0.968_681_f32;
                            *dst.add(44).cast::<f32>() = 0i32 as f32;
                            *dst.add(48).cast::<f32>() = -0.017_174_7_f32;
                            *dst.add(52).cast::<f32>() = 0.531_875_f32;
                            *dst.add(56).cast::<f32>() = 0.158_254_f32;
                            *dst.add(60).cast::<f32>() = 1_f32;
                        };
                    });
                    {
                        let mut i: i32 = 0i32;
                        while i < 16i32 {
                            {
                                *(ffi::mat4_at(fit.add(BONE_CONNECT_REL_MAT), i)).cast::<f32>() =
                                    *(array_element::<4>(rabbit_fit, i as isize)).cast::<f32>();
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                }
                {
                    let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_11.create(|dst| {
                        (view::Components::<3>::splat(
                            (if rabbit { 1.094_75_f32 } else { 1.269_37_f32 }) / reference_scale,
                        ))
                        .store(dst);
                    }))
                    .store(piece_scale);
                }
                let target_bind_storage = std::pin::pin!(Storage::<12>::new(None));
                let target_bind = target_bind_storage.create(|dst| {
                    ffi::mat4_get_translation_part(
                        view::elements::<64>(target_data.add(SKELETON_FILE_DATA_BONE_MATS))
                            .get(*fit.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64),
                    )
                    .store(dst);
                });
                let target_com_storage = std::pin::pin!(Storage::<12>::new(None));
                let target_com = target_com_storage.create(|dst| {
                    ffi::div(
                        dst,
                        (view::elements::<112>(
                            rigged
                                .add(RIGGED_OBJECT_SKELETON)
                                .add(SKELETON_PHYSICS_BONES),
                        )
                        .get(*fit.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64))
                        .add(PHYSICS_BONE_INITIAL_POSITION),
                        model_scale,
                    );
                });
                let origin_storage = std::pin::pin!(Storage::<12>::new(None));
                let origin = origin_storage.create(|dst| {
                    ffi::mat4_get_translation_part(fit.add(BONE_CONNECT_REL_MAT)).store(dst);
                });
                let position_storage = std::pin::pin!(Storage::<12>::new(None));
                let position = position_storage.create(|dst| {
                    (view::Components::<3>::splat(0.0)).store(dst);
                });
                {
                    let mut i_2: i32 = 0i32;
                    while i_2 < 3i32 {
                        {
                            *(position.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                .cast::<f32>() = ffi::campaign_equipment_retarget_anchor(
                                *(origin.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                *(reference_bind.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                *(reference_com.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                reference_scale,
                                *(target_bind.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                *(target_com.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                scale,
                                model_scale,
                            );
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                ffi::mat4_set_translation_part(fit.add(BONE_CONNECT_REL_MAT), position);
            }
        }
        {
            let range1: Ptr = attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 72);
            while begin1 != end1 {
                {
                    let bone: Ptr = begin1;
                    {
                        if *bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() != 0i32 {
                            if (*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() < 0i32)
                                || (((*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u32) as u64)
                                    >= view::elements::<28>(
                                        rigged.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS),
                                    )
                                    .len())
                            {
                                return 1i32.wrapping_neg();
                            }
                            if (*piece.add(ARMOR_TEMPLATE_WEARABLE_SLOT).cast::<Ptr>()).is_null()
                                && ((*piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>()
                                    != (HEAD as i32))
                                    || !(*piece.add(ARMOR_TEMPLATE_REFERENCE_RIG).cast::<Ptr>())
                                        .is_null())
                            {
                                if !ffi::asset_ref_valid_2(turner) {
                                    return 1i32.wrapping_neg();
                                }
                                let reference: Ptr =
                                    ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(turner));
                                if (((*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u32) as u64)
                                    >= view::elements::<64>(
                                        reference.add(SKELETON_FILE_DATA_BONE_MATS),
                                    )
                                    .len())
                                    || (((*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u32)
                                        as u64)
                                        >= view::elements::<64>(
                                            target_data.add(SKELETON_FILE_DATA_BONE_MATS),
                                        )
                                        .len())
                                {
                                    return 1i32.wrapping_neg();
                                }
                                let reference_bind_2_storage =
                                    std::pin::pin!(Storage::<12>::new(None));
                                let reference_bind_2 = reference_bind_2_storage.create(|dst| {
                                    ffi::mat4_get_translation_part(
                                        view::elements::<64>(
                                            reference.add(SKELETON_FILE_DATA_BONE_MATS),
                                        )
                                        .get(*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64),
                                    )
                                    .store(dst);
                                });
                                let target_bind_2_storage =
                                    std::pin::pin!(Storage::<12>::new(None));
                                let target_bind_2 = target_bind_2_storage.create(|dst| {
                                    ffi::mat4_get_translation_part(
                                        view::elements::<64>(
                                            target_data.add(SKELETON_FILE_DATA_BONE_MATS),
                                        )
                                        .get(*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64),
                                    )
                                    .store(dst);
                                });
                                let target_com_2_storage = std::pin::pin!(Storage::<12>::new(None));
                                let target_com_2 = target_com_2_storage.create(|dst| {
                                    ffi::div(
                                        dst,
                                        (view::elements::<112>(
                                            rigged
                                                .add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(*bone.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64))
                                        .add(PHYSICS_BONE_INITIAL_POSITION),
                                        model_scale,
                                    );
                                });
                                let original_storage = std::pin::pin!(Storage::<12>::new(None));
                                let original = original_storage.create(|dst| {
                                    ffi::mat4_get_translation_part(bone.add(BONE_CONNECT_REL_MAT))
                                        .store(dst);
                                });
                                let position_2_storage = std::pin::pin!(Storage::<12>::new(None));
                                let position_2 = position_2_storage.create(|dst| {
                                    (view::Components::<3>::splat(0.0)).store(dst);
                                });
                                {
                                    let mut i_3: i32 = 0i32;
                                    while i_3 < 3i32 {
                                        {
                                            *(position_2
                                                .wrapping_offset((i_3 as isize).wrapping_mul(4)))
                                            .cast::<f32>() =
                                                ffi::campaign_equipment_retarget_anchor(
                                                    *(original.wrapping_offset(
                                                        (i_3 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(reference_bind_2.wrapping_offset(
                                                        (i_3 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(reference_bind_2.wrapping_offset(
                                                        (i_3 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *piece
                                                        .add(ARMOR_TEMPLATE_REFERENCE_SCALE)
                                                        .cast::<f32>(),
                                                    *(target_bind_2.wrapping_offset(
                                                        (i_3 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(target_com_2.wrapping_offset(
                                                        (i_3 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    scale,
                                                    model_scale,
                                                );
                                        }
                                        i_3 = i_3.wrapping_add(1i32);
                                    }
                                }
                                ffi::mat4_set_translation_part(
                                    bone.add(BONE_CONNECT_REL_MAT),
                                    position_2,
                                );
                            }
                            count = count.wrapping_add(
                                *bone.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>(),
                            );
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 72);
            }
        }
        if !(count != 0i32) {
            return 1i32.wrapping_neg();
        }
        let world_storage = std::pin::pin!(Storage::<64>::new(None));
        let world = world_storage.create(|dst| {
            ffi::init_mat4(dst, 0.0f32);
        });
        if fixed {
            let Some(placement) = crate::objects::riggedobject::fit_mount(rigged, attachment)
            else {
                return -1;
            };
            world.cast::<[f32; 16]>().write(placement);
        } else {
            let range1_2: Ptr = attachment.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
            let mut begin1_2: Ptr = range1_2;
            let end1_2: Ptr = range1_2.wrapping_offset((4i64 as isize) * 72);
            while begin1_2 != end1_2 {
                {
                    let bone_2: Ptr = begin1_2;
                    {
                        if *bone_2.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() != 0i32 {
                            {
                                let tmp_12 = std::pin::pin!(Storage::<64>::new(None));
                                let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                                let tmp_14 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::mat4_add_assign(
                                    world,
                                     tmp_14.create(|dst|{
                                        ffi::mat4_star_2(
                                            dst,
                                             tmp_13.create(|dst|{
                                                ffi::mat4_star(
                                                    dst,
                                                     tmp_12.create(|dst|{
                                                        ffi::bone_transform_get_mat4(
                                                            dst,
                                                             view::elements::<28>(rigged.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS)).get(*bone_2.add(BONE_CONNECT_BONE_ID).cast::<i32>() as u64)
                                                        );
                                                    }),
                                                     bone_2.add(BONE_CONNECT_REL_MAT)
                                                );
                                            }),
                                             (*bone_2.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() as f32) / (count as f32)
                                        );
                                    })
                                );
                            }
                        }
                    }
                }
                begin1_2 = begin1_2.wrapping_offset((1i32 as isize) * 72);
            }
        }
        {
            let mut i_4: i32 = 0i32;
            while i_4 < 16i32 {
                {
                    if !(ffi::std_isfinite(*ffi::mat4_at(world, i_4).cast::<f32>())) {
                        return 1i32.wrapping_neg();
                    }
                }
                i_4 = i_4.wrapping_add(1i32);
            }
        }
        let desc_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
        let desc = desc_storage.create(|dst| {
            ffi::init_entity_description(dst, piece.add(ARMOR_TEMPLATE_DESCRIPTION));
        });
        ffi::clear_desc_id(desc);
        ffi::vector_clear(desc.add(ENTITY_DESCRIPTION_CHILDREN));
        {
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<1>::new(None));
            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
            tmp_22.create(|dst| {
                ffi::vector_erase(
                    dst,
                    desc.add(ENTITY_DESCRIPTION_FIELDS),
                    tmp_19.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_18.create(|dst| {
                                ffi::std_remove_if_2(
                                    dst,
                                    tmp_15.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<32>(
                                                desc.add(ENTITY_DESCRIPTION_FIELDS),
                                            )
                                            .first,
                                        );
                                    }),
                                    tmp_16.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<32>(
                                                desc.add(ENTITY_DESCRIPTION_FIELDS),
                                            )
                                            .last,
                                        );
                                    }),
                                    tmp_17.create(|dst| {
                                        {
                                            zero_bytes(dst, 1);
                                        };
                                    }),
                                );
                            }),
                        );
                    }),
                    tmp_21.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_20.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<32>(desc.add(ENTITY_DESCRIPTION_FIELDS)).last,
                                );
                            }),
                        );
                    }),
                );
            });
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
            ffi::entity_description_add_vec3(
                desc,
                EDF_TRANSLATION,
                tmp_23.create(|dst| {
                    ffi::mat4_get_translation_part(world).store(dst);
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
            ffi::entity_description_add_quaternion(
                desc,
                EDF_ROTATION,
                tmp_25.create(|dst| {
                    ffi::quaternion_from_mat4(
                        dst,
                        tmp_24.create(|dst| {
                            ffi::mat4_get_rotation_part(dst, world);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
            ffi::entity_description_add_vec3(
                desc,
                EDF_SCALE,
                tmp_26.create(|dst| {
                    ffi::star(dst, piece_scale, scale);
                }),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<1>::new(None));
            ffi::entity_description_add_bool(desc, EDF_NO_NAVMESH, tmp_27.put(true));
        }
        let object = crate::editors::map_editor::add_description(graph, desc, false, request);
        if object.is_null() || ((ffi::object_get_type(object) as i32) != (ENV_OBJECT as i32)) {
            return 1i32.wrapping_neg();
        }
        *object.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
        *object.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
        *object.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = true;
        ffi::object_set_collision_enabled(object, false);
        ffi::object_set_parent(object, actor);
        let provenance_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let provenance = provenance_storage.create(|dst| {
            ffi::init_script_param(dst);
        });
        ffi::script_param_set_int(provenance, *piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>());
        {
            let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_29 = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            ffi::script_params_insert_script_param(
                ffi::object_get_script_params(object),
                tmp_28.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if material != 0i32 {
                            c_text(c"Progression Armor Region")
                        } else {
                            c_text(c"Campaign Armor Region")
                        },
                    );
                }),
                tmp_29.create(|dst| {
                    ffi::init_script_param_2(dst, provenance);
                }),
            );
        }
        ffi::armor_protection_apply_material(
            object,
            if material != 0i32 {
                material
            } else {
                ffi::armor_protection_material_tier_2(piece.add(ARMOR_TEMPLATE_PATH))
            },
        );
        *attachment.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>() = object;
        *attachment
            .add(ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID)
            .cast::<i32>() = ffi::object_get_id(object);
        *attachment
            .add(ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY)
            .cast::<bool>() = false;
        ffi::vector_push_back_4(rigged.add(RIGGED_OBJECT_CHILDREN), attachment);
        let region = piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>().read();
        let wearer = ffi::object_get_id(actor);
        roster::note(
            graph,
            object,
            Part::default(),
            piece.add(ARMOR_TEMPLATE_PATH),
            Factory::Armor {
                actor: wearer,
                region,
                material,
            },
            NULL,
        );
        if request.is_some() {
            return ffi::object_get_id(object);
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_31 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_5(
                online,
                tmp_30.create(|dst| {
                    ffi::init_basic_string_2(dst, piece.add(ARMOR_TEMPLATE_PATH));
                }),
                tmp_31.create(|dst| {
                    ffi::mat4_get_translation_part(world).store(dst);
                }),
                ffi::object_get_id(object),
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_6(
                online,
                ffi::object_get_id(actor),
                ffi::object_get_id(object),
                0i32,
                true,
                false,
                attachment,
                tmp_32.create(|dst| {
                    ffi::star(dst, piece_scale, scale);
                }),
                *piece.add(ARMOR_TEMPLATE_REGION).cast::<i32>(),
                false,
                material,
            );
        }
        ffi::object_get_id(object)
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_add_armor_piece_callback(
    _environment: Ptr,
    field: Ptr,
) -> bool {
    unsafe {
        {
            (((*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                == (EDF_TRANSLATION as i32))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_ROTATION as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() == (EDF_SCALE as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_NO_NAVMESH as i32))
        }
    }
}

// (anonymous namespace)::UpdateEquipment
pub(crate) unsafe extern "C" fn anonymous_namespace_update_equipment(
    online: Ptr,
    graph: Ptr,
    state: Ptr,
    sample: Ptr,
) {
    unsafe {
        let held: bool = ffi::online_coop_cutscene(online)
            || ffi::level_dialogue_camera_control(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
        let survival: bool = ffi::online_is_survival_mode(online);
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end_4(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR));
                    }),
                )
            } {
                let actor: Ptr = ffi::anonymous_namespace_actor(
                    graph,
                    *ffi::rb_tree_iterator_get(it).add(PAIR_FIRST).cast::<i32>(),
                );
                if actor.is_null() || !ffi::anonymous_namespace_hostile(online, graph, actor) {
                    {
                        let range3: Ptr = ffi::rb_tree_iterator_get(it)
                            .add(PAIR_SECOND_7)
                            .add(EQUIPMENT_ARMOR);
                        let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3 = begin3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range3).first);
                        });
                        let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3 = end3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range3).last);
                        });
                        while view::cursor(begin3) != view::cursor(end3) {
                            {
                                let id: i32 = *view::cursor(begin3).cast::<i32>();
                                {
                                    if !ffi::scene_graph_get_object_from_id(graph, id).is_null() {
                                        ffi::map_editor_delete_id(
                                            *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                            id,
                                        );
                                    }
                                }
                            }
                            view::advance_cursor(begin3, 4);
                        }
                    }
                    if !actor.is_null() {
                        ffi::anonymous_namespace_publish_armor(online, actor, 0i32);
                    }
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            it,
                            tmp_3.create(|dst| {
                                ffi::map_erase(
                                    dst,
                                    state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR),
                                    tmp_2.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::rb_tree_iterator_next(it);
                }
            }
        }
        {
            let range1: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_3: {
                    let object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let actor_2: Ptr = object;
                        let mut inherited: bool = {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_has_param(
                                ffi::object_get_script_params(actor_2),
                                tmp_4.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Weapon Issued"));
                                }),
                            )
                        };
                        {
                            let range2: Ptr = ffi::movement_object_rigged_object(actor_2)
                                .add(RIGGED_OBJECT_CHILDREN);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<312>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<312>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                {
                                    let child: Ptr = view::cursor(begin2);
                                    {
                                        if {
                                            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            !(*child
                                                .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                .cast::<Ptr>())
                                            .is_null()
                                                && ffi::script_params_has_param(
                                                    ffi::object_get_script_params(
                                                        *child
                                                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                            .cast::<Ptr>(),
                                                    ),
                                                    tmp_5.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Campaign Armor Region"),
                                                        );
                                                    }),
                                                )
                                        } {
                                            inherited = true;
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 312);
                            }
                        }
                        if {
                            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                            !ffi::anonymous_namespace_hostile(online, graph, actor_2)
                                || (ffi::map_count(
                                    state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR),
                                    tmp_6.put(ffi::object_get_id(actor_2)),
                                ) != 0u64)
                        } {
                            break 'body_3;
                        }
                        let unit_storage = std::pin::pin!(Storage::<24>::new(None));
                        let unit = unit_storage.create(|dst| {
                            (if survival || ffi::online_is_competitive(online) {
                                {
                                    ffi::online_enemy_difficulty_for(
                                        dst,
                                        online,
                                        ffi::object_get_id(actor_2),
                                    );
                                }
                            } else {
                                copy_bytes(sample, dst, 24)
                            });
                        });
                        if {
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !inherited
                                && ((((((held
                                    || (!(*unit.add(SAMPLE_ARMOR).cast::<bool>())
                                        && !(*unit.add(SAMPLE_WEAPONS).cast::<bool>())))
                                    || !ffi::anonymous_namespace_ready_for_reinforcements(
                                        actor_2,
                                    ))
                                    || !ffi::anonymous_namespace_awake(actor_2))
                                    || !(ffi::movement_object_as_has_var(
                                        actor_2,
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"time"));
                                        }),
                                    )))
                                    || (ffi::movement_object_as_get_float_var(
                                        actor_2,
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"time"));
                                        }),
                                    ) <= (0i32 as f32)))
                                    || (!survival
                                        && (ffi::anonymous_namespace_nearest_main_party(
                                            online,
                                            graph,
                                            actor_2.add(MOVEMENT_OBJECT_POSITION),
                                        ) > 55_f32)))
                        } {
                            break 'body_3;
                        }
                        let mut extra: Ptr = NULL;
                        {
                            let range2_2: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                ffi::map_begin_2(dst, range2_2);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                ffi::map_end_5(dst, range2_2);
                            });
                            while ffi::std_different_7(begin2_2, end2_2) {
                                {
                                    let entry: Ptr = ffi::rb_tree_iterator_star(begin2_2);
                                    {
                                        {
                                            let range3_2: Ptr =
                                                entry.add(PAIR_SECOND_8).add(ENCOUNTER_EXTRAS);
                                            let begin3_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin3_2 = begin3_2_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<40>(range3_2).first,
                                                );
                                            });
                                            let end3_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end3_2 = end3_2_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<40>(range3_2).last,
                                                );
                                            });
                                            while view::cursor(begin3_2) != view::cursor(end3_2) {
                                                {
                                                    let candidate: Ptr = view::cursor(begin3_2);
                                                    {
                                                        if *candidate
                                                            .add(REINFORCEMENT_ACTOR)
                                                            .cast::<i32>()
                                                            == ffi::object_get_id(actor_2)
                                                        {
                                                            extra = candidate;
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin3_2, 40);
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_2(begin2_2);
                            }
                        }
                        let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                        let gear: Ptr = ffi::map_at(
                            state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR),
                            tmp_9.put(ffi::object_get_id(actor_2)),
                        );
                        *gear.add(EQUIPMENT_ARMOR_ENABLED).cast::<bool>() =
                            *unit.add(SAMPLE_ARMOR).cast::<bool>();
                        *gear.add(EQUIPMENT_WEAPONS_ENABLED).cast::<bool>() =
                            *unit.add(SAMPLE_WEAPONS).cast::<bool>();
                        *gear.add(EQUIPMENT_SEED).cast::<u32>() =
                            ffi::anonymous_namespace_loadout_seed(online, actor_2);
                        if !extra.is_null() {
                            {
                                let range3_3: Ptr = extra.add(REINFORCEMENT_EQUIPMENT);
                                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_3).first);
                                });
                                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    {
                                        let mut id_2: i32 = *view::cursor(begin3_3).cast::<i32>();
                                        {
                                            let item: Ptr =
                                                ffi::scene_graph_get_object_from_id(graph, id_2);
                                            if !item.is_null()
                                                && ((ffi::object_get_type(item) as i32)
                                                    == (ITEM_OBJECT as i32))
                                            {
                                                ffi::vector_push_back_5(
                                                    gear.add(EQUIPMENT_WEAPONS),
                                                    (&raw mut id_2).cast::<u8>(),
                                                );
                                                {
                                                    let place = gear.add(EQUIPMENT_WEAPONS_GIVEN);
                                                    *place.cast::<i32>() =
                                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                                };
                                                *gear.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() =
                                                    true;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 4);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_4(dst, range1_2);
            });
            while ffi::std_different_6(begin1_2, end1_2) {
                {
                    let entry_2: Ptr = ffi::rb_tree_iterator_star_2(begin1_2);
                    {
                        {
                            let actor_3: Ptr = ffi::anonymous_namespace_actor(
                                graph,
                                *entry_2.add(PAIR_FIRST).cast::<i32>(),
                            );
                            if !actor_3.is_null() {
                                let gear_2: Ptr = entry_2.add(PAIR_SECOND_7);
                                if !survival {
                                    *gear_2.add(EQUIPMENT_ARMOR_ENABLED).cast::<bool>() =
                                        *sample.add(SAMPLE_ARMOR).cast::<bool>();
                                    *gear_2.add(EQUIPMENT_WEAPONS_ENABLED).cast::<bool>() =
                                        *sample.add(SAMPLE_WEAPONS).cast::<bool>();
                                }
                                // Reconcile actual attachments before issuing anything. A script may
                                // have equipped a guard after the plan was made, or a promoted host
                                // may have inherited pieces without this local director's bookkeeping.
                                let mut reserved: i32 = ffi::online_authored_armor_regions(
                                    online,
                                    ffi::object_get_id(actor_3),
                                );
                                {
                                    let range3_4: Ptr = ffi::movement_object_rigged_object(actor_3)
                                        .add(RIGGED_OBJECT_CHILDREN);
                                    let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin3_4 = begin3_4_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<312>(range3_4).first,
                                        );
                                    });
                                    let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end3_4 = end3_4_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<312>(range3_4).last,
                                        );
                                    });
                                    while view::cursor(begin3_4) != view::cursor(end3_4) {
                                        {
                                            let child_2: Ptr = view::cursor(begin3_4);
                                            {
                                                if {
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    !(*child_2.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>()).is_null() && ffi::script_params_has_param(
                                                        ffi::object_get_script_params(*child_2.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>()),
                                                         tmp_10.create(|dst|{
                                                            ffi::init_basic_string(dst, c_text(c"Progression Armor Region"));
                                                        })
                                                    )
                                                } {
                                                    {
                                                        let tmp_11 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        reserved = reserved | ffi::script_params_as_get_int(
                                                            ffi::object_get_script_params(*child_2.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>()),
                                                             tmp_11.create(|dst|{
                                                                ffi::init_basic_string(dst, c_text(c"Progression Armor Region"));
                                                            })
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin3_4, 312);
                                    }
                                }
                                let unit_2_storage = std::pin::pin!(Storage::<24>::new(None));
                                let unit_2 = unit_2_storage.create(|dst| {
                                    (if survival || ffi::online_is_competitive(online) {
                                        {
                                            ffi::online_enemy_difficulty_for(
                                                dst,
                                                online,
                                                ffi::object_get_id(actor_3),
                                            );
                                        }
                                    } else {
                                        copy_bytes(sample, dst, 24)
                                    });
                                });
                                let purchases: i32 =
                                    ffi::anonymous_namespace_loadout(online, actor_3, unit_2);
                                if (purchases != *gear_2.add(EQUIPMENT_PURCHASES).cast::<i32>())
                                    || (reserved
                                        != *gear_2.add(EQUIPMENT_RESERVED_REGIONS).cast::<i32>())
                                {
                                    *gear_2.add(EQUIPMENT_PURCHASES).cast::<i32>() = purchases;
                                    *gear_2.add(EQUIPMENT_RESERVED_REGIONS).cast::<i32>() =
                                        reserved;
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::plan_assign(
                                            gear_2.add(EQUIPMENT_PLAN),
                                            tmp_12.create(|dst| {
                                                ffi::difficulty_director_equipment(
                                                    dst,
                                                    purchases,
                                                    *gear_2.add(EQUIPMENT_SEED).cast::<u32>(),
                                                    reserved,
                                                );
                                            }),
                                        );
                                    }
                                    *gear_2.add(EQUIPMENT_INTENSITY).cast::<f64>() = 0.32_f64
                                        * (ffi::difficulty_director_rank(purchases, PROTECTION)
                                            as f64);
                                    if {
                                        let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        (ffi::movement_object_as_has_var(
                                            actor_3,
                                            tmp_13.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"g_wearing_metal_armor"),
                                                );
                                            }),
                                        ) && ffi::movement_object_as_get_bool_var(
                                            actor_3,
                                            tmp_14.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"g_wearing_metal_armor"),
                                                );
                                            }),
                                        )) && ((ffi::string_variant_to_number(ffi::config_at(
                                            ffi::global_config(),
                                            tmp_15.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"armor_localized"),
                                                );
                                            }),
                                        )) == 0i32)
                                            || !(reserved != 0i32))
                                    } {
                                        *gear_2
                                            .add(EQUIPMENT_PLAN)
                                            .add(PLAN_ARMOR_REGIONS)
                                            .cast::<i32>() = 0i32;
                                    }
                                    {
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        *gear_2.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() =
                                            ((*gear_2.add(EQUIPMENT_WEAPONS_GIVEN).cast::<i32>()
                                                > 0i32)
                                                || ((*gear_2
                                                    .add(EQUIPMENT_PLAN)
                                                    .add(PLAN_WEAPON)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (UNARMED as i32)))
                                                || (ffi::script_params_has_param(
                                                    ffi::object_get_script_params(actor_3),
                                                    tmp_16.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Campaign Weapon Issued"),
                                                        );
                                                    }),
                                                ) && (ffi::script_params_as_get_int(
                                                    ffi::object_get_script_params(actor_3),
                                                    tmp_17.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Campaign Weapon Issued"),
                                                        );
                                                    }),
                                                ) != 0i32));
                                    }
                                }
                                ffi::vector_clear_2(gear_2.add(EQUIPMENT_ARMOR));
                                let redundant_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                                let redundant = redundant_storage.create(|dst| {
                                    ffi::init_vector_8(dst);
                                });
                                let mut equipped: i32 = 0i32;
                                {
                                    let range3_5: Ptr = ffi::movement_object_rigged_object(actor_3)
                                        .add(RIGGED_OBJECT_CHILDREN);
                                    let begin3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin3_5 = begin3_5_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<312>(range3_5).first,
                                        );
                                    });
                                    let end3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end3_5 = end3_5_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<312>(range3_5).last,
                                        );
                                    });
                                    while view::cursor(begin3_5) != view::cursor(end3_5) {
                                        'body_10: {
                                            let child_3: Ptr = view::cursor(begin3_5);
                                            {
                                                let piece: Ptr = *child_3
                                                    .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                    .cast::<Ptr>();
                                                if {
                                                    let tmp_18 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    piece.is_null()
                                                        || !(ffi::script_params_has_param(
                                                            ffi::object_get_script_params(piece),
                                                            tmp_18.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(
                                                                        c"Campaign Armor Region",
                                                                    ),
                                                                );
                                                            }),
                                                        ))
                                                } {
                                                    break 'body_10;
                                                }
                                                let slot_2: i32 = {
                                                    let tmp_19 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::script_params_as_get_int(
                                                        ffi::object_get_script_params(piece),
                                                        tmp_19.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"Campaign Armor Region"),
                                                            );
                                                        }),
                                                    )
                                                };
                                                if (((!(*gear_2
                                                    .add(EQUIPMENT_ARMOR_ENABLED)
                                                    .cast::<bool>())
                                                    || !((slot_2
                                                        & *gear_2
                                                            .add(EQUIPMENT_PLAN)
                                                            .add(PLAN_ARMOR_REGIONS)
                                                            .cast::<i32>())
                                                        != 0i32))
                                                    || !((slot_2 & 511i32) != 0i32))
                                                    || ((slot_2 & slot_2.wrapping_sub(1i32))
                                                        != 0i32))
                                                    || (((reserved | equipped) & slot_2) != 0i32)
                                                {
                                                    {
                                                        let tmp_20 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        ffi::vector_push_back_6(
                                                            redundant,
                                                            tmp_20.put(ffi::object_get_id(piece)),
                                                        );
                                                    }
                                                    break 'body_10;
                                                }
                                                let index: u32 = ffi::campaign_equipment_pieces(
                                                    slot_2.wrapping_sub(1i32),
                                                )
                                                    as u32;
                                                if {
                                                    let tmp_21 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_22 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::script_params_has_param(
                                                        ffi::object_get_script_params(piece),
                                                        tmp_21.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"Armor Material Tier"),
                                                            );
                                                        }),
                                                    ) && (ffi::script_params_as_get_int(
                                                        ffi::object_get_script_params(piece),
                                                        tmp_22.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"Armor Material Tier"),
                                                            );
                                                        }),
                                                    ) != ffi::campaign_equipment_armor_tier(
                                                        *gear_2.add(EQUIPMENT_SEED).cast::<u32>(),
                                                        index,
                                                        *gear_2
                                                            .add(EQUIPMENT_INTENSITY)
                                                            .cast::<f64>(),
                                                    ))
                                                } {
                                                    {
                                                        let tmp_23 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        ffi::vector_push_back_6(
                                                            redundant,
                                                            tmp_23.put(ffi::object_get_id(piece)),
                                                        );
                                                    }
                                                    break 'body_10;
                                                }
                                                equipped = equipped | slot_2;
                                                {
                                                    let tmp_24 =
                                                        std::pin::pin!(Storage::<4>::new(None));
                                                    ffi::vector_push_back_6(
                                                        gear_2.add(EQUIPMENT_ARMOR),
                                                        tmp_24.put(ffi::object_get_id(piece)),
                                                    );
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin3_5, 312);
                                    }
                                }
                                {
                                    let range3_6: Ptr = redundant;
                                    let begin3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin3_6 = begin3_6_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range3_6).first);
                                    });
                                    let end3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end3_6 = end3_6_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range3_6).last);
                                    });
                                    while view::cursor(begin3_6) != view::cursor(end3_6) {
                                        {
                                            let id_3: i32 = *view::cursor(begin3_6).cast::<i32>();
                                            {
                                                ffi::map_editor_delete_id(
                                                    *graph
                                                        .add(SCENE_GRAPH_MAP_EDITOR)
                                                        .cast::<Ptr>(),
                                                    id_3,
                                                );
                                            }
                                        }
                                        view::advance_cursor(begin3_6, 4);
                                    }
                                }
                                *gear_2.add(EQUIPMENT_APPLIED_REGIONS).cast::<i32>() = equipped;
                                if {
                                    let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_has_var(
                                        actor_3,
                                        tmp_25.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"campaign_armor_regions"),
                                            );
                                        }),
                                    ) && (ffi::movement_object_as_get_int_var(
                                        actor_3,
                                        tmp_26.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"campaign_armor_regions"),
                                            );
                                        }),
                                    ) != equipped)
                                } {
                                    ffi::anonymous_namespace_publish_armor(
                                        online, actor_3, equipped,
                                    );
                                }
                                if !(*gear_2.add(EQUIPMENT_WEAPONS_ENABLED).cast::<bool>()) {
                                    {
                                        let it_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let it_2 = it_2_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(gear_2.add(EQUIPMENT_WEAPONS))
                                                    .first,
                                            );
                                        });
                                        while {
                                            let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                                            view::cursor(it_2)
                                                != view::cursor(tmp_27.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<4>(
                                                            gear_2.add(EQUIPMENT_WEAPONS),
                                                        )
                                                        .last,
                                                    );
                                                }))
                                        } {
                                            let object_2: Ptr = ffi::scene_graph_get_object_from_id(
                                                graph,
                                                *view::cursor(it_2).cast::<i32>(),
                                            );
                                            if (!object_2.is_null()
                                                && ((ffi::object_get_type(object_2) as i32)
                                                    == (ITEM_OBJECT as i32)))
                                                && (ffi::item_object_held_by_whom(object_2)
                                                    == ffi::object_get_id(actor_3))
                                            {
                                                ffi::map_editor_delete_id(
                                                    *graph
                                                        .add(SCENE_GRAPH_MAP_EDITOR)
                                                        .cast::<Ptr>(),
                                                    *view::cursor(it_2).cast::<i32>(),
                                                );
                                                {
                                                    *gear_2
                                                        .add(EQUIPMENT_WEAPONS_GIVEN)
                                                        .cast::<i32>() =
                                                        crate::math::scalar::maximum::<i32>(
                                                            0i32,
                                                            (*gear_2
                                                                .add(EQUIPMENT_WEAPONS_GIVEN)
                                                                .cast::<i32>())
                                                            .wrapping_sub(1i32),
                                                        );
                                                }
                                                *gear_2.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() =
                                                    false;
                                                if !(*gear_2
                                                    .add(EQUIPMENT_WEAPONS_GIVEN)
                                                    .cast::<i32>()
                                                    != 0i32)
                                                {
                                                    {
                                                        let tmp_30 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::script_params_as_set_int(
                                                            ffi::object_get_script_params(actor_3),
                                                            tmp_30.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(
                                                                        c"Campaign Weapon Issued",
                                                                    ),
                                                                );
                                                            }),
                                                            0i32,
                                                        );
                                                    }
                                                }
                                                {
                                                    let tmp_31 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_32 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    ffi::normal_iterator_assign(
                                                        it_2,
                                                        tmp_32.create(|dst| {
                                                            ffi::vector_erase_2(
                                                                dst,
                                                                gear_2.add(EQUIPMENT_WEAPONS),
                                                                tmp_31.create(|dst| {
                                                                    ffi::init_normal_iterator_2(
                                                                        dst, it_2,
                                                                    );
                                                                }),
                                                            );
                                                        }),
                                                    );
                                                }
                                            } else {
                                                view::advance_cursor(it_2, 4);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_2);
            }
        }
        if held
            || ((!survival && !(*sample.add(SAMPLE_ARMOR).cast::<bool>()))
                && !(*sample.add(SAMPLE_WEAPONS).cast::<bool>()))
        {
            return;
        }
        let mut budget: i32 = 2i32;
        {
            let range1_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_4(dst, range1_3);
            });
            while ffi::std_different_6(begin1_3, end1_3) {
                'body_13: {
                    let entry_3: Ptr = ffi::rb_tree_iterator_star_2(begin1_3);
                    {
                        let gear_3: Ptr = entry_3.add(PAIR_SECOND_7);
                        let actor_4: Ptr = ffi::anonymous_namespace_actor(
                            graph,
                            *entry_3.add(PAIR_FIRST).cast::<i32>(),
                        );
                        if (((((!(*gear_3.add(EQUIPMENT_WEAPONS_ENABLED).cast::<bool>())
                            || !(budget != 0i32))
                            || *gear_3.add(EQUIPMENT_WEAPON_DONE).cast::<bool>())
                            || ((*gear_3.add(EQUIPMENT_PLAN).add(PLAN_WEAPON).cast::<u32>()
                                as i32)
                                == (UNARMED as i32)))
                            || actor_4.is_null())
                            || !ffi::anonymous_namespace_awake(actor_4))
                            || !(*actor_4.add(OBJECT_ENABLED).cast::<bool>())
                        {
                            break 'body_13;
                        }
                        if !(*gear_3.add(EQUIPMENT_WEAPONS_GIVEN).cast::<i32>() != 0i32) {
                            {
                                let mut i: i32 = 0i32;
                                while i < 4i32 {
                                    {
                                        if {
                                            let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::movement_object_as_get_array_int_var(
                                                actor_4,
                                                tmp_33.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"weapon_slots"),
                                                    );
                                                }),
                                                i,
                                            ) != 1i32.wrapping_neg()
                                        } {
                                            *gear_3.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() =
                                                true;
                                        }
                                    }
                                    i = i.wrapping_add(1i32);
                                }
                            }
                            if *gear_3.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() {
                                break 'body_13;
                            }
                        }
                        let knife: bool =
                            (*gear_3.add(EQUIPMENT_PLAN).add(PLAN_WEAPON).cast::<u32>() as i32)
                                == (DAGGER as i32);
                        let path_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let path = path_storage.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                if knife {
                                    c_text(c"Data/Items/rabbit_weapons/rabbit_knife.xml")
                                } else {
                                    if (*gear_3.add(EQUIPMENT_PLAN).add(PLAN_WEAPON).cast::<u32>()
                                        as i32)
                                        == (SWORD as i32)
                                    {
                                        c_text(c"Data/Items/DogWeapons/DogSword.xml")
                                    } else {
                                        c_text(c"Data/Items/DogWeapons/DogSpear.xml")
                                    }
                                },
                            );
                        });
                        let mut id_4: i32 = ffi::map_editor_create_object(
                            *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                            path,
                        );
                        let object_3: Ptr = ffi::scene_graph_get_object_from_id(graph, id_4);
                        if object_3.is_null()
                            || ((ffi::object_get_type(object_3) as i32) != (ITEM_OBJECT as i32))
                        {
                            *gear_3.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() = true;
                            break 'body_13;
                        }
                        budget = budget.wrapping_sub(1i32);
                        ffi::object_set_translation(
                            object_3,
                            actor_4.add(MOVEMENT_OBJECT_POSITION),
                        );
                        *object_3.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
                        *object_3.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
                        {
                            let tmp_34 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_5(
                                online,
                                tmp_34.create(|dst| {
                                    ffi::init_basic_string_2(dst, path);
                                }),
                                tmp_35.create(|dst| {
                                    copy_bytes(actor_4.add(MOVEMENT_OBJECT_POSITION), dst, 12);
                                }),
                                id_4,
                            );
                        }
                        {
                            let tmp_36 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_int(
                                ffi::object_get_script_params(object_3),
                                tmp_36.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Weapon Owner"));
                                }),
                                ffi::online_get_original_id(online, ffi::object_get_id(actor_4)),
                            );
                        }
                        if {
                            let tmp_37 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_has_param(
                                ffi::object_get_script_params(actor_4),
                                tmp_37.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Epoch"));
                                }),
                            )
                        } {
                            {
                                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_set_int(
                                    ffi::object_get_script_params(object_3),
                                    tmp_38.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Weapon Epoch"),
                                        );
                                    }),
                                    ffi::script_params_as_get_int(
                                        ffi::object_get_script_params(actor_4),
                                        tmp_39.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Campaign Scaling Epoch"),
                                            );
                                        }),
                                    ),
                                );
                            }
                        }
                        // Runtime pickup, not an editor starting-loadout connection: retries
                        // must never steal this weapon back from a human who took it.
                        {
                            let tmp_40 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_41 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_42 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_execute(
                                actor_4,
                                tmp_42.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_41.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"AttachWeapon("),
                                                tmp_40.create(|dst| {
                                                    ffi::std_to_string(dst, id_4);
                                                }),
                                            );
                                        }),
                                        c_text(c");"),
                                    );
                                }),
                            );
                        }
                        let attached: bool =
                            ffi::item_object_held_by_whom(object_3) == ffi::object_get_id(actor_4);
                        if !attached {
                            ffi::map_editor_delete_id(
                                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                id_4,
                            );
                            *gear_3.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() = true;
                            break 'body_13;
                        }
                        let mirror: bool = {
                            let tmp_43 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_get_int_var(
                                actor_4,
                                tmp_43.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"primary_weapon_slot"));
                                }),
                            ) == 0i32
                        };
                        {
                            let tmp_44 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_7(
                                online,
                                ffi::object_get_id(actor_4),
                                id_4,
                                AT_GRIP,
                                true,
                                mirror,
                                NULL,
                                tmp_44.create(|dst| {
                                    (view::Components::<3>::splat(1.0f32)).store(dst);
                                }),
                                0i32,
                                true,
                            );
                        }
                        {
                            let range2_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_3 = begin2_3_storage.create(|dst| {
                                ffi::map_begin_2(dst, range2_3);
                            });
                            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_3 = end2_3_storage.create(|dst| {
                                ffi::map_end_5(dst, range2_3);
                            });
                            while ffi::std_different_7(begin2_3, end2_3) {
                                {
                                    let encounter: Ptr = ffi::rb_tree_iterator_star(begin2_3);
                                    {
                                        {
                                            let range3_7: Ptr =
                                                encounter.add(PAIR_SECOND_8).add(ENCOUNTER_EXTRAS);
                                            let begin3_7_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin3_7 = begin3_7_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<40>(range3_7).first,
                                                );
                                            });
                                            let end3_7_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end3_7 = end3_7_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<40>(range3_7).last,
                                                );
                                            });
                                            while view::cursor(begin3_7) != view::cursor(end3_7) {
                                                {
                                                    let extra_2: Ptr = view::cursor(begin3_7);
                                                    {
                                                        if *extra_2
                                                            .add(REINFORCEMENT_ACTOR)
                                                            .cast::<i32>()
                                                            == ffi::object_get_id(actor_4)
                                                        {
                                                            ffi::vector_push_back_5(
                                                                extra_2
                                                                    .add(REINFORCEMENT_EQUIPMENT),
                                                                (&raw mut id_4).cast::<u8>(),
                                                            );
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin3_7, 40);
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_2(begin2_3);
                            }
                        }
                        {
                            let place = gear_3.add(EQUIPMENT_WEAPONS_GIVEN);
                            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                        };
                        ffi::vector_push_back_5(
                            gear_3.add(EQUIPMENT_WEAPONS),
                            (&raw mut id_4).cast::<u8>(),
                        );
                        *gear_3.add(EQUIPMENT_WEAPON_DONE).cast::<bool>() =
                            *gear_3.add(EQUIPMENT_WEAPONS_GIVEN).cast::<i32>() >= 1i32;
                        {
                            let tmp_45 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_int(
                                ffi::object_get_script_params(actor_4),
                                tmp_45.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Weapon Issued"));
                                }),
                                1i32,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_3);
            }
        }
        let begin_storage = std::pin::pin!(Storage::<8>::new(None));
        let begin = begin_storage.create(|dst| {
            ffi::map_upper_bound(
                dst,
                state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR),
                state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR),
            );
        });
        {
            let mut n: u64 = 0i32 as u64;
            while (budget != 0i32) && (n < ffi::map_size(state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR)))
            {
                'body_17: {
                    if {
                        let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_equal_3(
                            begin,
                            tmp_46.create(|dst| {
                                ffi::map_end_4(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR));
                            }),
                        )
                    } {
                        {
                            let tmp_47 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_iterator_assign(
                                begin,
                                tmp_47.create(|dst| {
                                    ffi::map_begin(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR));
                                }),
                            );
                        }
                    }
                    let id_5: i32 = *ffi::rb_tree_iterator_get(begin)
                        .add(PAIR_FIRST)
                        .cast::<i32>();
                    let gear_4: Ptr = ffi::rb_tree_iterator_get(begin).add(PAIR_SECOND_7);
                    ffi::rb_tree_iterator_next(begin);
                    let actor_5: Ptr = ffi::anonymous_namespace_actor(graph, id_5);
                    if ((!(*gear_4.add(EQUIPMENT_ARMOR_ENABLED).cast::<bool>())
                        || actor_5.is_null())
                        || !(*actor_5.add(OBJECT_ENABLED).cast::<bool>()))
                        || !ffi::anonymous_namespace_awake(actor_5)
                    {
                        break 'body_17;
                    }
                    {
                        let mut slot_3: u32 = 0i32 as u32;
                        'cycle_18: while slot_3 < (9i32 as u32) {
                            'body_18: {
                                let region: i32 = 1i32.wrapping_shl(slot_3);
                                if !((*gear_4
                                    .add(EQUIPMENT_PLAN)
                                    .add(PLAN_ARMOR_REGIONS)
                                    .cast::<i32>()
                                    & region)
                                    != 0i32)
                                    || ((*gear_4.add(EQUIPMENT_APPLIED_REGIONS).cast::<i32>()
                                        & region)
                                        != 0i32)
                                {
                                    break 'body_18;
                                }
                                let pieces: Ptr = ffi::anonymous_namespace_shop_armor_templates(
                                    ffi::campaign_equipment_armor_tier(
                                        *gear_4.add(EQUIPMENT_SEED).cast::<u32>(),
                                        slot_3,
                                        *gear_4.add(EQUIPMENT_INTENSITY).cast::<f64>(),
                                    ),
                                );
                                let piece_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let piece_2 = {
                                    let tmp_48 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_49 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_50 = std::pin::pin!(Storage::<4>::new(None));
                                    piece_2_storage.create(|dst| {
                                        ffi::std_find_if_2(
                                            dst,
                                            tmp_48.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<440>(pieces).first,
                                                );
                                            }),
                                            tmp_49.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<440>(pieces).last,
                                                );
                                            }),
                                            tmp_50.create(|dst| {
                                                {
                                                    zero_bytes(dst, 4);
                                                    *dst.add(0).cast::<i32>() = region;
                                                };
                                            }),
                                        );
                                    })
                                };
                                if {
                                    let tmp_51 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(piece_2)
                                        == view::cursor(tmp_51.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<440>(pieces).last,
                                            );
                                        }))
                                } {
                                    break 'body_18;
                                }
                                let mut added: i32 = ffi::anonymous_namespace_add_armor_piece(
                                    online,
                                    graph,
                                    actor_5,
                                    view::cursor(piece_2),
                                );
                                if added < 0i32 {
                                    break 'body_18;
                                }
                                budget = budget.wrapping_sub(1i32);
                                ffi::vector_push_back_5(
                                    gear_4.add(EQUIPMENT_ARMOR),
                                    (&raw mut added).cast::<u8>(),
                                );
                                {
                                    let place = gear_4.add(EQUIPMENT_APPLIED_REGIONS);
                                    *place.cast::<i32>() = *place.cast::<i32>() | region;
                                };
                                *state
                                    .add(CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR)
                                    .cast::<i32>() = id_5;
                                ffi::anonymous_namespace_publish_armor(
                                    online,
                                    actor_5,
                                    *gear_4.add(EQUIPMENT_APPLIED_REGIONS).cast::<i32>(),
                                );
                                break 'cycle_18;
                            }
                            slot_3 = slot_3.wrapping_add(1u32);
                        }
                    }
                }
                n = n.wrapping_add(1u64);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_update_equipment_callback(
    environment: Ptr,
    p: Ptr,
) -> bool {
    unsafe {
        let region = environment.add(0);
        *p.add(ARMOR_TEMPLATE_REGION).cast::<i32>() == *region.cast::<i32>()
    }
}

// (anonymous namespace)::AdoptReinforcements
pub(crate) unsafe extern "C" fn anonymous_namespace_adopt_reinforcements(
    online: Ptr,
    graph: Ptr,
    state: Ptr,
) {
    unsafe {
        let tracked_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let tracked = tracked_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range1: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_5(dst, range1);
            });
            while ffi::std_different_7(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        {
                            let range2: Ptr = entry.add(PAIR_SECOND_8).add(ENCOUNTER_EXTRAS);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<40>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<40>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                {
                                    let extra: Ptr = view::cursor(begin2);
                                    {
                                        {
                                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                                            tmp.create(|dst| {
                                                ffi::set_insert_2(
                                                    dst,
                                                    tracked,
                                                    extra.add(REINFORCEMENT_ACTOR),
                                                );
                                            });
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 40);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        {
            let range1_2: Ptr = graph.add(SCENE_GRAPH_OBJECTS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let object: Ptr = *view::cursor(begin1_2).cast::<Ptr>();
                    {
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((ffi::object_get_type(object) as i32) == (ITEM_OBJECT as i32))
                                && ffi::script_params_has_param(
                                    ffi::object_get_script_params(object),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Weapon Epoch"),
                                        );
                                    }),
                                )
                        } {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                *state
                                    .add(CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH)
                                    .cast::<u32>() = *(ffi::std_max_2(
                                    state.add(CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH),
                                    tmp_4.put(ffi::script_params_as_get_int(
                                        ffi::object_get_script_params(object),
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Campaign Weapon Epoch"),
                                            );
                                        }),
                                    ) as u32),
                                ))
                                .cast::<u32>();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        {
            let range1_3: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                'body_4: {
                    let object_2: Ptr = *view::cursor(begin1_3).cast::<Ptr>();
                    {
                        let actor: Ptr = object_2;
                        let params: Ptr = ffi::object_get_script_params(actor);
                        if {
                            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (((ffi::online_is_player_character(online, ffi::object_get_id(actor))
                                || (ffi::set_count(
                                    tracked,
                                    tmp_5.put(ffi::object_get_id(actor)),
                                ) != 0u64))
                                || !(ffi::script_params_has_param(
                                    params,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Scaling Epoch"),
                                        );
                                    }),
                                )))
                                || !(ffi::script_params_has_param(
                                    params,
                                    tmp_7.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Scaling Hotspot"),
                                        );
                                    }),
                                )))
                                || !(ffi::script_params_has_param(
                                    params,
                                    tmp_8.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Scaling Slot"),
                                        );
                                    }),
                                ))
                        } {
                            break 'body_4;
                        }
                        let mut hotspot: i32 = {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_get_object_id(
                                online,
                                ffi::script_params_as_get_int(
                                    params,
                                    tmp_9.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Scaling Hotspot"),
                                        );
                                    }),
                                ),
                            )
                        };
                        let mut goal: i32 = {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_get_int(
                                params,
                                tmp_10.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Goal"));
                                }),
                            )
                        };
                        let slot_2: i32 = {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_get_int(
                                params,
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Slot"));
                                }),
                            )
                        };
                        let found_storage = std::pin::pin!(Storage::<8>::new(None));
                        let found = {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            found_storage.create(|dst| {
                                ffi::map_find_4(
                                    dst,
                                    state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS),
                                    tmp_12.create(|dst| {
                                        ffi::init_pair(
                                            dst,
                                            (&raw mut hotspot).cast::<u8>(),
                                            (&raw mut goal).cast::<u8>(),
                                        );
                                    }),
                                );
                            })
                        };
                        if {
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            (ffi::std_equal_4(
                                found,
                                tmp_13.create(|dst| {
                                    ffi::map_end_5(
                                        dst,
                                        state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS),
                                    );
                                }),
                            ) || (slot_2 < 0i32))
                                || (slot_2 >= 6i32)
                        } {
                            break 'body_4;
                        }
                        let extra_2_storage =
                            std::pin::pin!(Storage::<40>::new(Some(ffi::drop_reinforcement)));
                        let extra_2 = extra_2_storage.create(|dst| {
                            ffi::init_reinforcement(dst);
                        });
                        *extra_2.add(REINFORCEMENT_ACTOR).cast::<i32>() = ffi::object_get_id(actor);
                        *extra_2.add(REINFORCEMENT_SLOT).cast::<i32>() = slot_2;
                        {
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *extra_2.add(REINFORCEMENT_SEED).cast::<u32>() =
                                ffi::script_params_as_get_int(
                                    params,
                                    tmp_14.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Campaign Scaling Seed"),
                                        );
                                    }),
                                ) as u32;
                        }
                        let epoch: i32 = {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_get_int(
                                params,
                                tmp_15.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Campaign Scaling Epoch"));
                                }),
                            )
                        };
                        {
                            *state
                                .add(CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH)
                                .cast::<u32>() = crate::math::scalar::maximum::<u32>(
                                (state.add(CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH))
                                    .cast::<u32>()
                                    .read(),
                                epoch as u32,
                            );
                        }
                        {
                            let range2_2: Ptr = graph.add(SCENE_GRAPH_OBJECTS);
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).first);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).last);
                            });
                            while view::cursor(begin2_2) != view::cursor(end2_2) {
                                {
                                    let item: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (((((ffi::object_get_type(item) as i32)
                                                == (ITEM_OBJECT as i32))
                                                && ffi::script_params_has_param(
                                                    ffi::object_get_script_params(item),
                                                    tmp_17.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Campaign Weapon Owner"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::online_get_object_id(
                                                    online,
                                                    ffi::script_params_as_get_int(
                                                        ffi::object_get_script_params(item),
                                                        tmp_18.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"Campaign Weapon Owner"),
                                                            );
                                                        }),
                                                    ),
                                                ) == ffi::object_get_id(actor)))
                                                && ffi::script_params_has_param(
                                                    ffi::object_get_script_params(item),
                                                    tmp_19.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Campaign Weapon Epoch"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::script_params_as_get_int(
                                                    ffi::object_get_script_params(item),
                                                    tmp_20.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Campaign Weapon Epoch"),
                                                        );
                                                    }),
                                                ) == epoch)
                                        } {
                                            {
                                                let tmp_21 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                ffi::vector_push_back_6(
                                                    extra_2.add(REINFORCEMENT_EQUIPMENT),
                                                    tmp_21.put(ffi::object_get_id(item)),
                                                );
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin2_2, 8);
                            }
                        }
                        *actor.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = true;
                        *actor.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = true;
                        *actor.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = true;
                        ffi::vector_push_back_7(
                            ffi::rb_tree_iterator_get_2(found)
                                .add(PAIR_SECOND_8)
                                .add(ENCOUNTER_EXTRAS),
                            extra_2,
                        );
                        {
                            *ffi::rb_tree_iterator_get_2(found)
                                .add(PAIR_SECOND_8)
                                .add(ENCOUNTER_SPAWNED)
                                .cast::<i32>() = crate::math::scalar::maximum::<i32>(
                                (ffi::rb_tree_iterator_get_2(found)
                                    .add(PAIR_SECOND_8)
                                    .add(ENCOUNTER_SPAWNED))
                                .cast::<i32>()
                                .read(),
                                slot_2.wrapping_add(1i32),
                            );
                        }
                        *ffi::rb_tree_iterator_get_2(found)
                            .add(PAIR_SECOND_8)
                            .add(ENCOUNTER_REINFORCEMENT_TARGET)
                            .cast::<i32>() = *(ffi::std_max(
                            ffi::rb_tree_iterator_get_2(found)
                                .add(PAIR_SECOND_8)
                                .add(ENCOUNTER_REINFORCEMENT_TARGET),
                            ffi::rb_tree_iterator_get_2(found)
                                .add(PAIR_SECOND_8)
                                .add(ENCOUNTER_SPAWNED),
                        ))
                        .cast::<i32>();
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
    }
}

// (anonymous namespace)::RecheckReinforcementGoals
pub(crate) unsafe extern "C" fn anonymous_namespace_recheck_reinforcement_goals(
    online: Ptr,
    graph: Ptr,
    state: Ptr,
) {
    unsafe {
        if ffi::online_coop_cutscene(online)
            || ffi::level_dialogue_camera_control(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
        {
            return;
        }
        {
            let range1: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_5(dst, range1);
            });
            while ffi::std_different_7(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let encounter: Ptr = entry.add(PAIR_SECOND_8);
                        if !(*encounter
                            .add(ENCOUNTER_REINFORCEMENTS_RECHECK)
                            .cast::<bool>())
                        {
                            break 'body_1;
                        }
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                        );
                        let hotspot: Ptr = if !object.is_null()
                            && ((ffi::object_get_type(object) as i32) == (HOTSPOT_OBJECT as i32))
                        {
                            object
                        } else {
                            NULL
                        };
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            hotspot.is_null()
                                || (ffi::hotspot_as_get_int_var(
                                    hotspot,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progress"));
                                    }),
                                ) != *encounter.add(ENCOUNTER_GOAL).cast::<i32>())
                        } {
                            *encounter
                                .add(ENCOUNTER_REINFORCEMENTS_RECHECK)
                                .cast::<bool>() = false;
                            break 'body_1;
                        }
                        if !(ffi::online_campaign_encounter_defeated(
                            online,
                            *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                            *encounter.add(ENCOUNTER_GOAL).cast::<i32>(),
                        )) {
                            break 'body_1;
                        }
                        *encounter
                            .add(ENCOUNTER_REINFORCEMENTS_RECHECK)
                            .cast::<bool>() = false;
                        // A cancellation or settings change need not produce another KO
                        // event. Retry just this goal once, without fabricating combat events.
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::object_queue_script_message(
                                hotspot,
                                tmp_3.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"coop_recheck_encounter "),
                                        tmp_2.create(|dst| {
                                            ffi::std_to_string(
                                                dst,
                                                *encounter.add(ENCOUNTER_GOAL).cast::<i32>(),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
    }
}

// (anonymous namespace)::EnableSeat
pub(crate) unsafe extern "C" fn anonymous_namespace_enable_seat(
    online: Ptr,
    actor: Ptr,
    enabled: bool,
) {
    unsafe {
        ffi::object_set_enabled(actor, enabled);
        {
            let range1: Ptr = ffi::movement_object_rigged_object(actor)
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let attachment: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let item: Ptr = ffi::item_object_script_reader_get_attached(
                            attachment.add(ATTACHED_ITEM_ITEM),
                        );
                        if !item.is_null()
                            && ((*item.add(OBJECT_ENABLED).cast::<bool>() as i32)
                                != (enabled as i32))
                        {
                            ffi::object_set_enabled(item, enabled);
                            ffi::online_send_3(online, ffi::object_get_id(item), enabled);
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}

// (anonymous namespace)::StageOpponents
pub(crate) unsafe extern "C" fn anonymous_namespace_stage_opponents(
    online: Ptr,
    graph: Ptr,
    state: Ptr,
) {
    unsafe {
        let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let present = present_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let actor: Ptr = ffi::anonymous_namespace_actor(
                            graph,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if actor.is_null() {
                            break 'body_1;
                        }
                        if !ffi::online_lobby_force_teams(online)
                            || ffi::online_campaign_player_on_main_team(
                                online,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            )
                        {
                            if ffi::map_erase_2(
                                state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS),
                                player.add(PLAYER_STATE_PLAYER_ID),
                            ) != 0u64
                            {
                                ffi::anonymous_namespace_enable_seat(online, actor, true);
                            }
                            break 'body_1;
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_2.create(|dst| {
                                ffi::set_insert_3(dst, present, player.add(PLAYER_STATE_PLAYER_ID));
                            });
                        }
                        let opponent: Ptr = ffi::map_at_2(
                            state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS),
                            player.add(PLAYER_STATE_PLAYER_ID),
                        );
                        if (*opponent.add(OPPONENT_AVATAR).cast::<i32>()
                            != ffi::object_get_id(actor))
                            || (*opponent.add(OPPONENT_TEAM).cast::<i32>()
                                != *player.add(PLAYER_STATE_TEAM).cast::<i32>())
                        {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::opponent_assign(
                                    opponent,
                                    tmp_3.create(|dst| {
                                        ffi::init_opponent(dst);
                                    }),
                                );
                            }
                            *opponent.add(OPPONENT_AVATAR).cast::<i32>() =
                                ffi::object_get_id(actor);
                            *opponent.add(OPPONENT_TEAM).cast::<i32>() =
                                *player.add(PLAYER_STATE_TEAM).cast::<i32>();
                        }
                        // A seat can be disabled before its first ordinary Update establishes
                        // ownership. Keep remote humans as proxies even while unlinked.
                        if !(*actor.add(OBJECT_ENABLED).cast::<bool>())
                            || (*opponent.add(OPPONENT_DEPLOYMENT).cast::<u64>() == (0i32 as u64))
                        {
                            ffi::movement_object_set_network_proxy(
                                actor,
                                !(ffi::online_is_local_avatar(online, ffi::object_get_id(actor))),
                            );
                        }
                        if *opponent.add(OPPONENT_DEPLOYMENT).cast::<u64>() == (0i32 as u64) {
                            ffi::anonymous_namespace_enable_seat(online, actor, false);
                        }
                        if *opponent.add(OPPONENT_PLACEMENT_PENDING).cast::<bool>() {
                            let observed_storage = std::pin::pin!(Storage::<12>::new(None));
                            let observed = observed_storage.create(|dst| {
                                copy_bytes(actor.add(MOVEMENT_OBJECT_POSITION), dst, 12);
                            });
                            if !(ffi::online_is_local_avatar(online, ffi::object_get_id(actor))) {
                                let mut oldest: u32 = 0i32 as u32;
                                let mut newest: u32 = 0i32 as u32;
                                if ffi::buffer_source_time_range(
                                    actor.add(MOVEMENT_OBJECT_NET_BUFFER),
                                    (&raw mut oldest).cast::<u8>(),
                                    (&raw mut newest).cast::<u8>(),
                                ) {
                                    ffi::buffer_position_at(
                                        actor.add(MOVEMENT_OBJECT_NET_BUFFER),
                                        newest,
                                        observed,
                                    );
                                }
                            }
                            if ffi::anonymous_namespace_awake(actor)
                                && (view::Components::<3>::load(observed)
                                    .sub(view::Components::<3>::load(
                                        opponent.add(OPPONENT_PENDING_POSITION),
                                    ))
                                    .length_squared()
                                    < 2.25f32)
                            {
                                ffi::anonymous_namespace_enable_seat(online, actor, true);
                                *opponent.add(OPPONENT_PLACEMENT_PENDING).cast::<bool>() = false;
                                *opponent.add(OPPONENT_NOTICE_UNTIL).cast::<f64>() =
                                    ffi::online_clock_ms() + 1500.0f64;
                            } else {
                                if (ffi::online_clock_ms()
                                    - *opponent.add(OPPONENT_QUEUED_AT).cast::<f64>())
                                    > 5000.0f64
                                {
                                    ffi::online_place_avatar(
                                        online,
                                        ffi::object_get_id(actor),
                                        opponent.add(OPPONENT_PENDING_POSITION),
                                        opponent.add(OPPONENT_PENDING_FACING),
                                        *opponent.add(OPPONENT_TARGET).cast::<i32>(),
                                    );
                                    *opponent.add(OPPONENT_QUEUED_AT).cast::<f64>() =
                                        ffi::online_clock_ms();
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_3(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS));
            });
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_8(
                    it,
                    tmp_4.create(|dst| {
                        ffi::map_end_6(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS));
                    }),
                )
            } {
                if !(ffi::set_count_2(present, ffi::rb_tree_iterator_get_3(it).add(PAIR_FIRST_2))
                    != 0u64)
                {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_2(
                            it,
                            tmp_6.create(|dst| {
                                ffi::map_erase_3(
                                    dst,
                                    state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS),
                                    tmp_5.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::rb_tree_iterator_next_3(it);
                }
            }
        }
    }
}

// (anonymous namespace)::CombatParticipants
pub(crate) unsafe extern "C" fn anonymous_namespace_combat_participants(
    output: Ptr,
    online: Ptr,
    graph: Ptr,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector_8(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if !(ffi::online_campaign_player_on_main_team(
                            online,
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                        )) {
                            break 'body_1;
                        }
                        let member: Ptr = ffi::anonymous_namespace_actor(
                            graph,
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if !ffi::anonymous_namespace_awake(member)
                            || !(*member.add(OBJECT_ENABLED).cast::<bool>())
                        {
                            break 'body_1;
                        }
                        {
                            let range2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2).last);
                            });
                            'cycle_2: while view::cursor(begin2) != view::cursor(end2) {
                                'body_2: {
                                    let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                                    {
                                        let foe: Ptr = object;
                                        if ((((foe == member)
                                            || !(*foe.add(OBJECT_ENABLED).cast::<bool>()))
                                            || !ffi::anonymous_namespace_awake(foe))
                                            || ffi::movement_object_as_on_same_team(member, foe))
                                            || (view::Components::<3>::load(
                                                member.add(MOVEMENT_OBJECT_POSITION),
                                            )
                                            .sub(view::Components::<3>::load(
                                                foe.add(MOVEMENT_OBJECT_POSITION),
                                            ))
                                            .length_squared()
                                                > (35.0f32 * 35.0f32))
                                        {
                                            break 'body_2;
                                        }
                                        let foe_allowed: bool = {
                                            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (*foe.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>()
                                                || !(ffi::movement_object_as_has_var(
                                                    foe,
                                                    tmp_2.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"combat_allowed"),
                                                        );
                                                    }),
                                                )))
                                                || ffi::movement_object_as_get_bool_var(
                                                    foe,
                                                    tmp_3.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"combat_allowed"),
                                                        );
                                                    }),
                                                )
                                        };
                                        let member_allowed: bool = {
                                            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (*member.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>()
                                                || !(ffi::movement_object_as_has_var(
                                                    member,
                                                    tmp_4.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"combat_allowed"),
                                                        );
                                                    }),
                                                )))
                                                || ffi::movement_object_as_get_bool_var(
                                                    member,
                                                    tmp_5.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"combat_allowed"),
                                                        );
                                                    }),
                                                )
                                        };
                                        let member_attacks: bool = {
                                            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ((ffi::movement_object_as_has_var(
                                                member,
                                                tmp_6.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"state"));
                                                }),
                                            ) && (ffi::movement_object_as_get_int_var(
                                                member,
                                                tmp_7.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"state"));
                                                }),
                                            ) == 2i32))
                                                && ffi::movement_object_as_has_var(
                                                    member,
                                                    tmp_8.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"target_id"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    member,
                                                    tmp_9.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"target_id"),
                                                        );
                                                    }),
                                                ) == ffi::object_get_id(foe))
                                        };
                                        let foe_attacks: bool = {
                                            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (((foe_allowed
                                                && ffi::movement_object_as_has_var(
                                                    foe,
                                                    tmp_10.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"state"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    foe,
                                                    tmp_11.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"state"),
                                                        );
                                                    }),
                                                ) == 2i32))
                                                && ffi::movement_object_as_has_var(
                                                    foe,
                                                    tmp_12.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"target_id"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    foe,
                                                    tmp_13.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"target_id"),
                                                        );
                                                    }),
                                                ) == ffi::object_get_id(member))
                                        };
                                        let ai_chases: bool = {
                                            let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ((((foe_allowed
                                                && !(*foe
                                                    .add(MOVEMENT_OBJECT_CONTROLLED)
                                                    .cast::<bool>()))
                                                && ffi::movement_object_as_has_var(
                                                    foe,
                                                    tmp_14.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"goal"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    foe,
                                                    tmp_15.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"goal"),
                                                        );
                                                    }),
                                                ) == 1i32))
                                                && ffi::movement_object_as_has_var(
                                                    foe,
                                                    tmp_16.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"chase_target_id"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    foe,
                                                    tmp_17.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"chase_target_id"),
                                                        );
                                                    }),
                                                ) == ffi::object_get_id(member))
                                        };
                                        let member_chases: bool = {
                                            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ((((member_allowed
                                                && *player
                                                    .add(PLAYER_STATE_IS_BOT)
                                                    .cast::<bool>())
                                                && ffi::movement_object_as_has_var(
                                                    member,
                                                    tmp_18.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"goal"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    member,
                                                    tmp_19.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"goal"),
                                                        );
                                                    }),
                                                ) == 1i32))
                                                && ffi::movement_object_as_has_var(
                                                    member,
                                                    tmp_20.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"chase_target_id"),
                                                        );
                                                    }),
                                                ))
                                                && (ffi::movement_object_as_get_int_var(
                                                    member,
                                                    tmp_21.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"chase_target_id"),
                                                        );
                                                    }),
                                                ) == ffi::object_get_id(foe))
                                        };
                                        if ((member_attacks || foe_attacks) || ai_chases)
                                            || member_chases
                                        {
                                            {
                                                let tmp_22 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                ffi::vector_push_back_6(
                                                    result_2,
                                                    tmp_22.put(ffi::object_get_id(member)),
                                                );
                                            }
                                            break 'cycle_2;
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 8);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        ffi::init_vector_9(output, result_2);
        output
    }
}

// (anonymous namespace)::OpponentSpot
pub(crate) unsafe extern "C" fn anonymous_namespace_opponent_spot(
    online: Ptr,
    graph: Ptr,
    member: Ptr,
    seat: u32,
    spot: Ptr,
) -> bool {
    unsafe {
        {
            let mut attempt: i32 = 0i32;
            while attempt < 40i32 {
                'body_1: {
                    let angle: f32 = ((0.618_034_f32 * (seat as f32)) * 6.283185f32)
                        + ((attempt as f32) * 0.785_398_f32);
                    let close: bool = attempt >= 24i32;
                    let radius: f32 = if close {
                        if attempt < 32i32 { 4.0f32 } else { 2.5f32 }
                    } else {
                        11.0f32 + ((attempt.wrapping_div(8i32) as f32) * 4.0f32)
                    };
                    let base_storage = std::pin::pin!(Storage::<12>::new(None));
                    let base = {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        base_storage.create(|dst| {
                            view::Components::<3>::load(member.add(MOVEMENT_OBJECT_POSITION))
                                .add(view::Components::<3>::load(tmp.create(|dst| {
                                    (view::Components::<3>([
                                        (ffi::std_cos(angle) * radius),
                                        (0i32 as f32),
                                        (ffi::std_sin(angle) * radius),
                                    ]))
                                    .store(dst);
                                })))
                                .store(dst);
                        })
                    };
                    if {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        !(ffi::online_find_safe_spot(
                            online,
                            base,
                            tmp_2.create(|dst| {
                                ffi::movement_object_get_facing(member).store(dst);
                            }),
                            0i32,
                            spot,
                            ffi::object_get_id(member),
                        ))
                    } {
                        break 'body_1;
                    }
                    if view::Components::<3>::load(spot)
                        .sub(view::Components::<3>::load(
                            member.add(MOVEMENT_OBJECT_POSITION),
                        ))
                        .length_squared()
                        < (if close { 4.0f32 } else { 36.0f32 })
                    {
                        break 'body_1;
                    }
                    let mut occupied: bool = false;
                    {
                        let range2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range2).first);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range2).last);
                        });
                        'cycle_2: while view::cursor(begin2) != view::cursor(end2) {
                            {
                                let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                                {
                                    let actor: Ptr = object;
                                    let offset_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let offset = offset_storage.create(|dst| {
                                        view::Components::<3>::load(
                                            actor.add(MOVEMENT_OBJECT_POSITION),
                                        )
                                        .sub(view::Components::<3>::load(spot))
                                        .store(dst);
                                    });
                                    if (*actor.add(OBJECT_ENABLED).cast::<bool>()
                                        && (ffi::std_fabs(*offset.wrapping_add(4).cast::<f32>())
                                            < 1.8_f32))
                                        && (view::Components::<3>::load(offset).length_squared()
                                            < 3.0f32)
                                    {
                                        occupied = true;
                                        break 'cycle_2;
                                    }
                                }
                            }
                            view::advance_cursor(begin2, 8);
                        }
                    }
                    if !occupied {
                        return true;
                    }
                }
                attempt = attempt.wrapping_add(1i32);
            }
        }
        false
    }
}

// (anonymous namespace)::DeployOpponents
pub(crate) unsafe extern "C" fn anonymous_namespace_deploy_opponents(
    online: Ptr,
    graph: Ptr,
    state: Ptr,
    now: f64,
) {
    unsafe {
        if (!ffi::online_lobby_force_teams(online) || ffi::online_coop_cutscene(online))
            || ffi::level_dialogue_camera_control(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
        {
            return;
        }
        let participants_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let participants = participants_storage.create(|dst| {
            ffi::anonymous_namespace_combat_participants(dst, online, graph);
        });
        if view::elements::<4>(participants).is_empty() {
            if (now
                - *state
                    .add(CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT)
                    .cast::<f64>())
                >= 8000.0f64
            {
                *state.add(CAMPAIGN_DIFFICULTY_STATE_COMBAT).cast::<bool>() = false;
            }
        }
        let mut trigger: i32 = if view::elements::<4>(participants).is_empty() {
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET)
                .cast::<i32>()
        } else {
            *(view::elements::<4>(participants).first).cast::<i32>()
        };
        let mut entering: bool = false;
        {
            let range1: Ptr = participants;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mut id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        let previous_value_storage = std::pin::pin!(Storage::<8>::new(None));
                        let previous_value = previous_value_storage.create(|dst| {
                            ffi::map_find_5(
                                dst,
                                state.add(CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT),
                                (&raw mut id).cast::<u8>(),
                            );
                        });
                        if {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_equal_5(
                                previous_value,
                                tmp.create(|dst| {
                                    ffi::map_end_7(
                                        dst,
                                        state.add(CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT),
                                    );
                                }),
                            ) || ((now
                                - *ffi::rb_tree_iterator_get_4(previous_value)
                                    .add(PAIR_SECOND_9)
                                    .cast::<f64>())
                                >= 8000.0f64)
                        } {
                            trigger = id;
                            entering = true;
                        }
                        *(ffi::map_at_3(
                            state.add(CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT),
                            (&raw mut id).cast::<u8>(),
                        ))
                        .cast::<f64>() = now;
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        let mut member: Ptr = ffi::anonymous_namespace_actor(graph, trigger);
        if view::elements::<4>(participants).is_empty()
            && (!ffi::anonymous_namespace_awake(member)
                || !(*member.add(OBJECT_ENABLED).cast::<bool>()))
        {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2: Ptr = tmp_2.create(|dst| {
                    ffi::online_get_player_states(dst, online);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                'cycle_2: while view::cursor(begin2) != view::cursor(end2) {
                    'body_2: {
                        let player: Ptr = view::cursor(begin2);
                        {
                            if !(ffi::online_campaign_player_on_main_team(
                                online,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            )) {
                                break 'body_2;
                            }
                            let survivor: Ptr = ffi::anonymous_namespace_actor(
                                graph,
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            );
                            if ffi::anonymous_namespace_awake(survivor)
                                && *survivor.add(OBJECT_ENABLED).cast::<bool>()
                            {
                                member = survivor;
                                trigger = ffi::object_get_id(survivor);
                                break 'cycle_2;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        }
        if !ffi::anonymous_namespace_awake(member) || !(*member.add(OBJECT_ENABLED).cast::<bool>())
        {
            return;
        }
        if !(view::elements::<4>(participants).is_empty()) {
            *state.add(CAMPAIGN_DIFFICULTY_STATE_COMBAT).cast::<bool>() = true;
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT)
                .cast::<f64>() = now;
        }
        let mut encounter: Ptr = NULL;
        let mut closest: f32 = 1E30_f32;
        {
            let range1_2: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_5(dst, range1_2);
            });
            while ffi::std_different_7(begin1_2, end1_2) {
                'body_3: {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin1_2);
                    {
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *entry.add(PAIR_FIRST_3).add(PAIR_FIRST_4).cast::<i32>(),
                        );
                        if object.is_null()
                            || ((ffi::object_get_type(object) as i32) != (HOTSPOT_OBJECT as i32))
                        {
                            break 'body_3;
                        }
                        let hotspot: Ptr = object;
                        if {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::hotspot_as_get_int_var(
                                hotspot,
                                tmp_3.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"progress"));
                                }),
                            ) != *entry.add(PAIR_FIRST_3).add(PAIR_SECOND_10).cast::<i32>()
                        } {
                            break 'body_3;
                        }
                        {
                            let range2_2: Ptr = entry.add(PAIR_SECOND_8).add(ENCOUNTER_ORIGINALS);
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2_2).first);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2_2).last);
                            });
                            while view::cursor(begin2_2) != view::cursor(end2_2) {
                                'body_4: {
                                    let id_2: i32 = *view::cursor(begin2_2).cast::<i32>();
                                    {
                                        let source: Ptr =
                                            ffi::anonymous_namespace_actor(graph, id_2);
                                        if (source.is_null()
                                            || !(*source.add(OBJECT_ENABLED).cast::<bool>()))
                                            || !ffi::anonymous_namespace_awake(source)
                                        {
                                            break 'body_4;
                                        }
                                        let d: f32 = view::Components::<3>::load(
                                            source.add(MOVEMENT_OBJECT_POSITION),
                                        )
                                        .sub(view::Components::<3>::load(
                                            member.add(MOVEMENT_OBJECT_POSITION),
                                        ))
                                        .length_squared();
                                        if (d < closest) && (d < (55.0f32 * 55.0f32)) {
                                            closest = d;
                                            encounter = entry.add(PAIR_SECOND_8);
                                        }
                                    }
                                }
                                view::advance_cursor(begin2_2, 4);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_2);
            }
        }
        if !encounter.is_null() {
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::pair_assign(
                    state.add(CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER),
                    tmp_4.create(|dst| {
                        ffi::init_pair_2(
                            dst,
                            encounter.add(ENCOUNTER_HOTSPOT),
                            encounter.add(ENCOUNTER_GOAL),
                        );
                    }),
                );
            }
        } else {
            let old_storage = std::pin::pin!(Storage::<8>::new(None));
            let old = old_storage.create(|dst| {
                ffi::map_find_4(
                    dst,
                    state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS),
                    state.add(CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER),
                );
            });
            let object_2: Ptr = {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                if ffi::std_different_7(
                    old,
                    tmp_5.create(|dst| {
                        ffi::map_end_5(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS));
                    }),
                ) {
                    ffi::scene_graph_get_object_from_id(
                        graph,
                        *ffi::rb_tree_iterator_get_2(old)
                            .add(PAIR_FIRST_3)
                            .add(PAIR_FIRST_4)
                            .cast::<i32>(),
                    )
                } else {
                    NULL
                }
            };
            if {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (!object_2.is_null()
                    && ((ffi::object_get_type(object_2) as i32) == (HOTSPOT_OBJECT as i32)))
                    && (ffi::hotspot_as_get_int_var(
                        object_2,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"progress"));
                        }),
                    ) == *ffi::rb_tree_iterator_get_2(old)
                        .add(PAIR_FIRST_3)
                        .add(PAIR_SECOND_10)
                        .cast::<i32>())
            } {
                encounter = ffi::rb_tree_iterator_get_2(old).add(PAIR_SECOND_8);
            }
        }
        let new_encounter: bool = {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
            (!(view::elements::<4>(participants).is_empty()) && !encounter.is_null())
                && *((tmp_8.create(|dst| {
                    ffi::set_insert_4(
                        dst,
                        state.add(CAMPAIGN_DIFFICULTY_STATE_ENGAGED),
                        tmp_7.create(|dst| {
                            ffi::init_pair_2(
                                dst,
                                encounter.add(ENCOUNTER_HOTSPOT),
                                encounter.add(ENCOUNTER_GOAL),
                            );
                        }),
                    );
                }))
                .add(PAIR_SECOND_11))
                .cast::<bool>()
        };
        // Coalesce companions noticing the same fight over adjacent frames, while
        // allowing another MC member to start a new fight while P1 is still busy.
        if new_encounter
            || (entering
                && ((now
                    - *state
                        .add(CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT)
                        .cast::<f64>())
                    >= 2000.0f64))
        {
            {
                let place = state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
            };
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT)
                .cast::<f64>() = now;
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET)
                .cast::<i32>() = trigger;
            ffi::set_clear(state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS));
        }
        if !(view::elements::<4>(participants).is_empty()) {
            {
                let range2_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::map_begin_3(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::map_end_6(dst, range2_3);
                });
                while ffi::std_different_8(begin2_3, end2_3) {
                    {
                        let entry_2: Ptr = ffi::rb_tree_iterator_star_3(begin2_3);
                        {
                            {
                                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_9.create(|dst| {
                                    ffi::set_insert_3(
                                        dst,
                                        state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS),
                                        entry_2.add(PAIR_FIRST_2),
                                    );
                                });
                            }
                            if !encounter.is_null() {
                                {
                                    let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_10.create(|dst| {
                                        ffi::set_insert_3(
                                            dst,
                                            encounter.add(ENCOUNTER_OPPOSING_SEATS),
                                            entry_2.add(PAIR_FIRST_2),
                                        );
                                    });
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_3(begin2_3);
                }
            }
        }
        let mut attempted: i32 = 0i32;
        {
            let range1_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin_3(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_6(dst, range1_3);
            });
            while ffi::std_different_8(begin1_3, end1_3) {
                'body_6: {
                    let entry_3: Ptr = ffi::rb_tree_iterator_star_3(begin1_3);
                    {
                        let opponent: Ptr = entry_3.add(PAIR_SECOND_12);
                        let actor: Ptr = ffi::anonymous_namespace_actor(
                            graph,
                            *opponent.add(OPPONENT_AVATAR).cast::<i32>(),
                        );
                        if actor.is_null() {
                            break 'body_6;
                        }
                        // Finish the captured event in bounded batches even if its authored
                        // enemy dies before the remaining seats can be placed.
                        if ((ffi::set_count_2(
                            state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS),
                            entry_3.add(PAIR_FIRST_2),
                        ) != 0u64)
                            && (*opponent.add(OPPONENT_DEPLOYMENT).cast::<u64>()
                                != *state
                                    .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT)
                                    .cast::<u64>()))
                            && (attempted < 4i32)
                        {
                            attempted = attempted.wrapping_add(1i32);
                            let position_storage = std::pin::pin!(Storage::<12>::new(None));
                            let position = position_storage.create(|dst| {
                                (view::Components::<3>::splat(0.0)).store(dst);
                            });
                            if !(ffi::anonymous_namespace_opponent_spot(
                                online,
                                graph,
                                member,
                                *entry_3.add(PAIR_FIRST_2).cast::<u32>(),
                                position,
                            )) {
                                ffi::anonymous_namespace_enable_seat(online, actor, false);
                                *opponent.add(OPPONENT_PLACEMENT_PENDING).cast::<bool>() = false;
                                if (now
                                    - *state
                                        .add(CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT)
                                        .cast::<f64>())
                                    >= 5000.0f64
                                {
                                    // A crowded or tiny platform must not permanently lock
                                    // the story. This seat retries at the next combat event.
                                    *opponent.add(OPPONENT_DEPLOYMENT).cast::<u64>() = *state
                                        .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT)
                                        .cast::<u64>();
                                    *opponent.add(OPPONENT_PLACEMENT_PENDING).cast::<bool>() =
                                        false;
                                    {
                                        let range5: Ptr =
                                            state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                                        let begin5_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin5 = begin5_storage.create(|dst| {
                                            ffi::map_begin_2(dst, range5);
                                        });
                                        let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end5 = end5_storage.create(|dst| {
                                            ffi::map_end_5(dst, range5);
                                        });
                                        while ffi::std_different_7(begin5, end5) {
                                            {
                                                let goal: Ptr = ffi::rb_tree_iterator_star(begin5);
                                                {
                                                    ffi::set_erase_3(
                                                        goal.add(PAIR_SECOND_8)
                                                            .add(ENCOUNTER_OPPOSING_SEATS),
                                                        entry_3.add(PAIR_FIRST_2),
                                                    );
                                                }
                                            }
                                            ffi::rb_tree_iterator_next_2(begin5);
                                        }
                                    }
                                    {
                                        crate::logging::Line::new(
                                            INFO,
                                            b"__",
                                            b"director_campaign.cpp",
                                            1418,
                                        )
                                        .bytes(b"Campaign opposition: no safe ground for seat ")
                                        .number((entry_3.add(PAIR_FIRST_2)).cast::<u32>().read())
                                        .bytes(b", deferred")
                                        .newline();
                                    }
                                }
                                break 'body_6;
                            }
                            ffi::anonymous_namespace_enable_seat(online, actor, false);
                            let mut common: i32 =
                                ffi::online_get_original_id(online, ffi::object_get_id(actor));
                            if ffi::unordered_map_erase(
                                online.add(ONLINE_OWNER_OVERRIDES),
                                (&raw mut common).cast::<u8>(),
                            ) != 0u64
                            {
                                ffi::online_broadcast_owner_override(
                                    online,
                                    common,
                                    0i32 as u32,
                                    false,
                                    0i32 as f32,
                                    0i32 as u8,
                                    false,
                                );
                            }
                            ffi::movement_object_set_network_proxy(
                                actor,
                                !(ffi::online_is_local_avatar(online, ffi::object_get_id(actor))),
                            );
                            let facing_storage = std::pin::pin!(Storage::<12>::new(None));
                            let facing = facing_storage.create(|dst| {
                                view::Components::<3>::load(member.add(MOVEMENT_OBJECT_POSITION))
                                    .sub(view::Components::<3>::load(position))
                                    .store(dst);
                            });
                            *facing.wrapping_add(4).cast::<f32>() = 0i32 as f32;
                            if view::Components::<3>::load(facing).length_squared() > 0.01_f32 {
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_12.create(|dst| {
                                        ffi::normalize(dst, facing);
                                    }))
                                    .store(facing);
                                }
                            }
                            ffi::online_place_avatar(
                                online,
                                ffi::object_get_id(actor),
                                position,
                                facing,
                                ffi::object_get_id(member),
                            );
                            *opponent.add(OPPONENT_DEPLOYMENT).cast::<u64>() = *state
                                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT)
                                .cast::<u64>();
                            *opponent.add(OPPONENT_TARGET).cast::<i32>() = trigger;
                            *opponent.add(OPPONENT_NOTICE_UNTIL).cast::<f64>() = 0i32 as f64;
                            view::Components::<3>::load(position)
                                .store(opponent.add(OPPONENT_PENDING_POSITION));
                            view::Components::<3>::load(facing)
                                .store(opponent.add(OPPONENT_PENDING_FACING));
                            *opponent.add(OPPONENT_PLACEMENT_PENDING).cast::<bool>() = true;
                            *opponent.add(OPPONENT_QUEUED_AT).cast::<f64>() = now;
                            if !encounter.is_null() {
                                {
                                    let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_13.create(|dst| {
                                        ffi::set_insert_3(
                                            dst,
                                            encounter.add(ENCOUNTER_OPPOSING_SEATS),
                                            entry_3.add(PAIR_FIRST_2),
                                        );
                                    });
                                }
                            }
                            {
                                crate::logging::Line::new(
                                    INFO,
                                    b"__",
                                    b"director_campaign.cpp",
                                    1435,
                                )
                                .bytes(b"Campaign opposition: seat ")
                                .number((entry_3.add(PAIR_FIRST_2)).cast::<u32>().read())
                                .bytes(b" enters combat ")
                                .number(
                                    (state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT))
                                        .cast::<u64>()
                                        .read(),
                                )
                                .newline();
                            }
                        }
                        if {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((!(*actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>())
                                && !(*opponent.add(OPPONENT_PLACEMENT_PENDING).cast::<bool>()))
                                && (now < *opponent.add(OPPONENT_NOTICE_UNTIL).cast::<f64>()))
                                && (!(ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_15.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"goal"));
                                    }),
                                )) || (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_16.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"goal"));
                                    }),
                                ) != 1i32))
                        } {
                            {
                                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::object_receive_script_message(
                                    actor,
                                    tmp_18.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"notice "),
                                            tmp_17.create(|dst| {
                                                ffi::std_to_string(
                                                    dst,
                                                    *opponent.add(OPPONENT_TARGET).cast::<i32>(),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1_3);
            }
        }
    }
}

// Online::CampaignHumanCount
pub(crate) unsafe extern "C" fn online_campaign_human_count(this: Ptr) -> i32 {
    unsafe {
        let mut humans: i32 = 0i32;
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end(dst, range2);
                });
                while ffi::std_detail_different(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if (!(*entry
                                .add(PAIR_SECOND)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>())
                                && ffi::online_campaign_player_on_main_team(
                                    this,
                                    *entry.add(PAIR_FIRST_5).cast::<u32>(),
                                ))
                                && !(ffi::anonymous_namespace_actor(
                                    graph,
                                    *entry
                                        .add(PAIR_SECOND)
                                        .add(PLAYER_STATE_OBJECT_ID)
                                        .cast::<i32>(),
                                ))
                                .is_null()
                            {
                                humans = humans.wrapping_add(1i32);
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        crate::math::scalar::maximum::<i32>(1i32, humans)
    }
}

// Online::CampaignPartySize
pub(crate) unsafe extern "C" fn online_campaign_party_size(this: Ptr) -> i32 {
    unsafe {
        let mut participants: i32 = 0i32;
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end(dst, range2);
                });
                while ffi::std_detail_different(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            if ffi::online_campaign_player_on_main_team(
                                this,
                                *entry.add(PAIR_FIRST_5).cast::<u32>(),
                            ) && !(ffi::anonymous_namespace_actor(
                                graph,
                                *entry
                                    .add(PAIR_SECOND)
                                    .add(PLAYER_STATE_OBJECT_ID)
                                    .cast::<i32>(),
                            ))
                            .is_null()
                            {
                                participants = participants.wrapping_add(1i32);
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
        }
        crate::math::scalar::maximum::<i32>(1i32, participants)
    }
}

// Online::CampaignCharacterOnMainTeam
pub(crate) unsafe extern "C" fn online_campaign_character_on_main_team(
    this: Ptr,
    avatar: i32,
) -> bool {
    unsafe {
        if (!ffi::online_is_active(this) || !ffi::online_lobby_force_teams(this))
            || !ffi::online_coop_campaign(this)
        {
            return true;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>() == avatar {
                            return ffi::online_campaign_player_on_main_team(
                                this,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        false
    }
}

// Online::CampaignWaitingText
pub(crate) unsafe extern "C" fn online_campaign_waiting_text(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if (((!ffi::online_is_active(this) || !ffi::online_lobby_force_teams(this))
            || !ffi::online_coop_campaign(this))
            || ffi::online_coop_cutscene(this))
            || ffi::online_remote_cutscene_active(this)
        {
            ffi::init_basic_string(output, c_text(c""));
            return output;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_local_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        let actor: Ptr = ffi::anonymous_namespace_actor(
                            ffi::engine_get_scene_graph(ffi::engine_instance()),
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if ((!actor.is_null()
                            && (*player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>()
                                == ffi::active_cameras_get_id()))
                            && !(ffi::online_campaign_player_on_main_team(
                                this,
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            )))
                            && !(*actor.add(OBJECT_ENABLED).cast::<bool>())
                        {
                            ffi::init_basic_string(
                                output,
                                c_text(c"Waiting for the main character team to enter combat"),
                            );
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        ffi::init_basic_string(output, c_text(c""));
        output
    }
}

// Online::IsDifficultyEnemy
pub(crate) unsafe extern "C" fn online_is_difficulty_enemy(this: Ptr, id: i32) -> bool {
    unsafe {
        if !ffi::online_is_hosting(this)
            || (ffi::online_is_player_character(this, id)
                && !(ffi::online_is_competitive(this)
                    && ffi::anonymous_namespace_lobby_bot(this, id)))
        {
            return false;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        ffi::anonymous_namespace_difficulty_target(
            this,
            graph,
            ffi::anonymous_namespace_actor(graph, id),
        )
    }
}

// Online::SurvivalDirectorOptions

// Waves overlap. Keep each wave fighter's roll on the actor so a newer wave,
// reconnect or change of host cannot silently retune a fight already underway.
pub(crate) unsafe extern "C" fn online_survival_director_options(
    this: Ptr,
    team: i32,
    credits: Ptr,
) -> i32 {
    unsafe {
        *credits.cast::<i32>() = 0i32;
        if ((!ffi::online_is_hosting(this) || !ffi::online_is_survival_mode(this))
            || !ffi::online_difficulty_scaling_enabled(this))
            || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            return 0i32;
        }
        let unit_storage = std::pin::pin!(Storage::<24>::new(None));
        let unit = unit_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, this);
        });
        *unit.add(SAMPLE_HUMANS).cast::<i32>() = {
            let place = unit.add(SAMPLE_BOTS);
            *place.cast::<i32>() = 0i32;
            *place.cast::<i32>()
        };
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end(dst, range1);
            });
            while ffi::std_detail_different(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let seat: Ptr = entry.add(PAIR_SECOND);
                        if (*seat.add(PLAYER_STATE_TEAM).cast::<i32>() != team)
                            || (!(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                && !(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>()))
                        {
                            break 'body_1;
                        }
                        if *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                            {
                                let place = unit.add(SAMPLE_BOTS);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        } else {
                            {
                                let place = unit.add(SAMPLE_HUMANS);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        *unit.add(SAMPLE_PRESSURE).cast::<f32>() = ffi::online_mode_challenge_pressure(this);
        *credits.cast::<i32>() = ffi::difficulty_director_credits(unit);
        ffi::difficulty_director_options(unit)
    }
}

// Online::EnemyTacticsBoost
pub(crate) unsafe extern "C" fn online_enemy_tactics_boost(this: Ptr, id: i32) -> f32 {
    unsafe {
        if !ffi::online_is_hosting(this) || !ffi::online_is_difficulty_enemy(this, id) {
            return 0i32 as f32;
        }
        let actor: Ptr =
            ffi::anonymous_namespace_actor(ffi::engine_get_scene_graph(ffi::engine_instance()), id);
        let unit_storage = std::pin::pin!(Storage::<24>::new(None));
        let unit = unit_storage.create(|dst| {
            ffi::online_enemy_difficulty_for(dst, this, id);
        });
        let plan: i32 = ffi::anonymous_namespace_loadout(ffi::online_instance(), actor, unit);
        {
            if *unit.add(SAMPLE_AI).cast::<bool>() {
                crate::math::scalar::minimum::<f32>(
                    1.0f32,
                    (0.08_f32 * (*unit.add(SAMPLE_AI_RATE).cast::<i32>() as f32))
                        * (ffi::difficulty_director_rank(plan, TRAINING) as f32),
                )
            } else {
                0.0f32
            }
        }
    }
}

// Online::CompetitiveScalingBoundary
pub(crate) unsafe extern "C" fn online_competitive_scaling_boundary(
    this: Ptr,
    death: bool,
    avatar: i32,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((!ffi::online_is_hosting(this) || !ffi::online_is_competitive(this))
                || !ffi::online_difficulty_scaling_enabled(this))
                || !(ffi::online_mode_setting(
                    this,
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if death {
                                c_text(c"og-online-scaling.competitive_death")
                            } else {
                                c_text(c"og-online-scaling.competitive_round")
                            },
                        );
                    }),
                ) != 0i32)
        } {
            return;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() {
            return;
        }
        if death {
            let actor: Ptr = ffi::anonymous_namespace_actor(graph, avatar);
            if actor.is_null() || !ffi::anonymous_namespace_lobby_bot(this, avatar) {
                return;
            }
            let mut humans: i32 = 0i32;
            let mut bots: i32 = 0i32;
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2: Ptr = tmp_2.create(|dst| {
                    ffi::online_get_player_states(dst, this);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let member: Ptr = view::cursor(begin2);
                        {
                            if *member.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                bots = bots.wrapping_add(1i32);
                            } else {
                                if *member.add(PLAYER_STATE_CONNECTED).cast::<bool>() {
                                    humans = humans.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
            let params: Ptr = ffi::object_get_script_params(actor);
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_set_float(
                    params,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Competitive Spawn Pressure"));
                    }),
                    ffi::online_mode_challenge_pressure(this),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_set_int(
                    params,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Competitive Spawn Humans"));
                    }),
                    crate::math::scalar::maximum::<i32>(1i32, humans),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_set_int(
                    params,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Competitive Spawn Bots"));
                    }),
                    bots,
                );
            }
        } else {
            {
                let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2_2: Ptr = tmp_7.create(|dst| {
                    ffi::online_get_player_states(dst, this);
                });
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let seat: Ptr = view::cursor(begin2_2);
                        {
                            let actor_2: Ptr = ffi::anonymous_namespace_actor(
                                graph,
                                *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            );
                            if {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                !actor_2.is_null()
                                    && ffi::script_params_has_param(
                                        ffi::object_get_script_params(actor_2),
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Competitive Spawn Pressure"),
                                            );
                                        }),
                                    )
                            } {
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::script_params_as_remove(
                                        ffi::object_get_script_params(actor_2),
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Competitive Spawn Pressure"),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 72);
                }
            }
            ffi::online_capture_enemy_difficulty(this, true);
        }
    }
}

// Online::FreezeSurvivalEnemy
pub(crate) unsafe extern "C" fn online_freeze_survival_enemy(
    this: Ptr,
    id: i32,
    allow_weapons: bool,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (!ffi::online_is_hosting(this) || !ffi::online_is_survival_mode(this))
                || !(ffi::mod_loading_has_session_feature(
                    ffi::mod_loading_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"scaling"));
                    }),
                ))
        } {
            return;
        }
        let actor: Ptr =
            ffi::anonymous_namespace_actor(ffi::engine_get_scene_graph(ffi::engine_instance()), id);
        if actor.is_null() || (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            return;
        }
        let params: Ptr = ffi::object_get_script_params(actor);
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::script_params_has_param(
                params,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Team"));
                }),
            )) || ffi::script_params_has_param(
                params,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Base"));
                }),
            )
        } {
            return;
        }
        let team: i32 = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_get_int(
                params,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Survival Team"));
                }),
            )
        };
        let unit_storage = std::pin::pin!(Storage::<24>::new(None));
        let unit = unit_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, this);
        });
        *unit.add(SAMPLE_HUMANS).cast::<i32>() = {
            let place = unit.add(SAMPLE_BOTS);
            *place.cast::<i32>() = 0i32;
            *place.cast::<i32>()
        };
        {
            let range1: Ptr =
                (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end(dst, range1);
            });
            while ffi::std_detail_different(begin1, end1) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let seat: Ptr = entry.add(PAIR_SECOND);
                        if (!(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                            && !(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>()))
                            || (*seat.add(PLAYER_STATE_TEAM).cast::<i32>() != team)
                        {
                            break 'body_1;
                        }
                        if *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                            {
                                let place = unit.add(SAMPLE_BOTS);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        } else {
                            {
                                let place = unit.add(SAMPLE_HUMANS);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Humans"));
                }),
                crate::math::scalar::maximum::<i32>(
                    1i32,
                    (unit.add(SAMPLE_HUMANS)).cast::<i32>().read(),
                ),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Bots"));
                }),
                *unit.add(SAMPLE_BOTS).cast::<i32>(),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_float(
                params,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Pressure"));
                }),
                *unit.add(SAMPLE_PRESSURE).cast::<f32>(),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Party Stats"));
                }),
                *unit.add(SAMPLE_STATS).cast::<bool>() as i32,
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty AI Rate"));
                }),
                if *unit.add(SAMPLE_AI).cast::<bool>() {
                    *unit.add(SAMPLE_AI_RATE).cast::<i32>()
                } else {
                    0i32
                },
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Armor"));
                }),
                *unit.add(SAMPLE_ARMOR).cast::<bool>() as i32,
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_12.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Weapons"));
                }),
                (*unit.add(SAMPLE_WEAPONS).cast::<bool>() && allow_weapons) as i32,
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_float(
                params,
                tmp_13.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Base"));
                }),
                *unit.add(SAMPLE_BASE).cast::<f32>(),
            );
        }
    }
}

// Online::EnemyDifficultyFor
pub(crate) unsafe extern "C" fn online_enemy_difficulty_for(
    output: Ptr,
    this: Ptr,
    id: i32,
) -> Ptr {
    unsafe {
        if ffi::online_is_competitive(this) {
            let unit_storage = std::pin::pin!(Storage::<24>::new(None));
            let unit = unit_storage.create(|dst| {
                ffi::online_enemy_difficulty(dst, this);
            });
            let actor: Ptr = ffi::anonymous_namespace_actor(
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                id,
            );
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                !actor.is_null()
                    && ffi::script_params_has_param(
                        ffi::object_get_script_params(actor),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Competitive Spawn Pressure"));
                        }),
                    )
            } {
                let params: Ptr = ffi::object_get_script_params(actor);
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *unit.add(SAMPLE_PRESSURE).cast::<f32>() = ffi::script_params_as_get_float(
                        params,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Competitive Spawn Pressure"));
                        }),
                    );
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *unit.add(SAMPLE_HUMANS).cast::<i32>() = ffi::script_params_as_get_int(
                        params,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Competitive Spawn Humans"));
                        }),
                    );
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *unit.add(SAMPLE_BOTS).cast::<i32>() = ffi::script_params_as_get_int(
                        params,
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Competitive Spawn Bots"));
                        }),
                    );
                }
            }
            copy_bytes(unit, output, 24);
            return output;
        }
        if !ffi::online_is_survival_mode(this) {
            ffi::online_enemy_difficulty(output, this);
            return output;
        }
        let actor_2: Ptr =
            ffi::anonymous_namespace_actor(ffi::engine_get_scene_graph(ffi::engine_instance()), id);
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            actor_2.is_null()
                || !(ffi::script_params_has_param(
                    ffi::object_get_script_params(actor_2),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Wave Difficulty Base"));
                    }),
                ))
        } {
            ffi::online_enemy_difficulty(output, this);
            return output;
        }
        let params_2: Ptr = ffi::object_get_script_params(actor_2);
        let unit_2_storage = std::pin::pin!(Storage::<24>::new(None));
        let unit_2 = unit_2_storage.create(|dst| {
            ffi::init_sample(dst);
        });
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_HUMANS).cast::<i32>() = ffi::script_params_as_get_int(
                params_2,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Humans"));
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_BOTS).cast::<i32>() = ffi::script_params_as_get_int(
                params_2,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Bots"));
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_PRESSURE).cast::<f32>() = ffi::script_params_as_get_float(
                params_2,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Pressure"));
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_STATS).cast::<bool>() = ffi::script_params_as_get_int(
                params_2,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Party Stats"));
                }),
            ) != 0i32;
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_AI_RATE).cast::<i32>() = ffi::script_params_as_get_int(
                params_2,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty AI Rate"));
                }),
            );
        }
        *unit_2.add(SAMPLE_AI).cast::<bool>() = *unit_2.add(SAMPLE_AI_RATE).cast::<i32>() != 0i32;
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_ARMOR).cast::<bool>() = ffi::script_params_as_get_int(
                params_2,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Armor"));
                }),
            ) != 0i32;
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_WEAPONS).cast::<bool>() = ffi::script_params_as_get_int(
                params_2,
                tmp_12.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Weapons"));
                }),
            ) != 0i32;
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *unit_2.add(SAMPLE_BASE).cast::<f32>() = ffi::script_params_as_get_float(
                params_2,
                tmp_13.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wave Difficulty Base"));
                }),
            );
        }
        copy_bytes(unit_2, output, 24);
        output
    }
}

// ThrowRangeScale
pub(crate) unsafe extern "C" fn throw_range_scale(ranks: u8) -> f32 {
    1.0f32 + (0.03_f32 * (((ranks as i32) & 15i32) as f32))
}

// ThrowSpeedScale
pub(crate) unsafe extern "C" fn throw_speed_scale(ranks: u8) -> f32 {
    1.0f32 + (0.02_f32 * ((ranks as i32).wrapping_shr(4i32 as u32) as f32))
}

// Online::ReceiveCampaignScale
pub(crate) unsafe extern "C" fn online_receive_campaign_scale(
    this: Ptr,
    character: i32,
    mut vitality: f32,
    mut damage: f32,
    mut armor: f32,
    mut ai: f32,
    armor_regions: i32,
    base: f32,
    throw_ranks: u8,
    drills: u8,
) {
    unsafe {
        if ((((((((((((((((!ffi::std_isfinite(vitality)
            || !ffi::std_isfinite(damage))
            || !ffi::std_isfinite(armor))
            || !ffi::std_isfinite(ai))
            || (vitality < 0.75f32))
            || (vitality > 6_f32))
            || (damage < 0.962_5_f32))
            || (damage > 2_f32))
            || (armor < 0.975_f32))
            || (armor > 2_f32))
            || (ai < (0i32 as f32)))
            || (ai > 0.06_f32))
            || !ffi::std_isfinite(base))
            || ((base != (1i32.wrapping_neg() as f32))
                && ((base < (0i32 as f32)) || (base > 1_f32))))
            || (armor_regions < 1i32.wrapping_neg()))
            || (armor_regions > 511i32))
            || (((throw_ranks as i32) & 15i32) > crate::director::LIMITS[THROW_DISTANCE as usize]))
            || ((throw_ranks as i32).wrapping_shr(4i32 as u32)
                > crate::director::LIMITS[THROW_SPEED as usize])
        {
            return;
        }
        let actor: Ptr = ffi::anonymous_namespace_actor(
            ffi::engine_get_scene_graph(ffi::engine_instance()),
            ffi::online_get_object_id(this, character),
        );
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            actor.is_null()
                || !(ffi::movement_object_has_function(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"void SetCampaignScaling(float, float, float, float)"),
                        );
                    }),
                ))
        } {
            return;
        }
        let human = ffi::online_is_player_character(this, ffi::object_get_id(actor))
            && !ffi::anonymous_namespace_lobby_bot(this, ffi::object_get_id(actor));
        if drills > 7
            || (human
                && (vitality != 1.
                    || damage != 1.
                    || armor != 1.
                    || ai != 0.
                    || armor_regions > 0
                    || base >= 0.
                    || throw_ranks != 0
                    || drills != 0))
        {
            return;
        }
        crate::insane::install(actor, b"aio_drills", i32::from(drills));
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_has_var(
                actor,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                }),
            )
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_float_var(
                    actor,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                    }),
                    base,
                );
            }
        }
        ffi::as_arglist_add(args, (&raw mut vitality).cast::<u8>());
        ffi::as_arglist_add(args, (&raw mut damage).cast::<u8>());
        ffi::as_arglist_add(args, (&raw mut armor).cast::<u8>());
        ffi::as_arglist_add(args, (&raw mut ai).cast::<u8>());
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_call_script_function(
                ffi::unique_ptr_get(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)),
                tmp_4.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"void SetCampaignScaling(float, float, float, float)"),
                    );
                }),
                args,
            );
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_has_var(
                actor,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"scaling_throw_distance"));
                }),
            )
        } {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_float_var(
                    actor,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"scaling_throw_distance"));
                    }),
                    ffi::throw_range_scale(throw_ranks),
                );
            }
        }
        if {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_has_var(
                actor,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"scaling_throw_speed"));
                }),
            )
        } {
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_float_var(
                    actor,
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"scaling_throw_speed"));
                    }),
                    ffi::throw_speed_scale(throw_ranks),
                );
            }
        }
        if {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (armor_regions >= 0i32)
                && ffi::movement_object_as_has_var(
                    actor,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                    }),
                )
        } {
            {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_as_set_int_var(
                    actor,
                    tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                    }),
                    armor_regions,
                );
            }
        }
    }
}

// Online::ResetCampaignDifficulty
pub(crate) unsafe extern "C" fn online_reset_campaign_difficulty(this: Ptr, scene_disposed: bool) {
    unsafe {
        if !scene_disposed && ffi::online_is_hosting(this) {
            ffi::online_capture_enemy_difficulty_2(this);
        }
        if scene_disposed {
            ffi::shared_ptr_reset(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE));
        } else {
            if ffi::online_is_hosting(this)
                && ffi::shared_ptr_as_bool(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE))
            {
                *((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                    .add(CAMPAIGN_DIFFICULTY_STATE_RESET))
                .cast::<bool>() = true;
            }
        }
    }
}

// Online::CampaignEncounterDefeated
pub(crate) unsafe extern "C" fn online_campaign_encounter_defeated(
    this: Ptr,
    mut hotspot: i32,
    mut goal: i32,
) -> bool {
    unsafe {
        if (!ffi::online_is_hosting(this)
            || !(ffi::shared_ptr_as_bool(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE))))
            || *((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_RESET))
            .cast::<bool>()
        {
            return true;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            it_storage.create(|dst| {
                ffi::map_find_4(
                    dst,
                    (ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                        .add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS),
                    tmp.create(|dst| {
                        ffi::init_pair_2(
                            dst,
                            (&raw mut hotspot).cast::<u8>(),
                            (&raw mut goal).cast::<u8>(),
                        );
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_4(
                it,
                tmp_2.create(|dst| {
                    ffi::map_end_5(
                        dst,
                        (ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                            .add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS),
                    );
                }),
            )
        } {
            return true;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        // A wave is allocated over several updates. Killing its authored enemies
        // must not advance the goal before the remaining reserved extras arrive.
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, this);
        });
        if {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            (*sample.add(SAMPLE_STATS).cast::<bool>()
                && !(*ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_8)
                    .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                    .cast::<bool>()))
                && (*ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_8)
                    .add(ENCOUNTER_SPAWNED)
                    .cast::<i32>()
                    < *(ffi::std_min_2(
                        ffi::rb_tree_iterator_get_2(it)
                            .add(PAIR_SECOND_8)
                            .add(ENCOUNTER_REINFORCEMENT_TARGET),
                        (tmp_3.create(|dst| {
                            ffi::anonymous_namespace_budget_encounter(
                                dst,
                                graph,
                                ffi::rb_tree_iterator_get_2(it).add(PAIR_SECOND_8),
                                sample,
                            );
                        }))
                        .add(ENCOUNTER_BUDGET_RECRUITS),
                    ))
                    .cast::<i32>())
        } {
            *ffi::rb_tree_iterator_get_2(it)
                .add(PAIR_SECOND_8)
                .add(ENCOUNTER_REINFORCEMENTS_RECHECK)
                .cast::<bool>() = true;
            return false;
        }
        {
            let range1: Ptr = ffi::rb_tree_iterator_get_2(it)
                .add(PAIR_SECOND_8)
                .add(ENCOUNTER_EXTRAS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let extra: Ptr = view::cursor(begin1);
                    {
                        if ffi::anonymous_namespace_awake(ffi::anonymous_namespace_actor(
                            graph,
                            *extra.add(REINFORCEMENT_ACTOR).cast::<i32>(),
                        )) {
                            return false;
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        if ffi::online_lobby_force_teams(this)
            && !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            {
                let range2: Ptr = ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_SECOND_8)
                    .add(ENCOUNTER_OPPOSING_SEATS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::set_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::set_end_2(dst, range2);
                });
                while ffi::std_different_9(begin2, end2) {
                    'body_2: {
                        let mut seat: u32 =
                            *ffi::rb_tree_const_iterator_star_2(begin2).cast::<u32>();
                        {
                            let player_storage = std::pin::pin!(Storage::<8>::new(None));
                            let player = player_storage.create(|dst| {
                                ffi::unordered_map_find(
                                    dst,
                                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                        .add(ONLINE_SESSION_PLAYER_STATES),
                                    (&raw mut seat).cast::<u8>(),
                                );
                            });
                            if {
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_detail_equal(
                                    player,
                                    tmp_4.create(|dst| {
                                        ffi::unordered_map_end(
                                            dst,
                                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                                .add(ONLINE_SESSION_PLAYER_STATES),
                                        );
                                    }),
                                ) || ffi::online_campaign_player_on_main_team(this, seat)
                            } {
                                break 'body_2;
                            }
                            let actor: Ptr = ffi::anonymous_namespace_actor(
                                graph,
                                *ffi::node_iterator_get(player)
                                    .add(PAIR_SECOND)
                                    .add(PLAYER_STATE_OBJECT_ID)
                                    .cast::<i32>(),
                            );
                            let pending_storage = std::pin::pin!(Storage::<8>::new(None));
                            let pending = pending_storage.create(|dst| {
                                ffi::map_find_6(
                                    dst,
                                    (ffi::shared_ptr_access_get(
                                        this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE),
                                    ))
                                    .add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS),
                                    (&raw mut seat).cast::<u8>(),
                                );
                            });
                            if {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                (!actor.is_null()
                                    && ffi::std_different_8(
                                        pending,
                                        tmp_5.create(|dst| {
                                            ffi::map_end_6(
                                                dst,
                                                (ffi::shared_ptr_access_get(
                                                    this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE),
                                                ))
                                                .add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS),
                                            );
                                        }),
                                    ))
                                    && (*ffi::rb_tree_iterator_get_3(pending)
                                        .add(PAIR_SECOND_12)
                                        .add(OPPONENT_PLACEMENT_PENDING)
                                        .cast::<bool>()
                                        || ((ffi::set_count_2(
                                            (ffi::shared_ptr_access_get(
                                                this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE),
                                            ))
                                            .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS),
                                            (&raw mut seat).cast::<u8>(),
                                        ) != 0u64)
                                            && (*ffi::rb_tree_iterator_get_3(pending)
                                                .add(PAIR_SECOND_12)
                                                .add(OPPONENT_DEPLOYMENT)
                                                .cast::<u64>()
                                                != *((ffi::shared_ptr_access_get(
                                                    this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE),
                                                ))
                                                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT))
                                                .cast::<u64>())))
                            } {
                                return false;
                            }
                            if (!actor.is_null() && *actor.add(OBJECT_ENABLED).cast::<bool>())
                                && ffi::anonymous_namespace_awake(actor)
                            {
                                return false;
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next_2(begin2);
                }
            }
        }
        true
    }
}

// Online::ProgressionEncounterScope
pub(crate) unsafe extern "C" fn online_progression_encounter_scope(
    output: Ptr,
    this: Ptr,
    viewer: i32,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_value(dst, OBJECT_VALUE);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"actors")),
                tmp.create(|dst| {
                    ffi::init_value(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"pending")),
                tmp_2.create(|dst| {
                    ffi::init_value(dst, ARRAY_VALUE);
                }),
            );
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let reference: Ptr = ffi::anonymous_namespace_actor(graph, viewer);
        if (graph.is_null() || (*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
            || reference.is_null()
        {
            ffi::init_value_2(output, result_2);
            return output;
        }
        let arena: bool =
            ffi::std_equal(ffi::online_lobby_mode(this), c_text(c"com-wolfire-arena"))
                || ffi::std_equal(
                    ffi::online_lobby_campaign(this),
                    c_text(c"com-wolfire-arena"),
                );
        if ffi::online_is_competitive(this)
            && !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null()
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(result_2, c_text(c"label")),
                    tmp_3.create(|dst| {
                        ffi::init_value_3(dst, c_text(c"Current round"));
                    }),
                );
            }
            {
                let range2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::unordered_map_end(dst, range2);
                });
                while ffi::std_detail_different(begin2, end2) {
                    {
                        let entry: Ptr = ffi::node_iterator_star(begin2);
                        {
                            let seat: Ptr = entry.add(PAIR_SECOND);
                            if *seat.add(PLAYER_STATE_CONNECTED).cast::<bool>()
                                || *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            {
                                {
                                    let tmp_4 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_append(
                                        ffi::value_at(result_2, c_text(c"actors")),
                                        tmp_4.create(|dst| {
                                            ffi::init_value_4(
                                                dst,
                                                *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2);
                }
            }
            ffi::init_value_2(output, result_2);
            return output;
        }
        if arena {
            {
                let range2_2: Ptr =
                    (*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_AS_CONTEXTS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4280>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4280>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    'body_2: {
                        let hook: Ptr = view::cursor(begin2_2);
                        {
                            let module: Ptr = ffi::as_module_get_internal_script_module(
                                (*hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>())
                                    .add(AS_CONTEXT_MODULE),
                            );
                            if module.is_null() {
                                break 'body_2;
                            }
                            let index: i32 = ffi::as_i_script_module_get_global_var_index_by_name(
                                module,
                                c_text(c"roster"),
                            );
                            if index < 0i32 {
                                break 'body_2;
                            }
                            let mut type_value: i32 = 0i32;
                            ffi::as_i_script_module_get_global_var(
                                module,
                                index as u32,
                                NULL,
                                NULL,
                                (&raw mut type_value).cast::<u8>(),
                            );
                            if type_value
                                != ffi::as_i_script_module_get_type_id_by_decl(
                                    module,
                                    c_text(c"array<int>"),
                                )
                            {
                                break 'body_2;
                            }
                            let roster: Ptr = ffi::as_context_get_var_ptr(
                                *hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                                c_text(c"roster"),
                            );
                            if roster.is_null() {
                                break 'body_2;
                            }
                            {
                                let tmp_5 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at(result_2, c_text(c"label")),
                                    tmp_5.create(|dst| {
                                        ffi::init_value_3(dst, c_text(c"Current match"));
                                    }),
                                );
                            }
                            {
                                let mut member: u32 = 0i32 as u32;
                                while member < ffi::c_script_array_get_size(roster) {
                                    {
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            ffi::value_append(
                                                ffi::value_at(result_2, c_text(c"actors")),
                                                tmp_6.create(|dst| {
                                                    ffi::init_value_4(
                                                        dst,
                                                        *ffi::c_script_array_at(roster, member)
                                                            .cast::<i32>(),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                    member = member.wrapping_add(1u32);
                                }
                            }
                            ffi::init_value_2(output, result_2);
                            return output;
                        }
                    }
                    view::advance_cursor(begin2_2, 4280);
                }
            }
        }
        let mut current: Ptr = NULL;
        let mut nearest: f32 = f32::MAX;
        if ffi::shared_ptr_as_bool(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE))
            && (*((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_GRAPH))
            .cast::<Ptr>()
                == graph)
        {
            {
                let range2_3: Ptr =
                    (ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                        .add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::map_end_5(dst, range2_3);
                });
                while ffi::std_different_7(begin2_3, end2_3) {
                    'body_4: {
                        let entry_2: Ptr = ffi::rb_tree_iterator_star(begin2_3);
                        {
                            let encounter: Ptr = entry_2.add(PAIR_SECOND_8);
                            let object: Ptr = ffi::scene_graph_get_object_from_id(
                                graph,
                                *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                            );
                            if {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (object.is_null()
                                    || ((ffi::object_get_type(object) as i32)
                                        != (HOTSPOT_OBJECT as i32)))
                                    || (ffi::hotspot_as_get_int_var(
                                        object,
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"progress"));
                                        }),
                                    ) != *encounter.add(ENCOUNTER_GOAL).cast::<i32>())
                            } {
                                break 'body_4;
                            }
                            {
                                let range3: Ptr = encounter.add(ENCOUNTER_ORIGINALS);
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let id: i32 = *view::cursor(begin3).cast::<i32>();
                                        {
                                            {
                                                let actor: Ptr =
                                                    ffi::anonymous_namespace_actor(graph, id);
                                                if !actor.is_null() {
                                                    let distance: f32 =
                                                        view::Components::<3>::load(
                                                            reference.add(MOVEMENT_OBJECT_POSITION),
                                                        )
                                                        .sub(view::Components::<3>::load(
                                                            actor.add(MOVEMENT_OBJECT_POSITION),
                                                        ))
                                                        .length_squared();
                                                    if distance < nearest {
                                                        nearest = distance;
                                                        current = encounter;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 4);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin2_3);
                }
            }
        }
        if current.is_null() {
            let survival: bool = ffi::online_is_survival_mode(this);
            {
                let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(result_2, c_text(c"label")),
                    tmp_8.create(|dst| {
                        ffi::init_value_3(
                            dst,
                            if survival {
                                c_text(c"Active waves")
                            } else {
                                if arena {
                                    c_text(c"Current match")
                                } else {
                                    c_text(c"Nearby encounter")
                                }
                            },
                        );
                    }),
                );
            }
            {
                let range2_4: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let object_2: Ptr = *view::cursor(begin2_4).cast::<Ptr>();
                        {
                            let actor_2: Ptr = object_2;
                            if (((actor_2 != reference)
                                && *actor_2.add(OBJECT_ENABLED).cast::<bool>())
                                && !ffi::movement_object_as_on_same_team(reference, actor_2))
                                && ((survival || arena)
                                    || (view::Components::<3>::load(
                                        reference.add(MOVEMENT_OBJECT_POSITION),
                                    )
                                    .sub(view::Components::<3>::load(
                                        actor_2.add(MOVEMENT_OBJECT_POSITION),
                                    ))
                                    .length_squared()
                                        < (55.0f32 * 55.0f32)))
                            {
                                {
                                    let tmp_9 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_append(
                                        ffi::value_at(result_2, c_text(c"actors")),
                                        tmp_9.create(|dst| {
                                            ffi::init_value_4(dst, ffi::object_get_id(actor_2));
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_4, 8);
                }
            }
            ffi::init_value_2(output, result_2);
            return output;
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"label")),
                tmp_10.create(|dst| {
                    ffi::init_value_3(dst, c_text(c"Current encounter"));
                }),
            );
        }
        {
            let range1: Ptr = current.add(ENCOUNTER_ORIGINALS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let id_2: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        {
                            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at(result_2, c_text(c"actors")),
                                tmp_11.create(|dst| {
                                    ffi::init_value_4(dst, id_2);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        {
            let range1_2: Ptr = current.add(ENCOUNTER_EXTRAS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let extra: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at(result_2, c_text(c"actors")),
                                tmp_12.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *extra.add(REINFORCEMENT_ACTOR).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_2, 40);
            }
        }
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, this);
        });
        let target: i32 = {
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            if *sample.add(SAMPLE_STATS).cast::<bool>()
                && !(*current
                    .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                    .cast::<bool>())
            {
                *(ffi::std_max(
                    current.add(ENCOUNTER_SPAWNED),
                    (tmp_13.create(|dst| {
                        ffi::anonymous_namespace_budget_encounter(dst, graph, current, sample);
                    }))
                    .add(ENCOUNTER_BUDGET_RECRUITS),
                ))
                .cast::<i32>()
            } else {
                *current.add(ENCOUNTER_SPAWNED).cast::<i32>()
            }
        };
        if view::elements::<4>(current.add(ENCOUNTER_ORIGINALS)).is_empty() {
            ffi::init_value_2(output, result_2);
            return output;
        }
        let allocation_storage = std::pin::pin!(Storage::<12>::new(None));
        let allocation = allocation_storage.create(|dst| {
            ffi::anonymous_namespace_budget_encounter(dst, graph, current, sample);
        });
        {
            let mut slot_2: i32 = *current.add(ENCOUNTER_SPAWNED).cast::<i32>();
            while slot_2 < target {
                'body_9: {
                    let mut source: Ptr = ffi::anonymous_namespace_actor(
                        graph,
                        *(view::elements::<4>(current.add(ENCOUNTER_ORIGINALS)).get(
                            (slot_2 as u64).wrapping_rem(
                                view::elements::<4>(current.add(ENCOUNTER_ORIGINALS)).len(),
                            ),
                        ))
                        .cast::<i32>(),
                    );
                    if !(ffi::set_empty(current.add(ENCOUNTER_BOSSES))) {
                        {
                            let range3_2: Ptr = current.add(ENCOUNTER_ORIGINALS);
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_2).first);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3_2).last);
                            });
                            while view::cursor(begin3_2) != view::cursor(end3_2) {
                                {
                                    let id_3: i32 = *view::cursor(begin3_2).cast::<i32>();
                                    {
                                        {
                                            let candidate: Ptr =
                                                ffi::anonymous_namespace_actor(graph, id_3);
                                            if !candidate.is_null() {
                                                if source.is_null()
                                                    || (ffi::anonymous_namespace_strength(
                                                        candidate,
                                                    ) < ffi::anonymous_namespace_strength(
                                                        source,
                                                    ))
                                                {
                                                    source = candidate;
                                                }
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_2, 4);
                            }
                        }
                    }
                    if source.is_null() {
                        break 'body_9;
                    }
                    let seed: u32 = ffi::campaign_equipment_extra_seed(
                        ffi::online_get_original_id(
                            this,
                            *(view::elements::<4>(current.add(ENCOUNTER_ORIGINALS)).first)
                                .cast::<i32>(),
                        ) as u32,
                        ffi::online_get_original_id(
                            this,
                            *current.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                        ) as u32,
                        *current.add(ENCOUNTER_GOAL).cast::<i32>(),
                        slot_2,
                    );
                    let mut options: i32 = ffi::difficulty_director_options(sample);
                    if ffi::anonymous_namespace_strength(source) == (WOLF as i32) {
                        options = options & !(1i32.wrapping_shl((ARMAMENT as i32) as u32));
                    }
                    let purchases: i32 = crate::director::buy(
                        ffi::encounter_budget_share(
                            allocation,
                            (*allocation.add(ENCOUNTER_BUDGET_ORIGINALS).cast::<i32>())
                                .wrapping_add(slot_2),
                        ),
                        options,
                        seed,
                    );
                    let factors_storage = std::pin::pin!(Storage::<16>::new(None));
                    let factors = factors_storage.create(|dst| {
                        ffi::difficulty_director_factors(
                            dst,
                            purchases,
                            *sample.add(SAMPLE_PRESSURE).cast::<f32>(),
                            *sample.add(SAMPLE_AI_RATE).cast::<i32>(),
                        );
                    });
                    let plan_storage = std::pin::pin!(Storage::<8>::new(None));
                    let plan = plan_storage.create(|dst| {
                        ffi::difficulty_director_equipment(dst, purchases, seed, 0i32);
                    });
                    let intensity: f64 =
                        0.32_f64 * (ffi::difficulty_director_rank(purchases, PROTECTION) as f64);
                    let coverage_storage = std::pin::pin!(Storage::<36>::new(None));
                    let coverage = coverage_storage.create(|dst| {
                        zero_bytes(dst, 36);
                    });
                    {
                        let mut region: u32 = 0i32 as u32;
                        while (region as u64) < ffi::array_size(coverage) {
                            {
                                if (*plan.add(PLAN_ARMOR_REGIONS).cast::<i32>()
                                    & 1i32.wrapping_shl(region))
                                    != 0i32
                                {
                                    *(coverage.wrapping_add(
                                        ((region as u64) as usize).wrapping_mul(4),
                                    ))
                                    .cast::<i32>() =
                                        ffi::campaign_equipment_armor_tier(seed, region, intensity);
                                }
                            }
                            region = region.wrapping_add(1u32);
                        }
                    }
                    let weapon: u32 = *plan.add(PLAN_WEAPON).cast::<u32>();
                    let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let row = row_storage.create(|dst| {
                        ffi::init_value_5(dst);
                    });
                    {
                        let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(row, c_text(c"source")),
                            tmp_14.create(|dst| {
                                ffi::init_value_4(dst, ffi::object_get_id(source));
                            }),
                        );
                    }
                    {
                        let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(row, c_text(c"vitality")),
                            tmp_15.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    *factors.add(FACTORS_VITALITY).cast::<f32>() as f64,
                                );
                            }),
                        );
                    }
                    {
                        let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(row, c_text(c"damage")),
                            tmp_16.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    *factors.add(FACTORS_DAMAGE).cast::<f32>() as f64,
                                );
                            }),
                        );
                    }
                    {
                        let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(row, c_text(c"equipment")),
                            tmp_17.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    (ffi::armor_protection_rating(coverage) as f64)
                                        + (if (weapon as i32) == (UNARMED as i32) {
                                            0i32 as f64
                                        } else {
                                            if (weapon as i32) == (DAGGER as i32) {
                                                0.18_f64
                                            } else {
                                                0.38f64
                                            }
                                        }),
                                );
                            }),
                        );
                    }
                    ffi::value_append(ffi::value_at(result_2, c_text(c"pending")), row);
                }
                slot_2 = slot_2.wrapping_add(1i32);
            }
        }
        ffi::init_value_2(output, result_2);
        output
    }
}

// Online::UpdateCampaignDifficulty
pub(crate) unsafe extern "C" fn online_update_campaign_difficulty(this: Ptr, mut graph: Ptr) {
    unsafe {
        if ((((((!ffi::online_is_hosting(this)
            || !(*this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            || *this.add(ONLINE_LOADING).cast::<bool>())
            || ffi::online_lobby_waiting(this))
            || ffi::online_lobby_build(this))
            || ffi::online_build_session(this))
            || graph.is_null())
            || (*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null()
        {
            return;
        }
        let campaign: bool = ffi::online_coop_campaign(this);
        let scaling: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::mod_loading_has_session_feature(
                ffi::mod_loading_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"scaling"));
                }),
            )
        };
        if !campaign && !scaling {
            return;
        }
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, this);
        });
        if scaling && (*sample.add(SAMPLE_HUMANS).cast::<i32>() == 0i32) {
            ffi::online_capture_enemy_difficulty_2(this);
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(None));
                ffi::sample_assign(
                    sample,
                    tmp_2.create(|dst| {
                        ffi::online_enemy_difficulty(dst, this);
                    }),
                );
            }
        }
        let ai_scaling: bool = *sample.add(SAMPLE_AI).cast::<bool>();
        if (((((!campaign
            && !(ffi::shared_ptr_as_bool(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE))))
            && (*sample.add(SAMPLE_BASE).cast::<f32>() < (0i32 as f32)))
            && (*sample.add(SAMPLE_PRESSURE).cast::<f32>() == (0i32 as f32)))
            && !ai_scaling)
            && !(*sample.add(SAMPLE_ARMOR).cast::<bool>()))
            && !(*sample.add(SAMPLE_WEAPONS).cast::<bool>())
        {
            let mut inherited: bool = false;
            {
                let range2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            let actor: Ptr = object;
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                inherited = inherited
                                    || ffi::script_params_has_param(
                                        ffi::object_get_script_params(actor),
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Campaign Scaling Epoch"),
                                            );
                                        }),
                                    );
                            }
                            {
                                let range3: Ptr = ffi::movement_object_rigged_object(actor)
                                    .add(RIGGED_OBJECT_CHILDREN);
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<312>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<312>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let child: Ptr = view::cursor(begin3);
                                        {
                                            if {
                                                let tmp_4 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                !(*child
                                                    .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                    .cast::<Ptr>())
                                                .is_null()
                                                    && ffi::script_params_has_param(
                                                        ffi::object_get_script_params(
                                                            *child
                                                                .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                                .cast::<Ptr>(),
                                                        ),
                                                        tmp_4.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"Campaign Armor Region"),
                                                            );
                                                        }),
                                                    )
                                            } {
                                                inherited = true;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 312);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            if !inherited {
                return;
            }
        }
        if !(ffi::shared_ptr_as_bool(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
            || (*((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_GRAPH))
            .cast::<Ptr>()
                != graph)
        {
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr)));
                ffi::shared_ptr_assign(
                    this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE),
                    tmp_5.create(|dst| {
                        ffi::std_make_shared(dst);
                    }),
                );
            }
            *((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_GRAPH))
            .cast::<Ptr>() = graph;
        }
        let state: Ptr = ffi::shared_ptr_access_star(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE));
        let now: f64 = ffi::online_clock_ms();
        if *state.add(CAMPAIGN_DIFFICULTY_STATE_RESET).cast::<bool>() {
            {
                let range2_2: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::map_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::map_end_4(dst, range2_2);
                });
                while ffi::std_different_6(begin2_2, end2_2) {
                    {
                        let entry: Ptr = ffi::rb_tree_iterator_star_2(begin2_2);
                        {
                            {
                                let range3_2: Ptr = entry.add(PAIR_SECOND_7).add(EQUIPMENT_ARMOR);
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let id: i32 = *view::cursor(begin3_2).cast::<i32>();
                                        {
                                            if !ffi::scene_graph_get_object_from_id(graph, id)
                                                .is_null()
                                            {
                                                ffi::map_editor_delete_id(
                                                    *graph
                                                        .add(SCENE_GRAPH_MAP_EDITOR)
                                                        .cast::<Ptr>(),
                                                    id,
                                                );
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 4);
                                }
                            }
                            {
                                let actor_2: Ptr = ffi::anonymous_namespace_actor(
                                    graph,
                                    *entry.add(PAIR_FIRST).cast::<i32>(),
                                );
                                if !actor_2.is_null() {
                                    ffi::anonymous_namespace_publish_armor(this, actor_2, 0i32);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2_2);
                }
            }
            ffi::map_clear(state.add(CAMPAIGN_DIFFICULTY_STATE_GEAR));
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR)
                .cast::<i32>() = 1i32.wrapping_neg();
            {
                let range2_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::map_end_5(dst, range2_3);
                });
                while ffi::std_different_7(begin2_3, end2_3) {
                    {
                        let entry_2: Ptr = ffi::rb_tree_iterator_star(begin2_3);
                        {
                            {
                                let range3_3: Ptr =
                                    entry_2.add(PAIR_SECOND_8).add(ENCOUNTER_EXTRAS);
                                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<40>(range3_3).first);
                                });
                                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<40>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    {
                                        let extra: Ptr = view::cursor(begin3_3);
                                        {
                                            ffi::anonymous_namespace_remove_reinforcement(
                                                graph, extra,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 40);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin2_3);
                }
            }
            // A reset may also change allegiances. Restore every previous target
            // before rebuilding the roster, including a former enemy now allied.
            {
                let range2_4: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    ffi::map_begin_4(dst, range2_4);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    ffi::map_end_8(dst, range2_4);
                });
                while ffi::std_different_10(begin2_4, end2_4) {
                    {
                        let previous_value: Ptr = ffi::rb_tree_iterator_star_4(begin2_4);
                        {
                            if !(ffi::anonymous_namespace_actor(
                                graph,
                                *previous_value.add(PAIR_FIRST_6).cast::<i32>(),
                            ))
                            .is_null()
                            {
                                online_receive_campaign_scale(
                                    this,
                                    ffi::online_get_original_id(
                                        this,
                                        *previous_value.add(PAIR_FIRST_6).cast::<i32>(),
                                    ),
                                    1_f32,
                                    1_f32,
                                    1_f32,
                                    0.,
                                    0,
                                    -1.,
                                    0,
                                    0,
                                );
                                ffi::online_send_8(
                                    this,
                                    ffi::online_get_original_id(
                                        this,
                                        *previous_value.add(PAIR_FIRST_6).cast::<i32>(),
                                    ),
                                    1i32,
                                    1i32,
                                    1i32,
                                    0i32,
                                    0i32,
                                );
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_4(begin2_4);
                }
            }
            ffi::map_clear_2(state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS));
            ffi::map_clear_3(state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED));
            *state.add(CAMPAIGN_DIFFICULTY_STATE_RESET).cast::<bool>() = false;
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE)
                .cast::<f64>() = 0i32 as f64;
            ffi::map_clear_4(state.add(CAMPAIGN_DIFFICULTY_STATE_OPPONENTS));
            ffi::set_clear_2(state.add(CAMPAIGN_DIFFICULTY_STATE_ENGAGED));
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT)
                .cast::<u64>() = 0i32 as u64;
            *state.add(CAMPAIGN_DIFFICULTY_STATE_COMBAT).cast::<bool>() = false;
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT)
                .cast::<f64>() = 100000i32.wrapping_neg() as f64;
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET)
                .cast::<i32>() = 1i32.wrapping_neg();
            ffi::set_clear(state.add(CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS));
            ffi::map_clear_5(state.add(CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT));
            {
                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                ffi::pair_assign(
                    state.add(CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER),
                    tmp_8.create(|dst| {
                        ffi::init_pair_3(
                            dst,
                            tmp_6.put(1i32.wrapping_neg()),
                            tmp_7.put(1i32.wrapping_neg()),
                        );
                    }),
                );
            }
            *state
                .add(CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT)
                .cast::<f64>() = 100000i32.wrapping_neg() as f64;
        }
        if campaign {
            ffi::anonymous_namespace_stage_opponents(this, graph, state);
        }
        let humans: i32 = *sample.add(SAMPLE_HUMANS).cast::<i32>();
        let bots: i32 = *sample.add(SAMPLE_BOTS).cast::<i32>();
        let stats: bool = *sample.add(SAMPLE_STATS).cast::<bool>();
        // Reserve a newly activated fight on the first ordinary update, even if
        // the heavier scaling/spawning pass is still on its 350ms throttle.
        if (stats && !(*this.add(ONLINE_COOP_CUTSCENE).cast::<bool>()))
            && !(ffi::level_dialogue_camera_control(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()))
        {
            {
                let range2_5: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2_5);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    ffi::map_end_5(dst, range2_5);
                });
                while ffi::std_different_7(begin2_5, end2_5) {
                    'body_8: {
                        let entry_3: Ptr = ffi::rb_tree_iterator_star(begin2_5);
                        {
                            let encounter: Ptr = entry_3.add(PAIR_SECOND_8);
                            let object_2: Ptr = ffi::scene_graph_get_object_from_id(
                                graph,
                                *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                            );
                            if {
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ((*encounter
                                    .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                                    .cast::<bool>()
                                    || object_2.is_null())
                                    || ((ffi::object_get_type(object_2) as i32)
                                        != (HOTSPOT_OBJECT as i32)))
                                    || (ffi::hotspot_as_get_int_var(
                                        object_2,
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"progress"));
                                        }),
                                    ) != *encounter.add(ENCOUNTER_GOAL).cast::<i32>())
                            } {
                                break 'body_8;
                            }
                            {
                                let range3_4: Ptr = encounter.add(ENCOUNTER_ORIGINALS);
                                let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_4 = begin3_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_4).first);
                                });
                                let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_4 = end3_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_4).last);
                                });
                                'cycle_9: while view::cursor(begin3_4) != view::cursor(end3_4) {
                                    {
                                        let id_2: i32 = *view::cursor(begin3_4).cast::<i32>();
                                        {
                                            let actor_3: Ptr =
                                                ffi::anonymous_namespace_actor(graph, id_2);
                                            if (ffi::anonymous_namespace_ready_for_reinforcements(
                                                actor_3,
                                            ) && ffi::anonymous_namespace_awake(actor_3))
                                                && (ffi::anonymous_namespace_nearest_main_party(
                                                    this,
                                                    graph,
                                                    actor_3.add(MOVEMENT_OBJECT_POSITION),
                                                ) < 55.0f32)
                                            {
                                                {
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    *encounter.add(ENCOUNTER_REINFORCEMENT_TARGET).cast::<i32>() = *((tmp_10.create(|dst|{
                                                        ffi::anonymous_namespace_budget_encounter(dst, graph, encounter, sample);
                                                    })).add(ENCOUNTER_BUDGET_RECRUITS)).cast::<i32>();
                                                }
                                                break 'cycle_9;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_4, 4);
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin2_5);
                }
            }
        }
        if now
            < *state
                .add(CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE)
                .cast::<f64>()
        {
            return;
        }
        *state
            .add(CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE)
            .cast::<f64>() = now + 350.0f64;
        {
            let range1: Ptr = graph.add(SCENE_GRAPH_HOTSPOTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            'cycle_10: while view::cursor(begin1) != view::cursor(end1) {
                'body_10: {
                    let object_3: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if !campaign {
                            break 'cycle_10;
                        }
                        let hotspot: Ptr = object_3;
                        if {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (ffi::basic_string_find(
                                ffi::hotspot_get_script_file(hotspot),
                                c_text(c"overgrowth_level"),
                            ) == u64::MAX)
                                || !(ffi::hotspot_as_has_var(
                                    hotspot,
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progress"));
                                    }),
                                ))
                        } {
                            break 'body_10;
                        }
                        {
                            let range2_6: Ptr = ffi::script_params_get_parameter_map(
                                ffi::object_get_script_params(hotspot),
                            );
                            let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_6 = begin2_6_storage.create(|dst| {
                                ffi::map_begin_5(dst, range2_6);
                            });
                            let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_6 = end2_6_storage.create(|dst| {
                                ffi::map_end(dst, range2_6);
                            });
                            while ffi::std_different(begin2_6, end2_6) {
                                'body_11: {
                                    let param: Ptr = ffi::rb_tree_const_iterator_star_3(begin2_6);
                                    {
                                        if (ffi::basic_string_compare(
                                            param.add(PAIR_FIRST_7),
                                            0i32 as u64,
                                            5i32 as u64,
                                            c_text(c"goal_"),
                                        ) != 0i32)
                                            || !(ffi::script_param_is_string(
                                                param.add(PAIR_SECOND_2),
                                            ))
                                        {
                                            break 'body_11;
                                        }
                                        let tokens_storage = std::pin::pin!(Storage::<384>::new(
                                            Some(ffi::drop_basic_istringstream,)
                                        ));
                                        let tokens = tokens_storage.create(|dst| {
                                            ffi::init_basic_istringstream(
                                                dst,
                                                ffi::script_param_get_string(
                                                    param.add(PAIR_SECOND_2),
                                                ),
                                            );
                                        });
                                        let kind_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let kind = kind_storage.create(|dst| {
                                            ffi::init_basic_string_3(dst);
                                        });
                                        let token_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let token = token_storage.create(|dst| {
                                            ffi::init_basic_string_3(dst);
                                        });
                                        ffi::std_read(tokens, kind);
                                        if (ffi::std_different_11(kind, c_text(c"defeat"))
                                            && ffi::std_different_11(kind, c_text(c"spawn_defeat")))
                                            && ffi::std_different_11(
                                                kind,
                                                c_text(c"defeat_optional"),
                                            )
                                        {
                                            break 'body_11;
                                        }
                                        let mut goal: i32 = ffi::atoi(
                                            (view::characters(param.add(PAIR_FIRST_7)).first)
                                                .wrapping_offset(5i32 as isize),
                                        );
                                        let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                        let encounter_2: Ptr = ffi::map_at_4(
                                            state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS),
                                            tmp_13.create(|dst| {
                                                ffi::init_pair_4(
                                                    dst,
                                                    tmp_12.put(ffi::object_get_id(hotspot)),
                                                    (&raw mut goal).cast::<u8>(),
                                                );
                                            }),
                                        );
                                        *encounter_2.add(ENCOUNTER_HOTSPOT).cast::<i32>() =
                                            ffi::object_get_id(hotspot);
                                        *encounter_2.add(ENCOUNTER_GOAL).cast::<i32>() = goal;
                                        ffi::vector_clear_2(encounter_2.add(ENCOUNTER_ORIGINALS));
                                        ffi::set_clear_3(encounter_2.add(ENCOUNTER_BOSSES));
                                        let mut strongest: i32 = 0i32;
                                        let mut top_count: i32 = 0i32;
                                        while ffi::basic_ios_as_bool(ffi::cast_basic_ios(
                                            ffi::std_read(tokens, token),
                                        )) {
                                            'body_12: {
                                                if view::characters(token).is_empty()
                                                    || !(crate::text::digit(
                                                        (*(view::characters(token).get(0i32 as u64))
                                                            .cast::<i8>()
                                                            as u8)
                                                            as i32,
                                                    ) != 0i32)
                                                {
                                                    break 'body_12;
                                                }
                                                let mut id_3: i32 =
                                                    ffi::atoi(view::characters(token).first);
                                                let actor_4: Ptr =
                                                    ffi::anonymous_namespace_actor(graph, id_3);
                                                if !ffi::anonymous_namespace_hostile(
                                                    this, graph, actor_4,
                                                ) || ffi::online_is_player_character(this, id_3)
                                                {
                                                    break 'body_12;
                                                }
                                                ffi::vector_push_back_5(
                                                    encounter_2.add(ENCOUNTER_ORIGINALS),
                                                    (&raw mut id_3).cast::<u8>(),
                                                );
                                                if ffi::anonymous_namespace_strength(actor_4)
                                                    > strongest
                                                {
                                                    strongest =
                                                        ffi::anonymous_namespace_strength(actor_4);
                                                    top_count = 1i32;
                                                } else {
                                                    if ffi::anonymous_namespace_strength(actor_4)
                                                        == strongest
                                                    {
                                                        top_count = top_count.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                        }
                                        {
                                            let range3_5: Ptr =
                                                encounter_2.add(ENCOUNTER_ORIGINALS);
                                            let begin3_5_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin3_5 = begin3_5_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<4>(range3_5).first,
                                                );
                                            });
                                            let end3_5_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end3_5 = end3_5_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<4>(range3_5).last,
                                                );
                                            });
                                            while view::cursor(begin3_5) != view::cursor(end3_5) {
                                                {
                                                    let mut id_4: i32 =
                                                        *view::cursor(begin3_5).cast::<i32>();
                                                    {
                                                        let actor_5: Ptr =
                                                            ffi::anonymous_namespace_actor(
                                                                graph, id_4,
                                                            );
                                                        let rank: i32 =
                                                            ffi::anonymous_namespace_strength(
                                                                actor_5,
                                                            );
                                                        let inferred: bool = ((view::elements::<4>(
                                                            encounter_2.add(ENCOUNTER_ORIGINALS),
                                                        )
                                                        .len()
                                                            <= (2i32 as u64))
                                                            && ((rank >= (CAT_OR_DOG as i32))
                                                                || ffi::anonymous_namespace_elite(
                                                                    actor_5,
                                                                )))
                                                            || (((rank >= (BIG_DOG as i32))
                                                                && (rank == strongest))
                                                                && (top_count == 1i32));
                                                        if ffi::anonymous_namespace_explicit_boss(
                                                            actor_5, inferred,
                                                        ) {
                                                            {
                                                                let tmp_14 = std::pin::pin!(
                                                                    Storage::<16>::new(None)
                                                                );
                                                                tmp_14.create(|dst| {
                                                                    ffi::set_insert_2(
                                                                        dst,
                                                                        encounter_2
                                                                            .add(ENCOUNTER_BOSSES),
                                                                        (&raw mut id_4)
                                                                            .cast::<u8>(),
                                                                    );
                                                                });
                                                            }
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin3_5, 4);
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_const_iterator_next_3(begin2_6);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::anonymous_namespace_adopt_reinforcements(this, graph, state);
        ffi::map_clear_6(state.add(CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS));
        {
            let range1_2: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_5(dst, range1_2);
            });
            while ffi::std_different_7(begin1_2, end1_2) {
                {
                    let entry_4: Ptr = ffi::rb_tree_iterator_star(begin1_2);
                    {
                        let encounter_3: Ptr = entry_4.add(PAIR_SECOND_8);
                        let allocation_storage = std::pin::pin!(Storage::<12>::new(None));
                        let allocation = allocation_storage.create(|dst| {
                            ffi::anonymous_namespace_budget_encounter(
                                dst,
                                graph,
                                encounter_3,
                                sample,
                            );
                        });
                        let mut slot_2: i32 = 0i32;
                        {
                            let range2_7: Ptr = encounter_3.add(ENCOUNTER_ORIGINALS);
                            let begin2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_7 = begin2_7_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2_7).first);
                            });
                            let end2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_7 = end2_7_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2_7).last);
                            });
                            while view::cursor(begin2_7) != view::cursor(end2_7) {
                                {
                                    let mut id_5: i32 = *view::cursor(begin2_7).cast::<i32>();
                                    {
                                        *(ffi::map_at_5(
                                            state.add(CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS),
                                            (&raw mut id_5).cast::<u8>(),
                                        ))
                                        .cast::<i32>() = ffi::encounter_budget_share(allocation, {
                                            let previous = slot_2;
                                            slot_2 = slot_2.wrapping_add(1i32);
                                            previous
                                        });
                                    }
                                }
                                view::advance_cursor(begin2_7, 4);
                            }
                        }
                        {
                            let range2_8: Ptr = encounter_3.add(ENCOUNTER_EXTRAS);
                            let begin2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_8 = begin2_8_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<40>(range2_8).first);
                            });
                            let end2_8_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_8 = end2_8_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<40>(range2_8).last);
                            });
                            while view::cursor(begin2_8) != view::cursor(end2_8) {
                                {
                                    let extra_2: Ptr = view::cursor(begin2_8);
                                    {
                                        *(ffi::map_at_5(
                                            state.add(CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS),
                                            extra_2.add(REINFORCEMENT_ACTOR),
                                        ))
                                        .cast::<i32>() = ffi::encounter_budget_share(
                                            allocation,
                                            (*allocation
                                                .add(ENCOUNTER_BUDGET_ORIGINALS)
                                                .cast::<i32>())
                                            .wrapping_add(
                                                *extra_2.add(REINFORCEMENT_SLOT).cast::<i32>(),
                                            ),
                                        );
                                    }
                                }
                                view::advance_cursor(begin2_8, 40);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_2);
            }
        }
        let mut active_extras: i32 = 0i32;
        {
            let range1_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_5(dst, range1_3);
            });
            while ffi::std_different_7(begin1_3, end1_3) {
                {
                    let entry_5: Ptr = ffi::rb_tree_iterator_star(begin1_3);
                    {
                        let encounter_4: Ptr = entry_5.add(PAIR_SECOND_8);
                        let object_4: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *encounter_4.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                        );
                        let mut completed: bool = {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (!object_4.is_null()
                                && ((ffi::object_get_type(object_4) as i32)
                                    == (HOTSPOT_OBJECT as i32)))
                                && (ffi::hotspot_as_get_int_var(
                                    object_4,
                                    tmp_15.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progress"));
                                    }),
                                ) > *encounter_4.add(ENCOUNTER_GOAL).cast::<i32>())
                        };
                        {
                            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_18 = std::pin::pin!(Storage::<40>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_23.create(|dst| {
                                ffi::vector_erase_3(
                                    dst,
                                    encounter_4.add(ENCOUNTER_EXTRAS),
                                    tmp_20.create(|dst| {
                                        ffi::init_normal_iterator_3(
                                            dst,
                                            tmp_19.create(|dst| {
                                                ffi::std_remove_if_3(
                                                    dst,
                                                    tmp_16.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<40>(
                                                                encounter_4.add(ENCOUNTER_EXTRAS),
                                                            )
                                                            .first,
                                                        );
                                                    }),
                                                    tmp_17.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<40>(
                                                                encounter_4.add(ENCOUNTER_EXTRAS),
                                                            )
                                                            .last,
                                                        );
                                                    }),
                                                    tmp_18.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 40);
                                                            *dst.add(0).cast::<Ptr>() =
                                                                (&raw mut graph).cast::<u8>();
                                                            *dst.add(8).cast::<Ptr>() =
                                                                (&raw mut active_extras)
                                                                    .cast::<u8>();
                                                            *dst.add(16).cast::<Ptr>() =
                                                                (&raw mut completed).cast::<u8>();
                                                            *dst.add(24).cast::<Ptr>() = this;
                                                            *dst.add(32).cast::<Ptr>() = state;
                                                        };
                                                    }),
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_22.create(|dst| {
                                        ffi::init_normal_iterator_3(
                                            dst,
                                            tmp_21.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<40>(
                                                        encounter_4.add(ENCOUNTER_EXTRAS),
                                                    )
                                                    .last,
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_3);
            }
        }
        let apply_storage = std::pin::pin!(Storage::<24>::new(None));
        let apply = apply_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<Ptr>() = this;
                *dst.add(8).cast::<Ptr>() = sample;
                *dst.add(16).cast::<Ptr>() = state;
            };
        });
        let mut active_hostiles: i32 = 0i32;
        {
            let range1_4: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                {
                    let object_5: Ptr = *view::cursor(begin1_4).cast::<Ptr>();
                    {
                        let actor_6: Ptr = object_5;
                        let hostile: bool = ffi::anonymous_namespace_hostile(this, graph, actor_6);
                        // Future scripted enemies elsewhere in a chapter are not part of the
                        // current fight's budget. Generated enemies retain a separate global
                        // concurrency cap, including any still fighting a distant party member.
                        if ((hostile && ffi::anonymous_namespace_ready_for_reinforcements(actor_6))
                            && ffi::anonymous_namespace_awake(actor_6))
                            && (ffi::anonymous_namespace_nearest_main_party(
                                this,
                                graph,
                                actor_6.add(MOVEMENT_OBJECT_POSITION),
                            ) < 55.0f32)
                        {
                            active_hostiles = active_hostiles.wrapping_add(1i32);
                        }
                        if {
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            scaling && ffi::movement_object_has_function(
                                actor_6,
                                 tmp_24.create(|dst|{
                                    ffi::init_basic_string(
                                        dst,
                                         c_text(c"void SetCampaignScaling(float, float, float, float)")
                                    );
                                })
                            )
                        } {
                            online_update_campaign_difficulty_apply(apply, actor_6, hostile);
                        }
                    }
                }
                view::advance_cursor(begin1_4, 8);
            }
        }
        if scaling {
            ffi::anonymous_namespace_update_equipment(this, graph, state, sample);
        }
        if !campaign {
            return;
        }
        ffi::anonymous_namespace_deploy_opponents(this, graph, state, now);
        if ((!stats || ((humans <= 1i32) && (bots == 0i32)))
            || *this.add(ONLINE_COOP_CUTSCENE).cast::<bool>())
            || ffi::level_dialogue_camera_control(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
        {
            ffi::anonymous_namespace_recheck_reinforcement_goals(this, graph, state);
            return;
        }
        let k_spawns_per_update: i32 = 2i32;
        let mut spawns: i32 = 0i32;
        {
            let range1_5: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
            let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_5 = begin1_5_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_5);
            });
            let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_5 = end1_5_storage.create(|dst| {
                ffi::map_end_5(dst, range1_5);
            });
            while ffi::std_different_7(begin1_5, end1_5) {
                'body_19: {
                    let entry_6: Ptr = ffi::rb_tree_iterator_star(begin1_5);
                    {
                        let encounter_5: Ptr = entry_6.add(PAIR_SECOND_8);
                        let object_6: Ptr = ffi::scene_graph_get_object_from_id(
                            graph,
                            *encounter_5.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                        );
                        let hotspot_2: Ptr = if !object_6.is_null()
                            && ((ffi::object_get_type(object_6) as i32) == (HOTSPOT_OBJECT as i32))
                        {
                            object_6
                        } else {
                            NULL
                        };
                        if {
                            let tmp_25 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            hotspot_2.is_null()
                                || (ffi::hotspot_as_get_int_var(
                                    hotspot_2,
                                    tmp_25.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progress"));
                                    }),
                                ) != *encounter_5.add(ENCOUNTER_GOAL).cast::<i32>())
                        } {
                            break 'body_19;
                        }
                        let sources_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                        let sources = sources_storage.create(|dst| {
                            ffi::init_vector_10(dst);
                        });
                        let mut nearby: bool = false;
                        let mut originals_awake: bool = false;
                        {
                            let range2_9: Ptr = encounter_5.add(ENCOUNTER_ORIGINALS);
                            let begin2_9_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_9 = begin2_9_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2_9).first);
                            });
                            let end2_9_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_9 = end2_9_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range2_9).last);
                            });
                            while view::cursor(begin2_9) != view::cursor(end2_9) {
                                'body_20: {
                                    let id_6: i32 = *view::cursor(begin2_9).cast::<i32>();
                                    {
                                        let mut actor_7: Ptr =
                                            ffi::anonymous_namespace_actor(graph, id_6);
                                        if !ffi::anonymous_namespace_ready_for_reinforcements(
                                            actor_7,
                                        ) {
                                            break 'body_20;
                                        }
                                        originals_awake = originals_awake
                                            || ffi::anonymous_namespace_awake(actor_7);
                                        if !ffi::anonymous_namespace_awake(actor_7)
                                            && (*encounter_5
                                                .add(ENCOUNTER_REINFORCEMENT_TARGET)
                                                .cast::<i32>()
                                                <= *encounter_5
                                                    .add(ENCOUNTER_SPAWNED)
                                                    .cast::<i32>())
                                        {
                                            break 'body_20;
                                        }
                                        ffi::vector_push_back_8(
                                            sources,
                                            (&raw mut actor_7).cast::<u8>(),
                                        );
                                        nearby = nearby
                                            || (ffi::anonymous_namespace_nearest_main_party(
                                                this,
                                                graph,
                                                actor_7.add(MOVEMENT_OBJECT_POSITION),
                                            ) < 55.0f32);
                                    }
                                }
                                view::advance_cursor(begin2_9, 4);
                            }
                        }
                        if *encounter_5
                            .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                            .cast::<bool>()
                        {
                            break 'body_19;
                        }
                        if view::elements::<8>(sources).is_empty() {
                            // A removed/disabled story template cannot leave a pending wave
                            // holding the objective forever.
                            if !originals_awake
                                && (*encounter_5
                                    .add(ENCOUNTER_REINFORCEMENT_TARGET)
                                    .cast::<i32>()
                                    > *encounter_5.add(ENCOUNTER_SPAWNED).cast::<i32>())
                            {
                                *encounter_5
                                    .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                                    .cast::<bool>() = true;
                            }
                            break 'body_19;
                        }
                        if !nearby {
                            if !originals_awake
                                && (*encounter_5
                                    .add(ENCOUNTER_REINFORCEMENT_TARGET)
                                    .cast::<i32>()
                                    > *encounter_5.add(ENCOUNTER_SPAWNED).cast::<i32>())
                            {
                                *encounter_5
                                    .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                                    .cast::<bool>() = true;
                            }
                            break 'body_19;
                        }
                        let boss_fight: bool = !(ffi::set_empty(encounter_5.add(ENCOUNTER_BOSSES)));
                        {
                            let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
                            *encounter_5
                                .add(ENCOUNTER_REINFORCEMENT_TARGET)
                                .cast::<i32>() = *((tmp_26.create(|dst| {
                                ffi::anonymous_namespace_budget_encounter(
                                    dst,
                                    graph,
                                    encounter_5,
                                    sample,
                                );
                            }))
                            .add(ENCOUNTER_BUDGET_RECRUITS))
                            .cast::<i32>();
                        }
                        'cycle_21: while (*encounter_5.add(ENCOUNTER_SPAWNED).cast::<i32>()
                            < *encounter_5
                                .add(ENCOUNTER_REINFORCEMENT_TARGET)
                                .cast::<i32>())
                            && (spawns < k_spawns_per_update)
                        {
                            if (active_extras >= 8i32) || (active_hostiles >= 32i32) {
                                // While the authored fight is ongoing, retry after casualties
                                // free space. Once it is over, don't lock the story waiting
                                // for an unrelated distant encounter to release its budget.
                                if !originals_awake {
                                    *encounter_5
                                        .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                                        .cast::<bool>() = true;
                                }
                                break 'cycle_21;
                            }
                            let mut source: Ptr = NULL;
                            let extra_3_storage =
                                std::pin::pin!(Storage::<40>::new(Some(ffi::drop_reinforcement)));
                            let extra_3 = extra_3_storage.create(|dst| {
                                ffi::init_reinforcement(dst);
                            });
                            let candidates_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                            let candidates = candidates_storage.create(|dst| {
                                ffi::init_vector_11(dst, sources);
                            });
                            if boss_fight {
                                {
                                    let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_29 = std::pin::pin!(Storage::<1>::new(None));
                                    ffi::std_stable_sort(
                                        tmp_27.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(candidates).first,
                                            );
                                        }),
                                        tmp_28.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(candidates).last,
                                            );
                                        }),
                                        tmp_29.create(|dst| {
                                            {
                                                zero_bytes(dst, 1);
                                            };
                                        }),
                                    );
                                }
                            } else {
                                {
                                    // Rotate within the current templates instead of always cloning the first.
                                    let row = view::elements::<8>(candidates).write_slice::<Ptr>();
                                    if !row.is_empty() {
                                        let start =
                                            encounter_5.add(ENCOUNTER_SPAWNED).cast::<i32>().read()
                                                as usize
                                                % row.len();
                                        row.rotate_left(start);
                                    }
                                }
                            }
                            {
                                let range3_6: Ptr = candidates;
                                let begin3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_6 = begin3_6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_6).first);
                                });
                                let end3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_6 = end3_6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_6).last);
                                });
                                'cycle_22: while view::cursor(begin3_6) != view::cursor(end3_6) {
                                    {
                                        let candidate: Ptr = *view::cursor(begin3_6).cast::<Ptr>();
                                        {
                                            {
                                                let tmp_35 = std::pin::pin!(Storage::<40>::new(
                                                    Some(ffi::drop_reinforcement,)
                                                ));
                                                ffi::reinforcement_assign(
                                                    extra_3,
                                                    tmp_35.create(|dst| {
                                                        ffi::anonymous_namespace_spawn(
                                                            dst,
                                                            this,
                                                            graph,
                                                            candidate,
                                                            (*encounter_5
                                                                .add(ENCOUNTER_SPAWNED)
                                                                .cast::<i32>())
                                                            .wrapping_add(1i32),
                                                        );
                                                    }),
                                                );
                                            }
                                            if *extra_3.add(REINFORCEMENT_ACTOR).cast::<i32>()
                                                >= 0i32
                                            {
                                                source = candidate;
                                                break 'cycle_22;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_6, 8);
                                }
                            }
                            if *extra_3.add(REINFORCEMENT_ACTOR).cast::<i32>() < 0i32 {
                                *encounter_5
                                    .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                                    .cast::<bool>() = true;
                                {
                                    crate::logging::Line::new(INFO, b"__", b"director_campaign.cpp", 1962)
                                        .bytes(b"Campaign scaling: no safe reinforcement ground for encounter ")
                                        .number((encounter_5.add(ENCOUNTER_HOTSPOT)).cast::<i32>().read())
                                        .bytes(b":")
                                        .number((encounter_5.add(ENCOUNTER_GOAL)).cast::<i32>().read())
                                        .bytes(b", deferred")
                                        .newline();
                                }
                                break 'cycle_21;
                            }
                            *extra_3.add(REINFORCEMENT_SLOT).cast::<i32>() =
                                *encounter_5.add(ENCOUNTER_SPAWNED).cast::<i32>();
                            *extra_3.add(REINFORCEMENT_SEED).cast::<u32>() =
                                ffi::campaign_equipment_extra_seed(
                                    ffi::online_get_original_id(
                                        this,
                                        *(view::elements::<4>(
                                            encounter_5.add(ENCOUNTER_ORIGINALS),
                                        )
                                        .first)
                                            .cast::<i32>(),
                                    ) as u32,
                                    ffi::online_get_original_id(
                                        this,
                                        *encounter_5.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                                    ) as u32,
                                    *encounter_5.add(ENCOUNTER_GOAL).cast::<i32>(),
                                    *extra_3.add(REINFORCEMENT_SLOT).cast::<i32>(),
                                );
                            {
                                let actor_8: Ptr = ffi::anonymous_namespace_actor(
                                    graph,
                                    *extra_3.add(REINFORCEMENT_ACTOR).cast::<i32>(),
                                );
                                if !actor_8.is_null() {
                                    {
                                        let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::script_params_as_set_int(
                                            ffi::object_get_script_params(actor_8),
                                            tmp_37.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Campaign Scaling Hotspot"),
                                                );
                                            }),
                                            ffi::online_get_original_id(
                                                this,
                                                *encounter_5.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                                            ),
                                        );
                                    }
                                    {
                                        let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::script_params_as_set_int(
                                            ffi::object_get_script_params(actor_8),
                                            tmp_38.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Campaign Scaling Goal"),
                                                );
                                            }),
                                            *encounter_5.add(ENCOUNTER_GOAL).cast::<i32>(),
                                        );
                                    }
                                    {
                                        let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::script_params_as_set_int(
                                            ffi::object_get_script_params(actor_8),
                                            tmp_39.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Campaign Scaling Slot"),
                                                );
                                            }),
                                            *extra_3.add(REINFORCEMENT_SLOT).cast::<i32>(),
                                        );
                                    }
                                    {
                                        let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::script_params_as_set_int(
                                            ffi::object_get_script_params(actor_8),
                                            tmp_40.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Campaign Scaling Seed"),
                                                );
                                            }),
                                            *extra_3.add(REINFORCEMENT_SEED).cast::<u32>() as i32,
                                        );
                                    }
                                    {
                                        let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::script_params_as_set_int(
                                            ffi::object_get_script_params(actor_8),
                                            tmp_41.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Campaign Scaling Epoch"),
                                                );
                                            }),
                                            ({
                                                let place = state
                                                    .add(CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH);
                                                *place.cast::<u32>() =
                                                    (*place.cast::<u32>()).wrapping_add(1u32);
                                                *place.cast::<u32>()
                                            } as i32),
                                        );
                                    }
                                }
                            }
                            let allocation_2_storage = std::pin::pin!(Storage::<12>::new(None));
                            let allocation_2 = allocation_2_storage.create(|dst| {
                                ffi::anonymous_namespace_budget_encounter(
                                    dst,
                                    graph,
                                    encounter_5,
                                    sample,
                                );
                            });
                            *(ffi::map_at_5(
                                state.add(CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS),
                                extra_3.add(REINFORCEMENT_ACTOR),
                            ))
                            .cast::<i32>() = ffi::encounter_budget_share(
                                allocation_2,
                                (*allocation_2.add(ENCOUNTER_BUDGET_ORIGINALS).cast::<i32>())
                                    .wrapping_add(*extra_3.add(REINFORCEMENT_SLOT).cast::<i32>()),
                            );
                            ffi::vector_push_back_7(encounter_5.add(ENCOUNTER_EXTRAS), extra_3);
                            {
                                let place = encounter_5.add(ENCOUNTER_SPAWNED);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                            active_extras = active_extras.wrapping_add(1i32);
                            active_hostiles = active_hostiles.wrapping_add(1i32);
                            spawns = spawns.wrapping_add(1i32);
                            {
                                let actor_9: Ptr = ffi::anonymous_namespace_actor(
                                    graph,
                                    *extra_3.add(REINFORCEMENT_ACTOR).cast::<i32>(),
                                );
                                if !actor_9.is_null() {
                                    online_update_campaign_difficulty_apply(apply, actor_9, true);
                                }
                            }
                            {
                                crate::logging::Line::new(
                                    INFO,
                                    b"__",
                                    b"director_campaign.cpp",
                                    1978,
                                )
                                .bytes(b"Campaign scaling: reinforcement ")
                                .number((extra_3.add(REINFORCEMENT_ACTOR)).cast::<i32>().read())
                                .bytes(b" from ")
                                .number((ffi::object_get_id(source)) as i32)
                                .bytes(b", humans ")
                                .number((humans) as i32)
                                .newline();
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_5);
            }
        }
        ffi::anonymous_namespace_recheck_reinforcement_goals(this, graph, state);
    }
}
pub(crate) unsafe extern "C" fn online_update_campaign_difficulty_callback(
    environment: Ptr,
    extra: Ptr,
) -> bool {
    unsafe {
        let graph = *environment.add(0).cast::<Ptr>();
        let active_extras = *environment.add(8).cast::<Ptr>();
        let completed = *environment.add(16).cast::<Ptr>();
        let this = *environment.add(24).cast::<Ptr>();
        let state = *environment.add(32).cast::<Ptr>();
        {
            let actor: Ptr = ffi::anonymous_namespace_actor(
                *graph.cast::<Ptr>(),
                *extra.add(REINFORCEMENT_ACTOR).cast::<i32>(),
            );
            if !actor.is_null() && ffi::anonymous_namespace_awake(actor) {
                if *actor.add(OBJECT_ENABLED).cast::<bool>() {
                    *active_extras.cast::<i32>() =
                        (*active_extras.cast::<i32>()).wrapping_add(1i32);
                }
                return false;
            }
            if !(*completed.cast::<bool>())
                || (!actor.is_null()
                    && (ffi::anonymous_namespace_nearest_main_party_2(
                        this,
                        *graph.cast::<Ptr>(),
                        actor.add(MOVEMENT_OBJECT_POSITION),
                        true,
                    ) < 65.0f32))
            {
                return false;
            }
            // Keep nearby ground loot visible too; never delete a taken item.
            {
                let range3: Ptr = extra.add(REINFORCEMENT_EQUIPMENT);
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let id: i32 = *view::cursor(begin3).cast::<i32>();
                        {
                            let item: Ptr =
                                ffi::scene_graph_get_object_from_id(*graph.cast::<Ptr>(), id);
                            if ((!item.is_null()
                                && ((ffi::object_get_type(item) as i32) == (ITEM_OBJECT as i32)))
                                && (ffi::item_object_held_by_whom(item) == 1i32.wrapping_neg()))
                                && (ffi::anonymous_namespace_nearest_main_party_2(
                                    this,
                                    *graph.cast::<Ptr>(),
                                    ffi::object_get_translation(item),
                                    true,
                                ) < 65.0f32)
                            {
                                return false;
                            }
                        }
                    }
                    view::advance_cursor(begin3, 4);
                }
            }
            ffi::map_erase_4(
                state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED),
                extra.add(REINFORCEMENT_ACTOR),
            );
            ffi::anonymous_namespace_remove_reinforcement(*graph.cast::<Ptr>(), extra);
            true
        }
    }
}
pub(crate) unsafe extern "C" fn online_update_campaign_difficulty_apply(
    environment: Ptr,
    actor: Ptr,
    hostile: bool,
) {
    unsafe {
        let this = *environment.add(0).cast::<Ptr>();
        let sample = *environment.add(8).cast::<Ptr>();
        let state = *environment.add(16).cast::<Ptr>();
        {
            let unit_storage = std::pin::pin!(Storage::<24>::new(None));
            let unit = unit_storage.create(|dst| {
                (if hostile
                    && (ffi::online_is_survival_mode(this) || ffi::online_is_competitive(this))
                {
                    {
                        ffi::online_enemy_difficulty_for(dst, this, ffi::object_get_id(actor));
                    }
                } else {
                    copy_bytes(sample, dst, 24)
                });
            });
            let scale_fighter: bool = hostile
                && (ffi::online_is_competitive(this)
                    || !(ffi::anonymous_namespace_lobby_bot(this, ffi::object_get_id(actor))));
            let plan: i32 = if scale_fighter {
                ffi::anonymous_namespace_loadout(this, actor, unit)
            } else {
                0i32
            };
            let drills = if *unit.add(SAMPLE_AI).cast::<bool>() {
                crate::director::drills(plan) as u8
            } else {
                0
            };
            let throws: u8 = (ffi::difficulty_director_rank(plan, THROW_DISTANCE)
                | ffi::difficulty_director_rank(plan, THROW_SPEED).wrapping_shl(4i32 as u32))
                as u8;
            let factors_storage = std::pin::pin!(Storage::<16>::new(None));
            let factors = factors_storage.create(|dst| {
                (if scale_fighter {
                    {
                        ffi::difficulty_director_factors(
                            dst,
                            plan,
                            if ffi::online_is_survival_mode(this) {
                                0.0f32
                            } else {
                                *unit.add(SAMPLE_PRESSURE).cast::<f32>()
                            },
                            *unit.add(SAMPLE_AI_RATE).cast::<i32>(),
                        );
                    }
                } else {
                    ffi::init_factors(dst)
                });
            });
            let base: f32 = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if scale_fighter
                    && ffi::movement_object_as_has_var(
                        actor,
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                        }),
                    )
                {
                    *unit.add(SAMPLE_BASE).cast::<f32>()
                } else {
                    -1.0f32
                }
            };
            let values_storage = std::pin::pin!(Storage::<20>::new(None));
            let values = values_storage.create(|dst| {
                {
                    zero_bytes(dst, 20);
                    {
                        zero_bytes(dst.add(ARRAY_M_ELEMS), 20);
                        *dst.add(ARRAY_M_ELEMS).add(0).cast::<f32>() =
                            *factors.add(FACTORS_VITALITY).cast::<f32>();
                        *dst.add(ARRAY_M_ELEMS).add(4).cast::<f32>() =
                            *factors.add(FACTORS_DAMAGE).cast::<f32>();
                        *dst.add(ARRAY_M_ELEMS).add(8).cast::<f32>() =
                            *factors.add(FACTORS_ARMOR).cast::<f32>();
                        *dst.add(ARRAY_M_ELEMS).add(12).cast::<f32>() =
                            *factors.add(FACTORS_AI).cast::<f32>();
                        *dst.add(ARRAY_M_ELEMS).add(16).cast::<f32>() = base;
                    };
                };
            });
            let old_storage = std::pin::pin!(Storage::<8>::new(None));
            let old = {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                old_storage.create(|dst| {
                    ffi::map_find_7(
                        dst,
                        state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED),
                        tmp_2.put(ffi::object_get_id(actor)),
                    );
                })
            };
            let names_storage = std::pin::pin!(Storage::<32>::new(None));
            let names = names_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<Ptr>() = c_text(c"campaign_vitality_mult");
                    *dst.add(8).cast::<Ptr>() = c_text(c"campaign_damage_mult");
                    *dst.add(16).cast::<Ptr>() = c_text(c"campaign_armor_mult");
                    *dst.add(24).cast::<Ptr>() = c_text(c"campaign_ai_bonus");
                };
            });
            let mut installed: bool = {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                !(ffi::movement_object_as_has_var(
                    actor,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                    }),
                )) || (ffi::movement_object_as_get_float_var(
                    actor,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_base_difficulty"));
                    }),
                ) == base)
            };
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                installed = (installed
                    && (!(ffi::movement_object_as_has_var(
                        actor,
                        tmp_5.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"scaling_throw_distance"));
                        }),
                    )) || (ffi::movement_object_as_get_float_var(
                        actor,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"scaling_throw_distance"));
                        }),
                    ) == ffi::throw_range_scale(throws))))
                    && (!(ffi::movement_object_as_has_var(
                        actor,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"scaling_throw_speed"));
                        }),
                    )) || (ffi::movement_object_as_get_float_var(
                        actor,
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"scaling_throw_speed"));
                        }),
                    ) == ffi::throw_speed_scale(throws)));
            }
            {
                let mut i: i32 = 0i32;
                while i < 4i32 {
                    {
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            installed = (installed
                                && ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_9.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            *(array_element::<8>(names, i as isize)).cast::<Ptr>(),
                                        );
                                    }),
                                ))
                                && (ffi::std_fabs(
                                    ffi::movement_object_as_get_float_var(
                                        actor,
                                        tmp_10.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                *(array_element::<8>(names, i as isize))
                                                    .cast::<Ptr>(),
                                            );
                                        }),
                                    ) - *(values
                                        .wrapping_add(((i as u64) as usize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                ) < 1E-5_f32);
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            // Character ResetGlobals can run after the level's reset message. A
            // cached send does not prove the host's new script has installed it.
            installed &= crate::insane::read(actor, b"aio_drills")
                .is_none_or(|actual| actual == i32::from(drills));
            if installed && {
                let end = std::pin::pin!(Storage::<8>::new(None));
                if ffi::std_different_10(
                    old,
                    end.create(|dst| {
                        ffi::map_end_8(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED));
                    }),
                ) {
                    let prior = ffi::rb_tree_iterator_get_5(old).add(PAIR_SECOND_6);
                    prior.add(APPLIED_SCALE_FACTORS).cast::<[f32; 5]>().read()
                        == values.cast::<[f32; 5]>().read()
                        && *prior.add(APPLIED_SCALE_THROW_RANKS) == throws
                        && *prior.add(APPLIED_SCALE_DRILLS) == drills
                } else {
                    false
                }
            } {
                return;
            }
            if {
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                !hostile
                    && ffi::std_equal_7(
                        old,
                        tmp_12.create(|dst| {
                            ffi::map_end_8(dst, state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED));
                        }),
                    )
            } {
                return;
            }
            ffi::online_receive_campaign_scale(
                this,
                ffi::online_get_original_id(this, ffi::object_get_id(actor)),
                *factors.add(FACTORS_VITALITY).cast::<f32>(),
                *factors.add(FACTORS_DAMAGE).cast::<f32>(),
                *factors.add(FACTORS_ARMOR).cast::<f32>(),
                *factors.add(FACTORS_AI).cast::<f32>(),
                1i32.wrapping_neg(),
                base,
                throws,
                drills,
            );
            // Persistent scale messages coalesce by actor. Keep the current mask
            // with newer stats so a late join never loses its armor protection.
            let armor_regions: i32 = {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if ffi::movement_object_as_has_var(
                    actor,
                    tmp_13.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                    }),
                ) {
                    ffi::movement_object_as_get_int_var(
                        actor,
                        tmp_14.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                        }),
                    )
                } else {
                    0i32
                }
            };
            ffi::online_send_9(
                this,
                ffi::online_get_original_id(this, ffi::object_get_id(actor)),
                *factors.add(FACTORS_VITALITY).cast::<f32>(),
                *factors.add(FACTORS_DAMAGE).cast::<f32>(),
                *factors.add(FACTORS_ARMOR).cast::<f32>(),
                *factors.add(FACTORS_AI).cast::<f32>(),
                armor_regions,
                base,
                throws,
                drills,
            );
            {
                let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<24>::new(None));
                ffi::applied_scale_assign(
                    ffi::map_at_6(
                        state.add(CAMPAIGN_DIFFICULTY_STATE_APPLIED),
                        tmp_15.put(ffi::object_get_id(actor)),
                    ),
                    tmp_16.create(|dst| {
                        {
                            zero_bytes(dst, 24);
                            copy_bytes(values, dst.add(APPLIED_SCALE_FACTORS), 20);
                            *dst.add(APPLIED_SCALE_THROW_RANKS).cast::<u8>() = throws;
                            *dst.add(APPLIED_SCALE_DRILLS) = drills;
                        };
                    }),
                );
            }
        }
    }
}
pub(crate) unsafe extern "C" fn online_update_campaign_difficulty_callback_2(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe { ffi::anonymous_namespace_strength(a) < ffi::anonymous_namespace_strength(b) }
}

// (anonymous namespace)::InstalledHUDFactors
pub(crate) unsafe extern "C" fn anonymous_namespace_installed_hud_factors(
    output: Ptr,
    actor: Ptr,
) -> Ptr {
    unsafe {
        let values_storage = std::pin::pin!(Storage::<16>::new(None));
        let values = values_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                {
                    zero_bytes(dst.add(ARRAY_M_ELEMS_2), 16);
                    *dst.add(ARRAY_M_ELEMS_2).add(0).cast::<f32>() = 1_f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(4).cast::<f32>() = 1_f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(8).cast::<f32>() = 1_f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(12).cast::<f32>() = 0i32 as f32;
                };
            };
        });
        let names_storage = std::pin::pin!(Storage::<32>::new(None));
        let names = names_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = c_text(c"campaign_vitality_mult");
                *dst.add(8).cast::<Ptr>() = c_text(c"campaign_damage_mult");
                *dst.add(16).cast::<Ptr>() = c_text(c"campaign_armor_mult");
                *dst.add(24).cast::<Ptr>() = c_text(c"campaign_ai_bonus");
            };
        });
        {
            let mut i: i32 = 0i32;
            while !actor.is_null() && (i < 4i32) {
                {
                    if {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_as_has_var(
                            actor,
                            tmp.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    *(array_element::<8>(names, i as isize)).cast::<Ptr>(),
                                );
                            }),
                        )
                    } {
                        let value: f32 = {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_get_float_var(
                                actor,
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        *(array_element::<8>(names, i as isize)).cast::<Ptr>(),
                                    );
                                }),
                            )
                        };
                        if ffi::std_isfinite(value) && (value >= (0i32 as f32)) {
                            *(values.wrapping_add(((i as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>() = value;
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        copy_bytes(values, output, 16);
        output
    }
}

// (anonymous namespace)::ForecastSample
pub(crate) unsafe extern "C" fn anonymous_namespace_forecast_sample(output: Ptr, ctx: Ptr) -> Ptr {
    unsafe {
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>());
        });
        *sample.add(SAMPLE_HUMANS).cast::<i32>() = *ctx.add(HUD_CONTEXT_HUMANS).cast::<i32>();
        *sample.add(SAMPLE_BOTS).cast::<i32>() = *ctx.add(HUD_CONTEXT_BOTS).cast::<i32>();
        *sample.add(SAMPLE_PRESSURE).cast::<f32>() =
            *ctx.add(HUD_CONTEXT_NEXT_PRESSURE).cast::<f64>() as f32;
        *sample.add(SAMPLE_STATS).cast::<bool>() = *ctx.add(HUD_CONTEXT_STATS).cast::<bool>();
        *sample.add(SAMPLE_AI).cast::<bool>() = *ctx.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>();
        *sample.add(SAMPLE_AI_RATE).cast::<i32>() = *ctx.add(HUD_CONTEXT_AI_RATE).cast::<i32>();
        copy_bytes(sample, output, 24);
        output
    }
}

// (anonymous namespace)::HUDWeaponLabel
pub(crate) unsafe extern "C" fn anonymous_namespace_hud_weapon_label(tier: i32) -> Ptr {
    {
        if tier == (SPEAR as i32) {
            c_text(c"spear")
        } else {
            if tier == (SWORD as i32) {
                c_text(c"sword")
            } else {
                if tier == (DAGGER as i32) {
                    c_text(c"dagger")
                } else {
                    c_text(c"unarmed")
                }
            }
        }
    }
}

// (anonymous namespace)::HUDProfile
pub(crate) unsafe extern "C" fn anonymous_namespace_hud_profile(
    output: Ptr,
    ctx: Ptr,
    mut encounter: Ptr,
    mut forecast: bool,
    nearby: Ptr,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_value(dst, OBJECT_VALUE);
        });
        let actors_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let actors = actors_storage.create(|dst| {
            ffi::init_value(dst, ARRAY_VALUE);
        });
        let mut originals: i32 = if !encounter.is_null() {
            view::elements::<4>(encounter.add(ENCOUNTER_ORIGINALS)).len() as i32
        } else {
            if forecast || view::elements::<8>(nearby).is_empty() {
                1i32
            } else {
                view::elements::<8>(nearby).len() as i32
            }
        };
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::anonymous_namespace_forecast_sample(dst, ctx);
        });
        let allocation_storage = std::pin::pin!(Storage::<12>::new(None));
        let allocation = allocation_storage.create(|dst| {
            (if !encounter.is_null() {
                {
                    ffi::anonymous_namespace_budget_encounter(
                        dst,
                        *ctx.add(HUD_CONTEXT_GRAPH).cast::<Ptr>(),
                        encounter,
                        sample,
                    );
                }
            } else {
                zero_bytes(dst, 12)
            });
        });
        let mut expected: i32 = *allocation.add(ENCOUNTER_BUDGET_RECRUITS).cast::<i32>();
        let mut spawned: i32 = if !forecast && !encounter.is_null() {
            *encounter.add(ENCOUNTER_SPAWNED).cast::<i32>()
        } else {
            0i32
        };
        let deferred: bool = (!forecast && !encounter.is_null())
            && *encounter
                .add(ENCOUNTER_REINFORCEMENTS_DEFERRED)
                .cast::<bool>();
        let target: i32 = if forecast {
            expected
        } else {
            if !encounter.is_null() {
                *(ffi::std_max(
                    (&raw mut spawned).cast::<u8>(),
                    if deferred || !(*ctx.add(HUD_CONTEXT_STATS).cast::<bool>()) {
                        (&raw mut spawned).cast::<u8>()
                    } else {
                        ffi::std_min_2(
                            (&raw mut expected).cast::<u8>(),
                            encounter.add(ENCOUNTER_REINFORCEMENT_TARGET),
                        )
                    },
                ))
                .cast::<i32>()
            } else {
                0i32
            }
        };
        let mut alive: i32 = 0i32;
        let mut extra_alive: i32 = 0i32;
        let mut varied_ai: i32 = 0i32;
        let mut eligible_ai: i32 = 0i32;
        let mut armor_pieces: i32 = 0i32;
        let mut armored_actors: i32 = 0i32;
        let mut weapon_count: i32 = 0i32;
        let mut weapon_tier: i32 = 0i32;
        let mut health_damage: f64 = 0i32 as f64;
        let minimum_storage = std::pin::pin!(Storage::<16>::new(None));
        let minimum = minimum_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                {
                    zero_bytes(dst.add(ARRAY_M_ELEMS_2), 16);
                    *dst.add(ARRAY_M_ELEMS_2).add(0).cast::<f32>() = 1E30_f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(4).cast::<f32>() = 1E30_f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(8).cast::<f32>() = 1E30_f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(12).cast::<f32>() = 1E30_f32;
                };
            };
        });
        let maximum_storage = std::pin::pin!(Storage::<16>::new(None));
        let maximum = maximum_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                {
                    zero_bytes(dst.add(ARRAY_M_ELEMS_2), 16);
                    *dst.add(ARRAY_M_ELEMS_2).add(0).cast::<f32>() = 0i32 as f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(4).cast::<f32>() = 0i32 as f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(8).cast::<f32>() = 0i32 as f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(12).cast::<f32>() = 0i32 as f32;
                };
            };
        });
        let sum_storage = std::pin::pin!(Storage::<16>::new(None));
        let sum = sum_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                {
                    zero_bytes(dst.add(ARRAY_M_ELEMS_2), 16);
                    *dst.add(ARRAY_M_ELEMS_2).add(0).cast::<f32>() = 0i32 as f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(4).cast::<f32>() = 0i32 as f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(8).cast::<f32>() = 0i32 as f32;
                    *dst.add(ARRAY_M_ELEMS_2).add(12).cast::<f32>() = 0i32 as f32;
                };
            };
        });
        let add_storage = std::pin::pin!(Storage::<152>::new(None));
        let add = add_storage.create(|dst| {
            {
                zero_bytes(dst, 152);
                *dst.add(0).cast::<Ptr>() = actors;
                *dst.add(8).cast::<Ptr>() = ctx;
                *dst.add(16).cast::<Ptr>() = (&raw mut encounter).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = (&raw mut originals).cast::<u8>();
                *dst.add(32).cast::<Ptr>() = sample;
                *dst.add(40).cast::<Ptr>() = allocation;
                *dst.add(48).cast::<Ptr>() = (&raw mut forecast).cast::<u8>();
                *dst.add(56).cast::<Ptr>() = (&raw mut armor_pieces).cast::<u8>();
                *dst.add(64).cast::<Ptr>() = (&raw mut armored_actors).cast::<u8>();
                *dst.add(72).cast::<Ptr>() = (&raw mut weapon_count).cast::<u8>();
                *dst.add(80).cast::<Ptr>() = (&raw mut weapon_tier).cast::<u8>();
                *dst.add(88).cast::<Ptr>() = (&raw mut alive).cast::<u8>();
                *dst.add(96).cast::<Ptr>() = (&raw mut extra_alive).cast::<u8>();
                *dst.add(104).cast::<Ptr>() = (&raw mut eligible_ai).cast::<u8>();
                *dst.add(112).cast::<Ptr>() = (&raw mut varied_ai).cast::<u8>();
                *dst.add(120).cast::<Ptr>() = (&raw mut health_damage).cast::<u8>();
                *dst.add(128).cast::<Ptr>() = minimum;
                *dst.add(136).cast::<Ptr>() = maximum;
                *dst.add(144).cast::<Ptr>() = sum;
            };
        });
        let sources_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let sources = sources_storage.create(|dst| {
            ffi::init_vector_10(dst);
        });
        if !encounter.is_null() {
            {
                let range2: Ptr = encounter.add(ENCOUNTER_ORIGINALS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let id: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            {
                                let mut actor: Ptr = ffi::anonymous_namespace_actor(
                                    *ctx.add(HUD_CONTEXT_GRAPH).cast::<Ptr>(),
                                    id,
                                );
                                if !actor.is_null() {
                                    ffi::vector_push_back_8(sources, (&raw mut actor).cast::<u8>());
                                    anonymous_namespace_hud_profile_add(add, actor, false);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            if forecast && !(view::elements::<8>(sources).is_empty()) {
                {
                    let mut i: i32 = 0i32;
                    while i < expected {
                        {
                            let mut source: Ptr = *(view::elements::<8>(sources)
                                .get((i as u64).wrapping_rem(view::elements::<8>(sources).len())))
                            .cast::<Ptr>();
                            if !(ffi::set_empty(encounter.add(ENCOUNTER_BOSSES))) {
                                {
                                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    source = *(view::cursor(tmp_4.create(|dst| {
                                        ffi::std_min_element(
                                            dst,
                                            tmp.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<8>(sources).first,
                                                );
                                            }),
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<8>(sources).last,
                                                );
                                            }),
                                            tmp_3.create(|dst| {
                                                {
                                                    zero_bytes(dst, 1);
                                                };
                                            }),
                                        );
                                    })))
                                    .cast::<Ptr>();
                                }
                            }
                            anonymous_namespace_hud_profile_add(add, source, true);
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
            }
            if !forecast {
                {
                    let range3: Ptr = encounter.add(ENCOUNTER_EXTRAS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<40>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<40>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let extra: Ptr = view::cursor(begin3);
                            {
                                {
                                    let actor_2: Ptr = ffi::anonymous_namespace_actor(
                                        *ctx.add(HUD_CONTEXT_GRAPH).cast::<Ptr>(),
                                        *extra.add(REINFORCEMENT_ACTOR).cast::<i32>(),
                                    );
                                    if !actor_2.is_null() {
                                        anonymous_namespace_hud_profile_add(add, actor_2, true);
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 40);
                    }
                }
            }
        } else {
            if !forecast {
                {
                    let range3_2: Ptr = nearby;
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).first);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).last);
                    });
                    while view::cursor(begin3_2) != view::cursor(end3_2) {
                        {
                            let actor_3: Ptr = *view::cursor(begin3_2).cast::<Ptr>();
                            {
                                anonymous_namespace_hud_profile_add(add, actor_3, false);
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
            }
        }
        if ffi::value_empty(actors) {
            // No scene actor is claimed by a reference estimate.
            anonymous_namespace_hud_profile_add(add, NULL, false);
            alive = 0i32;
            if forecast {
                {
                    let mut i_2: i32 = 0i32;
                    while i_2 < expected {
                        {
                            anonymous_namespace_hud_profile_add(add, NULL, true);
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
            }
        }
        let names_storage = std::pin::pin!(Storage::<32>::new(None));
        let names = names_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = c_text(c"vitality");
                *dst.add(8).cast::<Ptr>() = c_text(c"damage");
                *dst.add(16).cast::<Ptr>() = c_text(c"armor");
                *dst.add(24).cast::<Ptr>() = c_text(c"ai");
            };
        });
        {
            let mut i_3: i32 = 0i32;
            while i_3 < 4i32 {
                {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(
                                ffi::value_at(
                                    ffi::value_at(result_2, c_text(c"factors")),
                                    *(array_element::<8>(names, i_3 as isize)).cast::<Ptr>(),
                                ),
                                c_text(c"min"),
                            ),
                            tmp_5.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    *(minimum.wrapping_add(((i_3 as u64) as usize).wrapping_mul(4)))
                                        .cast::<f32>() as f64,
                                );
                            }),
                        );
                    }
                    {
                        let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(
                                ffi::value_at(
                                    ffi::value_at(result_2, c_text(c"factors")),
                                    *(array_element::<8>(names, i_3 as isize)).cast::<Ptr>(),
                                ),
                                c_text(c"max"),
                            ),
                            tmp_6.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    *(maximum.wrapping_add(((i_3 as u64) as usize).wrapping_mul(4)))
                                        .cast::<f32>() as f64,
                                );
                            }),
                        );
                    }
                    {
                        let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at(
                                ffi::value_at(
                                    ffi::value_at(result_2, c_text(c"factors")),
                                    *(array_element::<8>(names, i_3 as isize)).cast::<Ptr>(),
                                ),
                                c_text(c"mean"),
                            ),
                            tmp_7.create(|dst| {
                                ffi::init_value_6(
                                    dst,
                                    (*(sum.wrapping_add(((i_3 as u64) as usize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        / (ffi::value_size(actors) as f32))
                                        as f64,
                                );
                            }),
                        );
                    }
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        let wave: i32 = if forecast {
            originals.wrapping_add(expected)
        } else {
            if !encounter.is_null() {
                originals.wrapping_add(spawned)
            } else {
                originals
            }
        };
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"known")),
                tmp_8.create(|dst| {
                    ffi::init_value_7(dst, encounter != NULL);
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"label")),
                tmp_9.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        if !encounter.is_null() {
                            if !(ffi::set_empty(encounter.add(ENCOUNTER_BOSSES))) {
                                c_text(c"Boss encounter")
                            } else {
                                c_text(c"Encounter")
                            }
                        } else {
                            if forecast {
                                c_text(c"Next encounter (estimate)")
                            } else {
                                if view::elements::<8>(nearby).is_empty() {
                                    c_text(c"Reference enemy")
                                } else {
                                    c_text(c"Nearby enemies")
                                }
                            }
                        },
                    );
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"hotspot")),
                tmp_10.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if !encounter.is_null() {
                            ffi::online_get_original_id(
                                *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                                *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                            )
                        } else {
                            1i32.wrapping_neg()
                        },
                    );
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"goal")),
                tmp_11.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if !encounter.is_null() {
                            *encounter.add(ENCOUNTER_GOAL).cast::<i32>()
                        } else {
                            1i32.wrapping_neg()
                        },
                    );
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"boss")),
                tmp_12.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        !encounter.is_null() && !(ffi::set_empty(encounter.add(ENCOUNTER_BOSSES))),
                    );
                }),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"approximate")),
                tmp_13.create(|dst| {
                    ffi::init_value_7(dst, true);
                }),
            );
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"factor_source")),
                tmp_14.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        if forecast {
                            c_text(c"forecast")
                        } else {
                            if encounter.is_null() && view::elements::<8>(nearby).is_empty() {
                                c_text(c"reference")
                            } else {
                                c_text(c"installed")
                            }
                        },
                    );
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"reference")),
                tmp_15.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        if forecast && encounter.is_null() {
                            c_text(c"regular_rabbit")
                        } else {
                            c_text(c"")
                        },
                    );
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"original_count")),
                tmp_16.create(|dst| {
                    ffi::init_value_4(dst, originals);
                }),
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"actor_count")),
                tmp_17.create(|dst| {
                    ffi::init_value_8(dst, ffi::value_size(actors));
                }),
            );
        }
        {
            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"alive_count")),
                tmp_18.create(|dst| {
                    ffi::init_value_4(dst, alive);
                }),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"wave_count")),
                tmp_19.create(|dst| {
                    ffi::init_value_4(dst, wave);
                }),
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_expected")),
                tmp_20.create(|dst| {
                    ffi::init_value_4(dst, expected);
                }),
            );
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_spawned")),
                tmp_21.create(|dst| {
                    ffi::init_value_4(dst, spawned);
                }),
            );
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_target")),
                tmp_22.create(|dst| {
                    ffi::init_value_4(dst, target);
                }),
            );
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_pending")),
                tmp_25.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        crate::math::scalar::maximum::<i32>(0i32, target.wrapping_sub(spawned)),
                    );
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_alive")),
                tmp_26.create(|dst| {
                    ffi::init_value_4(dst, extra_alive);
                }),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_deferred")),
                tmp_27.create(|dst| {
                    ffi::init_value_7(dst, deferred);
                }),
            );
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"extras_reserved")),
                tmp_28.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if !encounter.is_null() && !forecast {
                            *encounter.add(ENCOUNTER_REINFORCEMENT_TARGET).cast::<i32>()
                        } else {
                            target
                        },
                    );
                }),
            );
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"ai_varied_actors")),
                tmp_29.create(|dst| {
                    ffi::init_value_4(dst, varied_ai);
                }),
            );
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"ai_eligible_actors")),
                tmp_30.create(|dst| {
                    ffi::init_value_4(dst, eligible_ai);
                }),
            );
        }
        ffi::value_assign(ffi::value_at(result_2, c_text(c"actors")), actors);
        {
            let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"armor_pieces")),
                tmp_31.create(|dst| {
                    ffi::init_value_4(dst, armor_pieces);
                }),
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"armored_actors")),
                tmp_32.create(|dst| {
                    ffi::init_value_4(dst, armored_actors);
                }),
            );
        }
        {
            let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"weapons")),
                tmp_33.create(|dst| {
                    ffi::init_value_4(dst, weapon_count);
                }),
            );
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"weapon_tier")),
                tmp_34.create(|dst| {
                    ffi::init_value_4(dst, weapon_tier);
                }),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"weapon_label")),
                tmp_35.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        if (weapon_count != 0i32) && !(weapon_tier != 0i32) {
                            c_text(c"other")
                        } else {
                            ffi::anonymous_namespace_hud_weapon_label(weapon_tier)
                        },
                    );
                }),
            );
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"gear_source")),
                tmp_36.create(|dst| {
                    ffi::init_value_3(
                        dst,
                        if forecast {
                            c_text(c"planned estimate")
                        } else {
                            c_text(c"applied")
                        },
                    );
                }),
            );
        }
        {
            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"threat")),
                tmp_38.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        (((wave as f64)
                            / (crate::math::scalar::maximum::<i32>(1i32, originals) as f64))
                            * health_damage)
                            / (ffi::value_size(actors) as f64),
                    );
                }),
            );
        }
        ffi::init_value_2(output, result_2);
        output
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_hud_profile_add(
    environment: Ptr,
    actor: Ptr,
    generated: bool,
) {
    unsafe {
        let actors = *environment.add(0).cast::<Ptr>();
        let ctx = *environment.add(8).cast::<Ptr>();
        let encounter = *environment.add(16).cast::<Ptr>();
        let originals = *environment.add(24).cast::<Ptr>();
        let sample = *environment.add(32).cast::<Ptr>();
        let allocation = *environment.add(40).cast::<Ptr>();
        let forecast = *environment.add(48).cast::<Ptr>();
        let armor_pieces = *environment.add(56).cast::<Ptr>();
        let armored_actors = *environment.add(64).cast::<Ptr>();
        let weapon_count = *environment.add(72).cast::<Ptr>();
        let weapon_tier = *environment.add(80).cast::<Ptr>();
        let alive = *environment.add(88).cast::<Ptr>();
        let extra_alive = *environment.add(96).cast::<Ptr>();
        let eligible_ai = *environment.add(104).cast::<Ptr>();
        let varied_ai = *environment.add(112).cast::<Ptr>();
        let health_damage = *environment.add(120).cast::<Ptr>();
        let minimum = *environment.add(128).cast::<Ptr>();
        let maximum = *environment.add(136).cast::<Ptr>();
        let sum = *environment.add(144).cast::<Ptr>();
        {
            let slot_2: i32 = ffi::value_size(actors) as i32;
            let mut seed: u32 = if !actor.is_null() {
                ffi::anonymous_namespace_loadout_seed(
                    *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                    actor,
                )
            } else {
                0i32 as u32
            };
            if (generated && !(*encounter.cast::<Ptr>()).is_null())
                && !(view::elements::<4>((*encounter.cast::<Ptr>()).add(ENCOUNTER_ORIGINALS))
                    .is_empty())
            {
                seed = ffi::campaign_equipment_extra_seed(
                    ffi::online_get_original_id(
                        *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                        *(view::elements::<4>((*encounter.cast::<Ptr>()).add(ENCOUNTER_ORIGINALS))
                            .first)
                            .cast::<i32>(),
                    ) as u32,
                    ffi::online_get_original_id(
                        *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                        *((*encounter.cast::<Ptr>()).add(ENCOUNTER_HOTSPOT)).cast::<i32>(),
                    ) as u32,
                    *((*encounter.cast::<Ptr>()).add(ENCOUNTER_GOAL)).cast::<i32>(),
                    slot_2.wrapping_sub(*originals.cast::<i32>()),
                );
            }
            let mut options: i32 = ffi::difficulty_director_options(sample);
            if ffi::anonymous_namespace_strength(actor) == (WOLF as i32) {
                options = options & !(1i32.wrapping_shl((ARMAMENT as i32) as u32));
            }
            let purchases: i32 = crate::director::buy(
                if !(*encounter.cast::<Ptr>()).is_null() {
                    ffi::encounter_budget_share(allocation, slot_2)
                } else {
                    ffi::difficulty_director_credits(sample)
                },
                options,
                seed,
            );
            let predicted_storage = std::pin::pin!(Storage::<16>::new(None));
            let predicted = predicted_storage.create(|dst| {
                ffi::difficulty_director_factors(
                    dst,
                    purchases,
                    *sample.add(SAMPLE_PRESSURE).cast::<f32>(),
                    *sample.add(SAMPLE_AI_RATE).cast::<i32>(),
                );
            });
            let values_storage = std::pin::pin!(Storage::<16>::new(None));
            let values = values_storage.create(|dst| {
                (if *forecast.cast::<bool>() || actor.is_null() {
                    {
                        zero_bytes(dst, 16);
                        {
                            zero_bytes(dst.add(ARRAY_M_ELEMS_2), 16);
                            *dst.add(ARRAY_M_ELEMS_2).add(0).cast::<f32>() =
                                *predicted.add(FACTORS_VITALITY).cast::<f32>();
                            *dst.add(ARRAY_M_ELEMS_2).add(4).cast::<f32>() =
                                *predicted.add(FACTORS_DAMAGE).cast::<f32>();
                            *dst.add(ARRAY_M_ELEMS_2).add(8).cast::<f32>() = 1_f32;
                            *dst.add(ARRAY_M_ELEMS_2).add(12).cast::<f32>() =
                                *predicted.add(FACTORS_AI).cast::<f32>();
                        };
                    }
                } else {
                    {
                        ffi::anonymous_namespace_installed_hud_factors(dst, actor);
                    }
                });
            });
            let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let row = row_storage.create(|dst| {
                ffi::init_value_5(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"id")),
                    tmp.create(|dst| {
                        ffi::init_value_4(
                            dst,
                            if !actor.is_null() && !generated {
                                ffi::online_get_original_id(
                                    *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                                    ffi::object_get_id(actor),
                                )
                            } else {
                                if !actor.is_null() && !(*forecast.cast::<bool>()) {
                                    ffi::online_get_original_id(
                                        *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                                        ffi::object_get_id(actor),
                                    )
                                } else {
                                    1i32.wrapping_neg()
                                }
                            },
                        );
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"vitality")),
                    tmp_2.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            *(values.wrapping_add(((0i32 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>() as f64,
                        );
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"damage")),
                    tmp_3.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            *(values.wrapping_add(((1i32 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>() as f64,
                        );
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"armor")),
                    tmp_4.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            *(values.wrapping_add(((2i32 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>() as f64,
                        );
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"ai")),
                    tmp_5.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            *(values.wrapping_add(((3i32 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>() as f64,
                        );
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"generated")),
                    tmp_6.create(|dst| {
                        ffi::init_value_7(dst, generated);
                    }),
                );
            }
            let mut mask: i32 = {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if (!actor.is_null() && !(*forecast.cast::<bool>()))
                    && ffi::movement_object_as_has_var(
                        actor,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                        }),
                    )
                {
                    ffi::movement_object_as_get_int_var(
                        actor,
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"campaign_armor_regions"));
                        }),
                    )
                } else {
                    0i32
                }
            };
            let full_armor: bool = {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ((!actor.is_null() && !generated)
                    && ffi::movement_object_as_has_var(
                        actor,
                        tmp_9.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"g_wearing_metal_armor"));
                        }),
                    ))
                    && ffi::movement_object_as_get_bool_var(
                        actor,
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"g_wearing_metal_armor"));
                        }),
                    )
            };
            let stock_mask: i32 = if !actor.is_null() && !generated {
                ffi::online_authored_armor_regions(
                    *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                    ffi::object_get_id(actor),
                )
            } else {
                0i32
            };
            let mut armed: i32 = 0i32;
            let mut tier: i32 = 0i32;
            if (*forecast.cast::<bool>() && !(*encounter.cast::<Ptr>()).is_null())
                && ffi::online_difficulty_scaling_enabled(
                    *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>(),
                )
            {
                let plan_storage = std::pin::pin!(Storage::<8>::new(None));
                let plan = plan_storage.create(|dst| {
                    ffi::difficulty_director_equipment(dst, purchases, seed, stock_mask);
                });
                {
                    mask = if full_armor
                        && ((crate::internal::config::lookup::integer("armor_localized") == 0i32)
                            || !(stock_mask != 0i32))
                    {
                        0i32
                    } else {
                        *plan.add(PLAN_ARMOR_REGIONS).cast::<i32>()
                    };
                }
                tier = *plan.add(PLAN_WEAPON).cast::<u32>() as i32;
                armed = if tier != 0i32 { 1i32 } else { 0i32 };
            }
            if !actor.is_null() && (!(*forecast.cast::<bool>()) || !generated) {
                let held_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
                let held = held_storage.create(|dst| {
                    ffi::init_set(dst);
                });
                {
                    let mut i: i32 = 0i32;
                    while i < 4i32 {
                        'body_1: {
                            let mut id: i32 = {
                                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_get_array_int_var(
                                    actor,
                                    tmp_12.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"weapon_slots"));
                                    }),
                                    i,
                                )
                            };
                            let item: Ptr = if id >= 0i32 {
                                ffi::scene_graph_get_object_from_id(
                                    *ctx.add(HUD_CONTEXT_GRAPH).cast::<Ptr>(),
                                    id,
                                )
                            } else {
                                NULL
                            };
                            if {
                                let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                                (item.is_null()
                                    || ((ffi::object_get_type(item) as i32)
                                        != (ITEM_OBJECT as i32)))
                                    || !(*((tmp_13.create(|dst| {
                                        ffi::set_insert_2(dst, held, (&raw mut id).cast::<u8>());
                                    }))
                                    .add(PAIR_SECOND_5))
                                    .cast::<bool>())
                            } {
                                break 'body_1;
                            }
                            let asset: Ptr = ffi::item_object_item_ref(item);
                            if (ffi::item_get_item_type(ffi::asset_ref_get_4(asset)) as i32)
                                != (WEAPON as i32)
                            {
                                break 'body_1;
                            }
                            let label_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let label = label_storage.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    ffi::item_get_label(ffi::asset_ref_get_4(asset)),
                                );
                            });
                            {
                                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                                tier = *(ffi::std_max(
                                    (&raw mut tier).cast::<u8>(),
                                    if ffi::std_equal(label, c_text(c"spear")) {
                                        tmp_14.put(SPEAR as i32)
                                    } else {
                                        if (ffi::std_equal(label, c_text(c"sword"))
                                            || ffi::std_equal(label, c_text(c"big_sword")))
                                            || ffi::std_equal(label, c_text(c"rapier"))
                                        {
                                            tmp_15.put(SWORD as i32)
                                        } else {
                                            if ffi::std_equal(label, c_text(c"knife")) {
                                                tmp_16.put(DAGGER as i32)
                                            } else {
                                                tmp_17.put(0i32)
                                            }
                                        }
                                    },
                                ))
                                .cast::<i32>();
                            }
                            armed = armed.wrapping_add(1i32);
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
            }
            let physical_pieces: i32 = ffi::campaign_equipment_pieces(mask)
                .wrapping_add(ffi::campaign_equipment_pieces(stock_mask));
            {
                let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"armor_regions")),
                    tmp_18.create(|dst| {
                        ffi::init_value_4(dst, mask);
                    }),
                );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"authored_armor_regions")),
                    tmp_19.create(|dst| {
                        ffi::init_value_4(dst, stock_mask);
                    }),
                );
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"armor_pieces")),
                    tmp_20.create(|dst| {
                        ffi::init_value_4(dst, physical_pieces);
                    }),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"authored_full_armor")),
                    tmp_21.create(|dst| {
                        ffi::init_value_7(dst, full_armor);
                    }),
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"weapons")),
                    tmp_22.create(|dst| {
                        ffi::init_value_4(dst, armed);
                    }),
                );
            }
            {
                let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"weapon_tier")),
                    tmp_23.create(|dst| {
                        ffi::init_value_4(dst, tier);
                    }),
                );
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"weapon_label")),
                    tmp_24.create(|dst| {
                        ffi::init_value_3(
                            dst,
                            if (armed != 0i32) && !(tier != 0i32) {
                                c_text(c"other")
                            } else {
                                ffi::anonymous_namespace_hud_weapon_label(tier)
                            },
                        );
                    }),
                );
            }
            *armor_pieces.cast::<i32>() =
                (*armor_pieces.cast::<i32>()).wrapping_add(physical_pieces);
            if ((mask != 0i32) || (stock_mask != 0i32)) || full_armor {
                *armored_actors.cast::<i32>() = (*armored_actors.cast::<i32>()).wrapping_add(1i32);
            }
            *weapon_count.cast::<i32>() = (*weapon_count.cast::<i32>()).wrapping_add(armed);
            *weapon_tier.cast::<i32>() =
                crate::math::scalar::maximum::<i32>((weapon_tier).cast::<i32>().read(), tier);
            let awake: bool = *forecast.cast::<bool>()
                || ((!actor.is_null() && *actor.add(OBJECT_ENABLED).cast::<bool>())
                    && ffi::anonymous_namespace_awake(actor));
            {
                let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(row, c_text(c"alive")),
                    tmp_25.create(|dst| {
                        ffi::init_value_7(dst, awake);
                    }),
                );
            }
            ffi::value_append(actors, row);
            if awake {
                *alive.cast::<i32>() = (*alive.cast::<i32>()).wrapping_add(1i32);
                if generated {
                    *extra_alive.cast::<i32>() = (*extra_alive.cast::<i32>()).wrapping_add(1i32);
                }
            }
            if *(values.wrapping_add(((3i32 as u64) as usize).wrapping_mul(4))).cast::<f32>()
                > (0i32 as f32)
            {
                *eligible_ai.cast::<i32>() = (*eligible_ai.cast::<i32>()).wrapping_add(1i32);
                if {
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *forecast.cast::<bool>()
                        || ((!actor.is_null()
                            && ffi::movement_object_as_has_var(
                                actor,
                                tmp_26.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"campaign_ai_tweak"));
                                }),
                            ))
                            && (ffi::movement_object_as_get_int_var(
                                actor,
                                tmp_27.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"campaign_ai_tweak"));
                                }),
                            ) != 0i32))
                } {
                    *varied_ai.cast::<i32>() = (*varied_ai.cast::<i32>()).wrapping_add(1i32);
                }
            }
            *health_damage.cast::<f64>() = *health_damage.cast::<f64>()
                + ((*(values.wrapping_add(((0i32 as u64) as usize).wrapping_mul(4))).cast::<f32>()
                    as f64)
                    * (*(values.wrapping_add(((1i32 as u64) as usize).wrapping_mul(4)))
                        .cast::<f32>() as f64));
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 4i32 {
                    {
                        *(minimum.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                            (minimum.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>()
                                .read(),
                            (values.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>()
                                .read(),
                        );
                        *(maximum.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                            (maximum.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>()
                                .read(),
                            (values.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>()
                                .read(),
                        );
                        {
                            let place = sum.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4));
                            *place.cast::<f32>() = *place.cast::<f32>()
                                + *(values.wrapping_add(((i_2 as u64) as usize).wrapping_mul(4)))
                                    .cast::<f32>();
                        };
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_hud_profile_callback(
    _environment: Ptr,
    a: Ptr,
    b: Ptr,
) -> bool {
    unsafe { ffi::anonymous_namespace_strength(a) < ffi::anonymous_namespace_strength(b) }
}

// (anonymous namespace)::HUDNumber
unsafe fn anonymous_namespace_hud_number(output: Ptr, value: f64, precision: i32) -> Ptr {
    unsafe {
        let text_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let text = text_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::basic_ostream_append_2(
                ffi::std_append(
                    ffi::basic_ostream_append(text, ffi::pointer_std_fixed()),
                    tmp.create(|dst| {
                        ffi::std_setprecision(dst, precision);
                    }),
                ),
                value,
            );
        }
        let result_2_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::basic_ostringstream_str(dst, text);
        });
        while !view::characters(result_2).is_empty()
            && ((*view::characters(result_2).back().cast::<i8>() as i32) == (48i8 as i32))
        {
            ffi::basic_string_pop_back(result_2);
        }
        if !view::characters(result_2).is_empty()
            && ((*view::characters(result_2).back().cast::<i8>() as i32) == (46i8 as i32))
        {
            ffi::basic_string_pop_back(result_2);
        }
        ffi::init_basic_string_4(output, result_2);
        output
    }
}

// (anonymous namespace)::HUDRange
unsafe fn anonymous_namespace_hud_range(output: Ptr, factors: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        let minimum: f64 = ffi::value_as_double(ffi::value_at_2(
            ffi::value_at_2(factors, key_value),
            c_text(c"min"),
        ));
        let maximum: f64 = ffi::value_as_double(ffi::value_at_2(
            ffi::value_at_2(factors, key_value),
            c_text(c"max"),
        ));
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if f64::abs(maximum - minimum) < 0.005_f64 {
                anonymous_namespace_hud_default_number(output, maximum);
            } else {
                ffi::std_add_3(
                    output,
                    tmp_2.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp.create(|dst| {
                                anonymous_namespace_hud_number(dst, minimum, 1i32);
                            }),
                            c_text(c"-"),
                        );
                    }),
                    tmp_3.create(|dst| {
                        anonymous_namespace_hud_number(dst, maximum, 1i32);
                    }),
                );
            }
            output
        }
    }
}

// (anonymous namespace)::HUDMods
unsafe fn anonymous_namespace_hud_mods(output: Ptr, profile: Ptr) -> Ptr {
    unsafe {
        let factors: Ptr = ffi::value_at_2(profile, c_text(c"factors"));
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_3(
                output,
                tmp_3.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"HP x"),
                                tmp.create(|dst| {
                                    anonymous_namespace_hud_range(
                                        dst,
                                        factors,
                                        c_text(c"vitality"),
                                    );
                                }),
                            );
                        }),
                        c_text(c" Dmg x"),
                    );
                }),
                tmp_4.create(|dst| {
                    anonymous_namespace_hud_range(dst, factors, c_text(c"damage"));
                }),
            );
            output
        }
    }
}

// (anonymous namespace)::HUDGear
unsafe fn anonymous_namespace_hud_gear(output: Ptr, profile: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_2(
                output,
                tmp_8.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_6.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_5.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_3.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                tmp_2.create(|dst| {
                                                    ffi::std_add(
                                                        dst,
                                                        c_text(c"Gear "),
                                                        tmp.create(|dst| {
                                                            ffi::std_to_string(
                                                                dst,
                                                                ffi::value_as_int(ffi::value_at_2(
                                                                    profile,
                                                                    c_text(c"armor_pieces"),
                                                                )),
                                                            );
                                                        }),
                                                    );
                                                }),
                                                c_text(c" pieces | Weapons "),
                                            );
                                        }),
                                        tmp_4.create(|dst| {
                                            ffi::std_to_string(
                                                dst,
                                                ffi::value_as_int(ffi::value_at_2(
                                                    profile,
                                                    c_text(c"weapons"),
                                                )),
                                            );
                                        }),
                                    );
                                }),
                                c_text(c" ("),
                            );
                        }),
                        tmp_7.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at_2(profile, c_text(c"weapon_label")),
                            );
                        }),
                    );
                }),
                c_text(c")"),
            );
            output
        }
    }
}

// (anonymous namespace)::HUDRate
pub(crate) unsafe extern "C" fn anonymous_namespace_hud_rate(rate: i32) -> Ptr {
    {
        if rate == 1i32 {
            c_text(c"Gentle")
        } else {
            if rate == 2i32 {
                c_text(c"Standard")
            } else {
                if rate == 3i32 {
                    c_text(c"Brisk")
                } else {
                    if rate == 4i32 {
                        c_text(c"Nightmare")
                    } else {
                        c_text(c"Off")
                    }
                }
            }
        }
    }
}

// Online::DifficultyHUDSnapshot
pub(crate) unsafe extern "C" fn online_difficulty_hud_snapshot(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::mod_loading_has_session_feature(
                ffi::mod_loading_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"scaling"));
                }),
            ))
        } {
            ffi::init_basic_string(
                output,
                 c_text(
                    c"{\x22version\x22:1,\x22visible\x22:false,\x22scaled_context\x22:false,\x22progression\x22:{\x22master_enabled\x22:false}}"
                )
            );
            return output;
        }
        let engine: Ptr = ffi::engine_instance();
        let graph: Ptr = ffi::engine_get_scene_graph(engine);
        if !(ffi::shared_ptr_as_bool_2(this.add(ONLINE_DIFFICULTY_HUD_STATE))) {
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr_2)));
                ffi::shared_ptr_assign_2(
                    this.add(ONLINE_DIFFICULTY_HUD_STATE),
                    tmp_2.create(|dst| {
                        ffi::std_make_shared_2(dst);
                    }),
                );
            }
        }
        let cache: Ptr = ffi::shared_ptr_access_star_2(this.add(ONLINE_DIFFICULTY_HUD_STATE));
        let now: f64 = ffi::online_clock_ms();
        if (((*cache.add(DIFFICULTY_HUD_STATE_GRAPH).cast::<Ptr>() == graph)
            && ffi::std_equal_8(
                cache.add(DIFFICULTY_HUD_STATE_LEVEL),
                this.add(ONLINE_LEVEL_NAME),
            ))
            && (now < *cache.add(DIFFICULTY_HUD_STATE_NEXT_UPDATE).cast::<f64>()))
            && !(view::characters(cache.add(DIFFICULTY_HUD_STATE_PAYLOAD)).is_empty())
        {
            ffi::init_basic_string_2(output, cache.add(DIFFICULTY_HUD_STATE_PAYLOAD));
            return output;
        }
        *cache.add(DIFFICULTY_HUD_STATE_GRAPH).cast::<Ptr>() = graph;
        ffi::basic_string_assign_3(
            cache.add(DIFFICULTY_HUD_STATE_LEVEL),
            this.add(ONLINE_LEVEL_NAME),
        );
        *cache.add(DIFFICULTY_HUD_STATE_NEXT_UPDATE).cast::<f64>() = now + 250.0f64;
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_value(dst, OBJECT_VALUE);
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"version")),
                tmp_3.create(|dst| {
                    ffi::init_value_4(dst, 1i32);
                }),
            );
        }
        let scene: bool = ((!graph.is_null()
            && !(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
            && !(*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null())
            && ffi::engine_is_level_loaded(engine);
        let gameplay: bool = (((((scene
            && (!ffi::online_is_active(this)
                || *this.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()))
            && ((*((*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                == (K_IN_GAME as i32)))
            && !(*this.add(ONLINE_LOADING).cast::<bool>()))
            && !ffi::online_lobby_waiting(this))
            && !ffi::online_lobby_build(this))
            && !ffi::online_build_session(this);
        let authoritative: bool = !ffi::online_is_active(this) || ffi::online_is_hosting(this);
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"authoritative")),
                tmp_4.create(|dst| {
                    ffi::init_value_7(dst, authoritative);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::value_at(result_2, c_text(c"base")), c_text(c"name")),
                tmp_6.create(|dst| {
                    ffi::init_value_9(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::config_get_difficulty_preset(dst, ffi::global_config(), false);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"base")),
                    c_text(c"game_difficulty"),
                ),
                tmp_8.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        crate::internal::config::lookup::float("game_difficulty") as f64,
                    );
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"base")),
                    c_text(c"time_scale"),
                ),
                tmp_10.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        crate::internal::config::lookup::float("global_time_scale_mult") as f64,
                    );
                }),
            );
        }
        ffi::online_describe_challenge_hud(this, ffi::value_at(result_2, c_text(c"progression")));
        let ctx_storage = std::pin::pin!(Storage::<48>::new(None));
        let ctx = ctx_storage.create(|dst| {
            ffi::init_hud_context(dst);
        });
        *ctx.add(HUD_CONTEXT_ONLINE).cast::<Ptr>() = this;
        *ctx.add(HUD_CONTEXT_GRAPH).cast::<Ptr>() = graph;
        *ctx.add(HUD_CONTEXT_CAMPAIGN).cast::<bool>() =
            ffi::online_is_active(this) && ffi::online_coop_campaign(this);
        let master: bool = ffi::online_difficulty_scaling_enabled(this);
        {
            *ctx.add(HUD_CONTEXT_STATS).cast::<bool>() =
                (((*ctx.add(HUD_CONTEXT_CAMPAIGN).cast::<bool>()
                    || ffi::online_is_survival_mode(this))
                    || ffi::online_is_competitive(this))
                    && master)
                    && crate::internal::config::lookup::boolean("campaign_mp_scaling");
        }
        {
            *ctx.add(HUD_CONTEXT_AI_RATE).cast::<i32>() = crate::math::scalar::maximum::<i32>(
                0i32,
                crate::math::scalar::minimum::<i32>(
                    4i32,
                    crate::internal::config::lookup::integer("campaign_ai_scaling_rate"),
                ),
            );
        }
        {
            *ctx.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>() = (master
                && crate::internal::config::lookup::boolean("campaign_ai_scaling"))
                && (*ctx.add(HUD_CONTEXT_AI_RATE).cast::<i32>() != 0i32);
        }
        *ctx.add(HUD_CONTEXT_PRESSURE).cast::<f64>() = ffi::value_as_double(ffi::value_at(
            ffi::value_at(result_2, c_text(c"progression")),
            c_text(c"pressure"),
        ));
        *ctx.add(HUD_CONTEXT_NEXT_PRESSURE).cast::<f64>() = ffi::value_as_double(ffi::value_at(
            ffi::value_at(result_2, c_text(c"progression")),
            c_text(c"next_pressure"),
        ));
        let mut reference: Ptr = if scene {
            ffi::anonymous_namespace_actor(graph, ffi::online_challenge_reference_avatar(this))
        } else {
            NULL
        };
        if reference.is_null() && scene {
            {
                let range2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                'cycle_1: while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            let actor: Ptr = object;
                            if *actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() {
                                reference = actor;
                                break 'cycle_1;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
        *ctx.add(HUD_CONTEXT_HUMANS).cast::<i32>() = 0i32;
        if (ffi::online_is_active(this)
            && !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null())
            && scene
        {
            {
                let range2_2: Ptr = (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::unordered_map_end(dst, range2_2);
                });
                while ffi::std_detail_different(begin2_2, end2_2) {
                    'body_2: {
                        let entry: Ptr = ffi::node_iterator_star(begin2_2);
                        {
                            let actor_2: Ptr = ffi::anonymous_namespace_actor(
                                graph,
                                *entry
                                    .add(PAIR_SECOND)
                                    .add(PLAYER_STATE_OBJECT_ID)
                                    .cast::<i32>(),
                            );
                            if actor_2.is_null()
                                || (if *ctx.add(HUD_CONTEXT_CAMPAIGN).cast::<bool>() {
                                    !(ffi::online_campaign_player_on_main_team(
                                        this,
                                        *entry.add(PAIR_FIRST_5).cast::<u32>(),
                                    ))
                                } else {
                                    !reference.is_null()
                                        && !ffi::movement_object_as_on_same_team(actor_2, reference)
                                })
                            {
                                break 'body_2;
                            }
                            if *entry
                                .add(PAIR_SECOND)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>()
                            {
                                {
                                    let place = ctx.add(HUD_CONTEXT_BOTS);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                            } else {
                                {
                                    let place = ctx.add(HUD_CONTEXT_HUMANS);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2_2);
                }
            }
        }
        if !ffi::online_is_active(this) && !reference.is_null() {
            *ctx.add(HUD_CONTEXT_HUMANS).cast::<i32>() = 1i32;
        }
        let applied_storage = std::pin::pin!(Storage::<48>::new(None));
        let applied = applied_storage.create(|dst| {
            copy_bytes(ctx, dst, 48);
        });
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, this);
        });
        if *sample.add(SAMPLE_HUMANS).cast::<i32>() != 0i32 {
            if (*sample.add(SAMPLE_BASE).cast::<f32>() >= (0i32 as f32))
                && (*sample.add(SAMPLE_BASE).cast::<f32>()
                    != ffi::value_as_float(ffi::value_at(
                        ffi::value_at(result_2, c_text(c"base")),
                        c_text(c"game_difficulty"),
                    )))
            {
                // The selected preset also controls tutorials and world speed. Only
                // its enemy combat component is held until the next boundary.
                {
                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(ffi::value_at(result_2, c_text(c"base")), c_text(c"name")),
                        tmp_19.create(|dst| {
                            ffi::init_value_9(
                                dst,
                                tmp_18.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"Enemy base "),
                                        tmp_17.create(|dst| {
                                            anonymous_namespace_hud_number(
                                                dst,
                                                *sample.add(SAMPLE_BASE).cast::<f32>() as f64,
                                                2i32,
                                            );
                                        }),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at(
                            ffi::value_at(result_2, c_text(c"base")),
                            c_text(c"game_difficulty"),
                        ),
                        tmp_20.create(|dst| {
                            ffi::init_value_6(dst, *sample.add(SAMPLE_BASE).cast::<f32>() as f64);
                        }),
                    );
                }
            }
            *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>() =
                *sample.add(SAMPLE_HUMANS).cast::<i32>();
            *applied.add(HUD_CONTEXT_BOTS).cast::<i32>() = *sample.add(SAMPLE_BOTS).cast::<i32>();
            *applied.add(HUD_CONTEXT_STATS).cast::<bool>() =
                *sample.add(SAMPLE_STATS).cast::<bool>();
            *applied.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>() =
                *sample.add(SAMPLE_AI).cast::<bool>();
            *applied.add(HUD_CONTEXT_AI_RATE).cast::<i32>() =
                *sample.add(SAMPLE_AI_RATE).cast::<i32>();
            *applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>() =
                *sample.add(SAMPLE_PRESSURE).cast::<f32>() as f64;
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"progression")),
                    c_text(c"applied_pressure"),
                ),
                tmp_21.create(|dst| {
                    ffi::init_value_6(dst, *applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>());
                }),
            );
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"campaign")),
                tmp_22.create(|dst| {
                    ffi::init_value_7(dst, *ctx.add(HUD_CONTEXT_CAMPAIGN).cast::<bool>());
                }),
            );
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::value_at(result_2, c_text(c"party")), c_text(c"humans")),
                tmp_23.create(|dst| {
                    ffi::init_value_4(dst, *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>());
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::value_at(result_2, c_text(c"party")), c_text(c"bots")),
                tmp_24.create(|dst| {
                    ffi::init_value_4(dst, *applied.add(HUD_CONTEXT_BOTS).cast::<i32>());
                }),
            );
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"stats_enabled"),
                ),
                tmp_25.create(|dst| {
                    ffi::init_value_7(dst, *applied.add(HUD_CONTEXT_STATS).cast::<bool>());
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"stats_weight"),
                ),
                tmp_26.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        ffi::campaign_difficulty_effective_party_size(
                            *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>(),
                            *applied.add(HUD_CONTEXT_BOTS).cast::<i32>(),
                        ) as f64,
                    );
                }),
            );
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"count_weight"),
                ),
                tmp_30.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        (crate::math::scalar::maximum::<i32>(
                            1i32,
                            crate::math::scalar::minimum::<i32>(
                                64i32,
                                (applied.add(HUD_CONTEXT_HUMANS)).cast::<i32>().read(),
                            ),
                        ) as f64)
                            + (0.5f64
                                * (crate::math::scalar::minimum::<i32>(
                                    64i32,
                                    (applied.add(HUD_CONTEXT_BOTS)).cast::<i32>().read(),
                                ) as f64)),
                    );
                }),
            );
        }
        {
            let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"ai_humans"),
                ),
                tmp_31.create(|dst| {
                    ffi::init_value_4(dst, *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>());
                }),
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"ai_rate"),
                ),
                tmp_32.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if *applied.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>() {
                            *applied.add(HUD_CONTEXT_AI_RATE).cast::<i32>()
                        } else {
                            0i32
                        },
                    );
                }),
            );
        }
        {
            let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"pending_ai_rate"),
                ),
                tmp_33.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if *ctx.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>() {
                            *ctx.add(HUD_CONTEXT_AI_RATE).cast::<i32>()
                        } else {
                            0i32
                        },
                    );
                }),
            );
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"party")),
                    c_text(c"ai_enabled"),
                ),
                tmp_34.create(|dst| {
                    ffi::init_value_7(dst, *applied.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>());
                }),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"equipment")),
                    c_text(c"armor_enabled"),
                ),
                tmp_36.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        if *sample.add(SAMPLE_HUMANS).cast::<i32>() != 0i32 {
                            *sample.add(SAMPLE_ARMOR).cast::<bool>()
                        } else {
                            master
                                && ffi::string_variant_to_bool(ffi::config_at(
                                    ffi::global_config(),
                                    tmp_35.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"campaign_armor_scaling"),
                                        );
                                    }),
                                ))
                        },
                    );
                }),
            );
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"equipment")),
                    c_text(c"weapons_enabled"),
                ),
                tmp_38.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        if *sample.add(SAMPLE_HUMANS).cast::<i32>() != 0i32 {
                            *sample.add(SAMPLE_WEAPONS).cast::<bool>()
                        } else {
                            master
                                && ffi::string_variant_to_bool(ffi::config_at(
                                    ffi::global_config(),
                                    tmp_37.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"campaign_weapon_scaling"),
                                        );
                                    }),
                                ))
                        },
                    );
                }),
            );
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"equipment")),
                    c_text(c"localized"),
                ),
                tmp_40.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        crate::internal::config::lookup::boolean("armor_localized"),
                    );
                }),
            );
        }
        let mut current: Ptr = NULL;
        let mut next: Ptr = NULL;
        let mut current_distance: f32 = 1E30_f32;
        let mut retained_extras: bool = false;
        if ((scene && ffi::shared_ptr_as_bool(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
            && (*((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_GRAPH))
            .cast::<Ptr>()
                == graph))
            && !(*((ffi::shared_ptr_access_get(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE)))
                .add(CAMPAIGN_DIFFICULTY_STATE_RESET))
            .cast::<bool>())
        {
            let state: Ptr =
                ffi::shared_ptr_access_star(this.add(ONLINE_CAMPAIGN_DIFFICULTY_STATE));
            {
                let range2_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::map_begin_6(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::map_end_9(dst, range2_3);
                });
                while ffi::std_different_12(begin2_3, end2_3) {
                    'body_3: {
                        let entry_2: Ptr = ffi::rb_tree_const_iterator_star_4(begin2_3);
                        {
                            let encounter: Ptr = entry_2.add(PAIR_SECOND_8);
                            {
                                let range3: Ptr = encounter.add(ENCOUNTER_EXTRAS);
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<40>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<40>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let extra: Ptr = view::cursor(begin3);
                                        {
                                            {
                                                let actor_3: Ptr = ffi::anonymous_namespace_actor(
                                                    graph,
                                                    *extra.add(REINFORCEMENT_ACTOR).cast::<i32>(),
                                                );
                                                if !actor_3.is_null() {
                                                    if *actor_3.add(OBJECT_ENABLED).cast::<bool>()
                                                        && ffi::anonymous_namespace_awake(actor_3)
                                                    {
                                                        retained_extras = true;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 40);
                                }
                            }
                            let object_2: Ptr = ffi::scene_graph_get_object_from_id(
                                graph,
                                *encounter.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                            );
                            if (object_2.is_null()
                                || ((ffi::object_get_type(object_2) as i32)
                                    != (HOTSPOT_OBJECT as i32)))
                                || view::elements::<4>(encounter.add(ENCOUNTER_ORIGINALS))
                                    .is_empty()
                            {
                                break 'body_3;
                            }
                            let progress: i32 = {
                                let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::hotspot_as_get_int_var(
                                    object_2,
                                    tmp_41.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progress"));
                                    }),
                                )
                            };
                            if progress != *encounter.add(ENCOUNTER_GOAL).cast::<i32>() {
                                break 'body_3;
                            }
                            let mut nearest: f32 = 1E30_f32;
                            {
                                let range3_2: Ptr = encounter.add(ENCOUNTER_ORIGINALS);
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let id: i32 = *view::cursor(begin3_2).cast::<i32>();
                                        {
                                            {
                                                let actor_4: Ptr =
                                                    ffi::anonymous_namespace_actor(graph, id);
                                                if !actor_4.is_null() {
                                                    {
                                                        let tmp_42 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        let tmp_43 =
                                                            std::pin::pin!(Storage::<4>::new(None));
                                                        nearest = *(ffi::std_min(
                                                            (&raw mut nearest).cast::<u8>(),
                                                             if !reference.is_null() {
                                                                tmp_42.put(view::Components::<3>::load(reference.add(MOVEMENT_OBJECT_POSITION)).sub(view::Components::<3>::load(actor_4.add(MOVEMENT_OBJECT_POSITION))).length_squared())
                                                            } else {tmp_43.put(0.0f32)}
                                                        )).cast::<f32>();
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 4);
                                }
                            }
                            if current.is_null() || (nearest < current_distance) {
                                current = encounter;
                                current_distance = nearest;
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next_4(begin2_3);
                }
            }
            let mut preview_hotspot: i32 = if !current.is_null() {
                *current.add(ENCOUNTER_HOTSPOT).cast::<i32>()
            } else {
                1i32.wrapping_neg()
            };
            let mut ambiguous: bool = false;
            if current.is_null() {
                {
                    let range3_3: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                    let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_3 = begin3_3_storage.create(|dst| {
                        ffi::map_begin_6(dst, range3_3);
                    });
                    let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_3 = end3_3_storage.create(|dst| {
                        ffi::map_end_9(dst, range3_3);
                    });
                    while ffi::std_different_12(begin3_3, end3_3) {
                        'body_6: {
                            let entry_3: Ptr = ffi::rb_tree_const_iterator_star_4(begin3_3);
                            {
                                let encounter_2: Ptr = entry_3.add(PAIR_SECOND_8);
                                let object_3: Ptr = ffi::scene_graph_get_object_from_id(
                                    graph,
                                    *encounter_2.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                                );
                                if {
                                    let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ((object_3.is_null()
                                        || ((ffi::object_get_type(object_3) as i32)
                                            != (HOTSPOT_OBJECT as i32)))
                                        || view::elements::<4>(
                                            encounter_2.add(ENCOUNTER_ORIGINALS),
                                        )
                                        .is_empty())
                                        || (*encounter_2.add(ENCOUNTER_GOAL).cast::<i32>()
                                            <= ffi::hotspot_as_get_int_var(
                                                object_3,
                                                tmp_44.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"progress"),
                                                    );
                                                }),
                                            ))
                                } {
                                    break 'body_6;
                                }
                                if preview_hotspot < 0i32 {
                                    preview_hotspot =
                                        *encounter_2.add(ENCOUNTER_HOTSPOT).cast::<i32>();
                                } else {
                                    if preview_hotspot
                                        != *encounter_2.add(ENCOUNTER_HOTSPOT).cast::<i32>()
                                    {
                                        ambiguous = true;
                                    }
                                }
                            }
                        }
                        ffi::rb_tree_const_iterator_next_4(begin3_3);
                    }
                }
            }
            // Authored hotspot goal order is meaningful; IDs of unrelated
            // hotspots are not. Restrict a known preview to the current hotspot.
            {
                let range2_4: Ptr = state.add(CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    ffi::map_begin_6(dst, range2_4);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    ffi::map_end_9(dst, range2_4);
                });
                while ffi::std_different_12(begin2_4, end2_4) {
                    'body_7: {
                        let entry_4: Ptr = ffi::rb_tree_const_iterator_star_4(begin2_4);
                        {
                            let encounter_3: Ptr = entry_4.add(PAIR_SECOND_8);
                            let object_4: Ptr = ffi::scene_graph_get_object_from_id(
                                graph,
                                *encounter_3.add(ENCOUNTER_HOTSPOT).cast::<i32>(),
                            );
                            if (((object_4.is_null()
                                || ((ffi::object_get_type(object_4) as i32)
                                    != (HOTSPOT_OBJECT as i32)))
                                || view::elements::<4>(encounter_3.add(ENCOUNTER_ORIGINALS))
                                    .is_empty())
                                || ambiguous)
                                || (preview_hotspot
                                    != *encounter_3.add(ENCOUNTER_HOTSPOT).cast::<i32>())
                            {
                                break 'body_7;
                            }
                            let progress_2: i32 = {
                                let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::hotspot_as_get_int_var(
                                    object_4,
                                    tmp_45.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progress"));
                                    }),
                                )
                            };
                            if *encounter_3.add(ENCOUNTER_GOAL).cast::<i32>() <= progress_2 {
                                break 'body_7;
                            }
                            if next.is_null()
                                || (*encounter_3.add(ENCOUNTER_GOAL).cast::<i32>()
                                    < *next.add(ENCOUNTER_GOAL).cast::<i32>())
                            {
                                next = encounter_3;
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next_4(begin2_4);
                }
            }
        }
        let nearby_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let nearby = nearby_storage.create(|dst| {
            ffi::init_vector_10(dst);
        });
        let mut eligible_npcs: bool = false;
        let mut retained_factors: bool = false;
        if scene {
            {
                let range2_5: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).first);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).last);
                });
                while view::cursor(begin2_5) != view::cursor(end2_5) {
                    'body_8: {
                        let object_5: Ptr = *view::cursor(begin2_5).cast::<Ptr>();
                        {
                            let mut actor_5: Ptr = object_5;
                            if {
                                let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (*actor_5.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() || (ffi::online_is_player_character(this, ffi::object_get_id(actor_5)) && !(ffi::anonymous_namespace_lobby_bot(this, ffi::object_get_id(actor_5))))) || !(ffi::movement_object_has_function(
                                    actor_5,
                                     tmp_46.create(|dst|{
                                        ffi::init_basic_string(
                                            dst,
                                             c_text(c"void SetCampaignScaling(float, float, float, float)")
                                        );
                                    })
                                ))
                            } {
                                break 'body_8;
                            }
                            let hostile: bool = if ffi::online_is_active(this) {
                                ffi::anonymous_namespace_hostile(this, graph, actor_5)
                            } else {
                                !reference.is_null()
                                    && !ffi::movement_object_as_on_same_team(actor_5, reference)
                            };
                            if hostile {
                                eligible_npcs = true;
                                if (*actor_5.add(OBJECT_ENABLED).cast::<bool>()
                                    && ffi::anonymous_namespace_awake(actor_5))
                                    && (reference.is_null()
                                        || (view::Components::<3>::load(
                                            actor_5.add(MOVEMENT_OBJECT_POSITION),
                                        )
                                        .sub(view::Components::<3>::load(
                                            reference.add(MOVEMENT_OBJECT_POSITION),
                                        ))
                                        .length_squared()
                                            < (55.0f32 * 55.0f32)))
                                {
                                    ffi::vector_push_back_8(
                                        nearby,
                                        (&raw mut actor_5).cast::<u8>(),
                                    );
                                }
                            }
                            if *actor_5.add(OBJECT_ENABLED).cast::<bool>()
                                && ffi::anonymous_namespace_awake(actor_5)
                            {
                                let factors_storage = std::pin::pin!(Storage::<16>::new(None));
                                let factors = factors_storage.create(|dst| {
                                    ffi::anonymous_namespace_installed_hud_factors(dst, actor_5);
                                });
                                {
                                    let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    retained_factors = (((retained_factors
                                        || (ffi::std_fabs(
                                            *(factors.wrapping_add(
                                                ((0i32 as u64) as usize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                                - 1_f32,
                                        ) > 1E-4_f32))
                                        || (ffi::std_fabs(
                                            *(factors.wrapping_add(
                                                ((1i32 as u64) as usize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                                - 1_f32,
                                        ) > 1E-4_f32))
                                        || (*(factors.wrapping_add(
                                            ((3i32 as u64) as usize).wrapping_mul(4),
                                        ))
                                        .cast::<f32>()
                                            > 1E-4_f32))
                                        || (ffi::movement_object_as_has_var(
                                            actor_5,
                                            tmp_47.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"campaign_armor_regions"),
                                                );
                                            }),
                                        ) && (ffi::movement_object_as_get_int_var(
                                            actor_5,
                                            tmp_48.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"campaign_armor_regions"),
                                                );
                                            }),
                                        ) != 0i32));
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_5, 8);
                }
            }
        }
        {
            let tmp_49 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"current")),
                tmp_49.create(|dst| {
                    anonymous_namespace_hud_profile(dst, applied, current, false, nearby);
                }),
            );
        }
        {
            let tmp_50 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
            let tmp_51 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"next")),
                tmp_51.create(|dst| {
                    anonymous_namespace_hud_profile(
                        dst,
                        ctx,
                        next,
                        true,
                        tmp_50.create(|dst| {
                            ffi::init_vector_10(dst);
                        }),
                    );
                }),
            );
        }
        let arena: bool =
            ffi::std_equal(ffi::online_lobby_mode(this), c_text(c"com-wolfire-arena"))
                || ffi::std_equal(
                    ffi::online_lobby_campaign(this),
                    c_text(c"com-wolfire-arena"),
                );
        let rates: Ptr = ffi::value_at(
            ffi::value_at(result_2, c_text(c"progression")),
            c_text(c"rates"),
        );
        let completion_rate: i32 = if ffi::value_as_bool(ffi::value_at(
            ffi::value_at(result_2, c_text(c"progression")),
            c_text(c"completion_supported"),
        )) {
            ffi::value_as_int(ffi::value_at_2(rates, c_text(c"completion")))
        } else {
            0i32
        };
        let performance_mode: i32 = ffi::value_as_int(ffi::value_at(
            ffi::value_at(
                ffi::value_at(result_2, c_text(c"progression")),
                c_text(c"performance"),
            ),
            c_text(c"mode"),
        ));
        let performance_rate: i32 = ffi::value_as_int(ffi::value_at(
            ffi::value_at(
                ffi::value_at(result_2, c_text(c"progression")),
                c_text(c"performance"),
            ),
            c_text(c"rate"),
        ));
        let growth: bool = master
            && (((ffi::value_as_int(ffi::value_at_2(rates, c_text(c"time"))) != 0i32)
                || ((performance_mode != 0i32) && (performance_rate != 0i32)))
                || (completion_rate != 0i32));
        let party_stats: bool = *applied.add(HUD_CONTEXT_STATS).cast::<bool>()
            && ((*applied.add(HUD_CONTEXT_HUMANS).cast::<i32>() > 1i32)
                || (*applied.add(HUD_CONTEXT_BOTS).cast::<i32>() > 0i32));
        let ai: bool = *applied.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>()
            && (ffi::campaign_difficulty_ai_amount(
                *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>(),
                *applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>(),
                *applied.add(HUD_CONTEXT_AI_RATE).cast::<i32>(),
            ) > (0i32 as f32));
        // Both modes schedule new opponents after a gap with no living enemies.
        let schedules_enemies: bool = arena || ffi::online_is_survival_mode(this);
        let scaled: bool = (retained_factors || retained_extras)
            || ((eligible_npcs || schedules_enemies)
                && (((party_stats || ai) || growth)
                    || (*applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>() > 1E-5_f64)));
        {
            let tmp_52 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"scaled_context")),
                tmp_52.create(|dst| {
                    ffi::init_value_7(dst, scaled);
                }),
            );
        }
        {
            let tmp_53 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(result_2, c_text(c"visible")),
                tmp_53.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        (((((authoritative && gameplay) && scaled)
                            && !(ffi::online_is_survival_mode(this)
                                && *((*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                                    .add(LEVEL_SHOWING_RESULTS))
                                .cast::<bool>()))
                            && !ffi::online_coop_cutscene(this))
                            && !ffi::online_remote_cutscene_active(this))
                            && !(ffi::level_dialogue_camera_control(
                                *graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            )),
                    );
                }),
            );
        }
        ffi::value_assign(
            ffi::value_at(
                ffi::value_at(result_2, c_text(c"rating")),
                c_text(c"current"),
            ),
            ffi::value_at(
                ffi::value_at(result_2, c_text(c"current")),
                c_text(c"threat"),
            ),
        );
        ffi::value_assign(
            ffi::value_at(ffi::value_at(result_2, c_text(c"rating")), c_text(c"next")),
            ffi::value_at(ffi::value_at(result_2, c_text(c"next")), c_text(c"threat")),
        );
        {
            let tmp_54 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"rating")),
                    c_text(c"approximate"),
                ),
                tmp_54.create(|dst| {
                    ffi::init_value_7(dst, true);
                }),
            );
        }
        {
            let tmp_55 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::value_at(result_2, c_text(c"rating")), c_text(c"relative_to")),
                 tmp_55.create(|dst|{
                    ffi::init_value_3(
                        dst,
                         c_text(
                            c"Same authored encounter at the selected base preset, without party/progression scaling"
                        )
                    );
                })
            );
        }
        {
            let tmp_56 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(ffi::value_at(result_2, c_text(c"rating")), c_text(c"formula")),
                 tmp_56.create(|dst|{
                    ffi::init_value_3(
                        dst,
                         c_text(
                            c"wave count / authored count * mean(vitality * damage); excludes physical gear, AI, terrain and player enemies"
                        )
                    );
                })
            );
        }
        {
            let tmp_57 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at(
                    ffi::value_at(result_2, c_text(c"rating")),
                    c_text(c"wave_includes_defeated"),
                ),
                tmp_57.create(|dst| {
                    ffi::init_value_7(dst, true);
                }),
            );
        }
        ffi::value_assign(
            ffi::value_at(
                ffi::value_at(result_2, c_text(c"next")),
                c_text(c"preview_basis"),
            ),
            ffi::value_at(
                ffi::value_at(result_2, c_text(c"progression")),
                c_text(c"preview_basis"),
            ),
        );
        if next.is_null() {
            {
                let tmp_58 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_60 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at(ffi::value_at(result_2, c_text(c"next")), c_text(c"preview_basis")),
                     tmp_60.create(|dst|{
                        ffi::init_value_9(
                            dst,
                             tmp_59.create(|dst|{
                                ffi::std_add(
                                    dst,
                                     c_text(c"Regular rabbit reference, not a discovered upcoming wave; "),
                                     tmp_58.create(|dst|{
                                        ffi::value_as_string(
                                            dst,
                                             ffi::value_at(ffi::value_at(result_2, c_text(c"progression")), c_text(c"preview_basis"))
                                        );
                                    })
                                );
                            })
                        );
                    })
                );
            }
        }
        let lines_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let lines = lines_storage.create(|dst| {
            ffi::init_value(dst, ARRAY_VALUE);
        });
        {
            let tmp_61 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_62 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_63 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_64 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_65 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_66 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                lines,
                tmp_66.create(|dst| {
                    ffi::init_value_9(
                        dst,
                        tmp_65.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_64.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_62.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                tmp_61.create(|dst| {
                                                    ffi::value_as_string(
                                                        dst,
                                                        ffi::value_at(
                                                            ffi::value_at(
                                                                result_2,
                                                                c_text(c"base"),
                                                            ),
                                                            c_text(c"name"),
                                                        ),
                                                    );
                                                }),
                                                c_text(c" | Threat ~"),
                                            );
                                        }),
                                        tmp_63.create(|dst| {
                                            anonymous_namespace_hud_number(
                                                dst,
                                                ffi::value_as_double(ffi::value_at(
                                                    ffi::value_at(result_2, c_text(c"current")),
                                                    c_text(c"threat"),
                                                )),
                                                1i32,
                                            );
                                        }),
                                    );
                                }),
                                c_text(c"x base"),
                            );
                        }),
                    );
                }),
            );
        }
        let party_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let party = {
            let tmp_67 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_68 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_69 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_70 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            party_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_70.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_68.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_67.create(|dst| {
                                        ffi::std_to_string(
                                            dst,
                                            *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>(),
                                        );
                                    }),
                                    if *applied.add(HUD_CONTEXT_HUMANS).cast::<i32>() == 1i32 {
                                        c_text(c" human + ")
                                    } else {
                                        c_text(c" humans + ")
                                    },
                                );
                            }),
                            tmp_69.create(|dst| {
                                ffi::std_to_string(
                                    dst,
                                    *applied.add(HUD_CONTEXT_BOTS).cast::<i32>(),
                                );
                            }),
                        );
                    }),
                    if *applied.add(HUD_CONTEXT_BOTS).cast::<i32>() == 1i32 {
                        c_text(c" bot")
                    } else {
                        c_text(c" bots")
                    },
                );
            })
        };
        ffi::basic_string_add_assign(
            party,
            if *applied.add(HUD_CONTEXT_STATS).cast::<bool>() {
                c_text(c" | Party scaling on")
            } else {
                c_text(c" | Party scaling off")
            },
        );
        {
            let tmp_71 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                lines,
                tmp_71.create(|dst| {
                    ffi::init_value_9(dst, party);
                }),
            );
        }
        let live: Ptr = ffi::value_at(result_2, c_text(c"current"));
        let current_line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let current_line = {
            let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_73 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            current_line_storage.create(|dst| {
                ffi::std_add_3(
                    dst,
                    tmp_73.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if ffi::std_equal(
                                tmp_72.create(|dst| {
                                    ffi::value_as_string(
                                        dst,
                                        ffi::value_at_2(live, c_text(c"factor_source")),
                                    );
                                }),
                                c_text(c"reference"),
                            ) {
                                c_text(c"Now est ")
                            } else {
                                if ffi::value_as_bool(ffi::value_at_2(live, c_text(c"boss"))) {
                                    c_text(c"Now boss ")
                                } else {
                                    c_text(c"Now ")
                                }
                            },
                        );
                    }),
                    tmp_74.create(|dst| {
                        anonymous_namespace_hud_mods(dst, live);
                    }),
                );
            })
        };
        if !current.is_null() {
            {
                let tmp_75 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_76 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_77 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    current_line,
                    tmp_77.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_76.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" | +"),
                                    tmp_75.create(|dst| {
                                        ffi::std_to_string(
                                            dst,
                                            ffi::value_as_int(ffi::value_at_2(
                                                live,
                                                c_text(c"extras_spawned"),
                                            )),
                                        );
                                    }),
                                );
                            }),
                            c_text(c" enemies"),
                        );
                    }),
                );
            }
        }
        if ffi::value_as_int(ffi::value_at_2(live, c_text(c"extras_pending"))) > 0i32 {
            {
                let tmp_78 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_79 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_80 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    current_line,
                    tmp_80.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_79.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" ("),
                                    tmp_78.create(|dst| {
                                        ffi::std_to_string(
                                            dst,
                                            ffi::value_as_int(ffi::value_at_2(
                                                live,
                                                c_text(c"extras_pending"),
                                            )),
                                        );
                                    }),
                                );
                            }),
                            c_text(c" pending)"),
                        );
                    }),
                );
            }
        }
        {
            let tmp_81 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_82 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_add_assign_2(
                current_line,
                tmp_82.create(|dst| {
                    ffi::std_add(
                        dst,
                        c_text(c" | "),
                        tmp_81.create(|dst| {
                            anonymous_namespace_hud_gear(dst, live);
                        }),
                    );
                }),
            );
        }
        if ffi::value_as_int(ffi::value_at_2(live, c_text(c"ai_varied_actors"))) > 0i32 {
            {
                let tmp_83 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_84 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_85 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    current_line,
                    tmp_85.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_84.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" AI+"),
                                    tmp_83.create(|dst| {
                                        anonymous_namespace_hud_number(
                                            dst,
                                            ffi::value_as_double(ffi::value_at_2(
                                                ffi::value_at_2(
                                                    ffi::value_at_2(live, c_text(c"factors")),
                                                    c_text(c"ai"),
                                                ),
                                                c_text(c"max"),
                                            )) * 100_f64,
                                            1i32,
                                        );
                                    }),
                                );
                            }),
                            c_text(c"%"),
                        );
                    }),
                );
            }
        }
        {
            let tmp_86 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                lines,
                tmp_86.create(|dst| {
                    ffi::init_value_9(dst, current_line);
                }),
            );
        }
        let next_line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let next_line = next_line_storage.create(|dst| {
            ffi::init_basic_string(
                dst,
                if ffi::online_is_survival_mode(this) {
                    c_text(c"Next wave")
                } else {
                    if arena {
                        c_text(c"Next match")
                    } else {
                        if *ctx.add(HUD_CONTEXT_CAMPAIGN).cast::<bool>() {
                            c_text(c"Next save")
                        } else {
                            c_text(c"Next load")
                        }
                    }
                },
            );
        });
        {
            let tmp_87 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_88 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_89 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_90 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_91 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_92 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_add_assign_2(
                next_line,
                tmp_92.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_90.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_89.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_87.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                if !next.is_null() {
                                                    c_text(c" est ~")
                                                } else {
                                                    c_text(c" est (rabbit) ~")
                                                },
                                            );
                                        }),
                                        tmp_88.create(|dst| {
                                            anonymous_namespace_hud_number(
                                                dst,
                                                ffi::value_as_double(ffi::value_at(
                                                    ffi::value_at(result_2, c_text(c"next")),
                                                    c_text(c"threat"),
                                                )),
                                                1i32,
                                            );
                                        }),
                                    );
                                }),
                                c_text(c"x | "),
                            );
                        }),
                        tmp_91.create(|dst| {
                            anonymous_namespace_hud_mods(
                                dst,
                                ffi::value_at(result_2, c_text(c"next")),
                            );
                        }),
                    );
                }),
            );
        }
        if !next.is_null() {
            {
                let tmp_93 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_94 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_95 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    next_line,
                    tmp_95.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_94.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" | +"),
                                    tmp_93.create(|dst| {
                                        ffi::std_to_string(
                                            dst,
                                            ffi::value_as_int(ffi::value_at(
                                                ffi::value_at(result_2, c_text(c"next")),
                                                c_text(c"extras_expected"),
                                            )),
                                        );
                                    }),
                                );
                            }),
                            c_text(c" enemies"),
                        );
                    }),
                );
            }
        }
        {
            let tmp_96 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                lines,
                tmp_96.create(|dst| {
                    ffi::init_value_9(dst, next_line);
                }),
            );
        }
        let growth_line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let growth_line = growth_line_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let driver_storage = std::pin::pin!(Storage::<8>::new(None));
        let driver = driver_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = growth_line;
            };
        });
        if master {
            {
                let tmp_97 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                online_difficulty_hud_snapshot_driver(
                    driver,
                    tmp_97.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Time"));
                    }),
                    ffi::value_as_int(ffi::value_at_2(rates, c_text(c"time"))),
                );
            }
            {
                let tmp_98 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                online_difficulty_hud_snapshot_driver(
                    driver,
                    tmp_98.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Levels"));
                    }),
                    completion_rate,
                );
            }
            {
                let tmp_99 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                online_difficulty_hud_snapshot_driver(
                    driver,
                    tmp_99.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if performance_mode == 1i32 {
                                c_text(c"On win")
                            } else {
                                if performance_mode == 2i32 {
                                    c_text(c"On loss")
                                } else {
                                    c_text(c"Forced 50/50")
                                }
                            },
                        );
                    }),
                    if performance_mode != 0i32 {
                        performance_rate
                    } else {
                        0i32
                    },
                );
            }
            if *ctx.add(HUD_CONTEXT_AI_ENABLED).cast::<bool>() {
                {
                    let tmp_100 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    online_difficulty_hud_snapshot_driver(
                        driver,
                        tmp_100.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"AI"));
                        }),
                        *ctx.add(HUD_CONTEXT_AI_RATE).cast::<i32>(),
                    );
                }
            }
        }
        {
            let tmp_101 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_102 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_103 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_104 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                lines,
                tmp_104.create(|dst| {
                    ffi::init_value_9(
                        dst,
                        tmp_103.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"Growth: "),
                                if view::characters(growth_line).is_empty() {
                                    tmp_101.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Off"));
                                    })
                                } else {
                                    tmp_102.create(|dst| {
                                        ffi::init_basic_string_2(dst, growth_line);
                                    })
                                },
                            );
                        }),
                    );
                }),
            );
        }
        let progress_3: Ptr = ffi::value_at(result_2, c_text(c"progression"));
        let pressure_line_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let pressure_line = {
            let tmp_105 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_106 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_107 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_108 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            pressure_line_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_108.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_106.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"Applied "),
                                    tmp_105.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            if *applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>()
                                                >= (0i32 as f64)
                                            {
                                                c_text(c"+")
                                            } else {
                                                c_text(c"")
                                            },
                                        );
                                    }),
                                );
                            }),
                            tmp_107.create(|dst| {
                                anonymous_namespace_hud_number(
                                    dst,
                                    *applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>() * 100_f64,
                                    1i32,
                                );
                            }),
                        );
                    }),
                    c_text(c"%"),
                );
            })
        };
        if f64::abs(
            *ctx.add(HUD_CONTEXT_PRESSURE).cast::<f64>()
                - *applied.add(HUD_CONTEXT_PRESSURE).cast::<f64>(),
        ) >= 5E-4_f64
        {
            {
                let tmp_109 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_110 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_111 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_112 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_113 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    pressure_line,
                    tmp_113.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_112.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_110.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c" | Pending "),
                                            tmp_109.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    if *ctx.add(HUD_CONTEXT_PRESSURE).cast::<f64>()
                                                        >= (0i32 as f64)
                                                    {
                                                        c_text(c"+")
                                                    } else {
                                                        c_text(c"")
                                                    },
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_111.create(|dst| {
                                        anonymous_namespace_hud_number(
                                            dst,
                                            *ctx.add(HUD_CONTEXT_PRESSURE).cast::<f64>() * 100_f64,
                                            1i32,
                                        );
                                    }),
                                );
                            }),
                            c_text(c"%"),
                        );
                    }),
                );
            }
        }
        if ffi::value_as_bool(ffi::value_at_2(progress_3, c_text(c"win_pending"))) {
            {
                let tmp_114 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_115 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_116 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_117 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_118 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    pressure_line,
                    tmp_118.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_117.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_115.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c" -> "),
                                            tmp_114.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    if *ctx
                                                        .add(HUD_CONTEXT_NEXT_PRESSURE)
                                                        .cast::<f64>()
                                                        >= (0i32 as f64)
                                                    {
                                                        c_text(c"+")
                                                    } else {
                                                        c_text(c"")
                                                    },
                                                );
                                            }),
                                        );
                                    }),
                                    tmp_116.create(|dst| {
                                        anonymous_namespace_hud_number(
                                            dst,
                                            *ctx.add(HUD_CONTEXT_NEXT_PRESSURE).cast::<f64>()
                                                * 100_f64,
                                            1i32,
                                        );
                                    }),
                                );
                            }),
                            c_text(c"% on win"),
                        );
                    }),
                );
            }
        }
        if ffi::value_as_double(ffi::value_at_2(progress_3, c_text(c"encounter_relief")))
            > (0i32 as f64)
        {
            {
                let tmp_119 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_120 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_121 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    pressure_line,
                    tmp_121.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_120.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" | Retry relief "),
                                    tmp_119.create(|dst| {
                                        anonymous_namespace_hud_number(
                                            dst,
                                            ffi::value_as_double(ffi::value_at_2(
                                                progress_3,
                                                c_text(c"encounter_relief"),
                                            )) * 100_f64,
                                            1i32,
                                        );
                                    }),
                                );
                            }),
                            c_text(c"%"),
                        );
                    }),
                );
            }
        } else {
            {
                let tmp_122 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_123 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_124 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign_2(
                    pressure_line,
                    tmp_124.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_123.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c" | "),
                                    tmp_122.create(|dst| {
                                        ffi::std_to_string(
                                            dst,
                                            (ffi::value_as_double(ffi::value_at_2(
                                                progress_3,
                                                c_text(c"active_seconds"),
                                            )) / 60_f64)
                                                as i32,
                                        );
                                    }),
                                );
                            }),
                            c_text(c"m active"),
                        );
                    }),
                );
            }
        }
        {
            let tmp_125 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_append(
                lines,
                tmp_125.create(|dst| {
                    ffi::init_value_9(dst, pressure_line);
                }),
            );
        }
        ffi::value_assign(ffi::value_at(result_2, c_text(c"lines")), lines);
        {
            let tmp_127 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                cache.add(DIFFICULTY_HUD_STATE_PAYLOAD),
                tmp_127.create(|dst| {
                    ffi::fast_writer_write(dst, result_2);
                }),
            );
        }
        ffi::init_basic_string_2(output, cache.add(DIFFICULTY_HUD_STATE_PAYLOAD));
        output
    }
}
pub(crate) unsafe extern "C" fn online_difficulty_hud_snapshot_driver(
    environment: Ptr,
    label: Ptr,
    rate: i32,
) {
    unsafe {
        let growth_line = *environment.add(0).cast::<Ptr>();
        {
            if rate != 0i32 {
                if !view::characters(growth_line).is_empty() {
                    ffi::basic_string_add_assign(growth_line, c_text(c" | "));
                }
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign_2(
                        growth_line,
                        tmp_2.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp.create(|dst| {
                                    ffi::std_add_4(dst, label, c_text(c" "));
                                }),
                                ffi::anonymous_namespace_hud_rate(rate),
                            );
                        }),
                    );
                }
            }
        }
    }
}

// Online::AuthoredArmorRegions
pub(crate) unsafe extern "C" fn online_authored_armor_regions(_this: Ptr, avatar: i32) -> i32 {
    unsafe {
        let actor: Ptr = ffi::anonymous_namespace_actor(
            ffi::engine_get_scene_graph(ffi::engine_instance()),
            avatar,
        );
        if actor.is_null() || ffi::movement_object_rigged_object(actor).is_null() {
            return 0i32;
        }
        let mut mask: i32 = ffi::anonymous_namespace_worn_item_regions(actor);
        {
            let range1: Ptr = ffi::movement_object_rigged_object(actor).add(RIGGED_OBJECT_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<312>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<312>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        mask = mask
                            | ffi::anonymous_namespace_authored_piece_regions_2(
                                actor,
                                *child.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>(),
                                child,
                            );
                    }
                }
                view::advance_cursor(begin1, 312);
            }
        }
        mask
    }
}

// Online::WornArmorCoverage
pub(crate) unsafe extern "C" fn online_worn_armor_coverage(
    output: Ptr,
    _this: Ptr,
    avatar: i32,
) -> Ptr {
    unsafe {
        let actor: Ptr = ffi::anonymous_namespace_actor(
            ffi::engine_get_scene_graph(ffi::engine_instance()),
            avatar,
        );
        let pieces_storage = std::pin::pin!(Storage::<36>::new(None));
        let pieces = pieces_storage.create(|dst| {
            zero_bytes(dst, 36);
        });
        if actor.is_null() || ffi::movement_object_rigged_object(actor).is_null() {
            copy_bytes(pieces, output, 36);
            return output;
        }
        ffi::anonymous_namespace_worn_item_regions_2(actor, pieces);
        {
            let range1: Ptr = ffi::movement_object_rigged_object(actor).add(RIGGED_OBJECT_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<312>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<312>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let attachment: Ptr = view::cursor(begin1);
                    {
                        ffi::anonymous_namespace_authored_piece_regions_3(
                            actor,
                            *attachment.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>(),
                            attachment,
                            0i32,
                            pieces,
                        );
                    }
                }
                view::advance_cursor(begin1, 312);
            }
        }
        copy_bytes(pieces, output, 36);
        output
    }
}

// Online::WornArmorRating
pub(crate) unsafe extern "C" fn online_worn_armor_rating(this: Ptr, avatar: i32) -> f32 {
    unsafe {
        let actor: Ptr = ffi::anonymous_namespace_actor(
            ffi::engine_get_scene_graph(ffi::engine_instance()),
            avatar,
        );
        if actor.is_null() || ffi::movement_object_rigged_object(actor).is_null() {
            return 0i32 as f32;
        }
        let pieces_storage = std::pin::pin!(Storage::<36>::new(None));
        let pieces = pieces_storage.create(|dst| {
            ffi::online_worn_armor_coverage(dst, this, avatar);
        });
        let rating: f32 = ffi::armor_protection_rating(pieces);
        // A legacy actor may declare metal armor without any recognizable mesh.
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ((rating == (0i32 as f32))
                && ffi::movement_object_as_has_var(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"g_wearing_metal_armor"));
                    }),
                ))
                && ffi::movement_object_as_get_bool_var(
                    actor,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"g_wearing_metal_armor"));
                    }),
                )
            {
                0.36_f32
            } else {
                rating
            }
        }
    }
}

// (anonymous namespace)::OwnedWeapon
pub(crate) unsafe extern "C" fn anonymous_namespace_owned_weapon(graph: Ptr, entry: Ptr) -> Ptr {
    unsafe {
        if (*entry.add(WEAPON_ITEM).cast::<i32>() < 0i32)
            || !(ffi::scene_graph_does_object_with_id_exist(
                graph,
                *entry.add(WEAPON_ITEM).cast::<i32>(),
            ))
        {
            return NULL;
        }
        let item: Ptr =
            ffi::scene_graph_get_object_from_id(graph, *entry.add(WEAPON_ITEM).cast::<i32>());
        let params: Ptr = ffi::object_get_script_params(item);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ((((ffi::object_get_type(item) as i32) == (ITEM_OBJECT as i32))
                && ffi::std_equal_8(item.add(OBJECT_OBJ_FILE), entry.add(WEAPON_PATH)))
                && ffi::script_params_has_param(
                    params,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Progression Issued Weapon"));
                    }),
                ))
                && (ffi::script_params_as_get_int(
                    params,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Progression Issued Weapon"));
                    }),
                ) == *entry.add(WEAPON_ISSUING_AVATAR).cast::<i32>())
            {
                item
            } else {
                NULL
            }
        }
    }
}

// (anonymous namespace)::EquipAtSocket
pub(crate) unsafe extern "C" fn anonymous_namespace_equip_at_socket(
    online: Ptr,
    actor: Ptr,
    item: Ptr,
    slot_2: Ptr,
    already_carried: bool,
) {
    unsafe {
        let id: i32 = ffi::object_get_id(item);
        if already_carried {
            ffi::movement_object_network_detach_item(actor, id);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_execute(
                    actor,
                    tmp_3.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"NotifyItemDetach("),
                                    tmp.create(|dst| {
                                        ffi::std_to_string(dst, id);
                                    }),
                                );
                            }),
                            c_text(c");"),
                        );
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send_10(
                    online,
                    ffi::object_get_id(actor),
                    id,
                    0i32,
                    false,
                    false,
                    NULL,
                    tmp_4.create(|dst| {
                        (view::Components::<3>::splat(1_f32)).store(dst);
                    }),
                    0i32,
                    true,
                );
            }
        }
        ffi::object_set_translation(item, actor.add(MOVEMENT_OBJECT_POSITION));
        ffi::object_set_parent(item, actor);
        ffi::movement_object_attach_item_to_slot(
            actor,
            id,
            *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>(),
            *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>(),
        );
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_execute(
                actor,
                tmp_12.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_11.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_10.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_9.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_7.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        tmp_6.create(|dst| {
                                                            ffi::std_add(
                                                                dst,
                                                                c_text(c"HandleEditorAttachment("),
                                                                tmp_5.create(|dst| {
                                                                    ffi::std_to_string(dst, id);
                                                                }),
                                                            );
                                                        }),
                                                        c_text(c","),
                                                    );
                                                }),
                                                tmp_8.create(|dst| {
                                                    ffi::std_to_string(
                                                        dst,
                                                        *slot_2
                                                            .add(ATTACHMENT_SLOT_TYPE)
                                                            .cast::<u32>()
                                                            as i32,
                                                    );
                                                }),
                                            );
                                        }),
                                        c_text(c","),
                                    );
                                }),
                                if *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>() {
                                    c_text(c"true")
                                } else {
                                    c_text(c"false")
                                },
                            );
                        }),
                        c_text(c");"),
                    );
                }),
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_7(
                online,
                ffi::object_get_id(actor),
                id,
                *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>(),
                true,
                *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>(),
                NULL,
                tmp_13.create(|dst| {
                    (view::Components::<3>::splat(1_f32)).store(dst);
                }),
                0i32,
                true,
            );
        }
    }
}

// (anonymous namespace)::PrepareProgressionWeapons
pub(crate) unsafe extern "C" fn anonymous_namespace_prepare_progression_weapons(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
    build: Ptr,
    seat: Ptr,
) {
    unsafe {
        if *seat.add(SEAT_PREPARED).cast::<bool>() {
            return;
        }
        *seat.add(SEAT_PREPARED).cast::<bool>() = true;
        if !ffi::online_is_campaign_play_mode(online)
            && ffi::std_different_11(ffi::online_lobby_mode(online), c_text(c"com-wolfire-arena"))
        {
            return;
        }
        let mut main: bool = false;
        let mut off: bool = false;
        let reserved_hands_storage = std::pin::pin!(Storage::<2>::new(None));
        let reserved_hands = reserved_hands_storage.create(|dst| {
            zero_bytes(dst, 2);
        });
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let category: Ptr = ffi::weapon_categories_find(
                            (build
                                .add(BUILD_WEAPONS)
                                .wrapping_add(((i as u64) as usize).wrapping_mul(40)))
                            .add(ASSIGNED_WEAPON_CATEGORY),
                        );
                        if !category.is_null() {
                            *(if *category.add(CATEGORY_OFFHAND).cast::<bool>() {
                                (&raw mut off).cast::<u8>()
                            } else {
                                (&raw mut main).cast::<u8>()
                            })
                            .cast::<bool>() = true;
                            if i < 2i32 {
                                *(reserved_hands
                                    .wrapping_add(((i as u64) as usize).wrapping_mul(1)))
                                .cast::<bool>() = true;
                                if *category.add(CATEGORY_GRIP_HANDS).cast::<i32>() == 2i32 {
                                    *(reserved_hands.wrapping_add(
                                        ((1i32.wrapping_sub(i) as u64) as usize).wrapping_mul(1),
                                    ))
                                    .cast::<bool>() = true;
                                }
                            }
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if !main && !off {
            return;
        }
        let kept_daggers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
        let kept_daggers = kept_daggers_storage.create(|dst| {
            ffi::init_vector_12(dst);
        });
        let seen_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let seen = seen_storage.create(|dst| {
            ffi::init_set(dst);
        });
        let starting_items_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let starting_items = starting_items_storage.create(|dst| {
            ffi::init_vector_8(dst);
        });
        {
            let mut slot_2: i32 = 0i32;
            while slot_2 < 4i32 {
                {
                    let mut id: i32 = {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_as_get_array_int_var(
                            actor,
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"weapon_slots"));
                            }),
                            slot_2,
                        )
                    };
                    if {
                        let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                        (id >= 0i32)
                            && *((tmp_2.create(|dst| {
                                ffi::set_insert_2(dst, seen, (&raw mut id).cast::<u8>());
                            }))
                            .add(PAIR_SECOND_5))
                            .cast::<bool>()
                    } {
                        ffi::vector_push_back_5(starting_items, (&raw mut id).cast::<u8>());
                    }
                }
                slot_2 = slot_2.wrapping_add(1i32);
            }
        }
        // A reset can restore two editor links to one script slot before its
        // callbacks settle. Replace their physical attachments too, so an
        // unselected starter cannot remain drawn beside the selected weapon.
        {
            let range1: Ptr = ffi::movement_object_rigged_object(actor)
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let attached: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let item: Ptr = ffi::item_object_script_reader_get_attached(
                            attached.add(ATTACHED_ITEM_ITEM),
                        );
                        if {
                            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            !item.is_null()
                                && *((tmp_4.create(|dst| {
                                    ffi::set_insert(dst, seen, tmp_3.put(ffi::object_get_id(item)));
                                }))
                                .add(PAIR_SECOND_5))
                                .cast::<bool>()
                        } {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_6(
                                    starting_items,
                                    tmp_5.put(ffi::object_get_id(item)),
                                );
                            }
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        {
            let range1_2: Ptr = starting_items;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                'body_4: {
                    let id_2: i32 = *view::cursor(begin1_2).cast::<i32>();
                    {
                        let object: Ptr = if id_2 >= 0i32 {
                            ffi::scene_graph_get_object_from_id(graph, id_2)
                        } else {
                            NULL
                        };
                        if {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (object.is_null()
                                || ((ffi::object_get_type(object) as i32) != (ITEM_OBJECT as i32)))
                                || ffi::script_params_has_param(
                                    ffi::object_get_script_params(object),
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"Progression Issued Weapon"),
                                        );
                                    }),
                                )
                        } {
                            break 'body_4;
                        }
                        let mut item_2: Ptr = object;
                        let asset: Ptr = ffi::item_object_item_ref(item_2);
                        if !ffi::asset_ref_valid_4(asset)
                            || ((ffi::item_get_item_type(ffi::asset_ref_get_4(asset)) as i32)
                                != (WEAPON as i32))
                        {
                            break 'body_4;
                        }
                        let mut dagger: bool = ffi::std_equal(
                            ffi::item_get_label(ffi::asset_ref_get_4(asset)),
                            c_text(c"knife"),
                        );
                        {
                            let category_2: Ptr =
                                ffi::weapon_categories_for_item(object.add(OBJECT_OBJ_FILE));
                            if !category_2.is_null() {
                                dagger = *category_2.add(CATEGORY_OFFHAND).cast::<bool>();
                            }
                        }
                        // A bought large weapon replaces the supplied large weapon. A bought
                        // dagger supplements one supplied dagger, except with a chosen large
                        // weapon: that pair is the complete selected loadout.
                        let replace: bool = if dagger {
                            off && (main || !(view::elements::<8>(kept_daggers).is_empty()))
                        } else {
                            main
                        };
                        if dagger && !replace {
                            ffi::vector_push_back_9(kept_daggers, (&raw mut item_2).cast::<u8>());
                        }
                        if !replace {
                            break 'body_4;
                        }
                        {
                            let tmp_7 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_weapon)));
                            ffi::vector_push_back_10(
                                seat.add(SEAT_REPLACED),
                                tmp_7.create(|dst| {
                                    {
                                        zero_bytes(dst, 40);
                                        *dst.add(WEAPON_ITEM).cast::<i32>() = id_2;
                                        *dst.add(WEAPON_ISSUING_AVATAR).cast::<i32>() =
                                            ffi::object_get_id(actor);
                                        ffi::init_basic_string_2(
                                            dst.add(WEAPON_PATH),
                                            object.add(OBJECT_OBJ_FILE),
                                        );
                                    };
                                }),
                            );
                        }
                        {
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::script_params_as_set_int(
                                ffi::object_get_script_params(object),
                                tmp_8.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Progression Replaced Weapon"),
                                    );
                                }),
                                ffi::object_get_id(actor),
                            );
                        }
                        ffi::movement_object_network_detach_item(actor, id_2);
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_execute(
                                actor,
                                tmp_11.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_10.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                c_text(c"NotifyItemDetach("),
                                                tmp_9.create(|dst| {
                                                    ffi::std_to_string(dst, id_2);
                                                }),
                                            );
                                        }),
                                        c_text(c");"),
                                    );
                                }),
                            );
                        }
                        ffi::object_set_parent(object, NULL);
                        ffi::object_set_enabled(object, false);
                        {
                            let tmp_12 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::item_object_set_physics_transform(
                                item_2,
                                tmp_12.create(|dst| {
                                    ffi::item_object_get_physics_transform(dst, item_2);
                                }),
                            );
                        }
                        {
                            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::online_send_10(
                                online,
                                ffi::object_get_id(actor),
                                id_2,
                                0i32,
                                false,
                                false,
                                NULL,
                                tmp_13.create(|dst| {
                                    (view::Components::<3>::splat(1_f32)).store(dst);
                                }),
                                0i32,
                                true,
                            );
                        }
                        ffi::online_send_3(online, id_2, false);
                    }
                }
                view::advance_cursor(begin1_2, 4);
            }
        }
        // Some rounds supply a dagger in a grip. Keep that starter on a spare
        // belt when a selected weapon needs its hand at deployment.
        {
            let range1_3: Ptr = kept_daggers;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                'body_5: {
                    let starter: Ptr = *view::cursor(begin1_3).cast::<Ptr>();
                    {
                        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
                        let inventory = inventory_storage.create(|dst| {
                            ffi::init_weapon_inventory(dst, graph, actor);
                        });
                        if !(*(reserved_hands
                            .wrapping_add(((0i32 as u64) as usize).wrapping_mul(1)))
                        .cast::<bool>()
                            && (*(inventory
                                .add(WEAPON_INVENTORY_SLOTS)
                                .wrapping_add(((0i32 as u64) as usize).wrapping_mul(8)))
                            .cast::<Ptr>()
                                == starter))
                            && !(*(reserved_hands
                                .wrapping_add(((1i32 as u64) as usize).wrapping_mul(1)))
                            .cast::<bool>()
                                && (*(inventory
                                    .add(WEAPON_INVENTORY_SLOTS)
                                    .wrapping_add(((1i32 as u64) as usize).wrapping_mul(8)))
                                .cast::<Ptr>()
                                    == starter))
                        {
                            break 'body_5;
                        }
                        {
                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                            let range2: Ptr = tmp_15.create(|dst| {
                                {
                                    let items = tmp_14.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<i32>() = 2i32;
                                            *dst.add(4).cast::<i32>() = 3i32;
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 2;
                                };
                            });
                            let mut begin2: Ptr = ffi::initializer_list_begin(range2);
                            let end2: Ptr = ffi::initializer_list_end(range2);
                            'cycle_6: while begin2 != end2 {
                                {
                                    let belt: i32 = *begin2.cast::<i32>();
                                    {
                                        let destination_storage = std::pin::pin!(
                                            Storage::<40>::new(Some(ffi::drop_attachment_slot))
                                        );
                                        let destination = destination_storage.create(|dst| {
                                            ffi::init_attachment_slot(dst);
                                        });
                                        if (view::characters(
                                            (build.add(BUILD_WEAPONS).wrapping_add(
                                                ((belt as u64) as usize).wrapping_mul(40),
                                            ))
                                            .add(ASSIGNED_WEAPON_CATEGORY),
                                        )
                                        .is_empty()
                                            && ffi::weapon_inventory_can_place(
                                                inventory,
                                                belt,
                                                ffi::item_object_item_ref(starter),
                                            ))
                                            && ffi::weapon_inventory_socket_for(
                                                actor,
                                                ffi::item_object_item_ref(starter),
                                                belt,
                                                destination,
                                            )
                                        {
                                            ffi::anonymous_namespace_equip_at_socket(
                                                online,
                                                actor,
                                                starter,
                                                destination,
                                                true,
                                            );
                                            break 'cycle_6;
                                        }
                                    }
                                }
                                begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
    }
}

// (anonymous namespace)::IssueProgressionWeapon
pub(crate) unsafe extern "C" fn anonymous_namespace_issue_progression_weapon(
    online: Ptr,
    graph: Ptr,
    mut actor: Ptr,
    build: Ptr,
    socket: i32,
    member: Ptr,
    state: Ptr,
    allow_alternative: bool,
) -> bool {
    unsafe {
        let assigned: Ptr = build
            .add(BUILD_WEAPONS)
            .wrapping_add(((socket as u64) as usize).wrapping_mul(40));
        let category: Ptr = ffi::weapon_categories_find(assigned.add(ASSIGNED_WEAPON_CATEGORY));
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (category.is_null() || !(*category.add(CATEGORY_SHOP).cast::<bool>()))
                || ffi::std_equal(
                    ffi::character_script_getter_get_tag(
                        actor.add(MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"species"));
                        }),
                    ),
                    c_text(c"wolf"),
                )
        } {
            return false;
        }
        let tmp_2 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
        let tracked: Ptr = ffi::map_at_7(
            state.add(PROGRESSION_EQUIPMENT_STATE_PURCHASES),
            tmp_2.create(|dst| {
                ffi::init_pair_5(
                    dst,
                    assigned.add(ASSIGNED_WEAPON_PURCHASE),
                    assigned.add(ASSIGNED_WEAPON_CATEGORY),
                );
            }),
        );
        let mut item: Ptr = ffi::anonymous_namespace_owned_weapon(graph, tracked);
        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
        let inventory = inventory_storage.create(|dst| {
            ffi::init_weapon_inventory(dst, graph, actor);
        });
        let carried: bool =
            !item.is_null() && (ffi::item_object_held_by_whom(item) == ffi::object_get_id(actor));
        if carried {
            if *(inventory
                .add(WEAPON_INVENTORY_SLOTS)
                .wrapping_add(((socket as u64) as usize).wrapping_mul(8)))
            .cast::<Ptr>()
                == item
            {
                return true;
            }
            // Moving this purchase to another socket releases its original grip.
            {
                let range2: Ptr = inventory.add(WEAPON_INVENTORY_SLOTS);
                let mut begin2: Ptr = range2;
                let end2: Ptr = ffi::array_end_2(range2);
                while begin2 != end2 {
                    {
                        let slot_2: Ptr = begin2;
                        {
                            if *slot_2.cast::<Ptr>() == item {
                                *slot_2.cast::<Ptr>() = NULL;
                            }
                        }
                    }
                    begin2 = begin2.wrapping_offset((1i32 as isize) * 8);
                }
            }
        } else {
            if !item.is_null() {
                let existing: Ptr = item;
                // A captured or impaled purchase still exists. Survival considers it
                // again at the next battery break, after its holder has dropped it.
                if (ffi::item_object_held_by_whom(existing) >= 0i32)
                    || (ffi::item_object_stuck_in_whom(existing) >= 0i32)
                {
                    return ffi::online_is_survival_mode(online);
                }
            }
        }
        // Cosmetics are chosen only when creating a physical item. A recovered
        // purchase keeps the same skin even if its owner switched profiles.
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::init_basic_string_2(
                    dst,
                    if !item.is_null() {
                        item.add(OBJECT_OBJ_FILE)
                    } else {
                        (ffi::weapon_categories_appearance(
                            category,
                            if *member.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                tmp_3.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c""));
                                })
                            } else {
                                tmp_4.create(|dst| {
                                    ffi::local_profiles_weapon_skin(
                                        dst,
                                        *member.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                        category.add(CATEGORY_ID),
                                    );
                                })
                            },
                        ))
                        .add(SKIN_PATH)
                    },
                );
            })
        };
        let weapon_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
        let weapon = weapon_storage.create(|dst| {
            ffi::asset_manager_load_sync_3(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        if !ffi::asset_ref_valid_4(weapon) {
            return false;
        }
        let slot_3_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_attachment_slot)));
        let slot_3 = slot_3_storage.create(|dst| {
            ffi::init_attachment_slot(dst);
        });
        let can_use_storage = std::pin::pin!(Storage::<32>::new(None));
        let can_use = can_use_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = inventory;
                *dst.add(8).cast::<Ptr>() = weapon;
                *dst.add(16).cast::<Ptr>() = (&raw mut actor).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = slot_3;
            };
        });
        if !anonymous_namespace_issue_progression_weapon_can_use(can_use, socket) {
            let mut found: bool = false;
            if allow_alternative {
                {
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                    let range3: Ptr = tmp_6.create(|dst| {
                        {
                            let items = tmp_5.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(0).cast::<i32>() = 2i32;
                                    *dst.add(4).cast::<i32>() = 3i32;
                                    *dst.add(8).cast::<i32>() = 1i32;
                                    *dst.add(12).cast::<i32>() = 0i32;
                                };
                            });
                            *dst.cast::<Ptr>() = items;
                            *dst.add(8).cast::<usize>() = 4;
                        };
                    });
                    let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                    let end3: Ptr = ffi::initializer_list_end(range3);
                    'cycle_2: while begin3 != end3 {
                        'body_2: {
                            let alternative: i32 = *begin3.cast::<i32>();
                            {
                                if !(view::characters(
                                    (build.add(BUILD_WEAPONS).wrapping_add(
                                        ((alternative as u64) as usize).wrapping_mul(40),
                                    ))
                                    .add(ASSIGNED_WEAPON_CATEGORY),
                                )
                                .is_empty())
                                    || !anonymous_namespace_issue_progression_weapon_can_use(
                                        can_use,
                                        alternative,
                                    )
                                {
                                    break 'body_2;
                                }
                                found = true;
                                break 'cycle_2;
                            }
                        }
                        begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                    }
                }
            }
            if !found {
                return false;
            }
        }
        // A checkpoint resets everyone's rig. Return the original purchase,
        // whether it was sheathed, dropped or thrown on the previous attempt.
        if item.is_null() {
            let id: i32 = ffi::map_editor_create_object(
                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                path,
            );
            if (id < 0i32) || !ffi::scene_graph_does_object_with_id_exist(graph, id) {
                return false;
            }
            item = ffi::scene_graph_get_object_from_id(graph, id);
            if (ffi::object_get_type(item) as i32) != (ITEM_OBJECT as i32) {
                return false;
            }
            *item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = {
                let place = item.add(OBJECT_EXCLUDE_FROM_UNDO);
                *place.cast::<bool>() = true;
                *place.cast::<bool>()
            };
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send_5(
                    online,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string_2(dst, path);
                    }),
                    tmp_8.create(|dst| {
                        copy_bytes(actor.add(MOVEMENT_OBJECT_POSITION), dst, 12);
                    }),
                    id,
                );
            }
        }
        let id_2: i32 = ffi::object_get_id(item);
        *tracked.add(WEAPON_ITEM).cast::<i32>() = id_2;
        *tracked.add(WEAPON_ISSUING_AVATAR).cast::<i32>() =
            *member.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
        ffi::basic_string_assign_3(tracked.add(WEAPON_PATH), path);
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                ffi::object_get_script_params(item),
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued Weapon"));
                }),
                *member.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                ffi::object_get_script_params(item),
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued To Slot"));
                }),
                *assigned.add(ASSIGNED_WEAPON_PURCHASE).cast::<u32>() as i32,
            );
        }
        ffi::anonymous_namespace_equip_at_socket(online, actor, item, slot_3, carried);
        true
    }
}
pub(crate) unsafe extern "C" fn anonymous_namespace_issue_progression_weapon_can_use(
    environment: Ptr,
    index: i32,
) -> bool {
    unsafe {
        let inventory = *environment.add(0).cast::<Ptr>();
        let weapon = *environment.add(8).cast::<Ptr>();
        let actor = *environment.add(16).cast::<Ptr>();
        let slot_2 = *environment.add(24).cast::<Ptr>();
        {
            ffi::weapon_inventory_can_place(inventory, index, weapon)
                && ffi::weapon_inventory_socket_for(*actor.cast::<Ptr>(), weapon, index, slot_2)
        }
    }
}

// Online::ProgressionWeaponChanged
pub(crate) unsafe extern "C" fn online_progression_weapon_changed(
    this: Ptr,
    mut recipient: u32,
    socket: i32,
) {
    unsafe {
        if (!(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT))) || (socket < 0i32))
            || (socket >= 4i32)
        {
            return;
        }
        let state: Ptr = ffi::shared_ptr_access_star_3(this.add(ONLINE_PROGRESSION_EQUIPMENT));
        let seat: Ptr = ffi::map_at_8(
            state.add(PROGRESSION_EQUIPMENT_STATE_SEATS),
            (&raw mut recipient).cast::<u8>(),
        );
        {
            let place = seat.add(SEAT_ISSUED);
            *place.cast::<i32>() = *place.cast::<i32>() & !1i32.wrapping_shl(socket as u32);
        };
        {
            let place = seat.add(SEAT_RECALLING);
            *place.cast::<i32>() = *place.cast::<i32>() & !1i32.wrapping_shl(socket as u32);
        };
        // A live change to one purchase must never suppress another carried item.
        *seat.add(SEAT_PREPARED).cast::<bool>() = true;
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let old_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_assigned_weapon)));
        let old = {
            let tmp = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
            old_storage.create(|dst| {
                ffi::init_assigned_weapon(
                    dst,
                    ((tmp.create(|dst| {
                        ffi::friendly_progression_get_build(dst, recipient);
                    }))
                    .add(BUILD_WEAPONS))
                    .wrapping_add(((socket as u64) as usize).wrapping_mul(40)),
                );
            })
        };
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = {
            let tmp_2 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
            found_storage.create(|dst| {
                ffi::map_find_8(
                    dst,
                    state.add(PROGRESSION_EQUIPMENT_STATE_PURCHASES),
                    tmp_2.create(|dst| {
                        ffi::init_pair_5(
                            dst,
                            old.add(ASSIGNED_WEAPON_PURCHASE),
                            old.add(ASSIGNED_WEAPON_CATEGORY),
                        );
                    }),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            graph.is_null()
                || ffi::std_equal_9(
                    found,
                    tmp_3.create(|dst| {
                        ffi::map_end_10(dst, state.add(PROGRESSION_EQUIPMENT_STATE_PURCHASES));
                    }),
                )
        } {
            return;
        }
        let item: Ptr = ffi::anonymous_namespace_owned_weapon(
            graph,
            ffi::rb_tree_iterator_get_6(found).add(PAIR_SECOND_13),
        );
        let actor: Ptr =
            ffi::anonymous_namespace_actor(graph, *seat.add(SEAT_AVATAR).cast::<i32>());
        if (item.is_null() || actor.is_null())
            || (ffi::item_object_held_by_whom(item) != ffi::object_get_id(actor))
        {
            return;
        }
        let id: i32 = ffi::object_get_id(item);
        ffi::movement_object_network_detach_item(actor, id);
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_execute(
                actor,
                tmp_6.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_5.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"NotifyItemDetach("),
                                tmp_4.create(|dst| {
                                    ffi::std_to_string(dst, id);
                                }),
                            );
                        }),
                        c_text(c");"),
                    );
                }),
            );
        }
        ffi::object_set_parent(item, NULL);
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_10(
                this,
                ffi::object_get_id(actor),
                id,
                0i32,
                false,
                false,
                NULL,
                tmp_7.create(|dst| {
                    (view::Components::<3>::splat(1_f32)).store(dst);
                }),
                0i32,
                true,
            );
        }
        ffi::map_editor_delete_id(*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(), id);
        {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            tmp_9.create(|dst| {
                ffi::map_erase_5(
                    dst,
                    state.add(PROGRESSION_EQUIPMENT_STATE_PURCHASES),
                    tmp_8.create(|dst| {
                        copy_bytes(found, dst, 8);
                    }),
                );
            });
        }
    }
}

// Online::RecallPurchasedWeapons
pub(crate) unsafe extern "C" fn online_recall_purchased_weapons(this: Ptr) {
    unsafe {
        if (!ffi::online_is_hosting(this) || !ffi::online_is_survival_mode(this))
            || !(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
        {
            return;
        }
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let member: Ptr = view::cursor(begin1);
                    {
                        let build_storage =
                            std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                        let build = build_storage.create(|dst| {
                            ffi::friendly_progression_get_build(
                                dst,
                                *member.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            );
                        });
                        let seat: Ptr = ffi::map_at_8(
                            (ffi::shared_ptr_access_get_2(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
                                .add(PROGRESSION_EQUIPMENT_STATE_SEATS),
                            member.add(PLAYER_STATE_PLAYER_ID),
                        );
                        {
                            let mut socket: i32 = 0i32;
                            while socket < 4i32 {
                                'body_2: {
                                    let a: Ptr = build
                                        .add(BUILD_WEAPONS)
                                        .wrapping_add(((socket as u64) as usize).wrapping_mul(40));
                                    if view::characters(a.add(ASSIGNED_WEAPON_CATEGORY)).is_empty()
                                    {
                                        break 'body_2;
                                    }
                                    let found_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let found = {
                                        let tmp_2 = std::pin::pin!(Storage::<40>::new(Some(
                                            ffi::drop_pair
                                        )));
                                        found_storage.create(|dst| {
                                            ffi::map_find_8(
                                                dst,
                                                (ffi::shared_ptr_access_get_2(
                                                    this.add(ONLINE_PROGRESSION_EQUIPMENT),
                                                ))
                                                .add(PROGRESSION_EQUIPMENT_STATE_PURCHASES),
                                                tmp_2.create(|dst| {
                                                    ffi::init_pair_5(
                                                        dst,
                                                        a.add(ASSIGNED_WEAPON_PURCHASE),
                                                        a.add(ASSIGNED_WEAPON_CATEGORY),
                                                    );
                                                }),
                                            );
                                        })
                                    };
                                    let item: Ptr = {
                                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                        if ffi::std_equal_9(
                                            found,
                                            tmp_3.create(|dst| {
                                                ffi::map_end_10(
                                                    dst,
                                                    (ffi::shared_ptr_access_get_2(
                                                        this.add(ONLINE_PROGRESSION_EQUIPMENT),
                                                    ))
                                                    .add(PROGRESSION_EQUIPMENT_STATE_PURCHASES),
                                                );
                                            }),
                                        ) {
                                            NULL
                                        } else {
                                            ffi::anonymous_namespace_owned_weapon(
                                                graph,
                                                ffi::rb_tree_iterator_get_6(found)
                                                    .add(PAIR_SECOND_13),
                                            )
                                        }
                                    };
                                    // Older cards did not save floor items. Issue any missing purchase
                                    // at the next battery break, after checking surviving physical copies.
                                    if !item.is_null()
                                        && ((ffi::item_object_held_by_whom(item) >= 0i32)
                                            || (ffi::item_object_stuck_in_whom(item) >= 0i32))
                                    {
                                        break 'body_2;
                                    }
                                    {
                                        let place = seat.add(SEAT_ISSUED);
                                        *place.cast::<i32>() = *place.cast::<i32>()
                                            & !1i32.wrapping_shl(socket as u32);
                                    };
                                    {
                                        let place = seat.add(SEAT_RECALLING);
                                        *place.cast::<i32>() =
                                            *place.cast::<i32>() | 1i32.wrapping_shl(socket as u32);
                                    };
                                }
                                socket = socket.wrapping_add(1i32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        *((ffi::shared_ptr_access_get_2(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
            .add(PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK))
        .cast::<f64>() = 0i32 as f64;
    }
}

// Online::PendingWeaponLoadout
pub(crate) unsafe extern "C" fn online_pending_weapon_loadout(this: Ptr, holder: Ptr) -> i32 {
    unsafe {
        let player_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let player = player_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if (!ffi::online_is_hosting(this) || !ffi::friendly_progression_enabled())
            || !(ffi::online_try_get_player_state(this, player, ffi::object_get_id(holder)))
        {
            return 0i32;
        }
        let build_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
        let build = build_storage.create(|dst| {
            ffi::friendly_progression_get_build(
                dst,
                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
            );
        });
        let mut selected: i32 = 0i32;
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    if !(view::characters(
                        (build
                            .add(BUILD_WEAPONS)
                            .wrapping_add(((i as u64) as usize).wrapping_mul(40)))
                        .add(ASSIGNED_WEAPON_CATEGORY),
                    )
                    .is_empty())
                    {
                        selected = selected | 1i32.wrapping_shl(i as u32);
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if !(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT))) {
            return selected;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_9(
                dst,
                (ffi::shared_ptr_access_get_2(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
                    .add(PROGRESSION_EQUIPMENT_STATE_SEATS),
                player.add(PLAYER_STATE_PLAYER_ID),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_different_13(
                it,
                tmp.create(|dst| {
                    ffi::map_end_11(
                        dst,
                        (ffi::shared_ptr_access_get_2(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
                            .add(PROGRESSION_EQUIPMENT_STATE_SEATS),
                    );
                }),
            ) && (*ffi::rb_tree_iterator_get_7(it)
                .add(PAIR_SECOND_14)
                .add(SEAT_AVATAR)
                .cast::<i32>()
                == ffi::object_get_id(holder))
            {
                selected
                    & !(*ffi::rb_tree_iterator_get_7(it)
                        .add(PAIR_SECOND_14)
                        .add(SEAT_ISSUED)
                        .cast::<i32>())
            } else {
                selected
            }
        }
    }
}

// Online::RestoredWeaponLoadout
pub(crate) unsafe extern "C" fn online_restored_weapon_loadout(
    this: Ptr,
    holder: Ptr,
    pending: i32,
) {
    unsafe {
        let player_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let player = player_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if !ffi::online_is_hosting(this)
            || !(ffi::online_try_get_player_state(this, player, ffi::object_get_id(holder)))
        {
            return;
        }
        if !(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT))) {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr_3)));
                ffi::shared_ptr_assign_3(
                    this.add(ONLINE_PROGRESSION_EQUIPMENT),
                    tmp.create(|dst| {
                        ffi::std_make_shared_3(dst);
                    }),
                );
            }
        }
        let seat: Ptr = ffi::map_at_8(
            (ffi::shared_ptr_access_get_2(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
                .add(PROGRESSION_EQUIPMENT_STATE_SEATS),
            player.add(PLAYER_STATE_PLAYER_ID),
        );
        *seat.add(SEAT_AVATAR).cast::<i32>() = ffi::object_get_id(holder);
        // A card written mid-shop may still owe the player a newly selected weapon.
        *seat.add(SEAT_PREPARED).cast::<bool>() = true;
        *seat.add(SEAT_ISSUED).cast::<i32>() = 15i32 & !pending;
    }
}

// Online::TrackRestoredPurchase
pub(crate) unsafe extern "C" fn online_track_restored_purchase(
    this: Ptr,
    mut owner: u32,
    item: Ptr,
) {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(item);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued To Slot"));
                }),
                owner as i32,
            );
        }
        let mut issuer: i32 = 1i32.wrapping_neg();
        if !(*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>()).is_null() {
            let at_storage = std::pin::pin!(Storage::<8>::new(None));
            let at = at_storage.create(|dst| {
                ffi::unordered_map_find(
                    dst,
                    (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES),
                    (&raw mut owner).cast::<u8>(),
                );
            });
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_detail_different(
                    at,
                    tmp_2.create(|dst| {
                        ffi::unordered_map_end(
                            dst,
                            (*this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                                .add(ONLINE_SESSION_PLAYER_STATES),
                        );
                    }),
                )
            } {
                issuer = *ffi::node_iterator_get(at)
                    .add(PAIR_SECOND)
                    .add(PLAYER_STATE_OBJECT_ID)
                    .cast::<i32>();
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                params,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued Weapon"));
                }),
                issuer,
            );
        }
        let weapon: Ptr = ffi::weapon_categories_for_item(item.add(OBJECT_OBJ_FILE));
        if weapon.is_null() {
            return;
        }
        if !(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT))) {
            {
                let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr_3)));
                ffi::shared_ptr_assign_3(
                    this.add(ONLINE_PROGRESSION_EQUIPMENT),
                    tmp_4.create(|dst| {
                        ffi::std_make_shared_3(dst);
                    }),
                );
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
            let tmp_6 = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_weapon)));
            ffi::weapon_assign(
                ffi::map_at_7(
                    (ffi::shared_ptr_access_get_2(this.add(ONLINE_PROGRESSION_EQUIPMENT)))
                        .add(PROGRESSION_EQUIPMENT_STATE_PURCHASES),
                    tmp_5.create(|dst| {
                        ffi::init_pair_6(
                            dst,
                            (&raw mut owner).cast::<u8>(),
                            weapon.add(CATEGORY_ID),
                        );
                    }),
                ),
                tmp_6.create(|dst| {
                    {
                        zero_bytes(dst, 40);
                        *dst.add(WEAPON_ITEM).cast::<i32>() = ffi::object_get_id(item);
                        *dst.add(WEAPON_ISSUING_AVATAR).cast::<i32>() = issuer;
                        ffi::init_basic_string_2(dst.add(WEAPON_PATH), item.add(OBJECT_OBJ_FILE));
                    };
                }),
            );
        }
    }
}

// Online::RefreshProgressionLoadouts
pub(crate) unsafe extern "C" fn online_refresh_progression_loadouts(this: Ptr, arena_round: bool) {
    unsafe {
        if !ffi::online_is_hosting(this) || !ffi::friendly_progression_enabled() {
            return;
        }
        if !(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT))) {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr_3)));
                ffi::shared_ptr_assign_3(
                    this.add(ONLINE_PROGRESSION_EQUIPMENT),
                    tmp.create(|dst| {
                        ffi::std_make_shared_3(dst);
                    }),
                );
            }
        }
        let state: Ptr = ffi::shared_ptr_access_star_3(this.add(ONLINE_PROGRESSION_EQUIPMENT));
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() || (*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null() {
            return;
        }
        {
            let range1: Ptr = state.add(PROGRESSION_EQUIPMENT_STATE_SEATS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_7(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_11(dst, range1);
            });
            while ffi::std_different_13(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_5(begin1);
                    {
                        {
                            let range2: Ptr = entry.add(PAIR_SECOND_14).add(SEAT_REPLACED);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<40>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<40>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                'body_2: {
                                    let replaced: Ptr = view::cursor(begin2);
                                    {
                                        let item: Ptr =
                                            if ffi::scene_graph_does_object_with_id_exist(
                                                graph,
                                                *replaced.add(WEAPON_ITEM).cast::<i32>(),
                                            ) {
                                                ffi::scene_graph_get_object_from_id(
                                                    graph,
                                                    *replaced.add(WEAPON_ITEM).cast::<i32>(),
                                                )
                                            } else {
                                                NULL
                                            };
                                        if {
                                            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (((item.is_null()
                                                || ((ffi::object_get_type(item) as i32)
                                                    != (ITEM_OBJECT as i32)))
                                                || ffi::std_different_4(
                                                    item.add(OBJECT_OBJ_FILE),
                                                    replaced.add(WEAPON_PATH),
                                                ))
                                                || !(ffi::script_params_has_param(
                                                    ffi::object_get_script_params(item),
                                                    tmp_2.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Progression Replaced Weapon"),
                                                        );
                                                    }),
                                                )))
                                                || (ffi::script_params_as_get_int(
                                                    ffi::object_get_script_params(item),
                                                    tmp_3.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Progression Replaced Weapon"),
                                                        );
                                                    }),
                                                ) != *replaced
                                                    .add(WEAPON_ISSUING_AVATAR)
                                                    .cast::<i32>())
                                        } {
                                            break 'body_2;
                                        }
                                        {
                                            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::script_params_as_set_int(
                                                ffi::object_get_script_params(item),
                                                tmp_4.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"Progression Replaced Weapon"),
                                                    );
                                                }),
                                                1i32.wrapping_neg(),
                                            );
                                        }
                                        ffi::object_set_enabled(item, true);
                                        ffi::online_send_3(this, ffi::object_get_id(item), true);
                                    }
                                }
                                view::advance_cursor(begin2, 40);
                            }
                        }
                        ffi::vector_clear_3(entry.add(PAIR_SECOND_14).add(SEAT_REPLACED));
                        *entry.add(PAIR_SECOND_14).add(SEAT_PREPARED).cast::<bool>() = false;
                        *entry.add(PAIR_SECOND_14).add(SEAT_ISSUED).cast::<i32>() = 0i32;
                    }
                }
                ffi::rb_tree_iterator_next_5(begin1);
            }
        }
        *state
            .add(PROGRESSION_EQUIPMENT_STATE_ARENA_ARMED)
            .cast::<bool>() = arena_round;
        *state
            .add(PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK)
            .cast::<f64>() = 0i32 as f64;
    }
}

// Online::ApplyProgressionEquipment
pub(crate) unsafe extern "C" fn online_apply_progression_equipment(this: Ptr, graph: Ptr) {
    unsafe {
        if (((((ffi::online_lobby_waiting(this) || ffi::online_lobby_build(this))
            || ffi::online_build_session(this))
            || *this.add(ONLINE_LOADING).cast::<bool>())
            || graph.is_null())
            || (*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
            || (*graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null()
        {
            return;
        }
        if !(ffi::shared_ptr_as_bool_3(this.add(ONLINE_PROGRESSION_EQUIPMENT))) {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_shared_ptr_3)));
                ffi::shared_ptr_assign_3(
                    this.add(ONLINE_PROGRESSION_EQUIPMENT),
                    tmp.create(|dst| {
                        ffi::std_make_shared_3(dst);
                    }),
                );
            }
        }
        let state: Ptr = ffi::shared_ptr_access_star_3(this.add(ONLINE_PROGRESSION_EQUIPMENT));
        let now: f64 = ffi::online_clock_ms();
        if now
            < *state
                .add(PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK)
                .cast::<f64>()
        {
            return;
        }
        *state
            .add(PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK)
            .cast::<f64>() = now + 200_f64;
        let progression: bool = ffi::friendly_progression_enabled();
        let mut armor_budget: i32 = 2i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range1: Ptr = tmp_2.create(|dst| {
                ffi::online_get_player_states(dst, this);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let member: Ptr = view::cursor(begin1);
                    {
                        let actor: Ptr = ffi::anonymous_namespace_actor(
                            graph,
                            *member.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if (actor.is_null()
                            || !(ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT))))
                            || ffi::movement_object_rigged_object(actor).is_null()
                        {
                            break 'body_1;
                        }
                        let build_storage =
                            std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                        let build = build_storage.create(|dst| {
                            (if progression {
                                {
                                    ffi::friendly_progression_get_build(
                                        dst,
                                        *member.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                                }
                            } else {
                                ffi::init_build(dst)
                            });
                        });
                        let ai: i32 = if *member.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            && *build.add(BUILD_TRAINED).cast::<bool>()
                        {
                            *build.add(BUILD_AI).cast::<i32>()
                        } else {
                            1i32.wrapping_neg()
                        };
                        let rank = if *member.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                            let id = *member.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            crate::online::lobby::bot_starting_rank(this, id).max(ai)
                        } else {
                            -1
                        };
                        crate::insane::install(actor, b"aio_bot_rank", rank);
                        if {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor,
                                tmp_3.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"lobby_bot_difficulty"));
                                }),
                            )
                        } {
                            let difficulty: f32 = {
                                if *member.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                    crate::math::scalar::maximum::<f32>(
                                        ffi::online_lobby_bot_base_difficulty(
                                            this,
                                            *member.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                        ),
                                        crate::math::scalar::minimum::<f32>(
                                            1.0f32,
                                            (ai as f32) * 0.5f32,
                                        ),
                                    )
                                } else {
                                    -1.0f32
                                }
                            };
                            if {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_get_float_var(
                                    actor,
                                    tmp_7.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"lobby_bot_difficulty"),
                                        );
                                    }),
                                ) != difficulty
                            } {
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_float_var(
                                        actor,
                                        tmp_8.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"lobby_bot_difficulty"),
                                            );
                                        }),
                                        difficulty,
                                    );
                                }
                            }
                        }
                        if {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            !progression
                                || !(ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_9.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_ai"));
                                    }),
                                ))
                        } {
                            break 'body_1;
                        }
                        if {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor,
                                tmp_10.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"progression_throw_distance"),
                                    );
                                }),
                            )
                        } {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_throw_distance"),
                                        );
                                    }),
                                    *build.add(STAT_RANKS_THROW_DISTANCE).cast::<i32>(),
                                );
                            }
                        }
                        if {
                            let tmp_12 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor,
                                tmp_12.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"progression_throw_speed"));
                                }),
                            )
                        } {
                            {
                                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_13.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_throw_speed"),
                                        );
                                    }),
                                    *build.add(STAT_RANKS_THROW_SPEED).cast::<i32>(),
                                );
                            }
                        }
                        let has_fall_rank: bool = {
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_has_var(
                                actor,
                                tmp_14.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"progression_fall_resistance"),
                                    );
                                }),
                            )
                        };
                        if {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_17 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (((((((ffi::movement_object_as_get_int_var(
                                actor,
                                tmp_15.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"progression_health"));
                                }),
                            ) != *build.add(STAT_RANKS_BONE_HEALTH).cast::<i32>())
                                || (ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_16.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_flesh_health"),
                                        );
                                    }),
                                ) && (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_17.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_flesh_health"),
                                        );
                                    }),
                                ) != *build
                                    .add(STAT_RANKS_FLESH_HEALTH)
                                    .cast::<i32>())))
                                || (ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_18.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_damage"));
                                    }),
                                ) && (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_19.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_damage"));
                                    }),
                                ) != *build.add(STAT_RANKS_DAMAGE).cast::<i32>())))
                                || (has_fall_rank
                                    && (ffi::movement_object_as_get_int_var(
                                        actor,
                                        tmp_20.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"progression_fall_resistance"),
                                            );
                                        }),
                                    ) != *build
                                        .add(STAT_RANKS_FALL_RESISTANCE)
                                        .cast::<i32>())))
                                || (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_21.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_speed"));
                                    }),
                                ) != *build.add(STAT_RANKS_SPEED).cast::<i32>()))
                                || (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_22.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_ai"));
                                    }),
                                ) != ai))
                                || (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_23.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_stealth_passive"),
                                        );
                                    }),
                                ) != *build.add(STAT_RANKS_STEALTH_PASSIVE).cast::<i32>()))
                                || (ffi::movement_object_as_get_int_var(
                                    actor,
                                    tmp_24.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_stealth_active"),
                                        );
                                    }),
                                ) != *build.add(STAT_RANKS_STEALTH_ACTIVE).cast::<i32>())
                        } {
                            {
                                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_25.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_health"));
                                    }),
                                    *build.add(STAT_RANKS_BONE_HEALTH).cast::<i32>(),
                                );
                            }
                            if {
                                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_26.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_flesh_health"),
                                        );
                                    }),
                                )
                            } {
                                {
                                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_int_var(
                                        actor,
                                        tmp_27.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"progression_flesh_health"),
                                            );
                                        }),
                                        *build.add(STAT_RANKS_FLESH_HEALTH).cast::<i32>(),
                                    );
                                }
                            }
                            if {
                                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_28.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_damage"));
                                    }),
                                )
                            } {
                                {
                                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_int_var(
                                        actor,
                                        tmp_29.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"progression_damage"),
                                            );
                                        }),
                                        *build.add(STAT_RANKS_DAMAGE).cast::<i32>(),
                                    );
                                }
                            }
                            if has_fall_rank {
                                {
                                    let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::movement_object_as_set_int_var(
                                        actor,
                                        tmp_30.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"progression_fall_resistance"),
                                            );
                                        }),
                                        *build.add(STAT_RANKS_FALL_RESISTANCE).cast::<i32>(),
                                    );
                                }
                            }
                            {
                                let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_31.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_speed"));
                                    }),
                                    *build.add(STAT_RANKS_SPEED).cast::<i32>(),
                                );
                            }
                            {
                                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_32.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_stealth_passive"),
                                        );
                                    }),
                                    *build.add(STAT_RANKS_STEALTH_PASSIVE).cast::<i32>(),
                                );
                            }
                            {
                                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_33.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"progression_stealth_active"),
                                        );
                                    }),
                                    *build.add(STAT_RANKS_STEALTH_ACTIVE).cast::<i32>(),
                                );
                            }
                            {
                                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_set_int_var(
                                    actor,
                                    tmp_34.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_ai"));
                                    }),
                                    ai,
                                );
                            }
                            {
                                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_execute(
                                    actor,
                                    tmp_35.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"CampaignApplyAuthoredScaling();"),
                                        );
                                    }),
                                );
                            }
                        }
                        let mut mask: i32 = 0i32;
                        let replace_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                        let replace = replace_storage.create(|dst| {
                            ffi::init_vector_8(dst);
                        });
                        {
                            let range2: Ptr = ffi::movement_object_rigged_object(actor)
                                .add(RIGGED_OBJECT_CHILDREN);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<312>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<312>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                'body_2: {
                                    let child: Ptr = view::cursor(begin2);
                                    {
                                        if (*child
                                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                            .cast::<Ptr>())
                                        .is_null()
                                        {
                                            break 'body_2;
                                        }
                                        let params: Ptr = ffi::object_get_script_params(
                                            *child
                                                .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                .cast::<Ptr>(),
                                        );
                                        if {
                                            let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            !(ffi::script_params_has_param(
                                                params,
                                                tmp_36.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"Progression Armor Region"),
                                                    );
                                                }),
                                            ))
                                        } {
                                            break 'body_2;
                                        }
                                        let region: i32 = {
                                            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::script_params_as_get_int(
                                                params,
                                                tmp_37.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"Progression Armor Region"),
                                                    );
                                                }),
                                            )
                                        };
                                        mask = mask | region;
                                        if ffi::online_is_hosting(this) {
                                            {
                                                let mut i: u64 = 0i32 as u64;
                                                while i < ffi::array_size(build.add(BUILD_ARMOR)) {
                                                    {
                                                        if {
                                                            let tmp_38 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            (region == 1i32.wrapping_shl(i as u32)) && (*(build.add(BUILD_ARMOR).wrapping_add((i as usize).wrapping_mul(4))).cast::<i32>() != ffi::script_params_as_get_int(
                                                                params,
                                                                 tmp_38.create(|dst|{
                                                                    ffi::init_basic_string(dst, c_text(c"Armor Material Tier"));
                                                                })
                                                            ))
                                                        } {
                                                            {
                                                                let tmp_39 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                ffi::vector_push_back_6(
                                                                    replace,
                                                                     tmp_39.put(ffi::object_get_id(*child.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>()))
                                                                );
                                                            }
                                                        }
                                                    }
                                                    i = i.wrapping_add(1u64);
                                                }
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 312);
                            }
                        }
                        {
                            let tmp_40 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::movement_object_as_set_int_var(
                                actor,
                                tmp_40.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"progression_armor_regions"),
                                    );
                                }),
                                mask,
                            );
                        }
                        if (!ffi::online_is_hosting(this)
                            || !(*actor.add(OBJECT_ENABLED).cast::<bool>()))
                            || !ffi::anonymous_namespace_awake(actor)
                        {
                            break 'body_1;
                        }
                        if !ffi::friendly_progression_shop_open() {
                            {
                                let range3: Ptr = replace;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let id: i32 = *view::cursor(begin3).cast::<i32>();
                                        {
                                            ffi::map_editor_delete_id(
                                                *graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                                id,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3, 4);
                                }
                            }
                            if {
                                let tmp_41 = std::pin::pin!(Storage::<1>::new(None));
                                (armor_budget != 0i32)
                                    && ffi::std_any_of(
                                        build.add(BUILD_ARMOR),
                                        ffi::array_end_3(build.add(BUILD_ARMOR)),
                                        tmp_41.create(|dst| {
                                            {
                                                zero_bytes(dst, 1);
                                            };
                                        }),
                                    )
                            } {
                                {
                                    let mut index: u64 = 0i32 as u64;
                                    while (index < ffi::array_size(build.add(BUILD_ARMOR)))
                                        && (armor_budget != 0i32)
                                    {
                                        'body_5: {
                                            let region_2: i32 = 1i32.wrapping_shl(index as u32);
                                            let material: i32 = *(build
                                                .add(BUILD_ARMOR)
                                                .wrapping_add((index as usize).wrapping_mul(4)))
                                            .cast::<i32>();
                                            if !(material != 0i32) || ((mask & region_2) != 0i32) {
                                                break 'body_5;
                                            }
                                            let pieces: Ptr =
                                                ffi::anonymous_namespace_shop_armor_templates(
                                                    material,
                                                );
                                            let match_value_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let match_value = {
                                                let tmp_42 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_43 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_44 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                match_value_storage.create(|dst| {
                                                    ffi::std_find_if_3(
                                                        dst,
                                                        tmp_42.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<440>(pieces).first,
                                                            );
                                                        }),
                                                        tmp_43.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<440>(pieces).last,
                                                            );
                                                        }),
                                                        tmp_44.create(|dst| {
                                                            {
                                                                zero_bytes(dst, 4);
                                                                *dst.add(0).cast::<i32>() =
                                                                    region_2;
                                                            };
                                                        }),
                                                    );
                                                })
                                            };
                                            if {
                                                let tmp_45 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                (view::cursor(match_value)
                                                    != view::cursor(tmp_45.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<440>(pieces).last,
                                                        );
                                                    })))
                                                    && (ffi::anonymous_namespace_add_armor_piece_2(
                                                        this,
                                                        graph,
                                                        actor,
                                                        view::cursor(match_value),
                                                        material,
                                                    ) >= 0i32)
                                            } {
                                                armor_budget = armor_budget.wrapping_sub(1i32);
                                            }
                                        }
                                        index = index.wrapping_add(1u64);
                                    }
                                }
                            }
                        }
                        if {
                            let tmp_46 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((ffi::session_saves_loading() || ffi::online_coop_cutscene(this))
                                || (ffi::std_equal(
                                    ffi::online_lobby_mode(this),
                                    c_text(c"com-wolfire-arena"),
                                ) && !(*state
                                    .add(PROGRESSION_EQUIPMENT_STATE_ARENA_ARMED)
                                    .cast::<bool>())))
                                || !(ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_46.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"weapon_slots"));
                                    }),
                                ))
                        } {
                            break 'body_1;
                        }
                        // Sample and copy the campaign's starting weapons before applying
                        // personal overrides, including for guests who arrive later.
                        if {
                            let tmp_47 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_48 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ((ffi::online_coop_campaign(this)
                                && ffi::online_campaign_character_on_main_team(
                                    this,
                                    ffi::object_get_id(actor),
                                ))
                                && ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_47.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"coop_story_loadout_ready"),
                                        );
                                    }),
                                ))
                                && !(ffi::movement_object_as_get_bool_var(
                                    actor,
                                    tmp_48.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"coop_story_loadout_ready"),
                                        );
                                    }),
                                ))
                        } {
                            break 'body_1;
                        }
                        let seat: Ptr = ffi::map_at_8(
                            state.add(PROGRESSION_EQUIPMENT_STATE_SEATS),
                            member.add(PLAYER_STATE_PLAYER_ID),
                        );
                        if *seat.add(SEAT_AVATAR).cast::<i32>()
                            != *member.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                        {
                            *seat.add(SEAT_ISSUED).cast::<i32>() = 0i32;
                            // Replacing a body mid-shop does not turn its inventory into campaign starter gear.
                            if *seat.add(SEAT_AVATAR).cast::<i32>() >= 0i32 {
                                *seat.add(SEAT_PREPARED).cast::<bool>() = false;
                            }
                            *seat.add(SEAT_AVATAR).cast::<i32>() =
                                *member.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        }
                        let starter: bool = !(*seat.add(SEAT_PREPARED).cast::<bool>())
                            && (ffi::online_is_campaign_play_mode(this)
                                || ffi::std_equal(
                                    ffi::online_lobby_mode(this),
                                    c_text(c"com-wolfire-arena"),
                                ));
                        ffi::anonymous_namespace_prepare_progression_weapons(
                            this, graph, actor, build, seat,
                        );
                        {
                            let mut slot_2: i32 = 0i32;
                            while slot_2 < 4i32 {
                                'body_6: {
                                    let bit: i32 = 1i32.wrapping_shl(slot_2 as u32);
                                    if (*seat.add(SEAT_ISSUED).cast::<i32>() & bit) != 0i32 {
                                        break 'body_6;
                                    }
                                    if !(view::characters(
                                        (build.add(BUILD_WEAPONS).wrapping_add(
                                            ((slot_2 as u64) as usize).wrapping_mul(40),
                                        ))
                                        .add(ASSIGNED_WEAPON_CATEGORY),
                                    )
                                    .is_empty())
                                        && ffi::anonymous_namespace_issue_progression_weapon(
                                            this,
                                            graph,
                                            actor,
                                            build,
                                            slot_2,
                                            member,
                                            state,
                                            starter
                                                || ((*seat.add(SEAT_RECALLING).cast::<i32>()
                                                    & bit)
                                                    != 0i32),
                                        )
                                    {
                                        {
                                            let place = seat.add(SEAT_ISSUED);
                                            *place.cast::<i32>() = *place.cast::<i32>() | bit;
                                        };
                                        {
                                            let place = seat.add(SEAT_RECALLING);
                                            *place.cast::<i32>() = *place.cast::<i32>() & !bit;
                                        };
                                    }
                                }
                                slot_2 = slot_2.wrapping_add(1i32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        if ffi::online_is_hosting(this) {
            ffi::anonymous_namespace_reconcile_authored_armor(
                this,
                graph,
                state.add(PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR),
            );
        }
    }
}
pub(crate) unsafe extern "C" fn online_apply_progression_equipment_callback(
    _environment: Ptr,
    tier: i32,
) -> bool {
    tier > 0i32
}
pub(crate) unsafe extern "C" fn online_apply_progression_equipment_callback_2(
    environment: Ptr,
    p: Ptr,
) -> bool {
    unsafe {
        let region = environment.add(0);
        *p.add(ARMOR_TEMPLATE_REGION).cast::<i32>() == *region.cast::<i32>()
    }
}

unsafe fn anonymous_namespace_hud_default_number(output: Ptr, value: f64) -> Ptr {
    unsafe { anonymous_namespace_hud_number(output, value, 2) }
}
