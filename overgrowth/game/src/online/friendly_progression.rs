//! Online/friendly_progression from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

mod bodies;
mod catalog;
#[path = "friendly_progression/checkpoint.rs"]
pub(crate) mod checkpoint;
mod spawn;
pub(crate) mod state;
#[rustfmt::skip]
#[path = "bindings/friendly_progression.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};
use crate::{economy, online::races};

const RUN_COMPLETED_ROUNDS: usize = 304;
const RUN_COMPETITIVE_FREE_ONLY: usize = 363;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND: usize = 8;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const RUN_PLAYERS: usize = 128;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PAIR_SECOND_2: usize = 8;
const ACCOUNT_RACE: usize = 288;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const ACCOUNT_EQUIPPED_RACE: usize = 296;
const ACCOUNT_UNLOCKED_RACES: usize = 300;
const OBJECT_OBJ_FILE: usize = 144;
const ACTOR_FILE_CHARACTER: usize = 88;
const LOBBY_SLOT_ORDER: usize = 4;
const PLAYER_STATE_TEAM: usize = 12;
const PLAYER_STATE_CONNECTED: usize = 20;
const PAIR_FIRST: usize = 0;
const OBJECT_ENABLED: usize = 45;
const RUN_TEAMS: usize = 176;
const TEAM_WALLET: usize = 40;
const ACCOUNT_WALLET: usize = 0;
const WALLET_HELD: usize = 0;
const PAIR_SECOND_3: usize = 8;
const PENDING_RESTORE_TEAM_WALLET: usize = 4;
const PENDING_RESTORE_BUYER: usize = 0;
const PENDING_RESTORE_COST: usize = 16;
const RIGGED_OBJECT_ATTACHED_ITEMS: usize = 2512;
const ATTACHED_ITEMS_ITEMS: usize = 0;
const ATTACHED_ITEM_ITEM: usize = 8;
const PAIR_SECOND_4: usize = 8;
const SPAWN_ACTOR: usize = 0;
const SPAWN_EQUIPMENT: usize = 8;
const SPAWN_SAMPLE_UNTIL: usize = 16;
const SPAWN_ENGAGED: usize = 24;
const SPAWN_DEFEATED: usize = 25;
const MOVEMENT_OBJECT_CHARACTER_PATH: usize = 856;
const SAMPLE_BASE: usize = 12;
const SAMPLE_PRESSURE: usize = 8;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const RUN_XP_SCALES: usize = 480;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_5: usize = 8;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const STAT_RANKS_DAMAGE: usize = 8;
const STAT_RANKS_SPEED: usize = 12;
const STAT_RANKS_BONE_HEALTH: usize = 0;
const STAT_RANKS_FLESH_HEALTH: usize = 4;
const STAT_RANKS_FALL_RESISTANCE: usize = 16;
const STAT_RANKS_STEALTH_PASSIVE: usize = 28;
const STAT_RANKS_STEALTH_ACTIVE: usize = 32;
const STAT_RANKS_LUCK: usize = 36;
const STAT_RANKS_THROW_DISTANCE: usize = 20;
const STAT_RANKS_THROW_SPEED: usize = 24;
const RUN_OPEN: usize = 360;
const BUILD_ARMOR: usize = 40;
const PAIR_SECOND_6: usize = 8;
const ACCOUNT_BUILD: usize = 32;
const BUILD_AI: usize = 240;
const OFFER_ARMOR_MATERIAL: usize = 112;
const OFFER_NEXT_RACE: usize = 124;
const OFFER_ID: usize = 0;
const OFFER_RARITY: usize = 104;
const CATEGORY_PRICE_FAMILY: usize = 64;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const RUN_SOLD_AUTHORED: usize = 528;
const SKIN_ID: usize = 0;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const WEAPON_INVENTORY_SLOTS: usize = 0;
const CARRIED_WEAPON_ITEM: usize = 0;
const CARRIED_WEAPON_CATALOG: usize = 8;
const CARRIED_WEAPON_SKIN: usize = 16;
const CARRIED_WEAPON_KEY: usize = 24;
const CATEGORY_ID: usize = 0;
const BUILD_WEAPONS: usize = 80;
const ASSIGNED_WEAPON_CATEGORY: usize = 0;
const CATEGORY_OFFHAND: usize = 101;
const CATEGORY_GRIP_HANDS: usize = 104;
const CATEGORY_CAN_SHEATHE: usize = 108;
const ASSIGNED_WEAPON_PURCHASE: usize = 32;
const ACCOUNT_WEAPONS: usize = 304;
const PAIR_SECOND_7: usize = 32;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const FLOOR_SALE_COUNT: usize = 0;
const FLOOR_SALE_PRICE: usize = 8;
const LICH_MEMBER_SEAT: usize = 0;
const LICH_MEMBER_BOT: usize = 4;
const TEAM_LAST_RECIPIENT: usize = 72;
const RUN_RESTRICT_UPGRADES: usize = 0;
const RUN_MAP_UPGRADES: usize = 8;
const OFFER_LABEL: usize = 32;
const OFFER_DESCRIPTION: usize = 64;
const OFFER_COST: usize = 96;
const OFFER_RECIPIENT: usize = 108;
const OFFER_FULL_COST: usize = 116;
const OFFER_HEAL_QUOTE: usize = 120;
const OFFER_STAT_RECIPIENTS: usize = 128;
const OFFER_TIER_OWNED: usize = 152;
const OFFER_TIER_TOTAL: usize = 156;
const TEAM_TIER_NEXT: usize = 0;
const TEAM_TIER_RECIPIENT: usize = 12;
const TEAM_TIER_TOTAL: usize = 8;
const TEAM_TIER_MISSING: usize = 4;
const WEAPON_RECIPIENT_ID: usize = 0;
const WEAPON_RECIPIENT_PRESENT: usize = 4;
const WEAPON_RECIPIENT_MAIN: usize = 5;
const WEAPON_RECIPIENT_DAGGER: usize = 6;
const WEAPON_RECIPIENT_FREE_BELT: usize = 7;
const WEAPON_RECIPIENT_FREE_HANDS: usize = 8;
const CATEGORY_SHOP: usize = 100;
const CATEGORY_LABEL: usize = 32;
const CATEGORY_RARITY: usize = 96;
const TEAM_RECRUITS: usize = 76;
const PAIR_FIRST_3: usize = 0;
const ACCOUNT_REWARD_HANDS: usize = 360;
const PENDING_RESTORE_HAND: usize = 24;
const RUN_PURCHASE_SERIAL: usize = 236;
const RUN_PURCHASE_KEY: usize = 240;
const RUN_PURCHASE_LABEL: usize = 272;
const PENDING_RESTORE_ROTATE: usize = 29;
const PENDING_RESTORE_OBJECT: usize = 8;
const PENDING_RESTORE_PHASE: usize = 28;
const MOVEMENT_OBJECT_NET_RESTORE_PHASE: usize = 2056;
const MOVEMENT_OBJECT_NET_RESTORE_PENDING: usize = 2058;
const MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED: usize = 2057;
const PAIR_FIRST_4: usize = 0;
const ACCOUNT_FIRST_RACE: usize = 292;
const BUILD_OWNER: usize = 248;
const BUILD_TRAINED: usize = 245;
const BUILD_RECRUITED: usize = 244;
const RUN_REWARD_GENERATION: usize = 228;
const REWARD_HAND_TEAM: usize = 24;
const REWARD_HAND_CHOICES: usize = 28;
const REWARD_HAND_ORDER: usize = 0;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_8: usize = 8;
const RUN_DEADLINE_MS: usize = 424;
const UPGRADE_DEFINITION_ID: usize = 0;
const UPGRADE_DEFINITION_LABEL: usize = 32;
const UPGRADE_DEFINITION_ARTWORK: usize = 64;
const UPGRADE_DEFINITION_PREREQUISITE: usize = 96;
const UPGRADE_DEFINITION_RARITY: usize = 128;
const CATEGORY_SKINS: usize = 112;
const SKIN_ARTWORK: usize = 64;
const ACCOUNT_HANDICAP: usize = 352;
const LOBBY_SLOT_IS_BOT: usize = 89;
const PLAYER_STATE_PEER_ID: usize = 4;
const MOVEMENT_OBJECT_RIG_CHARACTER_PATH: usize = 2120;
const MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER: usize = 968;
const RUN_FINAL: usize = 361;
const RUN_LOOP: usize = 362;
const RUN_READY: usize = 432;
const RUN_PROFILE_RUN_ID: usize = 56;
const RUN_PROFILE_EVENT: usize = 88;
const RUN_ROUND_COMPLETED: usize = 364;
const WALLET_POOLED: usize = 8;
const RUN_MATCH_COMPLETED: usize = 365;
const RUN_ATTEMPT: usize = 232;
const RUN_CHECKPOINTS: usize = 312;
const RUN_SURVIVAL_CLEARS: usize = 376;
const RUN_SURVIVAL_BATTERY: usize = 368;
const RUN_PROFILE_COMPLETION: usize = 120;
const PAIR_SECOND_9: usize = 4;
const PAIR_FIRST_6: usize = 0;
const PAIR_SECOND_10: usize = 8;
const PAIR_SECOND_11: usize = 8;
const RUN_SHOP_GENERATION: usize = 224;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const PAIR_FIRST_7: usize = 0;
const PAIR_SECOND_12: usize = 8;
const PAIR_FIRST_8: usize = 0;
const PAIR_FIRST_9: usize = 0;
const SKIN_LABEL: usize = 32;
const WALLET_COMMIT_AMOUNT: usize = 16;
const WALLET_COMMIT_SERIAL: usize = 24;
const PAIR_SECOND_13: usize = 8;
const PAIR_SECOND_14: usize = 8;
const PAIR_FIRST_10: usize = 0;
const PAIR_SECOND_15: usize = 4;
const PAIR_FIRST_11: usize = 0;
const PAIR_FIRST_12: usize = 0;
const PAIR_FIRST_13: usize = 0;
const PAIR_SECOND_16: usize = 8;
const PAIR_SECOND_17: usize = 8;
const PAIR_SECOND_18: usize = 8;
const PAIR_SECOND_19: usize = 8;
const MOVEMENT_OBJECT: u32 = 21u32;
const WOLF: u32 = 4u32;
const WEAPON: u32 = 1u32;
const ARRAY_VALUE: u32 = 6u32;
const ITEM_OBJECT: u32 = 32u32;
const MODE: i32 = 1i32;
const CASUAL: i32 = 2i32;
const WOOD: u32 = 1u32;
const DOG: u32 = 3u32;
const ARENA_MATCH: i32 = 1i32;
const SURVIVAL_BATTERY: i32 = 2i32;
const CAMPAIGN_LEVEL: i32 = 0i32;
const GREY: u32 = 4u32;

// ArmorProtection::NextShopMaterial
pub(crate) unsafe extern "C" fn armor_protection_next_shop_material(i: u32, m: i32) -> i32 {
    unsafe { ffi::armor_protection_lich_material_next(i, m) }
}

// ArmorProtection::RestoredShopMaterial
pub(crate) unsafe extern "C" fn armor_protection_restored_shop_material(
    i: u32,
    m: i32,
    legacy: bool,
) -> i32 {
    unsafe { ffi::armor_protection_lich_material_restore(i, m, legacy) }
}

// ArmorProtection::MaterialName
pub(crate) unsafe extern "C" fn armor_protection_material_name(m: i32) -> Ptr {
    unsafe { ffi::armor_protection_lich_material_name(m) }
}

// ArmorProtection::Rating
pub(crate) unsafe extern "C" fn armor_protection_rating(row: Ptr) -> f32 {
    unsafe { ffi::armor_protection_lich_armor_rating(row) }
}

// FriendlyProgression::Wallet::Earn
pub(crate) unsafe extern "C" fn wallet_earn(this: Ptr, xp: f64, bank: bool) {
    unsafe {
        crate::economy::earn(&mut *this.cast(), xp, bank);
    }
}

// FriendlyProgression::Wallet::Commit
pub(crate) unsafe extern "C" fn wallet_commit(this: Ptr) {
    unsafe {
        crate::economy::commit(&mut *this.cast());
    }
}

// FriendlyProgression::(anonymous namespace)::Run::CompleteRound
pub(crate) unsafe extern "C" fn run_complete_round(this: Ptr) {
    unsafe {
        if *this.add(RUN_COMPLETED_ROUNDS).cast::<u32>() < 4294967295u32 {
            {
                let place = this.add(RUN_COMPLETED_ROUNDS);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
            };
        }
    }
}

// FriendlyProgression::(anonymous namespace)::Net
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_net() -> Ptr {
    unsafe { ffi::online_instance() }
}

// FriendlyProgression::(anonymous namespace)::Arena
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_arena() -> bool {
    unsafe {
        ffi::std_equal(
            ffi::online_lobby_mode(ffi::friendly_progression_anonymous_namespace_net()),
            c_text(c"com-wolfire-arena"),
        ) || ffi::std_equal(
            ffi::online_lobby_campaign(ffi::friendly_progression_anonymous_namespace_net()),
            c_text(c"com-wolfire-arena"),
        )
    }
}

// FriendlyProgression::(anonymous namespace)::PaidShop
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_paid_shop() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::friendly_progression_enabled()
                && !(*ffi::global_run()
                    .add(RUN_COMPETITIVE_FREE_ONLY)
                    .cast::<bool>()))
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_shop"));
                    }),
                ) != 0i32)
        }
    }
}

// FriendlyProgression::(anonymous namespace)::FreeBuffs
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_free_buffs() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_free_buffs"));
                }),
            ) != 0i32
        }
    }
}

// FriendlyProgression::(anonymous namespace)::Shared
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_shared() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_shared"));
                }),
            ) != 0i32
        }
    }
}

// FriendlyProgression::(anonymous namespace)::Seat
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_seat(mut id: u32) -> Ptr {
    unsafe {
        if (*ffi::friendly_progression_anonymous_namespace_net()
            .add(ONLINE_ONLINE_SESSION)
            .cast::<Ptr>())
        .is_null()
        {
            return NULL;
        }
        let players: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
            .add(ONLINE_ONLINE_SESSION)
            .cast::<Ptr>())
        .add(ONLINE_SESSION_PLAYER_STATES);
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::unordered_map_find(dst, players, (&raw mut id).cast::<u8>());
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_detail_equal(
                it,
                tmp.create(|dst| {
                    ffi::unordered_map_end(dst, players);
                }),
            ) {
                NULL
            } else {
                ffi::node_const_iterator_get(it).add(PAIR_SECOND)
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::Actor
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_actor(id: i32) -> Ptr {
    unsafe {
        let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let obj: Ptr = if !graph.is_null() && (id >= 0i32) {
            ffi::scene_graph_get_object_from_id(graph, id)
        } else {
            NULL
        };
        if !obj.is_null() && ((ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32)) {
            obj
        } else {
            NULL
        }
    }
}

// FriendlyProgression::(anonymous namespace)::NaturalRace
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_natural_race(
    actor: Ptr,
) -> i32 {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)))
                || !(ffi::movement_object_as_has_var(
                    actor,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"species"));
                    }),
                ))
        } {
            return 1i32.wrapping_neg();
        }
        let species: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::movement_object_as_get_int_var(
                actor,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"species"));
                }),
            )
        };
        races::script_tier(species)
    }
}

// FriendlyProgression::(anonymous namespace)::StartingRace
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_starting_race(
    bot: bool,
) -> i32 {
    unsafe {
        if bot
            && (ffi::friendly_progression_enabled()
                || ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net()))
        {
            return 1i32;
        }
        if ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net()) {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                return crate::math::scalar::minimum::<i32>(
                    4i32,
                    crate::math::scalar::maximum::<i32>(
                        0i32,
                        ffi::online_mode_setting(
                            ffi::friendly_progression_anonymous_namespace_net(),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"survival_starting_race"));
                            }),
                        ),
                    ),
                );
            }
        }
        1i32.wrapping_neg()
    }
}

// FriendlyProgression::(anonymous namespace)::HighestRace
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_highest_race(
    seat: Ptr,
) -> i32 {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find(
                dst,
                ffi::global_run().add(RUN_PLAYERS),
                seat.add(PLAYER_STATE_PLAYER_ID),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                found,
                tmp.create(|dst| {
                    ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                }),
            ) && (*ffi::rb_tree_iterator_get(found)
                .add(PAIR_SECOND_2)
                .add(ACCOUNT_RACE)
                .cast::<i32>()
                >= 0i32)
        } {
            return *ffi::rb_tree_iterator_get(found)
                .add(PAIR_SECOND_2)
                .add(ACCOUNT_RACE)
                .cast::<i32>();
        }
        let start: i32 = ffi::friendly_progression_anonymous_namespace_starting_race(
            *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>(),
        );
        if start >= 0i32 {
            return start;
        }
        let actor: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        if !actor.is_null() {
            ffi::friendly_progression_anonymous_namespace_natural_race(actor)
        } else {
            1i32.wrapping_neg()
        }
    }
}

// FriendlyProgression::(anonymous namespace)::CanCarryShopWeapons
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_can_carry_shop_weapons(
    seat: Ptr,
) -> bool {
    unsafe {
        let account_storage = std::pin::pin!(Storage::<8>::new(None));
        let account = account_storage.create(|dst| {
            ffi::map_find(
                dst,
                ffi::global_run().add(RUN_PLAYERS),
                seat.add(PLAYER_STATE_PLAYER_ID),
            );
        });
        let selected: i32 = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_different(
                account,
                tmp.create(|dst| {
                    ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                }),
            ) {
                *ffi::rb_tree_iterator_get(account)
                    .add(PAIR_SECOND_2)
                    .add(ACCOUNT_EQUIPPED_RACE)
                    .cast::<i32>()
            } else {
                1i32.wrapping_neg()
            }
        };
        // Both stock controllers drop weapons as wolves. Use the selected race
        // immediately, including the interval before the new rig is installed.
        (if selected >= 0i32 {
            selected
        } else {
            ffi::friendly_progression_anonymous_namespace_highest_race(seat)
        }) != (WOLF as i32)
    }
}

// FriendlyProgression::(anonymous namespace)::AuthoredRace

// The original actor resource survives rig swaps, including on an older
// save that recorded only the highest purchased tier.
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_authored_race(
    avatar: Ptr,
    path: Ptr,
) -> i32 {
    unsafe {
        if view::characters(avatar.add(OBJECT_OBJ_FILE)).is_empty() {
            return 1i32.wrapping_neg();
        }
        let assets: Ptr = ffi::engine_get_asset_manager(ffi::engine_instance());
        let actor_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let actor = actor_storage.create(|dst| {
            ffi::asset_manager_load_sync(dst, assets, avatar.add(OBJECT_OBJ_FILE));
        });
        if !ffi::asset_ref_valid(actor)
            || view::characters(ffi::asset_ref_get(actor).add(ACTOR_FILE_CHARACTER)).is_empty()
        {
            return 1i32.wrapping_neg();
        }
        let character_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let character = character_storage.create(|dst| {
            ffi::asset_manager_load_sync_2(
                dst,
                assets,
                ffi::asset_ref_get(actor).add(ACTOR_FILE_CHARACTER),
            );
        });
        if !ffi::asset_ref_valid_2(character) {
            return 1i32.wrapping_neg();
        }
        if !path.is_null() {
            ffi::basic_string_assign(path, ffi::asset_ref_get(actor).add(ACTOR_FILE_CHARACTER));
        }
        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let species: Ptr = ffi::character_get_tag(
            ffi::asset_ref_get_2(character),
            tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"species"));
            }),
        );
        races::asset_tier(crate::text::bytes(species))
    }
}

// FriendlyProgression::(anonymous namespace)::LegacyFirstRace
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_legacy_first_race(
    bot: bool,
    highest: i32,
    avatar: Ptr,
) -> i32 {
    unsafe {
        let mut start: i32 = ffi::friendly_progression_anonymous_namespace_starting_race(bot);
        if start < 0i32 {
            start = ffi::friendly_progression_anonymous_namespace_authored_race(avatar);
        }
        // A recorded purchase necessarily started below its final tier.
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            crate::math::scalar::minimum::<i32>(
                (if start < 0i32 {
                    tmp.put(1i32)
                } else {
                    (&raw mut start).cast::<u8>()
                })
                .cast::<i32>()
                .read(),
                crate::math::scalar::maximum::<i32>(0i32, highest.wrapping_sub(1i32)),
            )
        }
    }
}

// FriendlyProgression::(anonymous namespace)::ShopTeam
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_shop_team(
    seat: Ptr,
) -> i32 {
    unsafe {
        if ffi::online_is_free_for_all(ffi::friendly_progression_anonymous_namespace_net()) {
            let slot_2: Ptr = ffi::online_get_lobby_slot(
                ffi::friendly_progression_anonymous_namespace_net(),
                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
            );
            if !slot_2.is_null() {
                return *slot_2.add(LOBBY_SLOT_ORDER).cast::<u32>() as i32;
            }
        }
        if ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()) {
            let assigned: i32 = ffi::online_assigned_mode_team(
                ffi::friendly_progression_anonymous_namespace_net(),
                *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            );
            return if assigned > 0i32 {
                assigned
            } else {
                *seat.add(PLAYER_STATE_TEAM).cast::<i32>()
            };
        }
        if (!ffi::friendly_progression_anonymous_namespace_arena()
            && !(ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net())))
            && !(ffi::online_lobby_force_teams(ffi::friendly_progression_anonymous_namespace_net()))
        {
            return 1i32;
        }
        *seat.add(PLAYER_STATE_TEAM).cast::<i32>()
    }
}

// FriendlyProgression::(anonymous namespace)::Members
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_members(
    output: Ptr,
    team: i32,
    include_bots: bool,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range2);
            });
            while ffi::std_detail_different(begin2, end2) {
                {
                    let row: Ptr = ffi::node_iterator_star(begin2);
                    {
                        let p: Ptr = row.add(PAIR_SECOND);
                        if ((ffi::friendly_progression_anonymous_namespace_shop_team(p) == team)
                            && (include_bots || !(*p.add(PLAYER_STATE_IS_BOT).cast::<bool>())))
                            && (*p.add(PLAYER_STATE_CONNECTED).cast::<bool>()
                                || *p.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                        {
                            ffi::vector_push_back(result_2, row.add(PAIR_FIRST));
                        }
                    }
                }
                ffi::node_iterator_next(begin2);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(result_2).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(result_2).last);
                }),
            );
        }
        ffi::init_vector_2(output, result_2);
        output
    }
}

// FriendlyProgression::(anonymous namespace)::Alive
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_alive(p: Ptr) -> bool {
    unsafe {
        let actor: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
            *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((!actor.is_null() && *actor.add(OBJECT_ENABLED).cast::<bool>())
                && ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT)))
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

// FriendlyProgression::(anonymous namespace)::Balance
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_balance(p: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            if ffi::friendly_progression_anonymous_namespace_shared() {
                (ffi::map_at(
                    ffi::global_run().add(RUN_TEAMS),
                    tmp.put(ffi::friendly_progression_anonymous_namespace_shop_team(p)),
                ))
                .add(TEAM_WALLET)
            } else {
                (ffi::map_at_2(
                    ffi::global_run().add(RUN_PLAYERS),
                    p.add(PLAYER_STATE_PLAYER_ID),
                ))
                .add(ACCOUNT_WALLET)
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::Spendable
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_spendable(
    buyer: Ptr,
) -> f64 {
    unsafe {
        let team: i32 = if ffi::friendly_progression_anonymous_namespace_shared() {
            ffi::friendly_progression_anonymous_namespace_shop_team(buyer)
        } else {
            0i32
        };
        let mut xp: f64 = *ffi::friendly_progression_anonymous_namespace_balance(buyer)
            .add(WALLET_HELD)
            .cast::<f64>();
        {
            let range2: Ptr = ffi::global_pending_restores();
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_2(dst, range2);
            });
            while ffi::std_different_2(begin2, end2) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star(begin2);
                    {
                        let restore: Ptr = entry.add(PAIR_SECOND_3);
                        if (*restore.add(PENDING_RESTORE_TEAM_WALLET).cast::<i32>() == team)
                            && ((team != 0i32)
                                || (*restore.add(PENDING_RESTORE_BUYER).cast::<u32>()
                                    == *buyer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()))
                        {
                            xp = xp - *restore.add(PENDING_RESTORE_COST).cast::<f64>();
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin2);
            }
        }
        xp
    }
}

// FriendlyProgression::(anonymous namespace)::Publish
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_publish() {
    unsafe {
        if !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())) {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::session_mods_publish_feature(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"progression"));
            }));
        }
        *ffi::global_dirty().cast::<bool>() = false;
        *ffi::global_next_send().cast::<f64>() = ffi::online_clock_ms() + 150_f64;
    }
}

// FriendlyProgression::(anonymous namespace)::SpawnEquipment
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_spawn_equipment(
    actor: Ptr,
) -> f64 {
    unsafe {
        if ffi::movement_object_rigged_object(actor).is_null() {
            return 0i32 as f64;
        }
        let mut value: f64 = ffi::online_worn_armor_rating(
            ffi::friendly_progression_anonymous_namespace_net(),
            ffi::object_get_id(actor),
        ) as f64;
        let held_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let held = held_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range2: Ptr = ffi::movement_object_rigged_object(actor)
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::list_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::list_end(dst, range2);
            });
            while ffi::std_different_3(begin2, end2) {
                'body_1: {
                    let attachment: Ptr = ffi::list_iterator_star(begin2);
                    {
                        let item: Ptr = ffi::item_object_script_reader_get_attached(
                            attachment.add(ATTACHED_ITEM_ITEM),
                        );
                        if {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            item.is_null()
                                || !(*((tmp_2.create(|dst| {
                                    ffi::set_insert(dst, held, tmp.put(ffi::object_get_id(item)));
                                }))
                                .add(PAIR_SECOND_4))
                                .cast::<bool>())
                        } {
                            break 'body_1;
                        }
                        let asset: Ptr = ffi::item_object_item_ref(item);
                        if (ffi::item_get_item_type(ffi::asset_ref_get_3(asset)) as i32)
                            == (WEAPON as i32)
                        {
                            value = value
                                + (if ffi::std_equal(
                                    ffi::item_get_label(ffi::asset_ref_get_3(asset)),
                                    c_text(c"knife"),
                                ) {
                                    0.18_f64
                                } else {
                                    0.38f64
                                });
                        }
                    }
                }
                ffi::list_iterator_next(begin2);
            }
        }
        value
    }
}

// FriendlyProgression::(anonymous namespace)::Observe
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_observe(
    actor: Ptr,
) -> Ptr {
    unsafe { spawn::observe(actor) }
}

// FriendlyProgression::(anonymous namespace)::Rule
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_rule(
    key_value: Ptr,
) -> f64 {
    unsafe {
        crate::internal::modloading::rules("progression", [crate::text::bytes(key_value)])
            .map_or(0.0, |[price]| price)
    }
}

// FriendlyProgression::(anonymous namespace)::UpgradePrice
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_upgrade_price(
    rank: i32,
) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            economy::stat_price(
                rank,
                ffi::friendly_progression_anonymous_namespace_rule(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"stat_base"));
                })),
                ffi::friendly_progression_anonymous_namespace_rule(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"stat_linear"));
                })),
                ffi::friendly_progression_anonymous_namespace_rule(tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"stat_quadratic"));
                })),
            )
        }
    }
}

// FriendlyProgression::(anonymous namespace)::BaseBounty
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_base_bounty(
    species: i32,
    large_dog: bool,
) -> f64 {
    unsafe {
        let keys_storage = std::pin::pin!(Storage::<40>::new(None));
        let keys = keys_storage.create(|dst| {
            {
                zero_bytes(dst, 40);
                *dst.add(0).cast::<Ptr>() = c_text(c"bounty_rabbit");
                *dst.add(8).cast::<Ptr>() = c_text(c"bounty_wolf");
                *dst.add(16).cast::<Ptr>() = c_text(c"bounty_dog");
                *dst.add(24).cast::<Ptr>() = c_text(c"bounty_rat");
                *dst.add(32).cast::<Ptr>() = c_text(c"bounty_cat");
            };
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::friendly_progression_anonymous_namespace_rule(tmp_3.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    if large_dog {
                        c_text(c"bounty_large_dog")
                    } else {
                        *(array_element::<8>(
                            keys,
                            crate::math::scalar::maximum::<i32>(
                                0i32,
                                crate::math::scalar::minimum::<i32>(4i32, species),
                            ) as isize,
                        ))
                        .cast::<Ptr>()
                    },
                );
            }))
        }
    }
}

// FriendlyProgression::(anonymous namespace)::Bounty
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_bounty(
    mut victim: Ptr,
    gear: f64,
) -> f64 {
    unsafe {
        let species: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ffi::movement_object_as_has_var(
                victim,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"species"));
                }),
            ) {
                ffi::movement_object_as_get_int_var(
                    victim,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"species"));
                    }),
                )
            } else {
                0i32
            }
        };
        let large: bool = (species == 2i32)
            && (ffi::basic_string_find(
                victim.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                c_text(c"dog_big"),
            ) != 18446744073709551615u64);
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty_for(
                dst,
                ffi::friendly_progression_anonymous_namespace_net(),
                ffi::object_get_id(victim),
            );
        });
        let factor_storage = std::pin::pin!(Storage::<8>::new(None));
        let factor = factor_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = (&raw mut victim).cast::<u8>();
            };
        });
        {
            economy::reward(
                ffi::friendly_progression_anonymous_namespace_base_bounty(species, large),
                if *sample.add(SAMPLE_BASE).cast::<f32>() >= (0i32 as f32) {
                    *sample.add(SAMPLE_BASE).cast::<f32>() as f64
                } else {
                    crate::internal::config::lookup::double("game_difficulty")
                },
                gear,
                friendly_progression_anonymous_namespace_bounty_factor(
                    factor,
                    c_text(c"campaign_vitality_mult"),
                ) as f64,
                friendly_progression_anonymous_namespace_bounty_factor(
                    factor,
                    c_text(c"campaign_damage_mult"),
                ) as f64,
                *sample.add(SAMPLE_PRESSURE).cast::<f32>() as f64,
            )
        }
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_bounty_factor(
    environment: Ptr,
    name: Ptr,
) -> f32 {
    unsafe {
        let victim = *environment.add(0).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if ffi::movement_object_as_has_var(
                    *victim.cast::<Ptr>(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, name);
                    }),
                ) {
                    ffi::movement_object_as_get_float_var(
                        *victim.cast::<Ptr>(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, name);
                        }),
                    )
                } else {
                    1.0f32
                }
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::SampleXPScales
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_sample_xp_scales(
    graph: Ptr,
) {
    unsafe {
        let kills: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_gain_kill"));
                }),
            )
        };
        let damage: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_gain_damage"));
                }),
            )
        };
        let mut survival: bool =
            ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net());
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            ffi::online_enemy_difficulty(dst, ffi::friendly_progression_anonymous_namespace_net());
        });
        {
            let range2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range2);
            });
            while ffi::std_detail_different(begin2, end2) {
                'body_1: {
                    let row: Ptr = ffi::node_iterator_star(begin2);
                    {
                        let player: Ptr = row.add(PAIR_SECOND);
                        if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            || !(*player.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                        {
                            break 'body_1;
                        }
                        let mut hero: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
                            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if hero.is_null()
                            || !(ffi::unique_ptr_as_bool(hero.add(MOVEMENT_OBJECT_AS_CONTEXT)))
                        {
                            break 'body_1;
                        }
                        let mut world: f64 = 0i32 as f64;
                        let mut encounter: f64 = 0i32 as f64;
                        let enemy_storage = std::pin::pin!(Storage::<24>::new(None));
                        let enemy = enemy_storage.create(|dst| {
                            {
                                zero_bytes(dst, 24);
                                *dst.add(0).cast::<Ptr>() = (&raw mut hero).cast::<u8>();
                                *dst.add(8).cast::<Ptr>() = (&raw mut survival).cast::<u8>();
                                *dst.add(16).cast::<Ptr>() = player;
                            };
                        });
                        {
                            let range3: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                'body_2: {
                                    let object: Ptr = *view::cursor(begin3).cast::<Ptr>();
                                    {
                                        let actor: Ptr = object;
                                        if {
                                            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            !friendly_progression_anonymous_namespace_sample_xp_scales_enemy(enemy, actor) || (ffi::movement_object_as_get_int_var(
                                                actor,
                                                 tmp_3.create(|dst|{ffi::init_basic_string(dst, c_text(c"knocked_out"));})
                                            ) != 0i32)
                                        } {
                                            break 'body_2;
                                        }
                                        let spawn: Ptr =
                                            ffi::friendly_progression_anonymous_namespace_observe(
                                                actor,
                                            );
                                        if !(*spawn.add(SPAWN_DEFEATED).cast::<bool>()) {
                                            let mut remaining: f64 = 1.0f64;
                                            {
                                                let tmp_4 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let tmp_5 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let range5: Ptr = tmp_5.create(|dst| {
                                                    {
                                                        let items = tmp_4.create(|dst| {
                                                            {
                                                                zero_bytes(dst, 16);
                                                                *dst.add(0).cast::<Ptr>() =
                                                                    c_text(c"temp_health");
                                                                *dst.add(8).cast::<Ptr>() =
                                                                    c_text(c"blood_health");
                                                            };
                                                        });
                                                        *dst.cast::<Ptr>() = items;
                                                        *dst.add(8).cast::<usize>() = 2;
                                                    };
                                                });
                                                let mut begin5: Ptr =
                                                    ffi::initializer_list_begin(range5);
                                                let end5: Ptr = ffi::initializer_list_end(range5);
                                                while begin5 != end5 {
                                                    {
                                                        let key_value: Ptr = *begin5.cast::<Ptr>();
                                                        {
                                                            if {
                                                                let tmp_6 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                ffi::movement_object_as_has_var(
                                                                    actor,
                                                                    tmp_6.create(|dst| {
                                                                        ffi::init_basic_string(
                                                                            dst, key_value,
                                                                        );
                                                                    }),
                                                                )
                                                            } {
                                                                {
                                                                    let tmp_7 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_8 = std::pin::pin!(
                                                                        Storage::<8>::new(None)
                                                                    );
                                                                    remaining = *(ffi::std_min_2(
                                                                        (&raw mut remaining).cast::<u8>(),
                                                                         tmp_8.put(ffi::movement_object_as_get_float_var(
                                                                            actor,
                                                                             tmp_7.create(|dst|{ffi::init_basic_string(dst, key_value);})
                                                                        ) as f64)
                                                                    )).cast::<f64>();
                                                                }
                                                            }
                                                        }
                                                    }
                                                    begin5 =
                                                        begin5.wrapping_offset((1i32 as isize) * 8);
                                                }
                                            }
                                            {
                                                world = world + (ffi::friendly_progression_anonymous_namespace_bounty(
                                                    actor,
                                                     *spawn.add(SPAWN_EQUIPMENT).cast::<f64>()
                                                ) * ((kills as f64) + ((damage as f64) * crate::math::scalar::maximum::<f64>(0.0f64, remaining))));
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 8);
                            }
                        }
                        let scope_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let scope = scope_storage.create(|dst| {
                            ffi::online_progression_encounter_scope(
                                dst,
                                ffi::friendly_progression_anonymous_namespace_net(),
                                ffi::object_get_id(hero),
                            );
                        });
                        let counted_storage =
                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
                        let counted = counted_storage.create(|dst| {
                            ffi::init_set(dst);
                        });
                        {
                            let range3_2: Ptr = ffi::value_at(scope, c_text(c"actors"));
                            let begin3_2_storage = std::pin::pin!(Storage::<16>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                ffi::value_begin(dst, range3_2);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<16>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                ffi::value_end(dst, range3_2);
                            });
                            while ffi::value_iterator_base_different(begin3_2, end3_2) {
                                {
                                    let id: Ptr = ffi::value_const_iterator_star(begin3_2);
                                    {
                                        let actor_2: Ptr =
                                            ffi::friendly_progression_anonymous_namespace_actor(
                                                ffi::value_as_int(id),
                                            );
                                        if {
                                            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                                            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                                            friendly_progression_anonymous_namespace_sample_xp_scales_enemy(enemy, actor_2) && *((tmp_11.create(|dst|{
                                                ffi::set_insert(dst, counted, tmp_10.put(ffi::object_get_id(actor_2)));
                                            })).add(PAIR_SECOND_4)).cast::<bool>()
                                        } {
                                            encounter = encounter + ffi::friendly_progression_anonymous_namespace_bounty(
                                                actor_2,
                                                 *ffi::friendly_progression_anonymous_namespace_observe(actor_2).add(SPAWN_EQUIPMENT).cast::<f64>()
                                            );
                                        }
                                    }
                                }
                                ffi::value_const_iterator_next(begin3_2);
                            }
                        }
                        {
                            let range3_3: Ptr = ffi::value_at(scope, c_text(c"pending"));
                            let begin3_3_storage = std::pin::pin!(Storage::<16>::new(None));
                            let begin3_3 = begin3_3_storage.create(|dst| {
                                ffi::value_begin(dst, range3_3);
                            });
                            let end3_3_storage = std::pin::pin!(Storage::<16>::new(None));
                            let end3_3 = end3_3_storage.create(|dst| {
                                ffi::value_end(dst, range3_3);
                            });
                            while ffi::value_iterator_base_different(begin3_3, end3_3) {
                                'body_5: {
                                    let pending: Ptr = ffi::value_const_iterator_star(begin3_3);
                                    {
                                        let source: Ptr =
                                            ffi::friendly_progression_anonymous_namespace_actor(
                                                ffi::value_as_int(ffi::value_at(
                                                    pending,
                                                    c_text(c"source"),
                                                )),
                                            );
                                        if !friendly_progression_anonymous_namespace_sample_xp_scales_enemy(enemy, source) {break 'body_5;}
                                        let species: i32 = {
                                            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::movement_object_as_get_int_var(
                                                source,
                                                tmp_12.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"species"));
                                                }),
                                            )
                                        };
                                        let large: bool = (species == 2i32)
                                            && (ffi::basic_string_find(
                                                source.add(MOVEMENT_OBJECT_CHARACTER_PATH),
                                                c_text(c"dog_big"),
                                            ) != 18446744073709551615u64);
                                        {
                                            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            encounter = encounter + economy::reward(
                                                ffi::friendly_progression_anonymous_namespace_base_bounty(species, large),
                                                 if *sample.add(SAMPLE_BASE).cast::<f32>() >= (0i32 as f32) {*sample.add(SAMPLE_BASE).cast::<f32>() as f64} else {
                                                    ffi::string_variant_to_number(
                                                        ffi::config_at(
                                                            ffi::global_config(),
                                                             tmp_13.create(|dst|{ffi::init_basic_string(dst, c_text(c"game_difficulty"));})
                                                        )
                                                    )
                                                },
                                                 ffi::value_as_double(ffi::value_at(pending, c_text(c"equipment"))),
                                                 ffi::value_as_double(ffi::value_at(pending, c_text(c"vitality"))),
                                                 ffi::value_as_double(ffi::value_at(pending, c_text(c"damage"))),
                                                 *sample.add(SAMPLE_PRESSURE).cast::<f32>() as f64
                                            );
                                        }
                                    }
                                }
                                ffi::value_const_iterator_next(begin3_3);
                            }
                        }
                        let scale_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let scale = scale_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(scale, c_text(c"world_remaining")),
                                tmp_14.create(|dst| {
                                    ffi::init_value_2(dst, crate::economy::EARNED_XP * world);
                                }),
                            );
                        }
                        {
                            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(scale, c_text(c"encounter_expected")),
                                tmp_15.create(|dst| {
                                    ffi::init_value_2(
                                        dst,
                                        crate::economy::EARNED_XP
                                            * encounter
                                            * (kills.wrapping_add(damage) as f64),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(scale, c_text(c"encounter_label")),
                                tmp_19.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        tmp_18.create(|dst| {
                                            ffi::value_as_string(
                                                dst,
                                                tmp_17.create(|dst| {
                                                    ffi::value_get(
                                                        dst,
                                                        scope,
                                                        c_text(c"label"),
                                                        tmp_16.create(|dst| {
                                                            ffi::init_value_3(
                                                                dst,
                                                                c_text(c"Current encounter"),
                                                            );
                                                        }),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        if ffi::value_different(
                            ffi::map_at_4(
                                ffi::global_run().add(RUN_XP_SCALES),
                                player.add(PLAYER_STATE_PLAYER_ID),
                            ),
                            scale,
                        ) {
                            ffi::value_assign(
                                ffi::map_at_4(
                                    ffi::global_run().add(RUN_XP_SCALES),
                                    player.add(PLAYER_STATE_PLAYER_ID),
                                ),
                                scale,
                            );
                            *ffi::global_dirty().cast::<bool>() = true;
                        }
                    }
                }
                ffi::node_iterator_next(begin2);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_sample_xp_scales_enemy(
    environment: Ptr,
    actor: Ptr,
) -> bool {
    unsafe {
        let hero = *environment.add(0).cast::<Ptr>();
        let survival = *environment.add(8).cast::<Ptr>();
        let player = *environment.add(16).cast::<Ptr>();
        {
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (((actor.is_null() || (actor == *hero.cast::<Ptr>()))
                    || !(ffi::unique_ptr_as_bool(actor.add(MOVEMENT_OBJECT_AS_CONTEXT))))
                    || !(ffi::movement_object_as_has_var(
                        actor,
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"species"));
                        }),
                    )))
                    || !(ffi::movement_object_as_has_var(
                        actor,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"knocked_out"));
                        }),
                    ))
            } {
                return false;
            }
            if *survival.cast::<bool>() {
                let params: Ptr = ffi::object_get_script_params(actor);
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    return (*actor.add(OBJECT_ENABLED).cast::<bool>()
                        && ffi::script_params_has_param(
                            params,
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Survival Team"));
                            }),
                        ))
                        && (ffi::script_params_as_get_int(
                            params,
                            tmp_4.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Survival Team"));
                            }),
                        ) == *player.add(PLAYER_STATE_TEAM).cast::<i32>());
                }
            }
            !(ffi::movement_object_as_on_same_team(*hero.cast::<Ptr>(), actor))
        }
    }
}

// FriendlyProgression::(anonymous namespace)::PlayerStats
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_player_stats(
    output: Ptr,
    player: Ptr,
) -> Ptr {
    unsafe {
        let cache: Ptr = ffi::map_at_5(
            ffi::global_stats_cache(),
            player.add(PLAYER_STATE_PLAYER_ID),
        );
        let now: f64 = ffi::online_clock_ms();
        if (now < *cache.add(PAIR_FIRST_2).cast::<f64>())
            && !(ffi::value_is_null(cache.add(PAIR_SECOND_5)))
        {
            ffi::init_value_5(output, cache.add(PAIR_SECOND_5));
            return output;
        }
        *cache.add(PAIR_FIRST_2).cast::<f64>() = now + 200_f64;
        let stats_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let stats = stats_storage.create(|dst| {
            ffi::init_value(dst);
        });
        let build_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
        let build = build_storage.create(|dst| {
            ffi::friendly_progression_get_build(
                dst,
                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"player")),
                tmp.create(|dst| {
                    ffi::init_value_6(dst, *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>());
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"name")),
                tmp_2.create(|dst| {
                    ffi::init_value_4(dst, player.add(PLAYER_STATE_PLAYERNAME));
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"damage_rank")),
                tmp_3.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_DAMAGE).cast::<i32>());
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"speed_rank")),
                tmp_4.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_SPEED).cast::<i32>());
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"bone_health_rank")),
                tmp_5.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_BONE_HEALTH).cast::<i32>());
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"flesh_health_rank")),
                tmp_6.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_FLESH_HEALTH).cast::<i32>());
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"fall_resistance_rank")),
                tmp_7.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_FALL_RESISTANCE).cast::<i32>());
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"fall_resistance")),
                tmp_8.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        (1.0f32
                            - economy::fall_damage_multiplier(
                                *build.add(STAT_RANKS_FALL_RESISTANCE).cast::<i32>(),
                            )) as f64,
                    );
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"stealth_passive_rank")),
                tmp_9.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_STEALTH_PASSIVE).cast::<i32>());
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"stealth_active_rank")),
                tmp_10.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_STEALTH_ACTIVE).cast::<i32>());
                }),
            );
        }
        if ffi::friendly_progression_anonymous_namespace_free_buffs() {
            {
                let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(stats, c_text(c"luck_rank")),
                    tmp_11.create(|dst| {
                        ffi::init_value_7(dst, *build.add(STAT_RANKS_LUCK).cast::<i32>());
                    }),
                );
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(stats, c_text(c"reward_chance")),
                    tmp_12.create(|dst| {
                        ffi::init_value_2(
                            dst,
                            economy::reward_chance(*build.add(STAT_RANKS_LUCK).cast::<i32>()),
                        );
                    }),
                );
            }
            if ffi::friendly_progression_anonymous_namespace_shared() {
                let mut miss: f64 = 1.0f64;
                {
                    let range4: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                        .add(ONLINE_ONLINE_SESSION)
                        .cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin4 = begin4_storage.create(|dst| {
                        ffi::unordered_map_begin(dst, range4);
                    });
                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end4 = end4_storage.create(|dst| {
                        ffi::unordered_map_end_2(dst, range4);
                    });
                    while ffi::std_detail_different(begin4, end4) {
                        {
                            let entry: Ptr = ffi::node_iterator_star(begin4);
                            {
                                if *entry
                                    .add(PAIR_SECOND)
                                    .add(PLAYER_STATE_CONNECTED)
                                    .cast::<bool>()
                                    || *entry
                                        .add(PAIR_SECOND)
                                        .add(PLAYER_STATE_IS_BOT)
                                        .cast::<bool>()
                                {
                                    {
                                        let tmp_13 = std::pin::pin!(Storage::<256>::new(Some(
                                            ffi::drop_build
                                        )));
                                        miss = miss
                                            * (1.0f64
                                                - economy::reward_chance(
                                                    *((tmp_13.create(|dst| {
                                                        ffi::friendly_progression_get_build(
                                                            dst,
                                                            *entry.add(PAIR_FIRST).cast::<u32>(),
                                                        );
                                                    }))
                                                    .add(STAT_RANKS_LUCK))
                                                    .cast::<i32>(),
                                                ));
                                    }
                                }
                            }
                        }
                        ffi::node_iterator_next(begin4);
                    }
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(stats, c_text(c"shared_reward_chance")),
                        tmp_14.create(|dst| {
                            ffi::init_value_2(dst, 1.0f64 - miss);
                        }),
                    );
                }
            }
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"passive_range")),
                tmp_15.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        1.0 - crate::economy::PASSIVE_STEALTH
                            .total(*build.add(STAT_RANKS_STEALTH_PASSIVE).cast::<i32>()),
                    );
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"active_range")),
                tmp_16.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        economy::stealth_range_multiplier(
                            *build.add(STAT_RANKS_STEALTH_ACTIVE).cast::<i32>(),
                        ) as f64,
                    );
                }),
            );
        }
        let mut actor: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
            *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        let value_storage = std::pin::pin!(Storage::<8>::new(None));
        let value = value_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = (&raw mut actor).cast::<u8>();
            };
        });
        {
            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"durability")),
                tmp_19.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        1.0f64
                            / crate::math::scalar::maximum::<f64>(
                                1E-5_f64,
                                friendly_progression_anonymous_namespace_player_stats_value(
                                    value,
                                    c_text(c"p_damage_multiplier"),
                                    1_f64,
                                ),
                            ),
                    );
                }),
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"damage")),
                tmp_20.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        friendly_progression_anonymous_namespace_player_stats_value(
                            value,
                            c_text(c"p_attack_damage_mult"),
                            1_f64,
                        ),
                    );
                }),
            );
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"bone_health")),
                tmp_21.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        ffi::value_as_double(ffi::value_at_2(stats, c_text(c"durability")))
                            * (economy::durability_multiplier(
                                *build.add(STAT_RANKS_BONE_HEALTH).cast::<i32>(),
                            ) as f64),
                    );
                }),
            );
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"flesh_health")),
                tmp_22.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        ffi::value_as_double(ffi::value_at_2(stats, c_text(c"durability")))
                            * (economy::durability_multiplier(
                                *build.add(STAT_RANKS_FLESH_HEALTH).cast::<i32>(),
                            ) as f64),
                    );
                }),
            );
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"throw_distance_rank")),
                tmp_23.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_THROW_DISTANCE).cast::<i32>());
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"throw_speed_rank")),
                tmp_24.create(|dst| {
                    ffi::init_value_7(dst, *build.add(STAT_RANKS_THROW_SPEED).cast::<i32>());
                }),
            );
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"throw_distance")),
                tmp_25.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        friendly_progression_anonymous_namespace_player_stats_value(
                            value,
                            c_text(c"scaling_throw_distance"),
                            1_f64,
                        ) * (economy::throw_distance_multiplier(
                            *build.add(STAT_RANKS_THROW_DISTANCE).cast::<i32>(),
                        ) as f64),
                    );
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"throw_speed")),
                tmp_26.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        friendly_progression_anonymous_namespace_player_stats_value(
                            value,
                            c_text(c"scaling_throw_speed"),
                            1_f64,
                        ) * (economy::throw_speed_multiplier(
                            *build.add(STAT_RANKS_THROW_SPEED).cast::<i32>(),
                        ) as f64),
                    );
                }),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"movement")),
                tmp_27.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        friendly_progression_anonymous_namespace_player_stats_value(
                            value,
                            c_text(c"p_speed_mult"),
                            1_f64,
                        ) * (economy::speed_multiplier(*build.add(STAT_RANKS_SPEED).cast::<i32>())
                            as f64),
                    );
                }),
            );
        }
        let armor_storage = std::pin::pin!(Storage::<36>::new(None));
        let armor = armor_storage.create(|dst| {
            ffi::online_worn_armor_coverage(
                dst,
                ffi::friendly_progression_anonymous_namespace_net(),
                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            );
        });
        if *ffi::global_run().add(RUN_OPEN).cast::<bool>() {
            {
                let mut region: u32 = 0i32 as u32;
                while (region as u64) < ffi::array_size(armor) {
                    {
                        if *(build
                            .add(BUILD_ARMOR)
                            .wrapping_add(((region as u64) as usize).wrapping_mul(4)))
                        .cast::<i32>()
                            != 0i32
                        {
                            *(armor.wrapping_add(((region as u64) as usize).wrapping_mul(4)))
                                .cast::<i32>() = *(build
                                .add(BUILD_ARMOR)
                                .wrapping_add(((region as u64) as usize).wrapping_mul(4)))
                            .cast::<i32>();
                        }
                    }
                    region = region.wrapping_add(1u32);
                }
            }
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<1>::new(None));
            let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"armor_rating")),
                tmp_29.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        (if *ffi::global_run().add(RUN_OPEN).cast::<bool>()
                            && ffi::std_any_of(
                                armor,
                                ffi::array_end(armor),
                                tmp_28.create(|dst| {
                                    {
                                        zero_bytes(dst, 1);
                                    };
                                }),
                            )
                        {
                            ffi::armor_protection_rating(armor)
                        } else {
                            ffi::online_worn_armor_rating(
                                ffi::friendly_progression_anonymous_namespace_net(),
                                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            )
                        }) as f64,
                    );
                }),
            );
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"armor_reduction")),
                tmp_30.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        1.0f64
                            - (1.0f64
                                / (1.0f64
                                    + ffi::value_as_double(ffi::value_at_2(
                                        stats,
                                        c_text(c"armor_rating"),
                                    )))),
                    );
                }),
            );
        }
        let regional_rules: bool = {
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !actor.is_null()
                && ffi::movement_object_has_function(
                    actor,
                    tmp_31.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"float ArmorImpactFactor()"));
                    }),
                )
        };
        let metal: bool = {
            let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (!actor.is_null()
                && ffi::movement_object_as_has_var(
                    actor,
                    tmp_32.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"g_wearing_metal_armor"));
                    }),
                ))
                && ffi::movement_object_as_get_bool_var(
                    actor,
                    tmp_33.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"g_wearing_metal_armor"));
                    }),
                )
        };
        let mode: i32 = {
            if regional_rules {
                crate::internal::config::lookup::integer("armor_localized")
            } else {
                0i32
            }
        };
        {
            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"armor_mode")),
                tmp_35.create(|dst| {
                    ffi::init_value_7(dst, mode);
                }),
            );
        }
        let authored: i32 = if regional_rules {
            ffi::online_authored_armor_regions(
                ffi::friendly_progression_anonymous_namespace_net(),
                *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            )
        } else {
            0i32
        };
        let mut generated: i32 = 0i32;
        if regional_rules {
            {
                let tmp_36 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_37 = std::pin::pin!(Storage::<16>::new(None));
                let range3: Ptr = tmp_37.create(|dst| {
                    {
                        let items = tmp_36.create(|dst| {
                            {
                                zero_bytes(dst, 16);
                                *dst.add(0).cast::<Ptr>() = c_text(c"campaign_armor_regions");
                                *dst.add(8).cast::<Ptr>() = c_text(c"progression_armor_regions");
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 2;
                    };
                });
                let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                let end3: Ptr = ffi::initializer_list_end(range3);
                while begin3 != end3 {
                    {
                        let key_value: Ptr = *begin3.cast::<Ptr>();
                        {
                            if {
                                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::movement_object_as_has_var(
                                    actor,
                                    tmp_38.create(|dst| {
                                        ffi::init_basic_string(dst, key_value);
                                    }),
                                )
                            } {
                                {
                                    let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    generated = generated
                                        | ffi::movement_object_as_get_int_var(
                                            actor,
                                            tmp_39.create(|dst| {
                                                ffi::init_basic_string(dst, key_value);
                                            }),
                                        );
                                }
                            }
                        }
                    }
                    begin3 = begin3.wrapping_offset((1i32 as isize) * 8);
                }
            }
            if *ffi::global_run().add(RUN_OPEN).cast::<bool>() {
                {
                    let mut i: u32 = 0i32 as u32;
                    while (i as u64) < ffi::array_size(build.add(BUILD_ARMOR)) {
                        {
                            if *(build
                                .add(BUILD_ARMOR)
                                .wrapping_add(((i as u64) as usize).wrapping_mul(4)))
                            .cast::<i32>()
                                != 0i32
                            {
                                generated = generated | 1i32.wrapping_shl(i);
                            }
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
            }
        }
        {
            let tmp_40 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"armor_whole_body")),
                tmp_40.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        if mode == 0i32 {
                            metal || (generated != 0i32)
                        } else {
                            ((mode == 1i32) && metal) && !(authored != 0i32)
                        },
                    );
                }),
            );
        }
        {
            let tmp_41 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"armor_regions")),
                tmp_41.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        if mode == 1i32 {
                            authored | generated
                        } else {
                            0i32
                        },
                    );
                }),
            );
        }
        {
            let tmp_42 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(stats, c_text(c"armor")),
                tmp_42.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range2: Ptr = armor;
            let mut begin2: Ptr = range2;
            let end2: Ptr = ffi::array_end(range2);
            while begin2 != end2 {
                {
                    let tier: i32 = *begin2.cast::<i32>();
                    {
                        {
                            let tmp_43 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at_2(stats, c_text(c"armor")),
                                tmp_43.create(|dst| {
                                    ffi::init_value_7(dst, tier);
                                }),
                            );
                        }
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        ffi::value_assign(cache.add(PAIR_SECOND_5), stats);
        ffi::init_value_5(output, stats);
        output
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_player_stats_value(
    environment: Ptr,
    key_value: Ptr,
    fallback: f64,
) -> f64 {
    unsafe {
        let actor = *environment.add(0).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                if !(*actor.cast::<Ptr>()).is_null()
                    && ffi::movement_object_as_has_var(
                        *actor.cast::<Ptr>(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, key_value);
                        }),
                    )
                {
                    ffi::movement_object_as_get_float_var(
                        *actor.cast::<Ptr>(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, key_value);
                        }),
                    ) as f64
                } else {
                    fallback
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_player_stats_callback(
    _environment: Ptr,
    tier: i32,
) -> bool {
    tier > 0i32
}

// FriendlyProgression::(anonymous namespace)::BankCombatXPImmediately
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_bank_combat_xp_immediately()
-> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((ffi::friendly_progression_anonymous_namespace_arena()
                || ffi::online_is_survival_mode(
                    ffi::friendly_progression_anonymous_namespace_net(),
                ))
                || ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()))
                && !(ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_loss_damage"));
                    }),
                ) != 0i32))
                && !(ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_loss_death"));
                    }),
                ) != 0i32)
        }
    }
}

// FriendlyProgression::(anonymous namespace)::CommitPooledXP
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_commit_pooled_xp() {
    unsafe {
        {
            let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_2(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end(dst, range2);
            });
            while ffi::std_different(begin2, end2) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                    {
                        ffi::wallet_commit(entry.add(PAIR_SECOND_2).add(ACCOUNT_WALLET));
                    }
                }
                ffi::rb_tree_iterator_next_2(begin2);
            }
        }
        {
            let range2_2: Ptr = ffi::global_run().add(RUN_TEAMS);
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                ffi::map_begin_3(dst, range2_2);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                ffi::map_end_3(dst, range2_2);
            });
            while ffi::std_different_4(begin2_2, end2_2) {
                {
                    let entry_2: Ptr = ffi::rb_tree_iterator_star_3(begin2_2);
                    {
                        ffi::wallet_commit(entry_2.add(PAIR_SECOND_6).add(TEAM_WALLET));
                    }
                }
                ffi::rb_tree_iterator_next_3(begin2_2);
            }
        }
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

// FriendlyProgression::(anonymous namespace)::PersonalXPWallet

// Nightmare bots keep a personal training wallet even when their team shares XP.
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_personal_xp_wallet(
    seat: Ptr,
) -> Ptr {
    unsafe {
        if if *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
            *(((ffi::map_at_2(
                ffi::global_run().add(RUN_PLAYERS),
                seat.add(PLAYER_STATE_PLAYER_ID),
            ))
            .add(ACCOUNT_BUILD))
            .add(BUILD_AI))
            .cast::<i32>()
                != 3i32
        } else {
            ffi::friendly_progression_anonymous_namespace_shared()
        } {
            return NULL;
        }
        (ffi::map_at_2(
            ffi::global_run().add(RUN_PLAYERS),
            seat.add(PLAYER_STATE_PLAYER_ID),
        ))
        .add(ACCOUNT_WALLET)
    }
}

// FriendlyProgression::(anonymous namespace)::RewardKill
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_kill(
    killer: Ptr,
    fighter: Ptr,
    reward: f64,
) {
    let reward = crate::economy::EARNED_XP * reward;
    unsafe {
        let mut team: i32 = ffi::friendly_progression_anonymous_namespace_shop_team(killer);
        let bank: bool = ffi::friendly_progression_anonymous_namespace_bank_combat_xp_immediately();
        if ffi::friendly_progression_anonymous_namespace_shared() {
            ffi::wallet_earn(
                (ffi::map_at_6(
                    ffi::global_run().add(RUN_TEAMS),
                    (&raw mut team).cast::<u8>(),
                ))
                .add(TEAM_WALLET),
                reward,
                bank,
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range2: Ptr = tmp.create(|dst| {
                ffi::friendly_progression_anonymous_namespace_members(dst, team, true);
            });
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                'body_1: {
                    let id: u32 = *view::cursor(begin2).cast::<u32>();
                    {
                        let p: Ptr = ffi::friendly_progression_anonymous_namespace_seat(id);
                        if !ffi::friendly_progression_anonymous_namespace_alive(p) {
                            break 'body_1;
                        }
                        let actor: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
                            *p.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if !ffi::movement_object_as_on_same_team(actor, fighter) {
                            break 'body_1;
                        }
                        {
                            let wallet: Ptr =
                                ffi::friendly_progression_anonymous_namespace_personal_xp_wallet(p);
                            if !wallet.is_null() {
                                ffi::wallet_earn(wallet, reward, bank);
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 4);
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::RewardRecipients
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_recipients(
    recipients: Ptr,
    reward: f64,
    bank: bool,
) {
    let reward = crate::economy::EARNED_XP * reward;
    unsafe {
        let paid_teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let paid_teams = paid_teams_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let range2: Ptr = recipients;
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
                    let seat: Ptr = *view::cursor(begin2).cast::<Ptr>();
                    {
                        let mut team: i32 =
                            ffi::friendly_progression_anonymous_namespace_shop_team(seat);
                        if {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            ffi::friendly_progression_anonymous_namespace_shared()
                                && *((tmp.create(|dst| {
                                    ffi::set_insert_2(
                                        dst,
                                        paid_teams,
                                        (&raw mut team).cast::<u8>(),
                                    );
                                }))
                                .add(PAIR_SECOND_4))
                                .cast::<bool>()
                        } {
                            ffi::wallet_earn(
                                (ffi::map_at_6(
                                    ffi::global_run().add(RUN_TEAMS),
                                    (&raw mut team).cast::<u8>(),
                                ))
                                .add(TEAM_WALLET),
                                reward,
                                bank,
                            );
                        }
                        {
                            let wallet: Ptr =
                                ffi::friendly_progression_anonymous_namespace_personal_xp_wallet(
                                    seat,
                                );
                            if !wallet.is_null() {
                                ffi::wallet_earn(wallet, reward, bank);
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

/// Preserve team credit before personal credit. Shared XP can still have a
/// second recipient when a bot manages its own top-tier AI wallet. No wallet
/// borrow spans the lookup or insertion of another account.
unsafe fn seat_wallets(seat: Ptr, mut apply: impl FnMut(&mut crate::economy::Wallet)) {
    unsafe {
        if friendly_progression_anonymous_namespace_shared() {
            let mut team = friendly_progression_anonymous_namespace_shop_team(seat);
            let row = ffi::map_at_6(ffi::global_run().add(RUN_TEAMS), (&raw mut team).cast());
            apply(&mut *row.add(TEAM_WALLET).cast());
        }
        let personal = friendly_progression_anonymous_namespace_personal_xp_wallet(seat);
        if !personal.is_null() {
            apply(&mut *personal.cast());
        }
    }
}

// FriendlyProgression::(anonymous namespace)::ApplyHit
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_apply_hit(
    victim: Ptr,
    attacker: Ptr,
    damage: f32,
    defeat: bool,
) {
    unsafe {
        if victim.is_null() || !(ffi::unique_ptr_as_bool(victim.add(MOVEMENT_OBJECT_AS_CONTEXT))) {
            return;
        }
        let spawn: Ptr = ffi::friendly_progression_anonymous_namespace_observe(victim);
        if *spawn.add(SPAWN_DEFEATED).cast::<bool>() {
            return;
        }
        *spawn.add(SPAWN_ENGAGED).cast::<bool>() = true;
        *spawn.add(SPAWN_DEFEATED).cast::<bool>() = defeat;
        let hostile: bool = ((!attacker.is_null()
            && ffi::unique_ptr_as_bool(attacker.add(MOVEMENT_OBJECT_AS_CONTEXT)))
            && (attacker != victim))
            && !ffi::movement_object_as_on_same_team(victim, attacker);
        let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let seat = seat_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if hostile
            && ffi::online_try_get_player_state(
                ffi::friendly_progression_anonymous_namespace_net(),
                seat,
                ffi::object_get_id(attacker),
            )
        {
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                defeat
                    && (ffi::online_mode_setting(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"progression_gain_kill"));
                        }),
                    ) != 0i32)
            } {
                ffi::friendly_progression_anonymous_namespace_reward_kill(
                    seat,
                    attacker,
                    ffi::friendly_progression_anonymous_namespace_bounty(
                        victim,
                        *spawn.add(SPAWN_EQUIPMENT).cast::<f64>(),
                    ),
                );
            } else {
                if {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    !defeat
                        && (ffi::online_mode_setting(
                            ffi::friendly_progression_anonymous_namespace_net(),
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"progression_gain_damage"));
                            }),
                        ) != 0i32)
                } {
                    let reward: f64 = ffi::friendly_progression_anonymous_namespace_bounty(
                        victim,
                        *spawn.add(SPAWN_EQUIPMENT).cast::<f64>(),
                    ) * (damage as f64);
                    let bank: bool =
                        ffi::friendly_progression_anonymous_namespace_bank_combat_xp_immediately();
                    seat_wallets(seat, |w| {
                        crate::economy::earn(w, reward * crate::economy::EARNED_XP, bank)
                    });
                }
            }
        }
        if ffi::online_try_get_player_state(
            ffi::friendly_progression_anonymous_namespace_net(),
            seat,
            ffi::object_get_id(victim),
        ) {
            let handicap: bool = (defeat && !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                && ffi::friendly_progression_has_handicap(
                    *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                );
            if {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                handicap
                    || (ffi::online_mode_setting(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                if defeat {
                                    c_text(c"progression_loss_death")
                                } else {
                                    c_text(c"progression_loss_damage")
                                },
                            );
                        }),
                    ) != 0i32)
            } {
                // Use the opponent's threat for combat and the victim's own bounty
                // for unattributed damage, including a fall with no last attacker.
                let bounty: f64 = if hostile {
                    ffi::friendly_progression_anonymous_namespace_bounty(
                        attacker,
                        *ffi::friendly_progression_anonymous_namespace_observe(attacker)
                            .add(SPAWN_EQUIPMENT)
                            .cast::<f64>(),
                    )
                } else {
                    ffi::friendly_progression_anonymous_namespace_bounty(
                        victim,
                        *spawn.add(SPAWN_EQUIPMENT).cast::<f64>(),
                    )
                };
                let amount: f64 = {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    bounty
                        * (if defeat {
                            ffi::friendly_progression_anonymous_namespace_rule(tmp_5.create(
                                |dst| {
                                    ffi::init_basic_string(dst, c_text(c"death_loss_factor"));
                                },
                            ))
                        } else {
                            ffi::friendly_progression_anonymous_namespace_rule(tmp_6.create(
                                |dst| {
                                    ffi::init_basic_string(dst, c_text(c"damage_loss_factor"));
                                },
                            )) * (damage as f64)
                        })
                };
                seat_wallets(seat, |w| {
                    if handicap {
                        crate::economy::earn(w, crate::economy::EARNED_XP * amount, true);
                    } else {
                        crate::economy::lose(w, amount, defeat);
                    }
                });
            }
        }
        *ffi::global_dirty().cast::<bool>() = true;
    }
}
// FriendlyProgression::(anonymous namespace)::TeamTier::Add
pub(crate) unsafe extern "C" fn team_tier_add(this: Ptr, id: u32, next_tier: i32) {
    unsafe {
        ffi::friendly_progression_anonymous_namespace_lich_team_tier(this, id, next_tier);
    }
}

// FriendlyProgression::(anonymous namespace)::TierKey
unsafe fn friendly_progression_anonymous_namespace_tier_key(
    output: Ptr,
    id: Ptr,
    tier: i32,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_2(
                output,
                tmp.create(|dst| {
                    ffi::std_add(dst, id, c_text(c":"));
                }),
                tmp_2.create(|dst| {
                    ffi::std_to_string(dst, tier);
                }),
            );
            output
        }
    }
}

// FriendlyProgression::(anonymous namespace)::RewardKey

// The tier belongs to the purchase even when the same shop card advances
// to another material, race or level of training.
unsafe fn friendly_progression_anonymous_namespace_reward_key(output: Ptr, offer: Ptr) -> Ptr {
    unsafe {
        let race = *offer.add(OFFER_NEXT_RACE).cast::<i32>();
        if race >= 0 {
            bodies::key(output, race);
            return output;
        }
        if *offer.add(OFFER_ARMOR_MATERIAL).cast::<i32>() != 0
            || ffi::std_equal(offer.add(OFFER_ID), c_text(c"ai"))
        {
            friendly_progression_anonymous_namespace_tier_key(
                output,
                offer.add(OFFER_ID),
                *offer.add(OFFER_RARITY).cast::<i32>(),
            );
            return output;
        }
        ffi::init_basic_string_2(output, offer.add(OFFER_ID));
        output
    }
}

// FriendlyProgression::(anonymous namespace)::WeaponPrice
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_weapon_price(
    weapon: Ptr,
) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::friendly_progression_anonymous_namespace_rule(tmp_2.create(|dst| {
                ffi::std_add_3(
                    dst,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"weapon_"));
                    }),
                    weapon.add(CATEGORY_PRICE_FAMILY),
                );
            }))
            .ceil() as i32
        }
    }
}

// FriendlyProgression::(anonymous namespace)::ShopIssued
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_shop_issued(
    item: Ptr,
) -> bool {
    unsafe {
        let params: Ptr = ffi::object_get_script_params(item);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued Weapon"));
                }),
            ) || ffi::script_params_has_param(
                params,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Progression Issued To Slot"));
                }),
            )
        }
    }
}

// FriendlyProgression::(anonymous namespace)::RemoveSoldWeapon
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_remove_sold_weapon(
    item: Ptr,
    skin: Ptr,
) {
    unsafe {
        let id: i32 = ffi::object_get_id(item);
        if !(*item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>()) {
            // Authored weapons return with the same ID on a cold load.
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    ffi::map_at_7(
                        ffi::global_run().add(RUN_SOLD_AUTHORED),
                        tmp.put(ffi::online_get_original_id(
                            ffi::friendly_progression_anonymous_namespace_net(),
                            id,
                        )),
                    ),
                    if ffi::std_equal_2(
                        tmp_2.create(|dst| {
                            ffi::weapon_categories_old_item_path(dst, skin.add(SKIN_ID));
                        }),
                        item.add(OBJECT_OBJ_FILE),
                    ) {
                        skin.add(SKIN_ID)
                    } else {
                        item.add(OBJECT_OBJ_FILE)
                    },
                );
            }
        }
        ffi::map_editor_delete_id(
            *((ffi::engine_get_scene_graph(ffi::engine_instance())).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            id,
        );
    }
}

// FriendlyProgression::(anonymous namespace)::Carried
unsafe fn friendly_progression_anonymous_namespace_carried(
    output: Ptr,
    player: Ptr,
    inventory: Ptr,
    slot_2: i32,
) -> Ptr {
    unsafe {
        let item: Ptr = *(inventory
            .add(WEAPON_INVENTORY_SLOTS)
            .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(8)))
        .cast::<Ptr>();
        if item.is_null() {
            {
                zero_bytes(output, 56);
                *output.add(CARRIED_WEAPON_ITEM).cast::<Ptr>() = NULL;
                *output.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>() = NULL;
                *output.add(CARRIED_WEAPON_SKIN).cast::<Ptr>() = NULL;
                ffi::init_basic_string_3(output.add(CARRIED_WEAPON_KEY));
            };
            return output;
        }
        let result_2_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_carried_weapon)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_carried_weapon(dst);
        });
        *result_2.add(CARRIED_WEAPON_ITEM).cast::<Ptr>() = item;
        *result_2.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>() = ffi::weapon_categories_for_item(
            item.add(OBJECT_OBJ_FILE),
            result_2.add(CARRIED_WEAPON_SKIN),
        );
        if (!(*result_2.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>()).is_null()
            && !ffi::friendly_progression_anonymous_namespace_shop_issued(item))
            && (ffi::item_object_held_by_whom(item)
                == *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>())
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    result_2.add(CARRIED_WEAPON_KEY),
                     tmp_7.create(|dst|{
                        ffi::std_add_3(
                            dst,
                             tmp_6.create(|dst|{
                                ffi::std_add_5(
                                    dst,
                                     tmp_5.create(|dst|{
                                        ffi::std_add_2(
                                            dst,
                                             tmp_3.create(|dst|{
                                                ffi::std_add_5(
                                                    dst,
                                                     tmp_2.create(|dst|{
                                                        ffi::std_add_4(dst, c_text(c"sell_"), tmp.create(|dst|{ffi::std_to_string(dst, slot_2);}));
                                                    }),
                                                     c_text(c"_")
                                                );
                                            }),
                                             tmp_4.create(|dst|{
                                                ffi::std_to_string(
                                                    dst,
                                                     ffi::online_get_original_id(
                                                        ffi::friendly_progression_anonymous_namespace_net(),
                                                         ffi::object_get_id(item)
                                                    )
                                                );
                                            })
                                        );
                                    }),
                                     c_text(c"_")
                                );
                            }),
                             (*result_2.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>()).add(CATEGORY_ID)
                        );
                    })
                );
            }
        }
        ffi::init_carried_weapon_2(output, result_2);
        output
    }
}

// Dropping the physical object leaves the purchase and socket assignment alone.
// Recheck the common ID here on the host in case a replacement is already held.
unsafe fn drop_carried(subject: Ptr, key: &[u8]) -> bool {
    let [slot @ b'0'..=b'3', b':', common @ ..] = key else {
        return false;
    };
    let slot = usize::from(*slot - b'0');
    unsafe {
        let owner = *subject.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
        let actor = ffi::friendly_progression_anonymous_namespace_actor(owner);
        if actor.is_null() {
            return false;
        }
        let mut inventory = [NULL; 4];
        let ptr = inventory.as_mut_ptr().cast();
        ffi::init_weapon_inventory(
            ptr,
            ffi::engine_get_scene_graph(ffi::engine_instance()),
            actor,
        );
        let mut item = inventory[slot];
        if item.is_null() {
            item = ffi::weapon_inventory_supporting_grip(ptr, slot as i32);
        }
        if item.is_null() || ffi::item_object_held_by_whom(item) != owner {
            return false;
        }
        let net = ffi::friendly_progression_anonymous_namespace_net();
        let id = ffi::online_get_original_id(net, ffi::object_get_id(item));
        if id.to_string().as_bytes() != common {
            return false;
        }
        super::weapon_inventory::detach(net, actor, item);
        true
    }
}

// FriendlyProgression::(anonymous namespace)::Sell
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_sell(
    buyer: Ptr,
    subject: Ptr,
    key_value: Ptr,
) -> bool {
    unsafe {
        if view::characters(key_value).is_empty() {
            return false;
        }
        let actor: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
            *subject.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
        let inventory = inventory_storage.create(|dst| {
            ffi::init_weapon_inventory(
                dst,
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                actor,
            );
        });
        {
            let mut slot_2: i32 = 0i32;
            while slot_2 < 4i32 {
                'body_1: {
                    let held_storage =
                        std::pin::pin!(Storage::<56>::new(Some(ffi::drop_carried_weapon)));
                    let held = held_storage.create(|dst| {
                        friendly_progression_anonymous_namespace_carried(
                            dst, subject, inventory, slot_2,
                        );
                    });
                    if ffi::std_different_5(held.add(CARRIED_WEAPON_KEY), key_value) {
                        break 'body_1;
                    }
                    let id: i32 = ffi::object_get_id(*held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>());
                    ffi::movement_object_network_detach_item(actor, id);
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_execute(
                            actor,
                            tmp_3.create(|dst| {
                                ffi::std_add_5(
                                    dst,
                                    tmp_2.create(|dst| {
                                        ffi::std_add_4(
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
                        ffi::online_send(
                            ffi::friendly_progression_anonymous_namespace_net(),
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
                    ffi::friendly_progression_anonymous_namespace_remove_sold_weapon(
                        *held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>(),
                        *held.add(CARRIED_WEAPON_SKIN).cast::<Ptr>(),
                    );
                    ffi::wallet_earn(
                        ffi::friendly_progression_anonymous_namespace_balance(buyer),
                        crate::economy::held_sale_price(
                            ffi::friendly_progression_anonymous_namespace_weapon_price(
                                *held.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>(),
                            ),
                        ),
                        true,
                    );
                    return true;
                }
                slot_2 = slot_2.wrapping_add(1i32);
            }
        }
        false
    }
}

// FriendlyProgression::(anonymous namespace)::FirstCategory
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_first_category(
    build: Ptr,
    dagger: bool,
) -> Ptr {
    unsafe {
        {
            let range2: Ptr = build.add(BUILD_WEAPONS);
            let mut begin2: Ptr = range2;
            let end2: Ptr = ffi::array_end_2(range2);
            while begin2 != end2 {
                {
                    let assignment: Ptr = begin2;
                    {
                        let weapon: Ptr =
                            ffi::weapon_categories_find(assignment.add(ASSIGNED_WEAPON_CATEGORY));
                        if !weapon.is_null()
                            && ((*weapon.add(CATEGORY_OFFHAND).cast::<bool>() as i32)
                                == (dagger as i32))
                        {
                            return assignment;
                        }
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 40);
            }
        }
        NULL
    }
}

// FriendlyProgression::(anonymous namespace)::AssignmentFits
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_assignment_fits(
    build: Ptr,
    slot_2: i32,
    weapon: Ptr,
) -> bool {
    unsafe {
        let other: Ptr = if (slot_2 >= 0i32) && (slot_2 < 2i32) {
            ffi::weapon_categories_find(
                (build
                    .add(BUILD_WEAPONS)
                    .wrapping_add(((1i32.wrapping_sub(slot_2) as u64) as usize).wrapping_mul(40)))
                .add(ASSIGNED_WEAPON_CATEGORY),
            )
        } else {
            NULL
        };
        ffi::friendly_progression_anonymous_namespace_lich_assignment_fits(
            slot_2,
            *weapon.add(CATEGORY_GRIP_HANDS).cast::<i32>(),
            if !other.is_null() {
                *other.add(CATEGORY_GRIP_HANDS).cast::<i32>()
            } else {
                1i32.wrapping_neg()
            },
            *weapon.add(CATEGORY_CAN_SHEATHE).cast::<bool>(),
        ) != 0i32
    }
}

// FriendlyProgression::(anonymous namespace)::AutomaticSocket
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_automatic_socket(
    seat: Ptr,
    build: Ptr,
    weapon: Ptr,
) -> i32 {
    unsafe {
        let actor: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
        let inventory = inventory_storage.create(|dst| {
            ffi::init_weapon_inventory(
                dst,
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                actor,
            );
        });
        let mut allowed: u32 = 0i32 as u32;
        let mut occupied: u32 = 0i32 as u32;
        {
            let mut slot_2: i32 = 0i32;
            while slot_2 < 4i32 {
                {
                    if view::characters(
                        (build
                            .add(BUILD_WEAPONS)
                            .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40)))
                        .add(ASSIGNED_WEAPON_CATEGORY),
                    )
                    .is_empty()
                        && ffi::friendly_progression_anonymous_namespace_assignment_fits(
                            build, slot_2, weapon,
                        )
                    {
                        allowed = allowed | 1u32.wrapping_shl(slot_2 as u32);
                    }
                    if !(*(inventory
                        .add(WEAPON_INVENTORY_SLOTS)
                        .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(8)))
                    .cast::<Ptr>())
                    .is_null()
                    {
                        occupied = occupied | 1u32.wrapping_shl(slot_2 as u32);
                    }
                }
                slot_2 = slot_2.wrapping_add(1i32);
            }
        }
        ffi::friendly_progression_anonymous_namespace_lich_auto_slot(
            allowed,
            occupied,
            ffi::weapon_inventory_free_hands(inventory),
            *weapon.add(CATEGORY_GRIP_HANDS).cast::<i32>(),
            *weapon.add(CATEGORY_OFFHAND).cast::<bool>(),
        )
    }
}

// FriendlyProgression::(anonymous namespace)::AvailableWeapons
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_available_weapons(
    output: Ptr,
    seat: Ptr,
) -> Ptr {
    unsafe {
        let members_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let members = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            members_storage.create(|dst| {
                (if ffi::friendly_progression_anonymous_namespace_shared() {
                    {
                        ffi::friendly_progression_anonymous_namespace_members(
                            dst,
                            ffi::friendly_progression_anonymous_namespace_shop_team(seat),
                            true,
                        );
                    }
                } else {
                    ffi::init_vector_3(
                        dst,
                        tmp_2.create(|dst| {
                            {
                                let items = tmp.create(|dst| {
                                    {
                                        zero_bytes(dst, 4);
                                        *dst.add(0).cast::<u32>() =
                                            *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 1;
                            };
                        }),
                    )
                });
            })
        };
        let assigned_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let assigned = assigned_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_2(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end(dst, range2);
            });
            while ffi::std_different(begin2, end2) {
                {
                    let account: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                    {
                        {
                            let range3: Ptr = account
                                .add(PAIR_SECOND_2)
                                .add(ACCOUNT_BUILD)
                                .add(BUILD_WEAPONS);
                            let mut begin3: Ptr = range3;
                            let end3: Ptr = ffi::array_end_2(range3);
                            while begin3 != end3 {
                                {
                                    let slot_2: Ptr = begin3;
                                    {
                                        if !(view::characters(slot_2.add(ASSIGNED_WEAPON_CATEGORY))
                                            .is_empty())
                                        {
                                            {
                                                let tmp_3 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                tmp_3.create(|dst| {
                                                    ffi::set_emplace(
                                                        dst,
                                                        assigned,
                                                        slot_2.add(ASSIGNED_WEAPON_PURCHASE),
                                                        slot_2.add(ASSIGNED_WEAPON_CATEGORY),
                                                    );
                                                });
                                            }
                                        }
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 40);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin2);
            }
        }
        let available_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let available = available_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let range2_2: Ptr = members;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let mut id: u32 = *view::cursor(begin2_2).cast::<u32>();
                    {
                        {
                            let range3_2: Ptr = (ffi::map_at_2(
                                ffi::global_run().add(RUN_PLAYERS),
                                (&raw mut id).cast::<u8>(),
                            ))
                            .add(ACCOUNT_WEAPONS);
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                ffi::set_begin(dst, range3_2);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                ffi::set_end(dst, range3_2);
                            });
                            while ffi::std_different_6(begin3_2, end3_2) {
                                {
                                    let category: Ptr = ffi::rb_tree_const_iterator_star(begin3_2);
                                    {
                                        if {
                                            let tmp_4 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_pair
                                            )));
                                            !(ffi::set_count(
                                                assigned,
                                                tmp_4.create(|dst| {
                                                    ffi::init_pair(
                                                        dst,
                                                        (&raw mut id).cast::<u8>(),
                                                        category,
                                                    );
                                                }),
                                            ) != 0u64)
                                        } {
                                            {
                                                let tmp_5 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                tmp_5.create(|dst| {
                                                    ffi::map_emplace(
                                                        dst,
                                                        available,
                                                        category,
                                                        (&raw mut id).cast::<u8>(),
                                                    );
                                                });
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_const_iterator_next(begin3_2);
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 4);
            }
        }
        ffi::init_map_2(output, available);
        output
    }
}

// FriendlyProgression::(anonymous namespace)::AvailableCopy
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_available_copy(
    seat: Ptr,
    category: Ptr,
) -> u32 {
    unsafe {
        let available_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let available = available_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_available_weapons(dst, seat);
        });
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find_2(dst, available, category);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_equal_3(
                found,
                tmp.create(|dst| {
                    ffi::map_end_4(dst, available);
                }),
            ) {
                4294967295u32
            } else {
                *ffi::rb_tree_const_iterator_get(found)
                    .add(PAIR_SECOND_7)
                    .cast::<u32>()
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::AssignWeapon
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_assign_weapon(
    mut target: u32,
    slot_2: i32,
    category: Ptr,
    purchase: u32,
) {
    unsafe {
        ffi::online_progression_weapon_changed(
            ffi::friendly_progression_anonymous_namespace_net(),
            target,
            slot_2,
        );
        {
            let tmp = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_assigned_weapon)));
            ffi::assigned_weapon_assign(
                (((ffi::map_at_2(
                    ffi::global_run().add(RUN_PLAYERS),
                    (&raw mut target).cast::<u8>(),
                ))
                .add(ACCOUNT_BUILD))
                .add(BUILD_WEAPONS))
                .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40)),
                tmp.create(|dst| {
                    {
                        zero_bytes(dst, 40);
                        ffi::init_basic_string_2(dst.add(ASSIGNED_WEAPON_CATEGORY), category);
                        *dst.add(ASSIGNED_WEAPON_PURCHASE).cast::<u32>() = purchase;
                    };
                }),
            );
        }
    }
}

// FriendlyProgression::(anonymous namespace)::FloorWeapon
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_floor_weapon(
    item: Ptr,
    skin: Ptr,
) -> Ptr {
    unsafe {
        if (((((!(*item.add(OBJECT_ENABLED).cast::<bool>())
            || !(ffi::asset_ref_valid_3(ffi::item_object_item_ref(item))))
            || ((ffi::item_get_item_type(ffi::asset_ref_get_3(ffi::item_object_item_ref(item)))
                as i32)
                != (WEAPON as i32)))
            || ffi::item_object_is_held(item))
            || (ffi::item_object_stuck_in_whom(item) >= 0i32))
            || ffi::item_object_is_in_flight(item))
            || ffi::friendly_progression_anonymous_namespace_shop_issued(item)
        {
            return NULL;
        }
        ffi::weapon_categories_for_item(item.add(OBJECT_OBJ_FILE), skin)
    }
}

// FriendlyProgression::(anonymous namespace)::FloorTrash
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_floor_trash(
    output: Ptr,
    sell: bool,
) -> Ptr {
    unsafe {
        let sale_storage = std::pin::pin!(Storage::<16>::new(None));
        let sale = sale_storage.create(|dst| {
            ffi::init_floor_sale(dst);
        });
        let scene: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if scene.is_null() || (*scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).is_null() {
            copy_bytes(sale, output, 16);
            return output;
        }
        let items_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let items = items_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let range2: Ptr = scene.add(SCENE_GRAPH_ITEM_OBJECTS);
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
                        let item: Ptr = object;
                        if sell {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_2(items, tmp.put(ffi::object_get_id(item)));
                            }
                        } else {
                            {
                                let category: Ptr =
                                    ffi::friendly_progression_anonymous_namespace_floor_weapon(
                                        item,
                                    );
                                if !category.is_null() {
                                    {
                                        let place = sale.add(FLOOR_SALE_COUNT);
                                        *place.cast::<i32>() =
                                            (*place.cast::<i32>()).wrapping_add(1i32);
                                    };
                                    {
                                        let place = sale.add(FLOOR_SALE_PRICE);
                                        *place.cast::<f64>() = *place.cast::<f64>() + (ffi::friendly_progression_anonymous_namespace_weapon_price(category) as f64);
                                    };
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        // Deletion mutates item_objects_. Resolve each candidate again before paying for it.
        {
            let range2_2: Ptr = items;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_2: {
                    let id: i32 = *view::cursor(begin2_2).cast::<i32>();
                    {
                        let obj: Ptr = if ffi::scene_graph_does_object_with_id_exist(scene, id) {
                            ffi::scene_graph_get_object_from_id(scene, id)
                        } else {
                            NULL
                        };
                        if obj.is_null()
                            || ((ffi::object_get_type(obj) as i32) != (ITEM_OBJECT as i32))
                        {
                            break 'body_2;
                        }
                        let item_2: Ptr = obj;
                        let mut skin: Ptr = NULL;
                        {
                            let category_2: Ptr =
                                ffi::friendly_progression_anonymous_namespace_floor_weapon_2(
                                    item_2,
                                    (&raw mut skin).cast::<u8>(),
                                );
                            if !category_2.is_null() {
                                {
                                    let place = sale.add(FLOOR_SALE_COUNT);
                                    *place.cast::<i32>() =
                                        (*place.cast::<i32>()).wrapping_add(1i32);
                                };
                                {
                                    let place = sale.add(FLOOR_SALE_PRICE);
                                    *place.cast::<f64>() = *place.cast::<f64>() + (ffi::friendly_progression_anonymous_namespace_weapon_price(category_2) as f64);
                                };
                                ffi::friendly_progression_anonymous_namespace_remove_sold_weapon(
                                    item_2, skin,
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_2, 4);
            }
        }
        {
            let place = sale.add(FLOOR_SALE_PRICE);
            *place.cast::<f64>() = crate::economy::floor_sale_price(*place.cast::<f64>());
        };
        copy_bytes(sale, output, 16);
        output
    }
}

// FriendlyProgression::(anonymous namespace)::SellFloorTrash
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_sell_floor_trash(
    host: Ptr,
) -> bool {
    unsafe {
        let sale_storage = std::pin::pin!(Storage::<16>::new(None));
        let sale = sale_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_floor_trash(dst, true);
        });
        if !(*sale.add(FLOOR_SALE_COUNT).cast::<i32>() != 0i32) {
            return false;
        }
        if ffi::friendly_progression_anonymous_namespace_shared() {
            ffi::wallet_earn(
                ffi::friendly_progression_anonymous_namespace_balance(host),
                *sale.add(FLOOR_SALE_PRICE).cast::<f64>(),
                true,
            );
            return true;
        }
        let recipients_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let recipients = recipients_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        {
            let range2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range2);
            });
            while ffi::std_detail_different(begin2, end2) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin2);
                    {
                        if *entry
                            .add(PAIR_SECOND)
                            .add(PLAYER_STATE_CONNECTED)
                            .cast::<bool>()
                            && !(*entry
                                .add(PAIR_SECOND)
                                .add(PLAYER_STATE_IS_BOT)
                                .cast::<bool>())
                        {
                            ffi::vector_push_back(recipients, entry.add(PAIR_FIRST));
                        }
                    }
                }
                ffi::node_iterator_next(begin2);
            }
        }
        if view::elements::<4>(recipients).is_empty() {
            ffi::vector_push_back(recipients, host.add(PLAYER_STATE_PLAYER_ID));
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(recipients).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(recipients).last);
                }),
            );
        }
        let mut remaining: f64 = *sale.add(FLOOR_SALE_PRICE).cast::<f64>();
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<4>(recipients).len() {
                {
                    let share: f64 = ffi::friendly_progression_anonymous_namespace_lich_floor_share(
                        remaining,
                        (view::elements::<4>(recipients).len()).wrapping_sub(i),
                    );
                    ffi::wallet_earn(
                        (ffi::map_at_2(
                            ffi::global_run().add(RUN_PLAYERS),
                            view::elements::<4>(recipients).get(i),
                        ))
                        .add(ACCOUNT_WALLET),
                        share,
                        true,
                    );
                    remaining = remaining - share;
                }
                i = i.wrapping_add(1u64);
            }
        }
        true
    }
}

// FriendlyProgression::(anonymous namespace)::CanTarget
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_can_target(
    buyer: Ptr,
    subject: Ptr,
) -> bool {
    unsafe {
        if subject.is_null()
            || (!(*subject.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                && !(*subject.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
        {
            return false;
        }
        if ffi::friendly_progression_anonymous_namespace_shared()
            && ffi::online_is_lobby_host(
                ffi::friendly_progression_anonymous_namespace_net(),
                *buyer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
            )
        {
            return true;
        }
        (ffi::friendly_progression_anonymous_namespace_shop_team(buyer)
            == ffi::friendly_progression_anonymous_namespace_shop_team(subject))
            && (*subject.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                || (*buyer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                    == *subject.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()))
    }
}

// FriendlyProgression::(anonymous namespace)::Rotation
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_rotation(
    output: Ptr,
    mut team: i32,
) -> Ptr {
    unsafe {
        let list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let list = list_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_members(dst, team, true);
        });
        let members_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let members = members_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        {
            let range2: Ptr = list;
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
                    let id: u32 = *view::cursor(begin2).cast::<u32>();
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            ffi::vector_push_back_3(
                                members,
                                tmp.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(LICH_MEMBER_SEAT).cast::<u32>() = id;
                                        *dst.add(LICH_MEMBER_BOT).cast::<bool>() =
                                            *ffi::friendly_progression_anonymous_namespace_seat(id)
                                                .add(PLAYER_STATE_IS_BOT)
                                                .cast::<bool>();
                                    };
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2, 4);
            }
        }
        ffi::friendly_progression_anonymous_namespace_lich_team_rotate(
            view::elements::<8>(members).first,
            view::elements::<8>(members).len(),
            *((ffi::map_at_6(
                ffi::global_run().add(RUN_TEAMS),
                (&raw mut team).cast::<u8>(),
            ))
            .add(TEAM_LAST_RECIPIENT))
            .cast::<u32>(),
        );
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<8>(members).len() {
                {
                    *(view::elements::<4>(list).get(i)).cast::<u32>() =
                        *((view::elements::<8>(members).get(i)).add(LICH_MEMBER_SEAT))
                            .cast::<u32>();
                }
                i = i.wrapping_add(1u64);
            }
        }
        ffi::init_vector_2(output, list);
        output
    }
}

// FriendlyProgression::(anonymous namespace)::HealCeiling
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_heal_ceiling(
    rounds: u32,
) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            economy::heal_ceiling(
                rounds,
                ffi::friendly_progression_anonymous_namespace_rule(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"restore_base"));
                })),
                ffi::friendly_progression_anonymous_namespace_rule(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"restore_per_round"));
                })),
            )
        }
    }
}

// FriendlyProgression::(anonymous namespace)::HealPrice
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_heal_price(
    mut id: u32,
    ceiling: i32,
) -> i32 {
    unsafe {
        let seat: Ptr = ffi::friendly_progression_anonymous_namespace_seat(id);
        let actor: Ptr = if !seat.is_null() {
            ffi::friendly_progression_anonymous_namespace_actor(
                *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            )
        } else {
            NULL
        };
        if !actor.is_null()
            && ffi::map_count(ffi::global_pending_restores(), (&raw mut id).cast()) == 0
        {
            crate::objects::movementobject::restore_state(actor).price(ceiling)
        } else {
            0
        }
    }
}

// FriendlyProgression::(anonymous namespace)::HealingTeam
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_healing_team(
    output: Ptr,
    payer: Ptr,
) -> Ptr {
    unsafe {
        let members_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let members = members_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let self_value: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
            *payer.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
        );
        if self_value.is_null() {
            ffi::init_vector_2(output, members);
            return output;
        }
        ffi::vector_push_back(members, payer.add(PLAYER_STATE_PLAYER_ID));
        {
            let range2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range2);
            });
            while ffi::std_detail_different(begin2, end2) {
                'body_1: {
                    let entry: Ptr = ffi::node_iterator_star(begin2);
                    {
                        let seat: Ptr = entry.add(PAIR_SECOND);
                        if (*entry.add(PAIR_FIRST).cast::<u32>()
                            == *payer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>())
                            || (!(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                && !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                        {
                            break 'body_1;
                        }
                        let ally: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
                            *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                        );
                        if !ally.is_null() && ffi::movement_object_as_on_same_team(self_value, ally)
                        {
                            ffi::vector_push_back(members, entry.add(PAIR_FIRST));
                        }
                    }
                }
                ffi::node_iterator_next(begin2);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::cursor(tmp.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(members).first);
                        }))
                        .wrapping_offset(((1i32 as i64) as isize).wrapping_mul(4)),
                    );
                }),
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(members).last);
                }),
            );
        }
        ffi::init_vector_2(output, members);
        output
    }
}

// FriendlyProgression::(anonymous namespace)::Catalog
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_catalog(
    output: Ptr,
    buyer: Ptr,
    target: Ptr,
    free_choice: bool,
) -> Ptr {
    unsafe {
        let offers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let offers = offers_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        if *ffi::global_run().add(RUN_RESTRICT_UPGRADES).cast::<bool>()
            && ffi::set_empty(ffi::global_run().add(RUN_MAP_UPGRADES))
        {
            ffi::init_vector_7(output, offers);
            return output;
        }
        let mut team_id: i32 = ffi::friendly_progression_anonymous_namespace_shop_team(buyer);
        let team: Ptr = ffi::map_at_6(
            ffi::global_run().add(RUN_TEAMS),
            (&raw mut team_id).cast::<u8>(),
        );
        let mut shared: bool = ffi::friendly_progression_anonymous_namespace_shared();
        let choices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let choices = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            choices_storage.create(|dst| {
                (if shared {
                    {
                        ffi::friendly_progression_anonymous_namespace_rotation(dst, team_id);
                    }
                } else {
                    ffi::init_vector_3(
                        dst,
                        tmp_2.create(|dst| {
                            {
                                let items = tmp.create(|dst| {
                                    {
                                        zero_bytes(dst, 4);
                                        *dst.add(0).cast::<u32>() =
                                            *target.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 1;
                            };
                        }),
                    )
                });
            })
        };
        let offer_storage = std::pin::pin!(Storage::<16>::new(None));
        let offer = offer_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = offers;
                *dst.add(8).cast::<Ptr>() = (&raw mut shared).cast::<u8>();
            };
        });
        {
            for stat in &catalog::STATS {
                'body_1: {
                    {
                        if {
                            (stat.rank == STAT_RANKS_LUCK)
                                && !ffi::friendly_progression_anonymous_namespace_free_buffs()
                        } {
                            break 'body_1;
                        }
                        let eligible_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let eligible = eligible_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        let mut low: i32 = 50i32;
                        let mut high: i32 = 0i32;
                        let mut cost: f64 = 0i32 as f64;
                        {
                            let range3: Ptr = choices;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                'body_2: {
                                    let mut id: u32 = *view::cursor(begin3).cast::<u32>();
                                    {
                                        let rank: i32 = {
                                            let tmp_4 = std::pin::pin!(Storage::<256>::new(Some(
                                                ffi::drop_build
                                            )));
                                            *((tmp_4.create(|dst| {
                                                ffi::friendly_progression_get_build(dst, id);
                                            }))
                                            .add(stat.rank))
                                            .cast::<i32>()
                                        };
                                        if rank >= 50i32 {
                                            break 'body_2;
                                        }
                                        low = crate::math::scalar::minimum::<i32>(low, rank);
                                        high = crate::math::scalar::maximum::<i32>(high, rank);
                                        ffi::vector_push_back(eligible, (&raw mut id).cast::<u8>());
                                        cost = cost + (ffi::friendly_progression_anonymous_namespace_upgrade_price(rank) as f64);
                                    }
                                }
                                view::advance_cursor(begin3, 4);
                            }
                        }
                        if view::elements::<4>(eligible).is_empty() {
                            break 'body_1;
                        }
                        let first = stat.percent(low);
                        let last = stat.percent(high);
                        let detail_storage = std::pin::pin!(Storage::<376>::new(Some(
                            ffi::drop_basic_ostringstream
                        )));
                        let detail = detail_storage.create(|dst| {
                            ffi::init_basic_ostringstream(dst);
                        });
                        ffi::basic_ostream_append(
                            ffi::std_append(detail, c_text(stat.prefix)),
                            crate::math::scalar::minimum::<f64>(first, last),
                        );
                        if first != last {
                            ffi::basic_ostream_append(
                                ffi::std_append(detail, c_text(c"\xe2\x80\x93")),
                                crate::math::scalar::maximum::<f64>(first, last),
                            );
                        }
                        ffi::std_append(detail, c_text(stat.benefit));
                        if shared {
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(detail, c_text(c" for ")),
                                    view::elements::<4>(eligible).len(),
                                ),
                                if view::elements::<4>(eligible).len() == (1i32 as u64) {
                                    c_text(c" teammate")
                                } else {
                                    c_text(c" teammates")
                                },
                            );
                        }
                        ffi::std_append(detail, c_text(c"."));
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            friendly_progression_anonymous_namespace_catalog_offer(
                                offer,
                                tmp_5.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(stat.key));
                                }),
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(stat.label));
                                }),
                                tmp_7.create(|dst| {
                                    ffi::basic_ostringstream_str(dst, detail);
                                }),
                                if free_choice {
                                    cost / (view::elements::<4>(eligible).len() as f64)
                                } else {
                                    cost
                                },
                                0i32,
                                *(view::elements::<4>(eligible).first).cast::<u32>(),
                                0i32,
                                0i32,
                            );
                        }
                        ffi::vector_assign(
                            (view::elements::<160>(offers).back()).add(OFFER_STAT_RECIPIENTS),
                            ffi::std_move(eligible),
                        );
                    }
                }
            }
        }
        // Prefer the first injured teammate in rotation. A healthy player can
        // still see the round's price ceiling in the paid shop.
        let rounds: u32 = if free_choice {
            0i32 as u32
        } else {
            *ffi::global_run().add(RUN_COMPLETED_ROUNDS).cast::<u32>()
        };
        let full_cost: i32 = ffi::friendly_progression_anonymous_namespace_heal_ceiling(rounds);
        let mut heal_recipient: Ptr = NULL;
        let mut heal_cost: i32 = 0i32;
        {
            let range2_2: Ptr = choices;
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_2).last);
            });
            'cycle_3: while view::cursor(begin2_2) != view::cursor(end2_2) {
                'body_3: {
                    let mut id_2: u32 = *view::cursor(begin2_2).cast::<u32>();
                    {
                        if ffi::map_count(
                            ffi::global_pending_restores(),
                            (&raw mut id_2).cast::<u8>(),
                        ) != 0u64
                        {
                            break 'body_3;
                        }
                        let seat: Ptr = ffi::friendly_progression_anonymous_namespace_seat(id_2);
                        let character: Ptr = if !seat.is_null() {
                            ffi::friendly_progression_anonymous_namespace_actor(
                                *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                            )
                        } else {
                            NULL
                        };
                        if character.is_null() {
                            break 'body_3;
                        }
                        let state = crate::objects::movementobject::restore_state(character);
                        if !state.available {
                            break 'body_3;
                        }
                        if state.injured() {
                            heal_recipient = seat;
                            heal_cost = state.price(full_cost);
                            break 'cycle_3;
                        }
                        if !free_choice && heal_recipient.is_null() {
                            heal_recipient = seat;
                        }
                    }
                }
                view::advance_cursor(begin2_2, 4);
            }
        }
        if {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !heal_recipient.is_null()
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_shop_heal"));
                    }),
                ) != 0i32)
        } {
            // Free draws use the item's base value for weighting. Only purchases are priced by injury.
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                friendly_progression_anonymous_namespace_catalog_offer(
                    offer,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"restore_health"));
                    }),
                    tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Restore health"));
                    }),
                    tmp_12.create(|dst| {
                        ffi::std_add_5(
                            dst,
                            tmp_11.create(|dst| {
                                ffi::std_add_6(
                                    dst,
                                    c_text(c"Heal all injuries and stop bleeding for "),
                                    heal_recipient.add(PLAYER_STATE_PLAYERNAME),
                                );
                            }),
                            c_text(c"."),
                        );
                    }),
                    (if free_choice { full_cost } else { heal_cost }) as f64,
                    0i32,
                    *heal_recipient.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    0i32,
                    0i32,
                );
            }
            if !free_choice {
                let heal: Ptr = view::elements::<160>(offers).back();
                *heal.add(OFFER_FULL_COST).cast::<i32>() = full_cost;
                *heal.add(OFFER_HEAL_QUOTE).cast::<i32>() = heal_cost;
                {
                    *heal.add(OFFER_COST).cast::<f64>() = crate::math::scalar::minimum::<f64>(
                        heal_cost as f64,
                        crate::math::scalar::maximum::<f64>(
                            0.0f64,
                            ffi::friendly_progression_anonymous_namespace_spendable(buyer),
                        ),
                    );
                }
                if *heal.add(OFFER_COST).cast::<f64>() < (heal_cost as f64) {
                    {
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
                        ffi::basic_string_assign_2(
                            heal.add(OFFER_DESCRIPTION),
                            tmp_20.create(|dst| {
                                ffi::std_add_5(
                                    dst,
                                    tmp_19.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_17.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    tmp_16.create(|dst| {
                                                        ffi::std_add_6(
                                                            dst,
                                                            c_text(
                                                                c"Spend your remaining XP to heal ",
                                                            ),
                                                            heal_recipient
                                                                .add(PLAYER_STATE_PLAYERNAME),
                                                        );
                                                    }),
                                                    c_text(c" for "),
                                                );
                                            }),
                                            tmp_18.create(|dst| {
                                                ffi::std_to_string(
                                                    dst,
                                                    ffi::round(
                                                        (100.0f64
                                                            * *heal.add(OFFER_COST).cast::<f64>())
                                                            / (heal_cost as f64),
                                                    )
                                                        as i32,
                                                );
                                            }),
                                        );
                                    }),
                                    c_text(c"% of their injuries."),
                                );
                            }),
                        );
                    }
                }
            }
        }
        bodies::cards(offer, offers, choices, free_choice);
        {
            let tmp_30 = std::pin::pin!(Storage::<36>::new(None));
            let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
            let range2_4: Ptr = tmp_31.create(|dst| {
                {
                    let items = tmp_30.create(|dst| {
                        {
                            zero_bytes(dst, 36);
                            *dst.add(0).cast::<u32>() = 3u32;
                            *dst.add(4).cast::<u32>() = 4u32;
                            *dst.add(8).cast::<u32>() = 7u32;
                            *dst.add(12).cast::<u32>() = 8u32;
                            *dst.add(16).cast::<u32>() = 5u32;
                            *dst.add(20).cast::<u32>() = 6u32;
                            *dst.add(24).cast::<u32>() = 2u32;
                            *dst.add(28).cast::<u32>() = 1u32;
                            *dst.add(32).cast::<u32>() = 0u32;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 9;
                };
            });
            let mut begin2_4: Ptr = ffi::initializer_list_begin_2(range2_4);
            let end2_4: Ptr = ffi::initializer_list_end_2(range2_4);
            while begin2_4 != end2_4 {
                'body_5: {
                    let i: u32 = *begin2_4.cast::<u32>();
                    {
                        let armor_storage = std::pin::pin!(Storage::<16>::new(None));
                        let armor = armor_storage.create(|dst| {
                            ffi::init_team_tier(dst);
                        });
                        {
                            let range3_2: Ptr = choices;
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
                                    let mut id_4: u32 = *view::cursor(begin3_2).cast::<u32>();
                                    {
                                        ffi::team_tier_add(
                                            armor,
                                            id_4,
                                            ffi::armor_protection_next_shop_material(
                                                i,
                                                *((((ffi::map_at_2(
                                                    ffi::global_run().add(RUN_PLAYERS),
                                                    (&raw mut id_4).cast::<u8>(),
                                                ))
                                                .add(ACCOUNT_BUILD))
                                                .add(BUILD_ARMOR))
                                                .wrapping_add(
                                                    ((i as u64) as usize).wrapping_mul(4),
                                                ))
                                                .cast::<i32>(),
                                            ),
                                        );
                                    }
                                }
                                view::advance_cursor(begin3_2, 4);
                            }
                        }
                        if !(*armor.add(TEAM_TIER_NEXT).cast::<i32>() != 0i32) {
                            break 'body_5;
                        }
                        let material_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let material = material_storage.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                ffi::armor_protection_material_name(
                                    *armor.add(TEAM_TIER_NEXT).cast::<i32>(),
                                ),
                            );
                        });
                        {
                            let tmp_32 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_33 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_34 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_35 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_36 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_37 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            friendly_progression_anonymous_namespace_catalog_offer(
                                offer,
                                tmp_33.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        c_text(c"armor_"),
                                        tmp_32.create(|dst| {
                                            ffi::std_to_string_2(dst, i);
                                        }),
                                    );
                                }),
                                tmp_35.create(|dst| {
                                    ffi::std_add_5(
                                        dst,
                                        tmp_34.create(|dst| {
                                            ffi::std_add(dst, material, c_text(c" / "));
                                        }),
                                        *(array_element::<8>(ffi::global_regions(), i as isize))
                                            .cast::<Ptr>(),
                                    );
                                }),
                                tmp_37.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_36.create(|dst| {
                                            ffi::std_add(dst, material, c_text(c" for "));
                                        }),
                                        (ffi::friendly_progression_anonymous_namespace_seat(
                                            *armor.add(TEAM_TIER_RECIPIENT).cast::<u32>(),
                                        ))
                                        .add(PLAYER_STATE_PLAYERNAME),
                                    );
                                }),
                                economy::armor_price(i, *armor.add(TEAM_TIER_NEXT).cast::<i32>())
                                    as f64,
                                *armor.add(TEAM_TIER_NEXT).cast::<i32>(),
                                *armor.add(TEAM_TIER_RECIPIENT).cast::<u32>(),
                                (*armor.add(TEAM_TIER_TOTAL).cast::<i32>())
                                    .wrapping_sub(*armor.add(TEAM_TIER_MISSING).cast::<i32>()),
                                *armor.add(TEAM_TIER_TOTAL).cast::<i32>(),
                            );
                        }
                        *((view::elements::<160>(offers).back()).add(OFFER_ARMOR_MATERIAL))
                            .cast::<i32>() = *armor.add(TEAM_TIER_NEXT).cast::<i32>();
                    }
                }
                begin2_4 = begin2_4.wrapping_offset((1i32 as isize) * 4);
            }
        }
        let recipients_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let recipients = recipients_storage.create(|dst| {
            ffi::init_vector_8(dst);
        });
        {
            let range2_5: Ptr = choices;
            let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_5 = begin2_5_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_5).first);
            });
            let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_5 = end2_5_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_5).last);
            });
            while view::cursor(begin2_5) != view::cursor(end2_5) {
                'body_7: {
                    let mut id_5: u32 = *view::cursor(begin2_5).cast::<u32>();
                    {
                        if !(ffi::friendly_progression_anonymous_namespace_can_carry_shop_weapons(
                            ffi::friendly_progression_anonymous_namespace_seat(id_5),
                        )) {
                            break 'body_7;
                        }
                        let build: Ptr = (ffi::map_at_2(
                            ffi::global_run().add(RUN_PLAYERS),
                            (&raw mut id_5).cast::<u8>(),
                        ))
                        .add(ACCOUNT_BUILD);
                        let character_2: Ptr = ffi::friendly_progression_anonymous_namespace_actor(
                            *ffi::friendly_progression_anonymous_namespace_seat(id_5)
                                .add(PLAYER_STATE_OBJECT_ID)
                                .cast::<i32>(),
                        );
                        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
                        let inventory = inventory_storage.create(|dst| {
                            ffi::init_weapon_inventory(
                                dst,
                                ffi::engine_get_scene_graph(ffi::engine_instance()),
                                character_2,
                            );
                        });
                        let recipient_storage = std::pin::pin!(Storage::<12>::new(None));
                        let recipient = recipient_storage.create(|dst| {
                            {
                                zero_bytes(dst, 12);
                                *dst.add(WEAPON_RECIPIENT_ID).cast::<u32>() = id_5;
                                *dst.add(WEAPON_RECIPIENT_PRESENT).cast::<bool>() = !character_2
                                    .is_null()
                                    && *character_2.add(OBJECT_ENABLED).cast::<bool>();
                                *dst.add(WEAPON_RECIPIENT_MAIN).cast::<bool>() =
                                    ffi::friendly_progression_anonymous_namespace_first_category(
                                        build, false,
                                    ) != NULL;
                                *dst.add(WEAPON_RECIPIENT_DAGGER).cast::<bool>() =
                                    ffi::friendly_progression_anonymous_namespace_first_category(
                                        build, true,
                                    ) != NULL;
                                *dst.add(WEAPON_RECIPIENT_FREE_BELT).cast::<bool>() = (*(inventory
                                    .add(WEAPON_INVENTORY_SLOTS)
                                    .wrapping_add(((2i32 as u64) as usize).wrapping_mul(8)))
                                .cast::<Ptr>())
                                .is_null()
                                    || (*(inventory
                                        .add(WEAPON_INVENTORY_SLOTS)
                                        .wrapping_add(((3i32 as u64) as usize).wrapping_mul(8)))
                                    .cast::<Ptr>())
                                    .is_null();
                                *dst.add(WEAPON_RECIPIENT_FREE_HANDS).cast::<i32>() =
                                    ffi::weapon_inventory_free_hands(inventory);
                            };
                        });
                        {
                            let range3_3: Ptr = inventory.add(WEAPON_INVENTORY_SLOTS);
                            let mut begin3_3: Ptr = range3_3;
                            let end3_3: Ptr = ffi::array_end_3(range3_3);
                            while begin3_3 != end3_3 {
                                'body_8: {
                                    let item: Ptr = *begin3_3.cast::<Ptr>();
                                    {
                                        if item.is_null()
                                            || ((ffi::item_get_item_type(ffi::asset_ref_get_3(
                                                ffi::item_object_item_ref(item),
                                            ))
                                                as i32)
                                                != (WEAPON as i32))
                                        {
                                            break 'body_8;
                                        }
                                        let category: Ptr = ffi::weapon_categories_for_item_2(
                                            item.add(OBJECT_OBJ_FILE),
                                        );
                                        let dagger: bool = if !category.is_null() {
                                            *category.add(CATEGORY_OFFHAND).cast::<bool>()
                                        } else {
                                            ffi::std_equal(
                                                ffi::item_get_label(ffi::asset_ref_get_3(
                                                    ffi::item_object_item_ref(item),
                                                )),
                                                c_text(c"knife"),
                                            )
                                        };
                                        *(if dagger {
                                            recipient.add(WEAPON_RECIPIENT_DAGGER)
                                        } else {
                                            recipient.add(WEAPON_RECIPIENT_MAIN)
                                        })
                                        .cast::<bool>() = true;
                                    }
                                }
                                begin3_3 = begin3_3.wrapping_offset((1i32 as isize) * 8);
                            }
                        }
                        ffi::vector_push_back_5(recipients, recipient);
                    }
                }
                view::advance_cursor(begin2_5, 4);
            }
        }
        {
            let range2_6: Ptr = ffi::weapon_categories_catalog();
            let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_6 = begin2_6_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<136>(range2_6).first);
            });
            let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_6 = end2_6_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<136>(range2_6).last);
            });
            while view::cursor(begin2_6) != view::cursor(end2_6) {
                'body_9: {
                    let weapon: Ptr = view::cursor(begin2_6);
                    {
                        if !(*weapon.add(CATEGORY_SHOP).cast::<bool>()) {
                            break 'body_9;
                        }
                        let mut next_2: Ptr = NULL;
                        let mut owned: i32 = 0i32;
                        {
                            let range3_4: Ptr = recipients;
                            let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_4 = begin3_4_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<12>(range3_4).first);
                            });
                            let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_4 = end3_4_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<12>(range3_4).last);
                            });
                            while view::cursor(begin3_4) != view::cursor(end3_4) {
                                {
                                    let recipient_2: Ptr = view::cursor(begin3_4);
                                    {
                                        if ffi::set_count_2(
                                            (ffi::map_at_2(
                                                ffi::global_run().add(RUN_PLAYERS),
                                                recipient_2.add(WEAPON_RECIPIENT_ID),
                                            ))
                                            .add(ACCOUNT_WEAPONS),
                                            weapon.add(CATEGORY_ID),
                                        ) != 0u64
                                        {
                                            owned = owned.wrapping_add(1i32);
                                        } else {
                                            if next_2.is_null() || (ffi::friendly_progression_anonymous_namespace_lich_team_prefer(
                                                recipient_2,
                                                 next_2,
                                                 *weapon.add(CATEGORY_GRIP_HANDS).cast::<i32>(),
                                                 *weapon.add(CATEGORY_CAN_SHEATHE).cast::<bool>(),
                                                 *weapon.add(CATEGORY_OFFHAND).cast::<bool>()
                                            ) != 0i32) {next_2 = recipient_2;}
                                        }
                                    }
                                }
                                view::advance_cursor(begin3_4, 12);
                            }
                        }
                        if !next_2.is_null() {
                            let weapon_price =
                                ffi::friendly_progression_anonymous_namespace_weapon_price(weapon);
                            {
                                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                friendly_progression_anonymous_namespace_catalog_offer(
                                    offer,
                                    tmp_38.create(|dst| {
                                        ffi::init_basic_string_2(dst, weapon.add(CATEGORY_ID));
                                    }),
                                    tmp_39.create(|dst| {
                                        ffi::init_basic_string_2(dst, weapon.add(CATEGORY_LABEL));
                                    }),
                                    tmp_40.create(|dst| {
                                        ffi::std_add_6(
                                            dst,
                                            c_text(c"Unlock for "),
                                            (ffi::friendly_progression_anonymous_namespace_seat(
                                                *next_2.add(WEAPON_RECIPIENT_ID).cast::<u32>(),
                                            ))
                                            .add(PLAYER_STATE_PLAYERNAME),
                                        );
                                    }),
                                    weapon_price as f64,
                                    crate::economy::weapon_rarity(weapon_price),
                                    *next_2.add(WEAPON_RECIPIENT_ID).cast::<u32>(),
                                    owned,
                                    view::elements::<12>(recipients).len() as i32,
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin2_6, 136);
            }
        }
        let bots_storage = std::pin::pin!(Storage::<16>::new(None));
        let bots = bots_storage.create(|dst| {
            ffi::init_team_tier(dst);
        });
        {
            let range2_7: Ptr = choices;
            let begin2_7_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_7 = begin2_7_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_7).first);
            });
            let end2_7_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_7 = end2_7_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2_7).last);
            });
            while view::cursor(begin2_7) != view::cursor(end2_7) {
                'body_11: {
                    let id_6: u32 = *view::cursor(begin2_7).cast::<u32>();
                    {
                        if !(*ffi::friendly_progression_anonymous_namespace_seat(id_6)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>())
                        {
                            break 'body_11;
                        }
                        let rank_2: i32 = {
                            let tmp_41 = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                            *((tmp_41.create(|dst| {
                                ffi::friendly_progression_get_build(dst, id_6);
                            }))
                            .add(BUILD_AI))
                            .cast::<i32>()
                        };
                        ffi::team_tier_add(
                            bots,
                            id_6,
                            if rank_2 < 3i32 {
                                rank_2.wrapping_add(1i32)
                            } else {
                                0i32
                            },
                        );
                    }
                }
                view::advance_cursor(begin2_7, 4);
            }
        }
        if *bots.add(TEAM_TIER_NEXT).cast::<i32>() != 0i32 {
            let training: i32 = (*bots.add(TEAM_TIER_NEXT).cast::<i32>()).wrapping_sub(1i32);
            static ONCE_PRICES: OnceValue<24> = OnceValue::new(None);
            let prices = ONCE_PRICES.get(|dst| {
                {
                    zero_bytes(dst, 24);
                    *dst.add(0).cast::<Ptr>() = c_text(c"ai_hardcore");
                    *dst.add(8).cast::<Ptr>() = c_text(c"ai_expert");
                    *dst.add(16).cast::<Ptr>() = c_text(c"ai_nightmare");
                };
            });
            {
                let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                friendly_progression_anonymous_namespace_catalog_offer(
                    offer,
                    tmp_42.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"ai"));
                    }),
                    tmp_43.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            *(array_element::<8>(ffi::global_training_names(), training as isize))
                                .cast::<Ptr>(),
                        );
                    }),
                    tmp_45.create(|dst| {
                        ffi::std_add_5(
                            dst,
                            tmp_44.create(|dst| {
                                ffi::std_add_6(
                                    dst,
                                    c_text(c"Train "),
                                    (ffi::friendly_progression_anonymous_namespace_seat(
                                        *bots.add(TEAM_TIER_RECIPIENT).cast::<u32>(),
                                    ))
                                    .add(PLAYER_STATE_PLAYERNAME),
                                );
                            }),
                            if training == 2i32 {
                                c_text(c" to earn XP and train its own stats.")
                            } else {
                                c_text(c".")
                            },
                        );
                    }),
                    ffi::friendly_progression_anonymous_namespace_rule(tmp_46.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            *(array_element::<8>(prices, training as isize)).cast::<Ptr>(),
                        );
                    })),
                    training.wrapping_add(2i32),
                    *bots.add(TEAM_TIER_RECIPIENT).cast::<u32>(),
                    (*bots.add(TEAM_TIER_TOTAL).cast::<i32>())
                        .wrapping_sub(*bots.add(TEAM_TIER_MISSING).cast::<i32>()),
                    *bots.add(TEAM_TIER_TOTAL).cast::<i32>(),
                );
            }
        }
        if ((shared || !(*target.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
            && !(view::elements::<4>(choices).is_empty()))
            && ffi::online_has_space_for_lobby_slot(
                ffi::friendly_progression_anonymous_namespace_net(),
            )
        {
            {
                let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_51 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                friendly_progression_anonymous_namespace_catalog_offer(
                    offer,
                    tmp_47.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"recruit"));
                    }),
                    tmp_48.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Recruit an ally"));
                    }),
                    tmp_49.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"A new ally with Casual AI."));
                    }),
                    economy::recruit_price(
                        *team.add(TEAM_RECRUITS).cast::<i32>(),
                        ffi::friendly_progression_anonymous_namespace_rule(tmp_50.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"recruit_base"));
                        })),
                        ffi::friendly_progression_anonymous_namespace_rule(tmp_51.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"recruit_growth"));
                        })),
                    ) as f64,
                    4i32,
                    *(view::elements::<4>(choices).first).cast::<u32>(),
                    0i32,
                    0i32,
                );
            }
        }
        if *ffi::global_run().add(RUN_RESTRICT_UPGRADES).cast::<bool>() {
            {
                let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_53 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_54 = std::pin::pin!(Storage::<1>::new(None));
                let tmp_55 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_56 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_57 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_58 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_59 = std::pin::pin!(Storage::<8>::new(None));
                tmp_59.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        offers,
                        tmp_56.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_55.create(|dst| {
                                    ffi::std_remove_if(
                                        dst,
                                        tmp_52.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<160>(offers).first,
                                            );
                                        }),
                                        tmp_53.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<160>(offers).last,
                                            );
                                        }),
                                        tmp_54.create(|dst| {
                                            {
                                                zero_bytes(dst, 1);
                                            };
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_58.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_57.create(|dst| {
                                    view::set_pointer(dst, view::elements::<160>(offers).last);
                                }),
                            );
                        }),
                    );
                });
            }
        }
        ffi::init_vector_7(output, offers);
        output
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_catalog_offer(
    environment: Ptr,
    id: Ptr,
    label: Ptr,
    desc: Ptr,
    cost: f64,
    rarity: i32,
    recipient: u32,
    owned: i32,
    total: i32,
) {
    unsafe {
        let offers = *environment.add(0).cast::<Ptr>();
        let shared = *environment.add(8).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_offer)));
                ffi::vector_push_back_4(
                    offers,
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 160);
                            ffi::init_basic_string_2(dst.add(OFFER_ID), id);
                            ffi::init_basic_string_2(dst.add(OFFER_LABEL), label);
                            ffi::init_basic_string_2(dst.add(OFFER_DESCRIPTION), desc);
                            *dst.add(OFFER_COST).cast::<f64>() = cost;
                            *dst.add(OFFER_RARITY).cast::<i32>() = rarity;
                            *dst.add(OFFER_RECIPIENT).cast::<u32>() = recipient;
                            *dst.add(OFFER_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(OFFER_FULL_COST).cast::<i32>() = 0i32;
                            *dst.add(OFFER_HEAL_QUOTE).cast::<i32>() = 0i32;
                            *dst.add(OFFER_NEXT_RACE).cast::<i32>() = 1i32.wrapping_neg();
                            ffi::init_vector(dst.add(OFFER_STAT_RECIPIENTS));
                            *dst.add(OFFER_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(OFFER_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
            if *shared.cast::<bool>() && (total > 1i32) {
                *((view::elements::<160>(offers).back()).add(OFFER_TIER_OWNED)).cast::<i32>() =
                    owned;
                *((view::elements::<160>(offers).back()).add(OFFER_TIER_TOTAL)).cast::<i32>() =
                    total;
            }
        }
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_catalog_callback(
    _environment: Ptr,
    candidate: Ptr,
) -> bool {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                !(ffi::set_count_2(
                    ffi::global_run().add(RUN_MAP_UPGRADES),
                    tmp.create(|dst| {
                        friendly_progression_anonymous_namespace_reward_key(dst, candidate);
                    }),
                ) != 0u64)
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::ConsumeReward
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_consume_reward(
    owner: u32,
    mut generation: u32,
) {
    unsafe {
        {
            let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_2(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end(dst, range2);
            });
            while ffi::std_different(begin2, end2) {
                'body_1: {
                    let account: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                    {
                        if (*account.add(PAIR_FIRST_3).cast::<u32>() != owner)
                            && !ffi::friendly_progression_anonymous_namespace_shared()
                        {
                            break 'body_1;
                        }
                        let hands: Ptr = account.add(PAIR_SECOND_2).add(ACCOUNT_REWARD_HANDS);
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_5.create(|dst| {
                                ffi::map_erase(
                                    dst,
                                    hands,
                                    tmp_2.create(|dst| {
                                        ffi::init_rb_tree_const_iterator(
                                            dst,
                                            tmp.create(|dst| {
                                                ffi::map_begin_4(dst, hands);
                                            }),
                                        );
                                    }),
                                    tmp_4.create(|dst| {
                                        ffi::init_rb_tree_const_iterator(
                                            dst,
                                            tmp_3.create(|dst| {
                                                ffi::map_upper_bound(
                                                    dst,
                                                    hands,
                                                    (&raw mut generation).cast::<u8>(),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin2);
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::CommitRestore
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_commit_restore(
    recipient: u32,
    restore: Ptr,
) {
    unsafe {
        if *restore.add(PENDING_RESTORE_HAND).cast::<u32>() != 0u32 {
            ffi::friendly_progression_anonymous_namespace_consume_reward(
                *restore.add(PENDING_RESTORE_BUYER).cast::<u32>(),
                *restore.add(PENDING_RESTORE_HAND).cast::<u32>(),
            );
        } else {
            let wallet: Ptr = if *restore.add(PENDING_RESTORE_TEAM_WALLET).cast::<i32>() != 0i32 {
                (ffi::map_at_6(
                    ffi::global_run().add(RUN_TEAMS),
                    restore.add(PENDING_RESTORE_TEAM_WALLET),
                ))
                .add(TEAM_WALLET)
            } else {
                (ffi::map_at_2(
                    ffi::global_run().add(RUN_PLAYERS),
                    restore.add(PENDING_RESTORE_BUYER),
                ))
                .add(ACCOUNT_WALLET)
            };
            ffi::wallet_earn(
                wallet,
                -(*restore.add(PENDING_RESTORE_COST).cast::<f64>()),
                true,
            );
            if *restore.add(PENDING_RESTORE_TEAM_WALLET).cast::<i32>() != 0i32 {
                {
                    let place = ffi::global_run().add(RUN_PURCHASE_SERIAL);
                    *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                };
                ffi::basic_string_assign_3(
                    ffi::global_run().add(RUN_PURCHASE_KEY),
                    c_text(c"restore_health"),
                );
                ffi::basic_string_assign_3(
                    ffi::global_run().add(RUN_PURCHASE_LABEL),
                    c_text(c"Restore health"),
                );
            }
            if *restore.add(PENDING_RESTORE_ROTATE).cast::<bool>() {
                *((ffi::map_at_6(
                    ffi::global_run().add(RUN_TEAMS),
                    restore.add(PENDING_RESTORE_TEAM_WALLET),
                ))
                .add(TEAM_LAST_RECIPIENT))
                .cast::<u32>() = recipient;
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::GrantRestore
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_grant_restore(
    buyer: Ptr,
    target: Ptr,
    offer: Ptr,
    hand: u32,
    hand_owner: u32,
) -> bool {
    unsafe {
        let seat: Ptr = ffi::friendly_progression_anonymous_namespace_seat(
            *offer.add(OFFER_RECIPIENT).cast::<u32>(),
        );
        let character: Ptr = if !seat.is_null() {
            ffi::friendly_progression_anonymous_namespace_actor(
                *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
            )
        } else {
            NULL
        };
        if character.is_null() {
            return false;
        }
        let receipt_storage = std::pin::pin!(Storage::<32>::new(None));
        let receipt = receipt_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                (if hand_owner == 4294967295u32 {
                    *dst.add(PENDING_RESTORE_BUYER).cast::<u32>() =
                        *buyer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                } else {
                    *dst.add(PENDING_RESTORE_BUYER).cast::<u32>() = hand_owner
                });
                (if ffi::friendly_progression_anonymous_namespace_shared() {
                    *dst.add(PENDING_RESTORE_TEAM_WALLET).cast::<i32>() =
                        ffi::friendly_progression_anonymous_namespace_shop_team(buyer)
                } else {
                    *dst.add(PENDING_RESTORE_TEAM_WALLET).cast::<i32>() = 0i32
                });
                *dst.add(PENDING_RESTORE_OBJECT).cast::<i32>() =
                    *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                (if hand != 0u32 {
                    *dst.add(PENDING_RESTORE_COST).cast::<f64>() = 0i32 as f64
                } else {
                    *dst.add(PENDING_RESTORE_COST).cast::<f64>() =
                        *offer.add(OFFER_COST).cast::<f64>()
                });
                *dst.add(PENDING_RESTORE_HAND).cast::<u32>() = hand;
                *dst.add(PENDING_RESTORE_PHASE).cast::<bool>() = !(*character
                    .add(MOVEMENT_OBJECT_NET_RESTORE_PHASE)
                    .cast::<bool>());
                *dst.add(PENDING_RESTORE_ROTATE).cast::<bool>() =
                    ffi::friendly_progression_anonymous_namespace_shared()
                        && !(*target.add(PLAYER_STATE_IS_BOT).cast::<bool>());
            };
        });
        let fraction: f32 = if hand != 0u32 {
            1.0f32
        } else {
            (*offer.add(OFFER_COST).cast::<f64>()
                / (*offer.add(OFFER_HEAL_QUOTE).cast::<i32>() as f64)) as f32
        };
        if !(ffi::online_progression_restore_health(
            ffi::friendly_progression_anonymous_namespace_net(),
            *offer.add(OFFER_RECIPIENT).cast::<u32>(),
            fraction,
        )) {
            return false;
        }
        if *character
            .add(MOVEMENT_OBJECT_NET_RESTORE_PENDING)
            .cast::<bool>()
        {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                tmp.create(|dst| {
                    ffi::map_emplace_2(
                        dst,
                        ffi::global_pending_restores(),
                        offer.add(OFFER_RECIPIENT),
                        receipt,
                    );
                });
            }
        } else {
            if *character
                .add(MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED)
                .cast::<bool>()
            {
                ffi::friendly_progression_anonymous_namespace_commit_restore(
                    *offer.add(OFFER_RECIPIENT).cast::<u32>(),
                    receipt,
                );
            } else {
                return false;
            }
        }
        true
    }
}

// FriendlyProgression::(anonymous namespace)::HealMembers

// Find the highest common health level the balance can reach. Quoted prices
// are rounded per fighter, so the same health gain can have a different cost.
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_heal_members(
    payer: Ptr,
    team: Ptr,
    target: u32,
) -> bool {
    unsafe {
        let ceiling = ffi::friendly_progression_anonymous_namespace_heal_ceiling(
            *ffi::global_run().add(RUN_COMPLETED_ROUNDS).cast::<u32>(),
        );
        let mut injuries = Vec::new();
        for entry in view::elements::<4>(team).iter() {
            let mut id = entry.cast::<u32>().read();
            if (target != u32::MAX && id != target)
                || ffi::map_count(ffi::global_pending_restores(), (&raw mut id).cast()) != 0
            {
                continue;
            }
            let seat = ffi::friendly_progression_anonymous_namespace_seat(id);
            if seat.is_null() {
                continue;
            }
            let character = ffi::friendly_progression_anonymous_namespace_actor(
                seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>().read(),
            );
            if character.is_null() {
                continue;
            }
            let state = crate::objects::movementobject::restore_state(character);
            if state.injured() {
                injuries.push(economy::Injury {
                    seat: id,
                    quote: state.price(ceiling),
                    missing: f64::from(state.damage),
                    cost: 0.,
                });
            }
        }
        economy::allocate(
            &mut injuries,
            ffi::friendly_progression_anonymous_namespace_spendable(payer),
        );
        let mut healed = false;
        for injury in injuries {
            // A prior grant may now be pending on another machine.
            let amount = crate::math::scalar::minimum::<f64>(
                ffi::friendly_progression_anonymous_namespace_spendable(payer),
                injury.cost,
            );
            if amount <= 0. {
                continue;
            }
            let recipient = ffi::friendly_progression_anonymous_namespace_seat(injury.seat);
            if recipient.is_null() {
                continue;
            }
            let storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_offer)));
            let heal = storage.create(|dst| {
                ffi::init_offer(dst);
            });
            *heal.add(OFFER_RECIPIENT).cast::<u32>() = injury.seat;
            *heal.add(OFFER_HEAL_QUOTE).cast::<i32>() = injury.quote;
            *heal.add(OFFER_COST).cast::<f64>() = amount;
            healed |= ffi::friendly_progression_anonymous_namespace_grant_restore(
                payer, recipient, heal, 0,
            );
        }
        healed
    }
}

// FriendlyProgression::(anonymous namespace)::FinishRemoteRestores
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_finish_remote_restores() {
    unsafe {
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin(dst, ffi::global_pending_restores());
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end_2(dst, ffi::global_pending_restores());
                    }),
                )
            } {
                'body_1: {
                    let restore: Ptr = ffi::rb_tree_iterator_get_2(it).add(PAIR_SECOND_3);
                    let seat: Ptr = ffi::friendly_progression_anonymous_namespace_seat(
                        *ffi::rb_tree_iterator_get_2(it)
                            .add(PAIR_FIRST_4)
                            .cast::<u32>(),
                    );
                    let character: Ptr = if (!seat.is_null()
                        && (*seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                            == *restore.add(PENDING_RESTORE_OBJECT).cast::<i32>()))
                        && (*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            || *seat.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                    {
                        ffi::friendly_progression_anonymous_namespace_actor(
                            *restore.add(PENDING_RESTORE_OBJECT).cast::<i32>(),
                        )
                    } else {
                        NULL
                    };
                    if !character.is_null()
                        && *character
                            .add(MOVEMENT_OBJECT_NET_RESTORE_PENDING)
                            .cast::<bool>()
                    {
                        ffi::rb_tree_iterator_next(it);
                        break 'body_1;
                    }
                    if (!character.is_null()
                        && ((*character
                            .add(MOVEMENT_OBJECT_NET_RESTORE_PHASE)
                            .cast::<bool>() as i32)
                            == (*restore.add(PENDING_RESTORE_PHASE).cast::<bool>() as i32)))
                        && *character
                            .add(MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED)
                            .cast::<bool>()
                    {
                        ffi::friendly_progression_anonymous_namespace_commit_restore(
                            *ffi::rb_tree_iterator_get_2(it)
                                .add(PAIR_FIRST_4)
                                .cast::<u32>(),
                            restore,
                        );
                    }
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            it,
                            tmp_3.create(|dst| {
                                ffi::map_erase_2(
                                    dst,
                                    ffi::global_pending_restores(),
                                    tmp_2.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                    *ffi::global_dirty().cast::<bool>() = true;
                }
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::GrantOffer
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_grant_offer(
    buyer: Ptr,
    offer: Ptr,
) -> bool {
    unsafe {
        let recipient = *offer.add(OFFER_RECIPIENT).cast::<u32>();
        if recipient == u32::MAX {
            return false;
        }
        let key_value: Ptr = offer.add(OFFER_ID);
        let mut team_id: i32 = ffi::friendly_progression_anonymous_namespace_shop_team(buyer);
        let team: Ptr = ffi::map_at_6(
            ffi::global_run().add(RUN_TEAMS),
            (&raw mut team_id).cast::<u8>(),
        );
        let account: Ptr = ffi::map_at_2(
            ffi::global_run().add(RUN_PLAYERS),
            offer.add(OFFER_RECIPIENT),
        );
        if let Some(stat) = catalog::find(crate::text::bytes(key_value)) {
            {
                let range3: Ptr = offer.add(OFFER_STAT_RECIPIENTS);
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
                        let mut id: u32 = *view::cursor(begin3).cast::<u32>();
                        {
                            {
                                let place = ((ffi::map_at_2(
                                    ffi::global_run().add(RUN_PLAYERS),
                                    (&raw mut id).cast::<u8>(),
                                ))
                                .add(ACCOUNT_BUILD))
                                .add(stat.rank);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                    view::advance_cursor(begin3, 4);
                }
            }
            ffi::map_clear(ffi::global_stats_cache());
            return true;
        }
        let race = *offer.add(OFFER_NEXT_RACE).cast::<i32>();
        if race >= 0 {
            if !bodies::grant(account, recipient, race) {
                return false;
            }
        } else {
            if ffi::std_equal(key_value, c_text(c"recruit")) {
                let mut bot: u32 = {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_add_lobby_bot(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c""));
                        }),
                        ffi::online_lobby_host_player_id(
                            ffi::friendly_progression_anonymous_namespace_net(),
                        ),
                        if ffi::online_is_survival_mode(
                            ffi::friendly_progression_anonymous_namespace_net(),
                        ) {
                            MODE
                        } else {
                            CASUAL
                        },
                    )
                };
                if bot == 4294967295u32 {
                    return false;
                }
                // The recruit belongs to the recipient's lobby team, including when
                // mode-managed teams temporarily share the same campaign party.
                ffi::online_set_lobby_team(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    bot,
                    *((ffi::friendly_progression_anonymous_namespace_seat(
                        *offer.add(OFFER_RECIPIENT).cast::<u32>(),
                    ))
                    .add(PLAYER_STATE_TEAM))
                    .cast::<i32>(),
                    ffi::online_lobby_host_player_id(
                        ffi::friendly_progression_anonymous_namespace_net(),
                    ),
                );
                let build: Ptr = (ffi::map_at_2(
                    ffi::global_run().add(RUN_PLAYERS),
                    (&raw mut bot).cast::<u8>(),
                ))
                .add(ACCOUNT_BUILD);
                *build.add(BUILD_OWNER).cast::<u32>() = *offer.add(OFFER_RECIPIENT).cast::<u32>();
                *build.add(BUILD_RECRUITED).cast::<bool>() = {
                    let place = build.add(BUILD_TRAINED);
                    *place.cast::<bool>() = true;
                    *place.cast::<bool>()
                };
                {
                    let place = team.add(TEAM_RECRUITS);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
            } else {
                if ffi::std_equal(key_value, c_text(c"ai")) {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                        *account.add(ACCOUNT_BUILD).add(BUILD_AI).cast::<i32>() = (*((tmp_2
                            .create(|dst| {
                                ffi::friendly_progression_get_build(
                                    dst,
                                    *offer.add(OFFER_RECIPIENT).cast::<u32>(),
                                );
                            }))
                        .add(BUILD_AI))
                        .cast::<i32>())
                        .wrapping_add(1i32);
                    }
                    *account.add(ACCOUNT_BUILD).add(BUILD_TRAINED).cast::<bool>() = true;
                } else {
                    {
                        let weapon: Ptr = ffi::weapon_categories_find(key_value);
                        if !weapon.is_null() {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_3.create(|dst| {
                                    ffi::set_insert_3(
                                        dst,
                                        account.add(ACCOUNT_WEAPONS),
                                        weapon.add(CATEGORY_ID),
                                    );
                                });
                            }
                            let slot_2: i32 =
                                ffi::friendly_progression_anonymous_namespace_automatic_socket(
                                    ffi::friendly_progression_anonymous_namespace_seat(
                                        *offer.add(OFFER_RECIPIENT).cast::<u32>(),
                                    ),
                                    account.add(ACCOUNT_BUILD),
                                    weapon,
                                );
                            if slot_2 >= 0i32 {
                                ffi::friendly_progression_anonymous_namespace_assign_weapon(
                                    *offer.add(OFFER_RECIPIENT).cast::<u32>(),
                                    slot_2,
                                    weapon.add(CATEGORY_ID),
                                    *offer.add(OFFER_RECIPIENT).cast::<u32>(),
                                );
                            }
                        } else {
                            let region: u32 = (*view::characters(key_value).back().cast::<i8>()
                                as i32)
                                .wrapping_sub(48i8 as i32)
                                as u32;
                            *(account
                                .add(ACCOUNT_BUILD)
                                .add(BUILD_ARMOR)
                                .wrapping_add(((region as u64) as usize).wrapping_mul(4)))
                            .cast::<i32>() = *offer.add(OFFER_ARMOR_MATERIAL).cast::<i32>();
                        }
                    }
                }
            }
        }
        if ffi::friendly_progression_anonymous_namespace_shared() {
            *team.add(TEAM_LAST_RECIPIENT).cast::<u32>() =
                *offer.add(OFFER_RECIPIENT).cast::<u32>();
        }
        ffi::map_clear(ffi::global_stats_cache());
        true
    }
}

// FriendlyProgression::(anonymous namespace)::Buy
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_buy(
    buyer: Ptr,
    target: Ptr,
    key_value: Ptr,
) -> bool {
    unsafe {
        let offers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let offers = offers_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_catalog(dst, buyer, target);
        });
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            it_storage.create(|dst| {
                ffi::std_find_if(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(dst, view::elements::<160>(offers).first);
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<160>(offers).last);
                    }),
                    tmp_3.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<Ptr>() = key_value;
                        };
                    }),
                );
            })
        };
        if {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            (view::cursor(it)
                == view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<160>(offers).last);
                })))
                || (ffi::friendly_progression_anonymous_namespace_spendable(buyer)
                    < *view::cursor(it).add(OFFER_COST).cast::<f64>())
        } {
            return false;
        }
        if ffi::std_equal(key_value, c_text(c"restore_health")) {
            return (*view::cursor(it).add(OFFER_COST).cast::<f64>() > (0i32 as f64))
                && ffi::friendly_progression_anonymous_namespace_grant_restore(
                    buyer,
                    target,
                    view::cursor(it),
                    0i32 as u32,
                );
        }
        if !(ffi::friendly_progression_anonymous_namespace_grant_offer(buyer, view::cursor(it))) {
            return false;
        }
        if ffi::friendly_progression_anonymous_namespace_shared() {
            {
                let place = ffi::global_run().add(RUN_PURCHASE_SERIAL);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
            };
            ffi::basic_string_assign(ffi::global_run().add(RUN_PURCHASE_KEY), key_value);
            ffi::basic_string_assign(
                ffi::global_run().add(RUN_PURCHASE_LABEL),
                view::cursor(it).add(OFFER_LABEL),
            );
        }
        {
            let place =
                ffi::friendly_progression_anonymous_namespace_balance(buyer).add(WALLET_HELD);
            *place.cast::<f64>() =
                *place.cast::<f64>() - *view::cursor(it).add(OFFER_COST).cast::<f64>();
        };
        true
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_buy_callback(
    environment: Ptr,
    offer: Ptr,
) -> bool {
    unsafe {
        let key_value = *environment.add(0).cast::<Ptr>();
        ffi::std_equal_2(offer.add(OFFER_ID), key_value)
    }
}

// FriendlyProgression::(anonymous namespace)::RewardPool
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_pool(
    output: Ptr,
    buyer: Ptr,
) -> Ptr {
    unsafe {
        let pool_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let pool = pool_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_catalog_2(dst, buyer, buyer, true);
        });
        if ffi::friendly_progression_anonymous_namespace_shared()
            || *buyer.add(PLAYER_STATE_IS_BOT).cast::<bool>()
        {
            ffi::init_vector_7(output, pool);
            return output;
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let range2: Ptr = tmp.create(|dst| {
                ffi::friendly_progression_anonymous_namespace_members(
                    dst,
                    ffi::friendly_progression_anonymous_namespace_shop_team(buyer),
                    true,
                );
            });
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).last);
            });
            'cycle_1: while view::cursor(begin2) != view::cursor(end2) {
                'body_1: {
                    let member: u32 = *view::cursor(begin2).cast::<u32>();
                    {
                        let ally: Ptr = ffi::friendly_progression_anonymous_namespace_seat(member);
                        if {
                            let tmp_2 = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                            !(*ally.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                || (*((tmp_2.create(|dst| {
                                    ffi::friendly_progression_get_build(dst, member);
                                }))
                                .add(BUILD_AI))
                                .cast::<i32>()
                                    >= 3i32)
                        } {
                            break 'body_1;
                        }
                        let offers_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                        let offers = offers_storage.create(|dst| {
                            ffi::friendly_progression_anonymous_namespace_catalog(dst, buyer, ally);
                        });
                        let train_storage = std::pin::pin!(Storage::<8>::new(None));
                        let train = {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
                            train_storage.create(|dst| {
                                ffi::std_find_if_2(
                                    dst,
                                    tmp_3.create(|dst| {
                                        view::set_pointer(dst, view::elements::<160>(offers).first);
                                    }),
                                    tmp_4.create(|dst| {
                                        view::set_pointer(dst, view::elements::<160>(offers).last);
                                    }),
                                    tmp_5.create(|dst| {
                                        {
                                            zero_bytes(dst, 1);
                                        };
                                    }),
                                );
                            })
                        };
                        if {
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(train)
                                != view::cursor(tmp_6.create(|dst| {
                                    view::set_pointer(dst, view::elements::<160>(offers).last);
                                }))
                        } {
                            ffi::vector_push_back_7(pool, view::cursor(train));
                            {
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign_2(
                                    (view::elements::<160>(pool).back()).add(OFFER_DESCRIPTION),
                                    tmp_8.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_7.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    ally.add(PLAYER_STATE_PLAYERNAME),
                                                    c_text(c" / "),
                                                );
                                            }),
                                            view::cursor(train).add(OFFER_DESCRIPTION),
                                        );
                                    }),
                                );
                            }
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin2, 4);
            }
        }
        ffi::init_vector_7(output, pool);
        output
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_pool_callback(
    _environment: Ptr,
    offer: Ptr,
) -> bool {
    unsafe { ffi::std_equal(offer.add(OFFER_ID), c_text(c"ai")) }
}

// Build contains short strings whose pointers can refer to the object's
// own buffer. End its lifetime in place before dealing any cards. Moving
// the initialized storage into drop() can invalidate those pointers.
unsafe fn player_luck(player: Ptr) -> i32 {
    unsafe {
        let id = *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
        let build = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
        let stats = build.create(|dst| ffi::friendly_progression_get_build(dst, id));
        *stats.add(STAT_RANKS_LUCK).cast::<i32>()
    }
}

// FriendlyProgression::(anonymous namespace)::DealReward
unsafe fn deal_reward(roller: Ptr) {
    unsafe {
        let shared: bool = ffi::friendly_progression_anonymous_namespace_shared();
        let automatic: bool = *roller.add(PLAYER_STATE_IS_BOT).cast::<bool>() && !shared;
        let budget: f64 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            economy::reward_budget(
                player_luck(roller),
                ffi::friendly_progression_anonymous_namespace_rule(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"recruit_base"));
                })),
            )
        };
        let pool_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let pool = pool_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_reward_pool(dst, roller);
        });
        // The pool owns these offers and remains pinned until the last key is copied.
        let offers = view::elements::<160>(pool);
        let (cards, prices): (Vec<_>, Vec<_>) = offers
            .iter()
            .filter(|offer| {
                !automatic || catalog::find(crate::text::bytes(offer.add(OFFER_ID))).is_some()
            })
            .map(|offer| (offer, offer.add(OFFER_COST).cast::<f64>().read()))
            .unzip();
        let order = economy::session_deal(&prices, budget, automatic);
        let Some(&first) = order.first() else { return };
        if automatic {
            // Match the first eligible offer with the drawn key. Several cards
            // can share a key when a team has more than one recipient.
            let chosen = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let key = chosen.create(|dst| {
                friendly_progression_anonymous_namespace_reward_key(dst, cards[first]);
            });
            for offer in offers.iter() {
                let candidate = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let value = candidate.create(|dst| {
                    friendly_progression_anonymous_namespace_reward_key(dst, offer);
                });
                if ffi::std_equal_2(value, key) {
                    ffi::friendly_progression_anonymous_namespace_grant_offer(roller, offer);
                    break;
                }
            }
            return;
        }
        let mut owner: u32 = if shared {
            ffi::online_lobby_host_player_id(ffi::friendly_progression_anonymous_namespace_net())
        } else {
            *roller.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
        };
        let hand: Ptr = ffi::map_at_8(
            (ffi::map_at_2(
                ffi::global_run().add(RUN_PLAYERS),
                (&raw mut owner).cast::<u8>(),
            ))
            .add(ACCOUNT_REWARD_HANDS),
            ffi::global_run().add(RUN_REWARD_GENERATION),
        );
        *hand.add(REWARD_HAND_CHOICES).cast::<i32>() =
            crate::economy::reward_choices(player_luck(roller));
        if shared {
            *hand.add(REWARD_HAND_TEAM).cast::<i32>() =
                ffi::friendly_progression_anonymous_namespace_shop_team(roller);
        }
        for index in order {
            let key = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let value = key.create(|dst| {
                friendly_progression_anonymous_namespace_reward_key(dst, cards[index]);
            });
            ffi::vector_push_back_11(hand.add(REWARD_HAND_ORDER), value);
        }
    }
}

// FriendlyProgression::(anonymous namespace)::RollCheckpointRewards
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_roll_checkpoint_rewards(
    participants: Ptr,
) {
    unsafe {
        if !ffi::friendly_progression_anonymous_namespace_free_buffs()
            || (*ffi::global_run().add(RUN_REWARD_GENERATION).cast::<u32>() == 4294967295u32)
        {
            return;
        }
        {
            let place = ffi::global_run().add(RUN_REWARD_GENERATION);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
        };
        let shared: bool = ffi::friendly_progression_anonymous_namespace_shared();
        let session = *ffi::friendly_progression_anonymous_namespace_net()
            .add(ONLINE_ONLINE_SESSION)
            .cast::<Ptr>();
        // Preserve the checkpoint's RNG order. Don't carry pointers into a
        // mutable roster across script callbacks while granting a reward.
        let roster = super::roster::collect(session, |info, _| info);
        let mut winners = Vec::new();
        for mut row in roster {
            if (!row.connected && !row.bot)
                || (!participants.is_null()
                    && ffi::set_count_3(participants, (&raw mut row.actor).cast()) == 0)
            {
                continue;
            }
            let seat = ffi::friendly_progression_anonymous_namespace_seat(row.id);
            if seat.is_null() || !economy::session_reward_roll(player_luck(seat)) {
                continue;
            }
            if shared {
                winners.push(row.id);
            } else {
                deal_reward(seat);
            }
        }
        // P(any success) = 1 - product(1 - p). Pick one successful fighter
        // without roster-order bias; only that fighter's Luck weights the cards.
        if !winners.is_empty() {
            let index = economy::session_reward_winner(winners.len() as u32);
            let seat = ffi::friendly_progression_anonymous_namespace_seat(winners[index]);
            if !seat.is_null() {
                deal_reward(seat);
            }
        }
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

// FriendlyProgression::(anonymous namespace)::RewardCards
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_cards(
    output: Ptr,
    buyer: Ptr,
    generation: Ptr,
    mut hand_owner: Ptr,
) -> Ptr {
    unsafe {
        *generation.cast::<u32>() = 0i32 as u32;
        let cards_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let cards = cards_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        let mut shared: bool = ffi::friendly_progression_anonymous_namespace_shared();
        if !ffi::friendly_progression_anonymous_namespace_free_buffs()
            || (shared
                && !(ffi::online_is_lobby_host(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    *buyer.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                )))
        {
            ffi::init_vector_7(output, cards);
            return output;
        }
        let consider_storage = std::pin::pin!(Storage::<40>::new(None));
        let consider = consider_storage.create(|dst| {
            {
                zero_bytes(dst, 40);
                *dst.add(0).cast::<Ptr>() = generation;
                *dst.add(8).cast::<Ptr>() = (&raw mut shared).cast::<u8>();
                *dst.add(16).cast::<Ptr>() = buyer;
                *dst.add(24).cast::<Ptr>() = cards;
                *dst.add(32).cast::<Ptr>() = (&raw mut hand_owner).cast::<u8>();
            };
        });
        if shared {
            // Also lets the current host pick hands saved under an earlier host
            // or by a version that rolled separately for every slot.
            {
                let range3: Ptr = ffi::global_run().add(RUN_PLAYERS);
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    ffi::map_begin_2(dst, range3);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    ffi::map_end(dst, range3);
                });
                while ffi::std_different(begin3, end3) {
                    {
                        let player: Ptr = ffi::rb_tree_iterator_star_2(begin3);
                        {
                            friendly_progression_anonymous_namespace_reward_cards_consider(
                                consider,
                                *player.add(PAIR_FIRST_3).cast::<u32>(),
                                player.add(PAIR_SECOND_2),
                            );
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin3);
                }
            }
        } else {
            let player_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let player_2 = player_2_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    ffi::global_run().add(RUN_PLAYERS),
                    buyer.add(PLAYER_STATE_PLAYER_ID),
                );
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    player_2,
                    tmp.create(|dst| {
                        ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                    }),
                )
            } {
                friendly_progression_anonymous_namespace_reward_cards_consider(
                    consider,
                    *ffi::rb_tree_iterator_get(player_2)
                        .add(PAIR_FIRST_3)
                        .cast::<u32>(),
                    ffi::rb_tree_iterator_get(player_2).add(PAIR_SECOND_2),
                );
            }
        }
        ffi::init_vector_7(output, cards);
        output
    }
}
pub(crate) unsafe extern "C" fn invoke_callback(environment: Ptr, o: Ptr) -> bool {
    unsafe {
        let key_value = *environment.add(0).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_equal_2(
                    tmp.create(|dst| {
                        friendly_progression_anonymous_namespace_reward_key(dst, o);
                    }),
                    key_value,
                )
            }
        }
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_cards_consider(
    environment: Ptr,
    owner: u32,
    account: Ptr,
) {
    unsafe {
        let generation = *environment.add(0).cast::<Ptr>();
        let shared = *environment.add(8).cast::<Ptr>();
        let buyer = *environment.add(16).cast::<Ptr>();
        let cards = *environment.add(24).cast::<Ptr>();
        let hand_owner = *environment.add(32).cast::<Ptr>();
        {
            {
                let range3: Ptr = account.add(ACCOUNT_REWARD_HANDS);
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    ffi::map_begin_5(dst, range3);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    ffi::map_end_5(dst, range3);
                });
                'cycle_1: while ffi::std_different_7(begin3, end3) {
                    'body_1: {
                        let entry: Ptr = ffi::rb_tree_const_iterator_star_2(begin3);
                        {
                            if (*generation.cast::<u32>() != 0u32)
                                && (*entry.add(PAIR_FIRST_5).cast::<u32>()
                                    >= *generation.cast::<u32>())
                            {
                                break 'cycle_1;
                            }
                            let hand: Ptr = entry.add(PAIR_SECOND_8);
                            let mut subject: Ptr =
                                ffi::friendly_progression_anonymous_namespace_seat(owner);
                            if *hand.add(REWARD_HAND_TEAM).cast::<i32>() != 0i32 {
                                if !(*shared.cast::<bool>()) {
                                    break 'body_1;
                                }
                                subject = buyer;
                                if *hand.add(REWARD_HAND_TEAM).cast::<i32>()
                                    != ffi::friendly_progression_anonymous_namespace_shop_team(
                                        buyer,
                                    )
                                {
                                    let team_storage =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                    let team = team_storage.create(|dst| {
                                        ffi::friendly_progression_anonymous_namespace_members(
                                            dst,
                                            *hand.add(REWARD_HAND_TEAM).cast::<i32>(),
                                            true,
                                        );
                                    });
                                    subject = if view::elements::<4>(team).is_empty() {
                                        NULL
                                    } else {
                                        ffi::friendly_progression_anonymous_namespace_seat(
                                            *(view::elements::<4>(team).first).cast::<u32>(),
                                        )
                                    };
                                }
                            }
                            if subject.is_null()
                                || (!(*subject.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                                    && !(*subject.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                            {
                                break 'body_1;
                            }
                            let pool_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let pool = pool_storage.create(|dst| {
                                ffi::friendly_progression_anonymous_namespace_reward_pool(
                                    dst, subject,
                                );
                            });
                            let available_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let available = available_storage.create(|dst| {
                                ffi::init_vector_6(dst);
                            });
                            {
                                let range4: Ptr = hand.add(REWARD_HAND_ORDER);
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range4).last);
                                });
                                'cycle_2: while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let key_value: Ptr = view::cursor(begin4);
                                        {
                                            let item_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let item = {
                                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                                item_storage.create(|dst| {
                                                    ffi::std_find_if_3(
                                                        dst,
                                                        tmp.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<160>(pool).first,
                                                            );
                                                        }),
                                                        tmp_2.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<160>(pool).last,
                                                            );
                                                        }),
                                                        tmp_3.create(|dst| {
                                                            {
                                                                zero_bytes(dst, 8);
                                                                *dst.add(0).cast::<Ptr>() =
                                                                    key_value;
                                                            };
                                                        }),
                                                    );
                                                })
                                            };
                                            if {
                                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                                view::cursor(item)
                                                    != view::cursor(tmp_4.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<160>(pool).last,
                                                        );
                                                    }))
                                            } {
                                                ffi::vector_push_back_7(
                                                    available,
                                                    view::cursor(item),
                                                );
                                            }
                                            if view::elements::<160>(available).len()
                                                == *hand.add(REWARD_HAND_CHOICES).cast::<i32>()
                                                    as u64
                                            {
                                                break 'cycle_2;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4, 32);
                                }
                            }
                            if !(view::elements::<160>(available).is_empty()) {
                                ffi::vector_assign_2(cards, ffi::std_move_2(available));
                                *generation.cast::<u32>() = *entry.add(PAIR_FIRST_5).cast::<u32>();
                                if !(*hand_owner.cast::<Ptr>()).is_null() {
                                    *(*hand_owner.cast::<Ptr>()).cast::<u32>() = owner;
                                }
                                break 'cycle_1;
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next_2(begin3);
                }
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::ClaimReward
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_claim_reward(
    buyer: Ptr,
    offer: Ptr,
    generation: u32,
    owner: u32,
) -> bool {
    unsafe {
        {
            let range2: Ptr = ffi::global_pending_restores();
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_2(dst, range2);
            });
            while ffi::std_different_2(begin2, end2) {
                {
                    let pending: Ptr = ffi::rb_tree_iterator_star(begin2);
                    {
                        if (*pending
                            .add(PAIR_SECOND_3)
                            .add(PENDING_RESTORE_BUYER)
                            .cast::<u32>()
                            == owner)
                            && (*pending
                                .add(PAIR_SECOND_3)
                                .add(PENDING_RESTORE_HAND)
                                .cast::<u32>()
                                == generation)
                        {
                            return false;
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin2);
            }
        }
        let recipient: Ptr = ffi::friendly_progression_anonymous_namespace_seat(
            *offer.add(OFFER_RECIPIENT).cast::<u32>(),
        );
        if recipient.is_null() {
            return false;
        }
        let payer: Ptr = if ffi::friendly_progression_anonymous_namespace_shared() {
            recipient
        } else {
            buyer
        };
        if ffi::std_equal(offer.add(OFFER_ID), c_text(c"restore_health")) {
            return ffi::friendly_progression_anonymous_namespace_grant_restore_2(
                payer, recipient, offer, generation, owner,
            );
        }
        if !ffi::friendly_progression_anonymous_namespace_grant_offer(payer, offer) {
            return false;
        }
        ffi::friendly_progression_anonymous_namespace_consume_reward(owner, generation);
        true
    }
}

// FriendlyProgression::(anonymous namespace)::HasIntermissionChoice
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_has_intermission_choice(
    seat: Ptr,
) -> bool {
    unsafe {
        if (((!(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>())
            || *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>())
            || (!(ffi::online_is_survival_mode(
                ffi::friendly_progression_anonymous_namespace_net(),
            )) && !(ffi::online_is_competitive(
                ffi::friendly_progression_anonymous_namespace_net(),
            ))))
            || !ffi::friendly_progression_anonymous_namespace_free_buffs())
            || (ffi::friendly_progression_anonymous_namespace_shared()
                && !(ffi::online_is_lobby_host(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                )))
        {
            return false;
        }
        {
            let range2: Ptr = ffi::global_pending_restores();
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end_2(dst, range2);
            });
            while ffi::std_different_2(begin2, end2) {
                {
                    let pending: Ptr = ffi::rb_tree_iterator_star(begin2);
                    {
                        if (*pending
                            .add(PAIR_SECOND_3)
                            .add(PENDING_RESTORE_HAND)
                            .cast::<u32>()
                            != 0u32)
                            && (ffi::friendly_progression_anonymous_namespace_shared()
                                || (*pending
                                    .add(PAIR_SECOND_3)
                                    .add(PENDING_RESTORE_BUYER)
                                    .cast::<u32>()
                                    == *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()))
                        {
                            return true;
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin2);
            }
        }
        let mut hand: u32 = 0i32 as u32;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            !(view::elements::<160>(tmp.create(|dst| {
                ffi::friendly_progression_anonymous_namespace_reward_cards(
                    dst,
                    seat,
                    (&raw mut hand).cast::<u8>(),
                );
            }))
            .is_empty())
        }
    }
}

// FriendlyProgression::(anonymous namespace)::TrainBots
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_train_bots() {
    unsafe {
        {
            let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::map_begin_2(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::map_end(dst, range2);
            });
            while ffi::std_different(begin2, end2) {
                'body_1: {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                    {
                        let account: Ptr = entry.add(PAIR_SECOND_2);
                        let build: Ptr = account.add(ACCOUNT_BUILD);
                        let seat: Ptr = ffi::friendly_progression_anonymous_namespace_seat(
                            *entry.add(PAIR_FIRST_3).cast::<u32>(),
                        );
                        if (seat.is_null() || !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()))
                            || (*build.add(BUILD_AI).cast::<i32>() != 3i32)
                        {
                            break 'body_1;
                        }
                        'cycle_2: loop {
                            let mut lowest: Ptr = NULL;
                            {
                                for stat in &catalog::STATS {
                                    'body_3: {
                                        {
                                            if {
                                                let tmp_2 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ((stat.rank == STAT_RANKS_LUCK) && !ffi::friendly_progression_anonymous_namespace_free_buffs()) || (*ffi::global_run().add(RUN_RESTRICT_UPGRADES).cast::<bool>() && !(ffi::set_count_2(
                                                    ffi::global_run().add(RUN_MAP_UPGRADES),
                                                     tmp_2.create(|dst|{
                                                        ffi::init_basic_string(dst, c_text(stat.key));
                                                    })
                                                ) != 0u64))
                                            } {
                                                break 'body_3;
                                            }
                                            let rank: Ptr = build.add(stat.rank);
                                            if lowest.is_null()
                                                || (*rank.cast::<i32>() < *lowest.cast::<i32>())
                                            {
                                                lowest = rank;
                                            }
                                        }
                                    }
                                }
                            }
                            if (lowest.is_null() || (*lowest.cast::<i32>() >= 50i32))
                                || (*account.add(ACCOUNT_WALLET).add(WALLET_HELD).cast::<f64>()
                                    < (ffi::friendly_progression_anonymous_namespace_upgrade_price(
                                        *lowest.cast::<i32>(),
                                    ) as f64))
                            {
                                break 'cycle_2;
                            }
                            {
                                let place = account.add(ACCOUNT_WALLET).add(WALLET_HELD);
                                *place.cast::<f64>() = *place.cast::<f64>()
                                    - (ffi::friendly_progression_anonymous_namespace_upgrade_price(
                                        *lowest.cast::<i32>(),
                                    ) as f64);
                            };
                            {
                                let place = lowest;
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin2);
            }
        }
    }
}

// FriendlyProgression::(anonymous namespace)::SecondsLeft
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_seconds_left() -> i32 {
    unsafe {
        {
            if *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>() <= (0i32 as f64) {
                1i32.wrapping_neg()
            } else {
                crate::math::scalar::maximum::<f64>(
                    0.0f64,
                    f64::ceil(
                        (*ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>()
                            - ffi::online_clock_ms())
                            / 1000.0f64,
                    ),
                ) as i32
            }
        }
    }
}

// FriendlyProgression::UpgradeCatalog
pub(crate) unsafe extern "C" fn friendly_progression_upgrade_catalog(output: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_vector_15(dst);
        });
        {
            for stat in &catalog::STATS {
                {
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<136>::new(Some(
                                ffi::drop_upgrade_definition
                            )));
                            ffi::vector_push_back_13(
                                result_2,
                                tmp.create(|dst| {
                                    {
                                        zero_bytes(dst, 136);
                                        ffi::init_basic_string(
                                            dst.add(UPGRADE_DEFINITION_ID),
                                            c_text(stat.key),
                                        );
                                        ffi::init_basic_string(
                                            dst.add(UPGRADE_DEFINITION_LABEL),
                                            c_text(stat.label),
                                        );
                                        ffi::init_basic_string(
                                            dst.add(UPGRADE_DEFINITION_ARTWORK),
                                            c_text(c""),
                                        );
                                        ffi::init_basic_string(
                                            dst.add(UPGRADE_DEFINITION_PREREQUISITE),
                                            c_text(c""),
                                        );
                                        *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() = 0i32;
                                    };
                                }),
                            );
                        }
                    }
                }
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_upgrade_definition)));
            ffi::vector_push_back_13(
                result_2,
                tmp_2.create(|dst| {
                    {
                        zero_bytes(dst, 136);
                        ffi::init_basic_string(
                            dst.add(UPGRADE_DEFINITION_ID),
                            c_text(c"restore_health"),
                        );
                        ffi::init_basic_string(
                            dst.add(UPGRADE_DEFINITION_LABEL),
                            c_text(c"Restore health"),
                        );
                        ffi::init_basic_string(dst.add(UPGRADE_DEFINITION_ARTWORK), c_text(c""));
                        ffi::init_basic_string(
                            dst.add(UPGRADE_DEFINITION_PREREQUISITE),
                            c_text(c""),
                        );
                        *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() = 1i32;
                    };
                }),
            );
        }
        let thumbs_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let thumbs = thumbs_storage.create(|dst| {
            ffi::init_basic_string(dst, c_text(c"Data/UI/spawner/thumbs/"));
        });
        let dog_armor_storage = std::pin::pin!(Storage::<72>::new(None));
        let dog_armor = dog_armor_storage.create(|dst| {
            {
                zero_bytes(dst, 72);
                *dst.add(0).cast::<Ptr>() = c_text(c"dog_armor_breastplate");
                *dst.add(8).cast::<Ptr>() = c_text(c"dog_armor_backplate");
                *dst.add(16).cast::<Ptr>() = c_text(c"dog_armor_helmet");
                *dst.add(24).cast::<Ptr>() = c_text(c"dog_armor_lower_arm");
                *dst.add(32).cast::<Ptr>() = c_text(c"dog_armor_lower_arm");
                *dst.add(40).cast::<Ptr>() = c_text(c"dog_armor_shoulder_b");
                *dst.add(48).cast::<Ptr>() = c_text(c"dog_armor_shoulder_b");
                *dst.add(56).cast::<Ptr>() = c_text(c"dog_armor_hip_plate");
                *dst.add(64).cast::<Ptr>() = c_text(c"dog_armor_hip_plate");
            };
        });
        {
            let mut region: u32 = 0i32 as u32;
            while region < (9i32 as u32) {
                {
                    let slot_2_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let slot_2 = {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        slot_2_storage.create(|dst| {
                            ffi::std_add_4(
                                dst,
                                c_text(c"armor_"),
                                tmp_3.create(|dst| {
                                    ffi::std_to_string_2(dst, region);
                                }),
                            );
                        })
                    };
                    let prerequisite_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let prerequisite = prerequisite_storage.create(|dst| {
                        ffi::init_basic_string_3(dst);
                    });
                    {
                        let mut tier: i32 = ffi::armor_protection_next_shop_material(region, 0i32);
                        while tier != 0i32 {
                            {
                                let id_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let id = id_storage.create(|dst| {
                                    friendly_progression_anonymous_namespace_tier_key(
                                        dst, slot_2, tier,
                                    );
                                });
                                let artwork_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let artwork = artwork_storage.create(|dst| {
                                    ffi::init_basic_string_3(dst);
                                });
                                if tier == (WOOD as i32) {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_2(
                                            artwork,
                                            tmp_4.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    thumbs,
                                                    c_text(c"O2/large_wood_plate.png"),
                                                );
                                            }),
                                        );
                                    }
                                }
                                if tier == (DOG as i32) {
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::basic_string_assign_2(
                                            artwork,
                                            tmp_7.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    tmp_6.create(|dst| {
                                                        ffi::std_add_5(
                                                            dst,
                                                            tmp_5.create(|dst| {
                                                                ffi::std_add(
                                                                    dst,
                                                                    thumbs,
                                                                    c_text(c"Object/"),
                                                                );
                                                            }),
                                                            *(array_element::<8>(
                                                                dog_armor,
                                                                region as isize,
                                                            ))
                                                            .cast::<Ptr>(),
                                                        );
                                                    }),
                                                    c_text(c".png"),
                                                );
                                            }),
                                        );
                                    }
                                }
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<136>::new(Some(
                                        ffi::drop_upgrade_definition
                                    )));
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_13(
                                        result_2,
                                         tmp_8.create(|dst|{
                                            {
                                                zero_bytes(dst,136);
                                                ffi::init_basic_string_2(dst.add(UPGRADE_DEFINITION_ID), id);
                                                ffi::std_add_5(
                                                    dst.add(UPGRADE_DEFINITION_LABEL),
                                                     tmp_10.create(|dst|{
                                                        ffi::std_add_5(
                                                            dst,
                                                             tmp_9.create(|dst|{
                                                                ffi::init_basic_string(dst, ffi::armor_protection_material_name(tier));
                                                            }),
                                                             c_text(c" / ")
                                                        );
                                                    }),
                                                     *(array_element::<8>(ffi::global_regions(), region as isize)).cast::<Ptr>()
                                                );
                                                ffi::init_basic_string_2(dst.add(UPGRADE_DEFINITION_ARTWORK), artwork);
                                                ffi::init_basic_string_2(dst.add(UPGRADE_DEFINITION_PREREQUISITE), prerequisite);
                                                *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() = tier;
                                            };
                                        })
                                    );
                                }
                                ffi::basic_string_assign(prerequisite, id);
                            }
                            tier = ffi::armor_protection_next_shop_material(region, tier);
                        }
                    }
                }
                region = region.wrapping_add(1u32);
            }
        }
        {
            let range1_2: Ptr = ffi::weapon_categories_catalog();
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<136>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<136>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let weapon: Ptr = view::cursor(begin1_2);
                    {
                        if *weapon.add(CATEGORY_SHOP).cast::<bool>() {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<136>::new(Some(
                                    ffi::drop_upgrade_definition
                                )));
                                ffi::vector_push_back_13(
                                    result_2,
                                    tmp_11.create(|dst| {
                                        {
                                            zero_bytes(dst, 136);
                                            ffi::init_basic_string_2(
                                                dst.add(UPGRADE_DEFINITION_ID),
                                                weapon.add(CATEGORY_ID),
                                            );
                                            ffi::init_basic_string_2(
                                                dst.add(UPGRADE_DEFINITION_LABEL),
                                                weapon.add(CATEGORY_LABEL),
                                            );
                                            ffi::init_basic_string_2(
                                                dst.add(UPGRADE_DEFINITION_ARTWORK),
                                                (view::elements::<136>(weapon.add(CATEGORY_SKINS))
                                                    .first)
                                                    .add(SKIN_ARTWORK),
                                            );
                                            ffi::init_basic_string(
                                                dst.add(UPGRADE_DEFINITION_PREREQUISITE),
                                                c_text(c""),
                                            );
                                            *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() =
                                                crate::math::scalar::maximum::<i32>(
                                                    1i32,
                                                    (weapon.add(CATEGORY_RARITY))
                                                        .cast::<i32>()
                                                        .read(),
                                                );
                                        };
                                    }),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 136);
            }
        }
        bodies::profiles(result_2);
        {
            let tmp_20 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_upgrade_definition)));
            ffi::vector_push_back_13(
                result_2,
                tmp_20.create(|dst| {
                    {
                        zero_bytes(dst, 136);
                        ffi::init_basic_string(dst.add(UPGRADE_DEFINITION_ID), c_text(c"recruit"));
                        ffi::init_basic_string(
                            dst.add(UPGRADE_DEFINITION_LABEL),
                            c_text(c"Recruit an ally"),
                        );
                        ffi::std_add(
                            dst.add(UPGRADE_DEFINITION_ARTWORK),
                            thumbs,
                            c_text(c"Character/turner.png"),
                        );
                        ffi::init_basic_string(
                            dst.add(UPGRADE_DEFINITION_PREREQUISITE),
                            c_text(c""),
                        );
                        *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() = 4i32;
                    };
                }),
            );
        }
        {
            let mut tier_3: i32 = 2i32;
            while tier_3 <= 4i32 {
                {
                    {
                        let tmp_21 =
                            std::pin::pin!(Storage::<136>::new(Some(ffi::drop_upgrade_definition)));
                        let tmp_22 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::vector_push_back_13(
                            result_2,
                            tmp_21.create(|dst| {
                                {
                                    zero_bytes(dst, 136);
                                    friendly_progression_anonymous_namespace_tier_key(
                                        dst.add(UPGRADE_DEFINITION_ID),
                                        tmp_22.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"ai"));
                                        }),
                                        tier_3,
                                    );
                                    ffi::init_basic_string(
                                        dst.add(UPGRADE_DEFINITION_LABEL),
                                        *(array_element::<8>(
                                            ffi::global_training_names(),
                                            tier_3.wrapping_sub(2i32) as isize,
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                    ffi::std_add(
                                        dst.add(UPGRADE_DEFINITION_ARTWORK),
                                        thumbs,
                                        c_text(c"Character/rabbitguard.png"),
                                    );
                                    if tier_3 == 2i32 {
                                        ffi::init_basic_string(
                                            dst.add(UPGRADE_DEFINITION_PREREQUISITE),
                                            c_text(c""),
                                        );
                                    } else {
                                        friendly_progression_anonymous_namespace_tier_key(
                                            dst.add(UPGRADE_DEFINITION_PREREQUISITE),
                                            tmp_23.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"ai"));
                                            }),
                                            tier_3.wrapping_sub(1i32),
                                        );
                                    }
                                    *dst.add(UPGRADE_DEFINITION_RARITY).cast::<i32>() = tier_3;
                                };
                            }),
                        );
                    }
                }
                tier_3 = tier_3.wrapping_add(1i32);
            }
        }
        ffi::init_vector_16(output, result_2);
        output
    }
}

// FriendlyProgression::CaptureMapUpgrades
pub(crate) unsafe extern "C" fn friendly_progression_capture_map_upgrades() {
    unsafe {
        if !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
            || ffi::online_lobby_waiting(ffi::friendly_progression_anonymous_namespace_net())
        {
            return;
        }
        let owned_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_3)));
        let owned = owned_storage.create(|dst| {
            ffi::local_profiles_upgrade_pool(dst, ffi::global_run().add(RUN_RESTRICT_UPGRADES));
        });
        ffi::set_clear(ffi::global_run().add(RUN_MAP_UPGRADES));
        // Keep inactive mod entries in the profile so they work again on reinstall.
        // Only installed upgrade definitions belong to this map's shared catalog.
        if !ffi::set_empty(owned) {
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                let range2: Ptr = tmp.create(|dst| {
                    ffi::friendly_progression_upgrade_catalog(dst);
                });
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<136>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<136>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let upgrade: Ptr = view::cursor(begin2);
                        {
                            if ffi::set_count_2(owned, upgrade.add(UPGRADE_DEFINITION_ID)) != 0u64 {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_2.create(|dst| {
                                        ffi::set_insert_3(
                                            dst,
                                            ffi::global_run().add(RUN_MAP_UPGRADES),
                                            upgrade.add(UPGRADE_DEFINITION_ID),
                                        );
                                    });
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 136);
                }
            }
        }
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

// FriendlyProgression::Enabled
pub(crate) unsafe extern "C" fn friendly_progression_enabled() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((ffi::online_is_active(ffi::friendly_progression_anonymous_namespace_net())
                && !(ffi::online_lobby_build(ffi::friendly_progression_anonymous_namespace_net())))
                && ((ffi::online_is_survival_mode(
                    ffi::friendly_progression_anonymous_namespace_net(),
                ) || ffi::online_is_campaign_play_mode(
                    ffi::friendly_progression_anonymous_namespace_net(),
                )) || ffi::std_equal(
                    ffi::online_lobby_mode(ffi::friendly_progression_anonymous_namespace_net()),
                    c_text(c"com-wolfire-arena"),
                )))
                && ffi::mod_loading_has_session_feature(
                    ffi::mod_loading_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression"));
                    }),
                ))
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression"));
                    }),
                ) != 0i32)
        }
    }
}

// FriendlyProgression::HasHandicap
pub(crate) unsafe extern "C" fn friendly_progression_has_handicap(mut id: u32) -> bool {
    unsafe {
        let account_storage = std::pin::pin!(Storage::<8>::new(None));
        let account = account_storage.create(|dst| {
            ffi::map_find(
                dst,
                ffi::global_run().add(RUN_PLAYERS),
                (&raw mut id).cast::<u8>(),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                account,
                tmp.create(|dst| {
                    ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                }),
            ) && *ffi::rb_tree_iterator_get(account)
                .add(PAIR_SECOND_2)
                .add(ACCOUNT_HANDICAP)
                .cast::<bool>()
        }
    }
}

// FriendlyProgression::CanSetHandicap
pub(crate) unsafe extern "C" fn friendly_progression_can_set_handicap(actor: u32, id: u32) -> bool {
    unsafe {
        if (!(ffi::online_lobby_waiting(ffi::friendly_progression_anonymous_namespace_net()))
            || ffi::online_lobby_migration_busy(ffi::friendly_progression_anonymous_namespace_net()))
            || !ffi::friendly_progression_enabled()
        {
            return false;
        }
        let target: Ptr = ffi::friendly_progression_anonymous_namespace_seat(id);
        let slot_2: Ptr =
            ffi::online_get_lobby_slot(ffi::friendly_progression_anonymous_namespace_net(), id);
        if slot_2.is_null() || *slot_2.add(LOBBY_SLOT_IS_BOT).cast::<bool>() {
            return false;
        }
        if ffi::online_is_lobby_host(ffi::friendly_progression_anonymous_namespace_net(), actor) {
            // Hosts can prepare a human placeholder before a controller or peer joins.
            return true;
        }
        let owner: Ptr = ffi::friendly_progression_anonymous_namespace_seat(actor);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((!target.is_null() && !owner.is_null())
                && ((*owner.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                    == (*target.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)))
                && ffi::online_is_lobby_leader(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    actor,
                ))
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_local_handicaps"));
                    }),
                ) != 0i32)
        }
    }
}

// FriendlyProgression::SetHandicap
pub(crate) unsafe extern "C" fn friendly_progression_set_handicap(
    actor: u32,
    mut id: u32,
    enabled: bool,
) -> bool {
    unsafe {
        if !ffi::friendly_progression_can_set_handicap(actor, id) {
            return false;
        }
        if ffi::online_is_client(ffi::friendly_progression_anonymous_namespace_net()) {
            let request_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let request = request_storage.create(|dst| {
                ffi::init_value(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"action")),
                    tmp.create(|dst| {
                        ffi::init_value_3(dst, c_text(c"progress_handicap"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"actor")),
                    tmp_2.create(|dst| {
                        ffi::init_value_6(dst, actor);
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"id")),
                    tmp_3.create(|dst| {
                        ffi::init_value_6(dst, id);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(request, c_text(c"enabled")),
                    tmp_4.create(|dst| {
                        ffi::init_value_8(dst, enabled);
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_send_2(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp_6.create(|dst| {
                        ffi::fast_writer_write(dst, request);
                    }),
                );
            }
        } else {
            if (ffi::friendly_progression_has_handicap(id) as i32) != (enabled as i32) {
                *((ffi::map_at_2(
                    ffi::global_run().add(RUN_PLAYERS),
                    (&raw mut id).cast::<u8>(),
                ))
                .add(ACCOUNT_HANDICAP))
                .cast::<bool>() = enabled;
                ffi::friendly_progression_anonymous_namespace_publish();
            }
        }
        true
    }
}

// FriendlyProgression::ShopHealingEnabled
pub(crate) unsafe extern "C" fn friendly_progression_shop_healing_enabled() -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::friendly_progression_anonymous_namespace_paid_shop()
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_shop_heal"));
                    }),
                ) != 0i32))
                && (!(*ffi::global_run().add(RUN_RESTRICT_UPGRADES).cast::<bool>())
                    || (ffi::set_count_2(
                        ffi::global_run().add(RUN_MAP_UPGRADES),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"restore_health"));
                        }),
                    ) != 0u64))
        }
    }
}

// FriendlyProgression::ShopOpen
pub(crate) unsafe extern "C" fn friendly_progression_shop_open() -> bool {
    unsafe {
        *ffi::global_run().add(RUN_OPEN).cast::<bool>() && ffi::friendly_progression_enabled()
    }
}

// FriendlyProgression::ApplyRace
pub(crate) unsafe extern "C" fn friendly_progression_apply_race(
    mut id: u32,
    bot: bool,
    avatar: Ptr,
) -> bool {
    unsafe {
        if !(ffi::unique_ptr_as_bool(avatar.add(MOVEMENT_OBJECT_AS_CONTEXT)))
            || ffi::movement_object_rigged_object(avatar).is_null()
        {
            return false;
        }
        let mut race: i32 = ffi::friendly_progression_anonymous_namespace_starting_race(bot);
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find(
                dst,
                ffi::global_run().add(RUN_PLAYERS),
                (&raw mut id).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            (ffi::friendly_progression_enabled()
                && ffi::std_different(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                    }),
                ))
                && (*ffi::rb_tree_iterator_get(it)
                    .add(PAIR_SECOND_2)
                    .add(ACCOUNT_RACE)
                    .cast::<i32>()
                    >= 0i32)
        } {
            let account: Ptr = ffi::rb_tree_iterator_get(it).add(PAIR_SECOND_2);
            if (*account.add(ACCOUNT_FIRST_RACE).cast::<i32>() < 0i32)
                && ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())
            {
                *account.add(ACCOUNT_FIRST_RACE).cast::<i32>() =
                    ffi::friendly_progression_anonymous_namespace_legacy_first_race(
                        bot,
                        *account.add(ACCOUNT_RACE).cast::<i32>(),
                        avatar,
                    );
                *ffi::global_dirty().cast::<bool>() = true;
            }
            race = if *account.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>() >= 0i32 {
                *account.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>()
            } else {
                *account.add(ACCOUNT_RACE).cast::<i32>()
            };
        }
        // Release incompatible purchases back into inventory, including loadouts
        // restored from older saves. Ordinary world pickups use the stock scripts.
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())
                && ffi::std_different(
                    it,
                    tmp_2.create(|dst| {
                        ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                    }),
                )
        } {
            let wolf: bool = (if race < 0i32 {
                ffi::friendly_progression_anonymous_namespace_natural_race(avatar)
            } else {
                race
            }) == (WOLF as i32);
            {
                let mut slot_2: i32 = 0i32;
                while slot_2 < 4i32 {
                    'body_1: {
                        let assignment: Ptr = ffi::rb_tree_iterator_get(it)
                            .add(PAIR_SECOND_2)
                            .add(ACCOUNT_BUILD)
                            .add(BUILD_WEAPONS)
                            .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40));
                        if view::characters(assignment.add(ASSIGNED_WEAPON_CATEGORY)).is_empty() {
                            break 'body_1;
                        }
                        let category: Ptr =
                            ffi::weapon_categories_find(assignment.add(ASSIGNED_WEAPON_CATEGORY));
                        if wolf
                            || (!category.is_null()
                                && !(*category.add(CATEGORY_SHOP).cast::<bool>()))
                        {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::friendly_progression_anonymous_namespace_assign_weapon_2(
                                    id,
                                    slot_2,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c""));
                                    }),
                                );
                            }
                            *ffi::global_dirty().cast::<bool>() = true;
                        }
                    }
                    slot_2 = slot_2.wrapping_add(1i32);
                }
            }
        }
        if race < 0i32 {
            return (ffi::friendly_progression_enabled()
                && ffi::online_is_campaign_play_mode(
                    ffi::friendly_progression_anonymous_namespace_net(),
                ))
                && (ffi::friendly_progression_anonymous_namespace_natural_race(avatar) >= 0i32);
        }
        // The replicated Species parameter can arrive before the new skeleton.
        // Keep authored skins when the equipped body and its gameplay species agree.
        let Some(desired) = races::RACES.get(race as usize) else {
            return false;
        };
        if {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_different_8(
                avatar.add(MOVEMENT_OBJECT_RIG_CHARACTER_PATH),
                c_text(desired.character),
            ) && ((ffi::friendly_progression_anonymous_namespace_natural_race(avatar) != race)
                || ffi::std_different_8(
                    ffi::character_script_getter_get_tag(
                        avatar.add(MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"species"));
                        }),
                    ),
                    c_text(desired.species),
                ))
        } {
            let authored_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let authored = authored_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            let original: bool = {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                (((!bot
                    && ffi::online_is_campaign_play_mode(
                        ffi::friendly_progression_anonymous_namespace_net(),
                    ))
                    && ffi::std_different(
                        it,
                        tmp_5.create(|dst| {
                            ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                        }),
                    ))
                    && (*ffi::rb_tree_iterator_get(it)
                        .add(PAIR_SECOND_2)
                        .add(ACCOUNT_FIRST_RACE)
                        .cast::<i32>()
                        == race))
                    && (ffi::friendly_progression_anonymous_namespace_authored_race_2(
                        avatar, authored,
                    ) == race)
            };
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::movement_object_apply_network_character(
                    avatar,
                    if original {
                        tmp_6.create(|dst| {
                            ffi::init_basic_string_2(dst, authored);
                        })
                    } else {
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(desired.character));
                        })
                    },
                );
            }
        }
        true
    }
}

// FriendlyProgression::SurvivalShopSeconds
pub(crate) unsafe extern "C" fn friendly_progression_survival_shop_seconds() -> i32 {
    unsafe {
        let index: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_timer"));
                }),
            )
        };
        if index == 0i32 {
            return 1i32.wrapping_neg();
        }
        if (index > 0i32) && (index < 6i32) {
            *(array_element::<4>(ffi::global_timers(), index as isize)).cast::<i32>()
        } else {
            0i32
        }
    }
}

// FriendlyProgression::LoopChosen
pub(crate) unsafe extern "C" fn friendly_progression_loop_chosen() -> bool {
    unsafe {
        (*ffi::global_run().add(RUN_FINAL).cast::<bool>()
            && *ffi::global_run().add(RUN_LOOP).cast::<bool>())
            && ffi::friendly_progression_enabled()
    }
}

// FriendlyProgression::CloseSurvivalUpgrades
pub(crate) unsafe extern "C" fn friendly_progression_close_survival_upgrades() {
    unsafe {
        if !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
            || !(ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net()))
        {
            return;
        }
        ffi::friendly_progression_anonymous_namespace_finish_remote_restores();
        {
            let range1: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let account: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        ffi::map_clear_2(account.add(PAIR_SECOND_2).add(ACCOUNT_REWARD_HANDS));
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        *ffi::global_run().add(RUN_OPEN).cast::<bool>() = false;
        *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>() = 0i32 as f64;
        ffi::set_clear_2(ffi::global_run().add(RUN_READY));
        ffi::friendly_progression_anonymous_namespace_publish();
    }
}

// FriendlyProgression::GetBuild
pub(crate) unsafe extern "C" fn friendly_progression_get_build(output: Ptr, mut id: u32) -> Ptr {
    unsafe {
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::map_find(
                dst,
                ffi::global_run().add(RUN_PLAYERS),
                (&raw mut id).cast::<u8>(),
            );
        });
        let b_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
        let b = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            b_storage.create(|dst| {
                (if ffi::std_equal_4(
                    found,
                    tmp.create(|dst| {
                        ffi::map_end(dst, ffi::global_run().add(RUN_PLAYERS));
                    }),
                ) {
                    ffi::init_build(dst)
                } else {
                    ffi::init_build_2(
                        dst,
                        ffi::rb_tree_iterator_get(found)
                            .add(PAIR_SECOND_2)
                            .add(ACCOUNT_BUILD),
                    )
                });
            })
        };
        let player: Ptr = ffi::friendly_progression_anonymous_namespace_seat(id);
        if !player.is_null() && *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
            let starting_rank: i32 = (2_f32
                * ffi::online_lobby_bot_base_difficulty(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    id,
                )) as i32;
            {
                *b.add(BUILD_AI).cast::<i32>() = crate::math::scalar::maximum::<i32>(
                    (b.add(BUILD_AI)).cast::<i32>().read(),
                    crate::math::scalar::maximum::<i32>(
                        0i32,
                        crate::math::scalar::minimum::<i32>(2i32, starting_rank),
                    ),
                );
            }
        } else {
            if !player.is_null() {
                let team_storage = std::pin::pin!(Storage::<8>::new(None));
                let team = {
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    team_storage.create(|dst| {
                        ffi::map_find_3(
                            dst,
                            ffi::global_run().add(RUN_TEAMS),
                            tmp_4.put(ffi::friendly_progression_anonymous_namespace_shop_team(
                                player,
                            )),
                        );
                    })
                };
                if {
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_4(
                        team,
                        tmp_5.create(|dst| {
                            ffi::map_end_3(dst, ffi::global_run().add(RUN_TEAMS));
                        }),
                    )
                } {
                    {
                        for stat in &catalog::STATS {
                            {
                                {
                                    {
                                        let place = b.add(stat.rank);
                                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                                            *(ffi::rb_tree_iterator_get_3(team)
                                                .add(PAIR_SECOND_6)
                                                .add(stat.rank))
                                            .cast::<i32>(),
                                        );
                                    };
                                }
                            }
                        }
                    }
                    *b.add(STAT_RANKS_LUCK).cast::<i32>() =
                        *(ffi::std_min(b.add(STAT_RANKS_LUCK), {
                            static CONSTANT: i32 = 50i32;
                            (&raw const CONSTANT).cast_mut().cast::<u8>()
                        }))
                        .cast::<i32>();
                }
            }
        }
        ffi::init_build_3(output, b);
        output
    }
}

// FriendlyProgression::AttackMultiplier
pub(crate) unsafe extern "C" fn friendly_progression_attack_multiplier(
    attacker: i32,
    _flesh: bool,
) -> f32 {
    unsafe {
        if (attacker < 0i32) || !ffi::friendly_progression_enabled() {
            return 1.0f32;
        }
        let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let seat = seat_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if !(ffi::online_try_get_player_state(
            ffi::friendly_progression_anonymous_namespace_net(),
            seat,
            attacker,
        )) {
            return 1.0f32;
        }
        let build_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
        let build = build_storage.create(|dst| {
            ffi::friendly_progression_get_build(
                dst,
                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
            );
        });
        economy::damage_multiplier(*build.add(STAT_RANKS_DAMAGE).cast::<i32>())
    }
}

// FriendlyProgression::SetSavedProfileRun
pub(crate) unsafe extern "C" fn friendly_progression_set_saved_profile_run(run_id: Ptr) {
    unsafe {
        ffi::basic_string_assign(ffi::global_run().add(RUN_PROFILE_RUN_ID), run_id);
    }
}

// FriendlyProgression::NewSession
pub(crate) unsafe extern "C" fn friendly_progression_new_session(keep_slot_handicaps: bool) {
    unsafe {
        let fresh_storage = std::pin::pin!(Storage::<576>::new(Some(ffi::drop_run)));
        let fresh = fresh_storage.create(|dst| {
            ffi::init_run(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                fresh.add(RUN_PROFILE_RUN_ID),
                tmp.create(|dst| {
                    if !crate::timeline::retry::write_id(dst) {
                        ffi::local_profiles_new_id(dst);
                    }
                }),
            );
        }
        ffi::map_clear_3(ffi::global_pending_restores());
        if keep_slot_handicaps {
            {
                let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let entry: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                        {
                            if *entry
                                .add(PAIR_SECOND_2)
                                .add(ACCOUNT_HANDICAP)
                                .cast::<bool>()
                            {
                                *((ffi::map_at_2(
                                    fresh.add(RUN_PLAYERS),
                                    entry.add(PAIR_FIRST_3),
                                ))
                                .add(ACCOUNT_HANDICAP))
                                .cast::<bool>() = true;
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin2);
                }
            }
        }
        ffi::run_assign(ffi::global_run(), ffi::std_move_3(fresh));
        *ffi::global_restore_sales().cast::<bool>() = false;
        ffi::map_clear_4(ffi::global_spawns());
        ffi::map_clear_5(ffi::global_last_action());
        *ffi::global_next_action().cast::<u32>() = 0i32 as u32;
        *ffi::global_dirty().cast::<bool>() = false;
        *ffi::global_next_sample().cast::<f64>() = {
            let place = ffi::global_next_send();
            *place.cast::<f64>() = 0i32 as f64;
            *place.cast::<f64>()
        };
        ffi::map_clear(ffi::global_stats_cache());
    }
}

// FriendlyProgression::ForgetPlayer
pub(crate) unsafe extern "C" fn friendly_progression_forget_player(mut id: u32) {
    unsafe {
        if !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
            || ffi::online_lobby_migration_busy(ffi::friendly_progression_anonymous_namespace_net())
        {
            return;
        }
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin(dst, ffi::global_pending_restores());
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    it,
                    tmp.create(|dst| {
                        ffi::map_end_2(dst, ffi::global_pending_restores());
                    }),
                )
            } {
                if (*ffi::rb_tree_iterator_get_2(it)
                    .add(PAIR_FIRST_4)
                    .cast::<u32>()
                    == id)
                    || (*ffi::rb_tree_iterator_get_2(it)
                        .add(PAIR_SECOND_3)
                        .add(PENDING_RESTORE_BUYER)
                        .cast::<u32>()
                        == id)
                {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            it,
                            tmp_3.create(|dst| {
                                ffi::map_erase_2(
                                    dst,
                                    ffi::global_pending_restores(),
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
            let range1: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        {
                            let mut slot_2: i32 = 0i32;
                            while slot_2 < 4i32 {
                                {
                                    let assignment: Ptr = entry
                                        .add(PAIR_SECOND_2)
                                        .add(ACCOUNT_BUILD)
                                        .add(BUILD_WEAPONS)
                                        .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40));
                                    if !(view::characters(assignment.add(ASSIGNED_WEAPON_CATEGORY))
                                        .is_empty())
                                        && ((*entry.add(PAIR_FIRST_3).cast::<u32>() == id)
                                            || (*assignment
                                                .add(ASSIGNED_WEAPON_PURCHASE)
                                                .cast::<u32>()
                                                == id))
                                    {
                                        {
                                            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::friendly_progression_anonymous_namespace_assign_weapon_2(
                                                *entry.add(PAIR_FIRST_3).cast::<u32>(),
                                                 slot_2,
                                                 tmp_4.create(|dst|{ffi::init_basic_string(dst, c_text(c""));})
                                            );
                                        }
                                    }
                                }
                                slot_2 = slot_2.wrapping_add(1i32);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        ffi::map_erase_3(
            ffi::global_run().add(RUN_PLAYERS),
            (&raw mut id).cast::<u8>(),
        );
        ffi::map_erase_4(
            ffi::global_run().add(RUN_XP_SCALES),
            (&raw mut id).cast::<u8>(),
        );
        ffi::map_erase_5(ffi::global_stats_cache(), (&raw mut id).cast::<u8>());
        ffi::set_erase(ffi::global_run().add(RUN_READY), (&raw mut id).cast::<u8>());
        ffi::map_erase_6(ffi::global_last_action(), (&raw mut id).cast::<u8>());
        {
            let range1_2: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end(dst, range1_2);
            });
            while ffi::std_different(begin1_2, end1_2) {
                {
                    let player: Ptr = ffi::rb_tree_iterator_star_2(begin1_2);
                    {
                        if *player
                            .add(PAIR_SECOND_2)
                            .add(ACCOUNT_BUILD)
                            .add(BUILD_OWNER)
                            .cast::<u32>()
                            == id
                        {
                            *player
                                .add(PAIR_SECOND_2)
                                .add(ACCOUNT_BUILD)
                                .add(BUILD_OWNER)
                                .cast::<u32>() = 4294967295u32;
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_2);
            }
        }
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

// FriendlyProgression::ResetAttempt
pub(crate) unsafe extern "C" fn friendly_progression_reset_attempt() {
    unsafe {
        ffi::basic_string_clear(ffi::global_run().add(RUN_PROFILE_EVENT));
        if !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
            || !ffi::friendly_progression_enabled()
        {
            return;
        }
        if ffi::friendly_progression_anonymous_namespace_arena()
            && *ffi::global_run().add(RUN_ROUND_COMPLETED).cast::<bool>()
        {
            // The remote owner's last hit report can arrive during the winner camera.
            ffi::friendly_progression_anonymous_namespace_commit_pooled_xp();
        } else {
            {
                let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let p: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                        {
                            *p.add(PAIR_SECOND_2)
                                .add(ACCOUNT_WALLET)
                                .add(WALLET_POOLED)
                                .cast::<f64>() = 0i32 as f64;
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin2);
                }
            }
            {
                let range2_2: Ptr = ffi::global_run().add(RUN_TEAMS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::map_begin_3(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::map_end_3(dst, range2_2);
                });
                while ffi::std_different_4(begin2_2, end2_2) {
                    {
                        let t: Ptr = ffi::rb_tree_iterator_star_3(begin2_2);
                        {
                            *t.add(PAIR_SECOND_6)
                                .add(TEAM_WALLET)
                                .add(WALLET_POOLED)
                                .cast::<f64>() = 0i32 as f64;
                        }
                    }
                    ffi::rb_tree_iterator_next_3(begin2_2);
                }
            }
        }
        ffi::map_clear_4(ffi::global_spawns());
        *ffi::global_run().add(RUN_ROUND_COMPLETED).cast::<bool>() = {
            let place = ffi::global_run().add(RUN_MATCH_COMPLETED);
            *place.cast::<bool>() = false;
            *place.cast::<bool>()
        };
        {
            let place = ffi::global_run().add(RUN_ATTEMPT);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
        };
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

// FriendlyProgression::NewWorld
pub(crate) unsafe extern "C" fn friendly_progression_new_world() {
    unsafe {
        ffi::map_clear_3(ffi::global_pending_restores());
        ffi::map_clear_4(ffi::global_spawns());
        ffi::map_clear(ffi::global_stats_cache());
        ffi::map_clear_6(ffi::global_run().add(RUN_XP_SCALES));
        *ffi::global_next_sample().cast::<f64>() = 0i32 as f64;
        if !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())) {
            return;
        }
        *ffi::global_run().add(RUN_OPEN).cast::<bool>() = {
            let place = ffi::global_run().add(RUN_FINAL);
            *place.cast::<bool>() = {
                let place = ffi::global_run().add(RUN_LOOP);
                *place.cast::<bool>() = {
                    let place = ffi::global_run().add(RUN_COMPETITIVE_FREE_ONLY);
                    *place.cast::<bool>() = false;
                    *place.cast::<bool>()
                };
                *place.cast::<bool>()
            };
            *place.cast::<bool>()
        };
        ffi::map_clear_7(ffi::global_run().add(RUN_CHECKPOINTS));
        ffi::map_clear_8(ffi::global_run().add(RUN_SOLD_AUTHORED));
        *ffi::global_restore_sales().cast::<bool>() = false;
        ffi::set_clear_3(ffi::global_run().add(RUN_SURVIVAL_CLEARS));
        *ffi::global_run().add(RUN_SURVIVAL_BATTERY).cast::<i32>() = 0i32;
        *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>() = 0i32 as f64;
        ffi::set_clear_2(ffi::global_run().add(RUN_READY));
        ffi::friendly_progression_reset_attempt();
    }
}

// FriendlyProgression::Checkpoint
pub(crate) unsafe extern "C" fn friendly_progression_checkpoint(checkpoint: i32, mut source: i32) {
    unsafe {
        if !ffi::friendly_progression_enabled()
            || !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
        {
            return;
        }
        if checkpoint != 0i32 {
            if ((!(ffi::online_is_campaign_play_mode(
                ffi::friendly_progression_anonymous_namespace_net(),
            )) || (checkpoint < 0i32))
                || (checkpoint > 4096i32))
                || (source < 1i32.wrapping_neg())
            {
                return;
            }
            let last: Ptr = ffi::map_at_9(
                ffi::global_run().add(RUN_CHECKPOINTS),
                (&raw mut source).cast::<u8>(),
            );
            if checkpoint <= *last.cast::<i32>() {
                return;
            }
            *last.cast::<i32>() = checkpoint;
            ffi::friendly_progression_anonymous_namespace_roll_checkpoint_rewards();
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_gain_checkpoint"));
                    }),
                ) != 0i32
            } {
                let recipients_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
                let recipients = recipients_storage.create(|dst| {
                    ffi::init_vector_14(dst);
                });
                {
                    let range3: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                        .add(ONLINE_ONLINE_SESSION)
                        .cast::<Ptr>())
                    .add(ONLINE_SESSION_PLAYER_STATES);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::unordered_map_begin(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::unordered_map_end_2(dst, range3);
                    });
                    while ffi::std_detail_different(begin3, end3) {
                        {
                            let row: Ptr = ffi::node_iterator_star(begin3);
                            {
                                let seat: Ptr = row.add(PAIR_SECOND);
                                if *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                                    || *seat.add(PLAYER_STATE_CONNECTED).cast::<bool>()
                                {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::vector_push_back_12(recipients, tmp_2.put(seat));
                                    }
                                }
                            }
                        }
                        ffi::node_iterator_next(begin3);
                    }
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::friendly_progression_anonymous_namespace_reward_recipients(
                        recipients,
                        ffi::friendly_progression_anonymous_namespace_rule(tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"checkpoint_xp"));
                        })),
                        false,
                    );
                }
            }
        }
        ffi::friendly_progression_anonymous_namespace_commit_pooled_xp();
    }
}

// FriendlyProgression::PayWin
pub(crate) unsafe extern "C" fn friendly_progression_pay_win(winners: Ptr, match_value: bool) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if match_value {
                            c_text(c"progression_gain_match")
                        } else {
                            c_text(c"progression_gain_round")
                        },
                    );
                }),
            ) != 0i32)
        } {
            return;
        }
        let winning_avatars_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let winning_avatars = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            winning_avatars_storage.create(|dst| {
                ffi::init_set_3(
                    dst,
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(winners).first);
                    }),
                    tmp_3.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(winners).last);
                    }),
                );
            })
        };
        let recipients_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let recipients = recipients_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        {
            let range1: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different(begin1, end1) {
                {
                    let row: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let seat: Ptr = row.add(PAIR_SECOND);
                        if (*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                            || *seat.add(PLAYER_STATE_CONNECTED).cast::<bool>())
                            && (ffi::set_count_3(winning_avatars, seat.add(PLAYER_STATE_OBJECT_ID))
                                != 0u64)
                        {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::vector_push_back_12(recipients, tmp_4.put(seat));
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::friendly_progression_anonymous_namespace_reward_recipients(
                recipients,
                ffi::friendly_progression_anonymous_namespace_rule(tmp_5.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if match_value {
                            c_text(c"match_win_xp")
                        } else {
                            c_text(c"round_win_xp")
                        },
                    );
                })),
                true,
            );
        }
    }
}

// FriendlyProgression::RecordProfileClear
pub(crate) unsafe extern "C" fn friendly_progression_record_profile_clear(
    kind: i32,
    event: Ptr,
    winners: Ptr,
) {
    unsafe {
        if ffi::std_equal_2(event, ffi::global_run().add(RUN_PROFILE_EVENT))
            || (*ffi::global_run().add(RUN_PROFILE_COMPLETION).cast::<u32>() == 4294967295u32)
        {
            return;
        }
        if view::characters(ffi::global_run().add(RUN_PROFILE_RUN_ID)).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    ffi::global_run().add(RUN_PROFILE_RUN_ID),
                    tmp.create(|dst| {
                        if !crate::timeline::retry::write_id(dst) {
                            ffi::local_profiles_new_id(dst);
                        }
                    }),
                );
            }
        }
        ffi::basic_string_assign(ffi::global_run().add(RUN_PROFILE_EVENT), event);
        ffi::local_profiles_award(
            kind,
            ffi::global_run().add(RUN_PROFILE_RUN_ID),
            {
                let place = ffi::global_run().add(RUN_PROFILE_COMPLETION);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                *place.cast::<u32>()
            },
            winners,
        );
        *ffi::global_dirty().cast::<bool>() = true;
    }
}

// FriendlyProgression::ArenaWin
pub(crate) unsafe extern "C" fn friendly_progression_arena_win(
    winners: Ptr,
    match_value: bool,
    participants: Ptr,
) {
    unsafe {
        if ((ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())
            && ffi::friendly_progression_anonymous_namespace_arena())
            && match_value)
            && !(view::elements::<4>(winners).is_empty())
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::friendly_progression_record_profile_clear(
                    ARENA_MATCH,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"arena_match"));
                    }),
                    winners,
                );
            }
        }
        if (!ffi::friendly_progression_enabled()
            || !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())))
            || !ffi::friendly_progression_anonymous_namespace_arena()
        {
            return;
        }
        let completed: Ptr = if match_value {
            ffi::global_run().add(RUN_MATCH_COMPLETED)
        } else {
            ffi::global_run().add(RUN_ROUND_COMPLETED)
        };
        if *completed.cast::<bool>() {
            return;
        }
        *completed.cast::<bool>() = true;
        *ffi::global_dirty().cast::<bool>() = true;
        if !match_value {
            ffi::run_complete_round(ffi::global_run());
            ffi::friendly_progression_anonymous_namespace_commit_pooled_xp();
            let roster_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let roster = roster_storage.create(|dst| {
                ffi::init_set(dst);
            });
            if !participants.is_null() {
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::set_insert_4(
                        roster,
                        tmp_2.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(participants).first);
                        }),
                        tmp_3.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(participants).last);
                        }),
                    );
                }
            }
            ffi::friendly_progression_anonymous_namespace_roll_checkpoint_rewards_2(
                if !participants.is_null() {
                    roster
                } else {
                    NULL
                },
            );
        }
        ffi::friendly_progression_pay_win(winners, match_value);
    }
}

// FriendlyProgression::SurvivalClear
pub(crate) unsafe extern "C" fn friendly_progression_survival_clear(
    battery: i32,
    mut wave: i32,
    winners: Ptr,
) {
    unsafe {
        if (((ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())
            && ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net()))
            && (battery > 0i32))
            && (wave == 0i32))
            && !(view::elements::<4>(winners).is_empty())
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::friendly_progression_record_profile_clear(
                    SURVIVAL_BATTERY,
                    tmp_2.create(|dst| {
                        ffi::std_add_4(
                            dst,
                            c_text(c"battery_"),
                            tmp.create(|dst| {
                                ffi::std_to_string(dst, battery);
                            }),
                        );
                    }),
                    winners,
                );
            }
        }
        if ((((((!ffi::friendly_progression_enabled()
            || !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())))
            || !(ffi::online_is_survival_mode(
                ffi::friendly_progression_anonymous_namespace_net(),
            )))
            || view::elements::<4>(winners).is_empty())
            || (battery < 1i32))
            || (battery < *ffi::global_run().add(RUN_SURVIVAL_BATTERY).cast::<i32>()))
            || (wave < 0i32))
            || (wave > 8192i32)
        {
            return;
        }
        if battery > *ffi::global_run().add(RUN_SURVIVAL_BATTERY).cast::<i32>() {
            ffi::set_clear_3(ffi::global_run().add(RUN_SURVIVAL_CLEARS));
            *ffi::global_run().add(RUN_SURVIVAL_BATTERY).cast::<i32>() = battery;
        }
        if {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::set_count_4(
                ffi::global_run().add(RUN_SURVIVAL_CLEARS),
                tmp_5.create(|dst| {
                    ffi::init_pair_2(dst, tmp_3.put(0i32), tmp_4.put(0i32));
                }),
            ) != 0u64
        } {
            return;
        }
        let match_value: bool = wave == 0i32;
        // Each team reports independently, and waves can finish out of order.
        let new_wave: bool = {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
            !match_value
                && ffi::std_none_of(
                    tmp_6.create(|dst| {
                        ffi::set_begin_2(dst, ffi::global_run().add(RUN_SURVIVAL_CLEARS));
                    }),
                    tmp_7.create(|dst| {
                        ffi::set_end_2(dst, ffi::global_run().add(RUN_SURVIVAL_CLEARS));
                    }),
                    tmp_8.create(|dst| {
                        {
                            zero_bytes(dst, 4);
                            *dst.add(0).cast::<i32>() = wave;
                        };
                    }),
                )
        };
        let winning_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let winning = {
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            winning_storage.create(|dst| {
                ffi::init_set_3(
                    dst,
                    tmp_9.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(winners).first);
                    }),
                    tmp_10.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(winners).last);
                    }),
                );
            })
        };
        let teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
        let teams = teams_storage.create(|dst| {
            ffi::init_map_3(dst);
        });
        {
            let range1: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        let seat: Ptr = entry.add(PAIR_SECOND);
                        if (*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>()
                            || *seat.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                            && (ffi::set_count_3(winning, seat.add(PLAYER_STATE_OBJECT_ID)) != 0u64)
                        {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::vector_push_back_12(
                                    ffi::map_at_10(
                                        teams,
                                        tmp_11.put(
                                            ffi::friendly_progression_anonymous_namespace_shop_team(
                                                seat,
                                            ),
                                        ),
                                    ),
                                    tmp_12.put(seat),
                                );
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        let paid_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let paid = paid_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let range1_2: Ptr = teams;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_6(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_6(dst, range1_2);
            });
            while ffi::std_different_9(begin1_2, end1_2) {
                'body_2: {
                    let team: Ptr = ffi::rb_tree_iterator_star_4(begin1_2);
                    {
                        if {
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                            !(*((tmp_14.create(|dst| {
                                ffi::set_insert_5(
                                    dst,
                                    ffi::global_run().add(RUN_SURVIVAL_CLEARS),
                                    tmp_13.create(|dst| {
                                        ffi::init_pair_3(
                                            dst,
                                            team.add(PAIR_FIRST_6),
                                            (&raw mut wave).cast::<u8>(),
                                        );
                                    }),
                                );
                            }))
                            .add(PAIR_SECOND_10))
                            .cast::<bool>())
                        } {
                            break 'body_2;
                        }
                        if ffi::friendly_progression_anonymous_namespace_shared() {
                            ffi::wallet_commit(
                                (ffi::map_at_6(
                                    ffi::global_run().add(RUN_TEAMS),
                                    team.add(PAIR_FIRST_6),
                                ))
                                .add(TEAM_WALLET),
                            );
                        }
                        {
                            let range2: Ptr = team.add(PAIR_SECOND_11);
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
                                    let seat_2: Ptr = *view::cursor(begin2).cast::<Ptr>();
                                    {
                                        {
                                            let wallet:Ptr=ffi::friendly_progression_anonymous_namespace_personal_xp_wallet(seat_2);
                                            if !wallet.is_null() {
                                                ffi::wallet_commit(wallet);
                                            }
                                        }
                                        ffi::vector_push_back_14(
                                            paid,
                                            seat_2.add(PLAYER_STATE_OBJECT_ID),
                                        );
                                    }
                                }
                                view::advance_cursor(begin2, 8);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_4(begin1_2);
            }
        }
        if view::elements::<4>(paid).is_empty() {
            return;
        }
        if new_wave {
            ffi::run_complete_round(ffi::global_run());
        }
        *ffi::global_dirty().cast::<bool>() = true;
        ffi::friendly_progression_pay_win(paid, match_value);
        if match_value {
            {
                let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                tmp_18.create(|dst| {
                    ffi::set_insert_5(
                        dst,
                        ffi::global_run().add(RUN_SURVIVAL_CLEARS),
                        tmp_17.create(|dst| {
                            ffi::init_pair_2(dst, tmp_15.put(0i32), tmp_16.put(0i32));
                        }),
                    );
                });
            }
            let participants_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let participants = {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                participants_storage.create(|dst| {
                    ffi::init_set_4(
                        dst,
                        tmp_19.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(paid).first);
                        }),
                        tmp_20.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(paid).last);
                        }),
                    );
                })
            };
            ffi::friendly_progression_anonymous_namespace_roll_checkpoint_rewards_2(participants);
        }
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_survival_clear_callback(
    environment: Ptr,
    clear: Ptr,
) -> bool {
    unsafe {
        let wave = environment.add(0);
        *clear.add(PAIR_SECOND_9).cast::<i32>() == *wave.cast::<i32>()
    }
}

// FriendlyProgression::BeginCompetitiveIntermission
pub(crate) unsafe extern "C" fn friendly_progression_begin_competitive_intermission(
    death: bool,
    participants: Ptr,
) {
    unsafe {
        let paid: bool = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_shop"));
                }),
            ) != 0i32)
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if death {
                                c_text(c"progression_shop_death")
                            } else {
                                c_text(c"progression_shop_round")
                            },
                        );
                    }),
                ) != 0i32)
        };
        let rewards: bool = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::friendly_progression_anonymous_namespace_free_buffs()
                && (ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if death {
                                c_text(c"progression_buff_death")
                            } else {
                                c_text(c"progression_buff_round")
                            },
                        );
                    }),
                ) != 0i32)
        };
        if !paid && !rewards {
            return;
        }
        if rewards {
            ffi::friendly_progression_anonymous_namespace_roll_checkpoint_rewards_2(participants);
        }
        // Simultaneous defeats can produce multiple hands in one shared window.
        if !(*ffi::global_run().add(RUN_OPEN).cast::<bool>()) || paid {
            *ffi::global_run()
                .add(RUN_COMPETITIVE_FREE_ONLY)
                .cast::<bool>() = !paid;
        }
        if !ffi::friendly_progression_begin_shop() {
            *ffi::global_run()
                .add(RUN_COMPETITIVE_FREE_ONLY)
                .cast::<bool>() = false;
        }
    }
}

// FriendlyProgression::CompetitiveDeath
pub(crate) unsafe extern "C" fn friendly_progression_competitive_death(player: u32) {
    unsafe {
        if (!ffi::friendly_progression_enabled()
            || !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())))
            || !(ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()))
        {
            return;
        }
        let seat: Ptr = ffi::friendly_progression_anonymous_namespace_seat(player);
        if seat.is_null() {
            return;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_shop_death"));
                }),
            ) != 0i32)
                && ffi::friendly_progression_anonymous_namespace_paid_shop()
        } {
            seat_wallets(seat, |w| crate::economy::commit(w));
        }
        let participants_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let participants = {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            participants_storage.create(|dst| {
                ffi::init_set_5(
                    dst,
                    tmp_4.create(|dst| {
                        {
                            let items = tmp_3.create(|dst| {
                                {
                                    zero_bytes(dst, 4);
                                    *dst.add(0).cast::<i32>() =
                                        *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                                };
                            });
                            *dst.cast::<Ptr>() = items;
                            *dst.add(8).cast::<usize>() = 1;
                        };
                    }),
                );
            })
        };
        ffi::friendly_progression_begin_competitive_intermission(true, participants);
    }
}
pub(crate) use spawn::retire;

// FriendlyProgression::CompetitiveRespawn
pub(crate) unsafe extern "C" fn friendly_progression_competitive_respawn(mut avatar: i32) {
    unsafe {
        ffi::map_erase_7(ffi::global_spawns(), (&raw mut avatar).cast::<u8>());
    }
}

// FriendlyProgression::CompetitiveRound
pub(crate) unsafe extern "C" fn friendly_progression_competitive_round(
    winners: Ptr,
    final_value: bool,
    match_winners: Ptr,
) {
    unsafe {
        if (!ffi::friendly_progression_enabled()
            || !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())))
            || !(ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()))
        {
            return;
        }
        ffi::run_complete_round(ffi::global_run());
        ffi::friendly_progression_anonymous_namespace_commit_pooled_xp();
        ffi::friendly_progression_pay_win(winners, false);
        if final_value {
            ffi::friendly_progression_pay_win(match_winners, true);
        }
    }
}

// FriendlyProgression::BeginCompetitiveRoundShop
pub(crate) unsafe extern "C" fn friendly_progression_begin_competitive_round_shop() {
    unsafe {
        if (ffi::friendly_progression_enabled()
            && ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
            && ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net())
        {
            ffi::friendly_progression_begin_competitive_intermission(false, NULL);
        }
    }
}

// FriendlyProgression::CompetitiveIntermissionOpen
pub(crate) unsafe extern "C" fn friendly_progression_competitive_intermission_open() -> bool {
    unsafe {
        ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net())
            && ffi::friendly_progression_shop_open()
    }
}

// FriendlyProgression::CampaignComplete
pub(crate) unsafe extern "C" fn friendly_progression_campaign_complete() {
    unsafe {
        if (ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())
            && !(ffi::online_lobby_waiting(ffi::friendly_progression_anonymous_namespace_net())))
            && ffi::online_is_campaign_play_mode(ffi::friendly_progression_anonymous_namespace_net())
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::friendly_progression_record_profile_clear(
                    CAMPAIGN_LEVEL,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"campaign_level"));
                    }),
                    NULL,
                );
            }
        }
    }
}

// View, equipment and catalog lookups rely on the account and wallet
// existing. Create both in the simulation even if no screen on this machine
// will ever show this player. Ordered destination maps make insertion order
// immaterial. The session owns the roster for the duration of this visit.
unsafe fn prepare_accounts() {
    unsafe {
        let session = *ffi::friendly_progression_anonymous_namespace_net()
            .add(ONLINE_ONLINE_SESSION)
            .cast::<Ptr>();
        if session.is_null() {
            return;
        }
        let seats = session.add(ONLINE_SESSION_PLAYER_STATES);
        let first = std::pin::pin!(Storage::<8>::new(None));
        let last = std::pin::pin!(Storage::<8>::new(None));
        let current = first.create(|dst| ffi::unordered_map_begin(dst, seats));
        let end = last.create(|dst| ffi::unordered_map_end_2(dst, seats));
        let run = ffi::global_run();
        while ffi::std_detail_different(current, end) {
            let player = ffi::node_iterator_star(current).add(PAIR_SECOND);
            ffi::map_at_2(run.add(RUN_PLAYERS), player.add(PLAYER_STATE_PLAYER_ID));
            let mut team = friendly_progression_anonymous_namespace_shop_team(player);
            ffi::map_at(run.add(RUN_TEAMS), (&raw mut team).cast());
            ffi::node_iterator_next(current);
        }
    }
}

// FriendlyProgression::BeginShop
pub(crate) unsafe extern "C" fn friendly_progression_begin_shop(final_value: bool) -> bool {
    unsafe {
        if (!ffi::friendly_progression_enabled()
            || !(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net())))
            || ffi::online_lobby_waiting(ffi::friendly_progression_anonymous_namespace_net())
        {
            return false;
        }
        prepare_accounts();
        if *ffi::global_run().add(RUN_OPEN).cast::<bool>() {
            return true;
        }
        if (!ffi::friendly_progression_anonymous_namespace_arena()
            && !(ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net())))
            && ffi::online_is_campaign_play_mode(ffi::friendly_progression_anonymous_namespace_net())
        {
            ffi::run_complete_round(ffi::global_run());
        }
        if !(ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net()))
            && !(ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()))
        {
            ffi::friendly_progression_checkpoint();
        }
        {
            let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            if !graph.is_null() {
                ffi::friendly_progression_anonymous_namespace_sample_xp_scales(graph);
            }
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()))
                && !(ffi::online_mode_setting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"progression_shop_heal"));
                    }),
                ) != 0i32)
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_13)));
                let range2: Ptr = tmp_2.create(|dst| {
                    ffi::online_get_player_states(
                        dst,
                        ffi::friendly_progression_anonymous_namespace_net(),
                    );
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
                        let seat: Ptr = view::cursor(begin2);
                        {
                            ffi::online_progression_restore_health(
                                ffi::friendly_progression_anonymous_namespace_net(),
                                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                1.0f32,
                            );
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
        }
        if ffi::friendly_progression_anonymous_namespace_paid_shop() {
            ffi::friendly_progression_anonymous_namespace_train_bots();
        }
        *ffi::global_run().add(RUN_PURCHASE_SERIAL).cast::<u32>() = 0i32 as u32;
        ffi::basic_string_clear(ffi::global_run().add(RUN_PURCHASE_KEY));
        ffi::basic_string_clear(ffi::global_run().add(RUN_PURCHASE_LABEL));
        {
            let place = ffi::global_run().add(RUN_SHOP_GENERATION);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
        };
        *ffi::global_run().add(RUN_OPEN).cast::<bool>() =
            ffi::friendly_progression_anonymous_namespace_paid_shop() || final_value;
        if !(*ffi::global_run().add(RUN_OPEN).cast::<bool>())
            && (ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net())
                || ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net()))
        {
            {
                let range2_2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                    .add(ONLINE_ONLINE_SESSION)
                    .cast::<Ptr>())
                .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2_2);
                });
                'cycle_2: while ffi::std_detail_different(begin2_2, end2_2) {
                    {
                        let row: Ptr = ffi::node_iterator_star(begin2_2);
                        {
                            if ffi::friendly_progression_anonymous_namespace_has_intermission_choice(
                                row.add(PAIR_SECOND),
                            ) {
                                *ffi::global_run().add(RUN_OPEN).cast::<bool>() = true;
                                break 'cycle_2;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2_2);
                }
            }
        }
        *ffi::global_run().add(RUN_FINAL).cast::<bool>() = final_value;
        *ffi::global_run().add(RUN_LOOP).cast::<bool>() = false;
        ffi::set_clear_2(ffi::global_run().add(RUN_READY));
        ffi::map_clear_5(ffi::global_last_action());
        if !(*ffi::global_run().add(RUN_OPEN).cast::<bool>()) {
            ffi::friendly_progression_anonymous_namespace_publish();
            return false;
        }
        let mut humans: i32 = 0i32;
        {
            let range1: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1);
            });
            while ffi::std_detail_different(begin1, end1) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if !(*entry
                            .add(PAIR_SECOND)
                            .add(PLAYER_STATE_IS_BOT)
                            .cast::<bool>())
                            && *entry
                                .add(PAIR_SECOND)
                                .add(PLAYER_STATE_CONNECTED)
                                .cast::<bool>()
                        {
                            humans = humans.wrapping_add(1i32);
                            if !ffi::friendly_progression_anonymous_namespace_paid_shop()
                                && !(ffi::online_is_lobby_host(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    *entry.add(PAIR_FIRST).cast::<u32>(),
                                ))
                            {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_3.create(|dst| {
                                        ffi::set_insert_6(
                                            dst,
                                            ffi::global_run().add(RUN_READY),
                                            entry.add(PAIR_FIRST),
                                        );
                                    });
                                }
                            }
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
        let index: i32 = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_mode_setting(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"progression_timer"));
                }),
            )
        };
        // Survival's director counts in gameplay time and closes the shop at deployment.
        let seconds: i32 = if ((!(ffi::online_is_survival_mode(
            ffi::friendly_progression_anonymous_namespace_net(),
        )) && (humans > 1i32))
            && (index >= 0i32))
            && (index < 6i32)
        {
            *(array_element::<4>(ffi::global_timers(), index as isize)).cast::<i32>()
        } else {
            0i32
        };
        *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>() = if seconds != 0i32 {
            ffi::online_clock_ms() + (1000.0f64 * (seconds as f64))
        } else {
            0i32 as f64
        };
        ffi::friendly_progression_anonymous_namespace_publish();
        true
    }
}

// FriendlyProgression::FinishShop
pub(crate) unsafe extern "C" fn friendly_progression_finish_shop() {
    unsafe {
        if ffi::online_is_survival_mode(ffi::friendly_progression_anonymous_namespace_net())
            || ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net())
        {
            {
                let range2: Ptr = ffi::global_run().add(RUN_PLAYERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let account: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                        {
                            ffi::map_clear_2(account.add(PAIR_SECOND_2).add(ACCOUNT_REWARD_HANDS));
                        }
                    }
                    ffi::rb_tree_iterator_next_2(begin2);
                }
            }
        }
        *ffi::global_run().add(RUN_OPEN).cast::<bool>() = false;
        *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>() = 0i32 as f64;
        *ffi::global_run()
            .add(RUN_COMPETITIVE_FREE_ONLY)
            .cast::<bool>() = false;
        if !(ffi::online_is_competitive(ffi::friendly_progression_anonymous_namespace_net())) {
            ffi::map_clear_4(ffi::global_spawns());
        }
        {
            let place = ffi::global_run().add(RUN_ATTEMPT);
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
        };
        ffi::friendly_progression_anonymous_namespace_publish();
    }
}

// FriendlyProgression::Update
pub(crate) unsafe extern "C" fn friendly_progression_update() {
    unsafe {
        if ((!(ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()))
            || (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .is_null())
            || ffi::online_lobby_waiting(ffi::friendly_progression_anonymous_namespace_net()))
            || !ffi::friendly_progression_enabled()
        {
            return;
        }
        prepare_accounts();
        ffi::friendly_progression_anonymous_namespace_finish_remote_restores();
        if ((*ffi::global_restore_sales().cast::<bool>()
            && *ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_HOST_STARTED_LEVEL)
                .cast::<bool>())
            && ffi::online_sending_remove_packages(
                ffi::friendly_progression_anonymous_namespace_net(),
            ))
            && ffi::engine_is_level_loaded(ffi::engine_instance())
        {
            let scene: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            {
                let range2: Ptr = ffi::global_run().add(RUN_SOLD_AUTHORED);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_7(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_7(dst, range2);
                });
                while ffi::std_different_10(begin2, end2) {
                    {
                        let sale: Ptr = ffi::rb_tree_iterator_star_5(begin2);
                        {
                            let id: i32 = ffi::online_get_object_id(
                                ffi::friendly_progression_anonymous_namespace_net(),
                                *sale.add(PAIR_FIRST_7).cast::<i32>(),
                            );
                            let expected_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let expected = expected_storage.create(|dst| {
                                (if ffi::online_utility_is_safe_asset_path(sale.add(PAIR_SECOND_12))
                                {
                                    ffi::init_basic_string_2(dst, sale.add(PAIR_SECOND_12))
                                } else {
                                    {
                                        ffi::weapon_categories_old_item_path(
                                            dst,
                                            sale.add(PAIR_SECOND_12),
                                        );
                                    }
                                });
                            });
                            let item: Ptr = if ffi::scene_graph_does_object_with_id_exist(scene, id)
                            {
                                ffi::scene_graph_get_object_from_id(scene, id)
                            } else {
                                NULL
                            };
                            if ((!item.is_null()
                                && ((ffi::object_get_type(item) as i32) == (ITEM_OBJECT as i32)))
                                && !(*item.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>()))
                                && ffi::std_equal_2(item.add(OBJECT_OBJ_FILE), expected)
                            {
                                ffi::map_editor_delete_id(
                                    *scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                    id,
                                );
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next_5(begin2);
                }
            }
            *ffi::global_restore_sales().cast::<bool>() = false;
        }
        let now: f64 = ffi::online_clock_ms();
        if *ffi::global_run().add(RUN_OPEN).cast::<bool>() {
            let mut waiting: bool = false;
            let paid: bool = ffi::friendly_progression_anonymous_namespace_paid_shop();
            let expired: bool = (!(ffi::online_is_survival_mode(
                ffi::friendly_progression_anonymous_namespace_net(),
            )) && (*ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>()
                > (0i32 as f64)))
                && (now >= *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>());
            {
                let range2_2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                    .add(ONLINE_ONLINE_SESSION)
                    .cast::<Ptr>())
                .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2_2);
                });
                while ffi::std_detail_different(begin2_2, end2_2) {
                    'body_2: {
                        let row: Ptr = ffi::node_iterator_star(begin2_2);
                        {
                            let seat: Ptr = row.add(PAIR_SECOND);
                            if (*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()
                                || !(*seat.add(PLAYER_STATE_CONNECTED).cast::<bool>()))
                                || (ffi::friendly_progression_anonymous_namespace_shared()
                                    && !(ffi::online_is_lobby_host(
                                        ffi::friendly_progression_anonymous_namespace_net(),
                                        *row.add(PAIR_FIRST).cast::<u32>(),
                                    )))
                            {
                                break 'body_2;
                            }
                            if (!ffi::friendly_progression_anonymous_namespace_shared()
                                && ffi::online_is_survival_mode(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                ))
                                && !ffi::friendly_progression_anonymous_namespace_alive(seat)
                            {
                                break 'body_2;
                            }
                            if ffi::friendly_progression_anonymous_namespace_has_intermission_choice(
                                seat,
                            ) || (!(ffi::set_count_5(
                                ffi::global_run().add(RUN_READY),
                                row.add(PAIR_FIRST),
                            ) != 0u64)
                                && (paid
                                    || (*ffi::global_run().add(RUN_FINAL).cast::<bool>()
                                        && ffi::online_is_lobby_host(
                                            ffi::friendly_progression_anonymous_namespace_net(),
                                            *row.add(PAIR_FIRST).cast::<u32>(),
                                        ))))
                            {
                                waiting = true;
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2_2);
                }
            }
            if !waiting || expired {
                ffi::friendly_progression_finish_shop();
            }
        } else {
            if ((now >= *ffi::global_next_sample().cast::<f64>())
                && *ffi::friendly_progression_anonymous_namespace_net()
                    .add(ONLINE_HOST_STARTED_LEVEL)
                    .cast::<bool>())
                && ffi::engine_is_level_loaded(ffi::engine_instance())
            {
                *ffi::global_next_sample().cast::<f64>() = now + 350_f64;
                let graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                if !graph.is_null() {
                    let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
                    let present = present_storage.create(|dst| {
                        ffi::init_set(dst);
                    });
                    {
                        let range4: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4).first);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4).last);
                        });
                        while view::cursor(begin4) != view::cursor(end4) {
                            {
                                let object: Ptr = *view::cursor(begin4).cast::<Ptr>();
                                {
                                    let actor: Ptr = object;
                                    if *actor.add(OBJECT_ENABLED).cast::<bool>()
                                        && ffi::unique_ptr_as_bool(
                                            actor.add(MOVEMENT_OBJECT_AS_CONTEXT),
                                        )
                                    {
                                        ffi::friendly_progression_anonymous_namespace_observe(
                                            actor,
                                        );
                                        {
                                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_2.create(|dst| {
                                                ffi::set_insert(
                                                    dst,
                                                    present,
                                                    tmp.put(ffi::object_get_id(actor)),
                                                );
                                            });
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4, 8);
                        }
                    }
                    {
                        let it_storage = std::pin::pin!(Storage::<8>::new(None));
                        let it = it_storage.create(|dst| {
                            ffi::map_begin_8(dst, ffi::global_spawns());
                        });
                        while {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_11(
                                it,
                                tmp_3.create(|dst| {
                                    ffi::map_end_8(dst, ffi::global_spawns());
                                }),
                            )
                        } {
                            if !(ffi::set_count_3(
                                present,
                                ffi::rb_tree_iterator_get_4(it).add(PAIR_FIRST_8),
                            ) != 0u64)
                            {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::rb_tree_iterator_assign_2(
                                        it,
                                        tmp_5.create(|dst| {
                                            ffi::map_erase_8(
                                                dst,
                                                ffi::global_spawns(),
                                                tmp_4.create(|dst| {
                                                    copy_bytes(it, dst, 8);
                                                }),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                ffi::rb_tree_iterator_next_6(it);
                            }
                        }
                    }
                    ffi::friendly_progression_anonymous_namespace_sample_xp_scales(graph);
                }
            }
        }
        if *ffi::global_dirty().cast::<bool>() && (now >= *ffi::global_next_send().cast::<f64>()) {
            ffi::friendly_progression_anonymous_namespace_publish();
        }
    }
}

// FriendlyProgression::ReportHit
pub(crate) unsafe extern "C" fn friendly_progression_report_hit(
    victim: i32,
    attacker: i32,
    damage: f32,
    defeat: bool,
) {
    unsafe {
        if ((!ffi::friendly_progression_enabled()
            || *ffi::global_run().add(RUN_OPEN).cast::<bool>())
            || !ffi::std_isfinite(damage))
            || !(ffi::online_is_local_avatar(
                ffi::friendly_progression_anonymous_namespace_net(),
                victim,
            ))
        {
            return;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !defeat
                && ((damage <= (0i32 as f32))
                    || (!(ffi::online_mode_setting(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"progression_gain_damage"));
                        }),
                    ) != 0i32)
                        && !(ffi::online_mode_setting(
                            ffi::friendly_progression_anonymous_namespace_net(),
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"progression_loss_damage"));
                            }),
                        ) != 0i32)))
        } {
            return;
        }
        if ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()) {
            ffi::friendly_progression_anonymous_namespace_apply_hit(
                ffi::friendly_progression_anonymous_namespace_actor(victim),
                ffi::friendly_progression_anonymous_namespace_actor(attacker),
                damage,
                defeat,
            );
        } else {
            if ffi::online_is_client(ffi::friendly_progression_anonymous_namespace_net()) {
                let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let message = message_storage.create(|dst| {
                    ffi::init_value(dst);
                });
                {
                    let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"action")),
                        tmp_3.create(|dst| {
                            ffi::init_value_3(dst, c_text(c"progress_hit"));
                        }),
                    );
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"run")),
                        tmp_4.create(|dst| {
                            ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_RUN_ID));
                        }),
                    );
                }
                {
                    let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"attempt")),
                        tmp_5.create(|dst| {
                            ffi::init_value_6(
                                dst,
                                *ffi::global_run().add(RUN_ATTEMPT).cast::<u32>(),
                            );
                        }),
                    );
                }
                {
                    let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"victim")),
                        tmp_6.create(|dst| {
                            ffi::init_value_7(
                                dst,
                                ffi::online_get_original_id(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    victim,
                                ),
                            );
                        }),
                    );
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"attacker")),
                        tmp_7.create(|dst| {
                            ffi::init_value_7(
                                dst,
                                ffi::online_get_original_id(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    attacker,
                                ),
                            );
                        }),
                    );
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"damage")),
                        tmp_8.create(|dst| {
                            ffi::init_value_2(dst, damage as f64);
                        }),
                    );
                }
                {
                    let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"defeat")),
                        tmp_9.create(|dst| {
                            ffi::init_value_8(dst, defeat);
                        }),
                    );
                }
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_2(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        tmp_11.create(|dst| {
                            ffi::fast_writer_write(dst, message);
                        }),
                    );
                }
            }
        }
    }
}

// FriendlyProgression::ReportRecovery
pub(crate) unsafe extern "C" fn friendly_progression_report_recovery(mut victim: i32) {
    unsafe {
        let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let seat = seat_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if ((!ffi::friendly_progression_enabled()
            || *ffi::global_run().add(RUN_OPEN).cast::<bool>())
            || !(ffi::online_is_local_avatar(
                ffi::friendly_progression_anonymous_namespace_net(),
                victim,
            )))
            || !(ffi::online_try_get_player_state(
                ffi::friendly_progression_anonymous_namespace_net(),
                seat,
                victim,
            ))
        {
            return;
        }
        if ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()) {
            ffi::map_erase_7(ffi::global_spawns(), (&raw mut victim).cast::<u8>());
        } else {
            if ffi::online_is_client(ffi::friendly_progression_anonymous_namespace_net()) {
                let message_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                let message = message_storage.create(|dst| {
                    ffi::init_value(dst);
                });
                {
                    let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"action")),
                        tmp.create(|dst| {
                            ffi::init_value_3(dst, c_text(c"progress_recover"));
                        }),
                    );
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"run")),
                        tmp_2.create(|dst| {
                            ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_RUN_ID));
                        }),
                    );
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"attempt")),
                        tmp_3.create(|dst| {
                            ffi::init_value_6(
                                dst,
                                *ffi::global_run().add(RUN_ATTEMPT).cast::<u32>(),
                            );
                        }),
                    );
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(message, c_text(c"victim")),
                        tmp_4.create(|dst| {
                            ffi::init_value_7(
                                dst,
                                ffi::online_get_original_id(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    victim,
                                ),
                            );
                        }),
                    );
                }
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_2(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        tmp_6.create(|dst| {
                            ffi::fast_writer_write(dst, message);
                        }),
                    );
                }
            }
        }
    }
}

// FriendlyProgression::ReceiveEvent
pub(crate) unsafe extern "C" fn friendly_progression_receive_event(peer: u8, m: Ptr) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ((((((!ffi::friendly_progression_enabled()
                || !(ffi::online_is_hosting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                )))
                || ffi::online_lobby_waiting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                ))
                || *ffi::global_run().add(RUN_OPEN).cast::<bool>())
                || !(ffi::value_is_u_int(ffi::value_at(m, c_text(c"attempt")))))
                || ffi::value_different(
                    ffi::value_at(m, c_text(c"run")),
                    tmp.create(|dst| {
                        ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_RUN_ID));
                    }),
                ))
                || (ffi::value_as_u_int(ffi::value_at(m, c_text(c"attempt")))
                    != *ffi::global_run().add(RUN_ATTEMPT).cast::<u32>()))
                || !(ffi::value_is_int(ffi::value_at(m, c_text(c"victim"))))
        } {
            return false;
        }
        let mut victim: i32 = ffi::online_get_object_id(
            ffi::friendly_progression_anonymous_namespace_net(),
            ffi::value_as_int(ffi::value_at(m, c_text(c"victim"))),
        );
        if ffi::online_get_avatar_owner(ffi::friendly_progression_anonymous_namespace_net(), victim)
            != (peer as u32)
        {
            return false;
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_equal(
                tmp_2.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at(m, c_text(c"action")));
                }),
                c_text(c"progress_recover"),
            )
        } {
            let seat_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
            let seat = seat_storage.create(|dst| {
                ffi::init_player_state(dst);
            });
            if !(ffi::online_try_get_player_state(
                ffi::friendly_progression_anonymous_namespace_net(),
                seat,
                victim,
            )) {
                return false;
            }
            ffi::map_erase_7(ffi::global_spawns(), (&raw mut victim).cast::<u8>());
            return true;
        }
        if (!(ffi::value_is_int(ffi::value_at(m, c_text(c"attacker"))))
            || !(ffi::value_is_numeric(ffi::value_at(m, c_text(c"damage")))))
            || !(ffi::value_is_bool(ffi::value_at(m, c_text(c"defeat"))))
        {
            return false;
        }
        let damage: f32 = ffi::value_as_float(ffi::value_at(m, c_text(c"damage")));
        if (!ffi::std_isfinite(damage) || (damage < (0i32 as f32))) || (damage > 1.001_f32) {
            return false;
        }
        ffi::friendly_progression_anonymous_namespace_apply_hit(
            ffi::friendly_progression_anonymous_namespace_actor(victim),
            ffi::friendly_progression_anonymous_namespace_actor(ffi::online_get_object_id(
                ffi::friendly_progression_anonymous_namespace_net(),
                ffi::value_as_int(ffi::value_at(m, c_text(c"attacker"))),
            )),
            damage,
            ffi::value_as_bool(ffi::value_at(m, c_text(c"defeat"))),
        );
        true
    }
}

// FriendlyProgression::EquipmentView
pub(crate) unsafe extern "C" fn friendly_progression_equipment_view(
    v: Ptr,
    subject: Ptr,
    editable: bool,
) {
    unsafe {
        let account: Ptr = ffi::map_at_2(
            ffi::global_run().add(RUN_PLAYERS),
            subject.add(PLAYER_STATE_PLAYER_ID),
        );
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"equip_target")),
                tmp.create(|dst| {
                    ffi::init_value_6(dst, *subject.add(PLAYER_STATE_PLAYER_ID).cast::<u32>());
                }),
            );
        }
        let highest: i32 = ffi::friendly_progression_anonymous_namespace_highest_race(subject);
        let owned = bodies::mask(subject);
        let equipped: i32 = if *account.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>() < 0i32 {
            highest
        } else {
            *account.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>()
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"races")),
                tmp_2.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            for tier in 0..=highest {
                if owned & (1 << tier) == 0 {
                    continue;
                }
                {
                    let option_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let option = option_storage.create(|dst| {
                        ffi::init_value(dst);
                    });
                    {
                        let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(option, c_text(c"id")),
                            tmp_3.create(|dst| {
                                ffi::init_value_3(dst, c_text(races::RACES[tier as usize].species));
                            }),
                        );
                    }
                    {
                        let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(option, c_text(c"name")),
                            tmp_4.create(|dst| {
                                ffi::init_value_3(dst, c_text(races::RACES[tier as usize].name));
                            }),
                        );
                    }
                    ffi::value_append(ffi::value_at_2(v, c_text(c"races")), option);
                }
            }
        }
        if equipped >= 0i32 {
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"equipped_race")),
                    tmp_5.create(|dst| {
                        ffi::init_value_3(dst, c_text(races::RACES[equipped as usize].species));
                    }),
                );
            }
        }
        {
            let range1: Ptr = ffi::weapon_categories_catalog();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<136>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<136>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let weapon: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(
                                    v,
                                    tmp_6.create(|dst| {
                                        ffi::std_add_6(
                                            dst,
                                            c_text(c"owned_"),
                                            weapon.add(CATEGORY_ID),
                                        );
                                    }),
                                ),
                                tmp_7.create(|dst| {
                                    ffi::init_value_8(
                                        dst,
                                        ffi::set_count_2(
                                            account.add(ACCOUNT_WEAPONS),
                                            weapon.add(CATEGORY_ID),
                                        ) != (0i32 as u64),
                                    );
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 136);
            }
        }
        let main: Ptr = ffi::friendly_progression_anonymous_namespace_first_category(
            account.add(ACCOUNT_BUILD),
            false,
        );
        let off: Ptr = ffi::friendly_progression_anonymous_namespace_first_category(
            account.add(ACCOUNT_BUILD),
            true,
        );
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"main_category")),
                tmp_10.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if !main.is_null() {
                            tmp_8.create(|dst| {
                                ffi::init_basic_string_2(dst, main.add(ASSIGNED_WEAPON_CATEGORY));
                            })
                        } else {
                            tmp_9.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c""));
                            })
                        },
                    );
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"offhand_category")),
                tmp_13.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        if !off.is_null() {
                            tmp_11.create(|dst| {
                                ffi::init_basic_string_2(dst, off.add(ASSIGNED_WEAPON_CATEGORY));
                            })
                        } else {
                            tmp_12.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c""));
                            })
                        },
                    );
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"dagger_variant")),
                tmp_16.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        if !off.is_null() {
                            crate::math::scalar::maximum::<i32>(
                                0i32,
                                ffi::weapon_categories_to_legacy(off.add(ASSIGNED_WEAPON_CATEGORY)),
                            )
                        } else {
                            0i32
                        },
                    );
                }),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"big_weapon")),
                tmp_19.create(|dst| {
                    ffi::init_value_7(
                        dst,
                        if !main.is_null() {
                            crate::math::scalar::maximum::<i32>(
                                0i32,
                                ffi::weapon_categories_to_legacy(
                                    main.add(ASSIGNED_WEAPON_CATEGORY),
                                ),
                            )
                        } else {
                            0i32
                        },
                    );
                }),
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"dagger")),
                tmp_20.create(|dst| {
                    ffi::init_value_8(dst, off != NULL);
                }),
            );
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"can_equip")),
                tmp_21.create(|dst| {
                    ffi::init_value_8(dst, editable);
                }),
            );
        }
        static ONCE_SLOTS: OnceValue<32> = OnceValue::new(None);
        let slots = ONCE_SLOTS.get(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = c_text(c"Left hand");
                *dst.add(8).cast::<Ptr>() = c_text(c"Right hand");
                *dst.add(16).cast::<Ptr>() = c_text(c"Left belt");
                *dst.add(24).cast::<Ptr>() = c_text(c"Right belt");
            };
        });
        let inventory_storage = std::pin::pin!(Storage::<32>::new(None));
        let inventory = inventory_storage.create(|dst| {
            ffi::init_weapon_inventory(
                dst,
                ffi::engine_get_scene_graph(ffi::engine_instance()),
                ffi::friendly_progression_anonymous_namespace_actor(
                    *subject.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                ),
            );
        });
        {
            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"inventory")),
                tmp_22.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        let available_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let available = available_storage.create(|dst| {
            (if editable
                && ffi::friendly_progression_anonymous_namespace_can_carry_shop_weapons(subject)
            {
                {
                    ffi::friendly_progression_anonymous_namespace_available_weapons(dst, subject);
                }
            } else {
                ffi::init_map(dst)
            });
        });
        {
            let mut slot_2: i32 = 0i32;
            while slot_2 < 4i32 {
                {
                    let held_storage =
                        std::pin::pin!(Storage::<56>::new(Some(ffi::drop_carried_weapon)));
                    let held = held_storage.create(|dst| {
                        friendly_progression_anonymous_namespace_carried(
                            dst, subject, inventory, slot_2,
                        );
                    });
                    let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    let row = row_storage.create(|dst| {
                        ffi::init_value(dst);
                    });
                    {
                        let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(row, c_text(c"slot")),
                            tmp_23.create(|dst| {
                                ffi::init_value_3(
                                    dst,
                                    *(array_element::<8>(slots, slot_2 as isize)).cast::<Ptr>(),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(row, c_text(c"assigned")),
                            tmp_24.create(|dst| {
                                ffi::init_value_4(
                                    dst,
                                    (account
                                        .add(ACCOUNT_BUILD)
                                        .add(BUILD_WEAPONS)
                                        .wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40)))
                                    .add(ASSIGNED_WEAPON_CATEGORY),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(row, c_text(c"choices")),
                            tmp_25.create(|dst| {
                                ffi::init_value_9(dst, ARRAY_VALUE);
                            }),
                        );
                    }
                    {
                        let range2: Ptr = available;
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            ffi::map_begin_9(dst, range2);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            ffi::map_end_4(dst, range2);
                        });
                        while ffi::std_different_12(begin2, end2) {
                            {
                                let entry: Ptr = ffi::rb_tree_const_iterator_star_3(begin2);
                                {
                                    let category: Ptr =
                                        ffi::weapon_categories_find(entry.add(PAIR_FIRST_9));
                                    if ((!category.is_null() && *category.add(CATEGORY_SHOP).cast::<bool>()) && ffi::std_different_5(
                                        category.add(CATEGORY_ID),
                                         (account.add(ACCOUNT_BUILD).add(BUILD_WEAPONS).wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40))).add(ASSIGNED_WEAPON_CATEGORY)
                                    )) && ffi::friendly_progression_anonymous_namespace_assignment_fits(
                                        account.add(ACCOUNT_BUILD),
                                         slot_2,
                                         category
                                    ) {
                                        {
                                            let tmp_26=std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                            ffi::value_append(
                                                ffi::value_at_2(row, c_text(c"choices")),
                                                 tmp_26.create(|dst|{ffi::init_value_4(dst, category.add(CATEGORY_ID));})
                                            );
                                        }
                                    }
                                }
                            }
                            ffi::rb_tree_const_iterator_next_3(begin2);
                        }
                    }
                    {
                        let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        ffi::value_assign(
                            ffi::value_at_2(row, c_text(c"item")),
                            tmp_27.create(|dst| {
                                ffi::init_value_7(
                                    dst,
                                    if !(*held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>()).is_null() {
                                        ffi::online_get_original_id(
                                            ffi::friendly_progression_anonymous_namespace_net(),
                                            ffi::object_get_id(
                                                *held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>(),
                                            ),
                                        )
                                    } else {
                                        1i32.wrapping_neg()
                                    },
                                );
                            }),
                        );
                    }
                    if !(*held.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>()).is_null() {
                        {
                            let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"label")),
                                tmp_28.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        (*held.add(CARRIED_WEAPON_SKIN).cast::<Ptr>())
                                            .add(SKIN_LABEL),
                                    );
                                }),
                            );
                        }
                        if !(view::characters(held.add(CARRIED_WEAPON_KEY)).is_empty()) {
                            {
                                let tmp_29 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row, c_text(c"price")),
                                     tmp_29.create(|dst|{
                                        ffi::init_value_2(
                                            dst,
                                             crate::economy::held_sale_price(ffi::friendly_progression_anonymous_namespace_weapon_price(*held.add(CARRIED_WEAPON_CATALOG).cast::<Ptr>()))
                                        );
                                    })
                                );
                            }
                            {
                                let tmp_30 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row, c_text(c"sell_key")),
                                    tmp_30.create(|dst| {
                                        ffi::init_value_4(dst, held.add(CARRIED_WEAPON_KEY));
                                    }),
                                );
                            }
                        } else {
                            if ffi::friendly_progression_anonymous_namespace_shop_issued(
                                *held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>(),
                            ) {
                                {
                                    let tmp_31 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_assign(
                                        ffi::value_at_2(row, c_text(c"purchased")),
                                        tmp_31.create(|dst| {
                                            ffi::init_value_8(dst, true);
                                        }),
                                    );
                                }
                            }
                        }
                    } else {
                        {
                            let grip: Ptr =
                                ffi::weapon_inventory_supporting_grip(inventory, slot_2);
                            if !grip.is_null() {
                                let mut skin: Ptr = NULL;
                                ffi::weapon_categories_for_item(
                                    grip.add(OBJECT_OBJ_FILE),
                                    (&raw mut skin).cast::<u8>(),
                                );
                                {
                                    let tmp_32 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_assign(
                                        ffi::value_at_2(row, c_text(c"support_item")),
                                         tmp_32.create(|dst|{
                                            ffi::init_value_7(
                                                dst,
                                                 ffi::online_get_original_id(
                                                    ffi::friendly_progression_anonymous_namespace_net(),
                                                     ffi::object_get_id(grip)
                                                )
                                            );
                                        })
                                    );
                                }
                                {
                                    let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_34 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_assign(
                                        ffi::value_at_2(row, c_text(c"label")),
                                        tmp_34.create(|dst| {
                                            ffi::init_value_4(
                                                dst,
                                                tmp_33.create(|dst| {
                                                    ffi::std_add(
                                                        dst,
                                                        if !skin.is_null() {
                                                            skin.add(SKIN_LABEL)
                                                        } else {
                                                            ffi::item_get_label(
                                                                ffi::asset_ref_get_3(
                                                                    ffi::item_object_item_ref(grip),
                                                                ),
                                                            )
                                                        },
                                                        c_text(c" (supporting grip)"),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                if !(*held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>()).is_null() {
                                    let path: Ptr = (*held.add(CARRIED_WEAPON_ITEM).cast::<Ptr>())
                                        .add(OBJECT_OBJ_FILE);
                                    {
                                        let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(
                                            ffi::drop_value
                                        )));
                                        ffi::value_assign(
                                            ffi::value_at_2(row, c_text(c"label")),
                                            tmp_36.create(|dst| {
                                                ffi::init_value_4(
                                                    dst,
                                                    tmp_35.create(|dst| {
                                                        ffi::basic_string_substr(
                                                            dst,
                                                            path,
                                                            ffi::basic_string_find_last_of(
                                                                path, 47i8,
                                                            )
                                                            .wrapping_add(1i32 as u64),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    ffi::value_append(ffi::value_at_2(v, c_text(c"inventory")), row);
                }
                slot_2 = slot_2.wrapping_add(1i32);
            }
        }
    }
}

// FriendlyProgression::View
pub(crate) unsafe extern "C" fn friendly_progression_view(
    output: Ptr,
    mut actor: u32,
    target: u32,
) -> Ptr {
    unsafe {
        let v_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let v = v_storage.create(|dst| {
            ffi::init_value(dst);
        });
        let buyer: Ptr = ffi::friendly_progression_anonymous_namespace_seat(actor);
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"enabled")),
                tmp.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        (ffi::friendly_progression_enabled() && !buyer.is_null())
                            && !(ffi::online_lobby_waiting(
                                ffi::friendly_progression_anonymous_namespace_net(),
                            )),
                    );
                }),
            );
        }
        if !(ffi::value_as_bool(ffi::value_at_2(v, c_text(c"enabled")))) {
            ffi::init_value_5(output, v);
            return output;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"shop_open")),
                tmp_2.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        *ffi::global_run().add(RUN_OPEN).cast::<bool>()
                            && (!ffi::friendly_progression_anonymous_namespace_shared()
                                || ffi::online_is_lobby_host(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    actor,
                                )),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"shop_enabled")),
                tmp_3.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        ffi::friendly_progression_anonymous_namespace_paid_shop(),
                    );
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"xp_enabled")),
                tmp_4.create(|dst| {
                    ffi::init_value_8(dst, true);
                }),
            );
        }
        if *ffi::global_run().add(RUN_OPEN).cast::<bool>() {
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"ready")),
                    tmp_5.create(|dst| {
                        ffi::init_value_8(
                            dst,
                            ffi::set_count_5(
                                ffi::global_run().add(RUN_READY),
                                (&raw mut actor).cast::<u8>(),
                            ) != (0i32 as u64),
                        );
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"can_force_finish")),
                    tmp_6.create(|dst| {
                        ffi::init_value_8(
                            dst,
                            ffi::online_is_lobby_host(
                                ffi::friendly_progression_anonymous_namespace_net(),
                                actor,
                            ),
                        );
                    }),
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"can_sell_floor")),
                    tmp_7.create(|dst| {
                        ffi::init_value_8(
                            dst,
                            (ffi::friendly_progression_anonymous_namespace_paid_shop()
                                && ffi::online_is_hosting(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                ))
                                && ffi::online_is_lobby_host(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    actor,
                                ),
                        );
                    }),
                );
            }
            if ffi::value_as_bool(ffi::value_at_2(v, c_text(c"can_sell_floor"))) {
                let sale_storage = std::pin::pin!(Storage::<16>::new(None));
                let sale = sale_storage.create(|dst| {
                    ffi::friendly_progression_anonymous_namespace_floor_trash_2(dst);
                });
                {
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(v, c_text(c"floor_sale_price")),
                        tmp_8.create(|dst| {
                            ffi::init_value_2(dst, *sale.add(FLOOR_SALE_PRICE).cast::<f64>());
                        }),
                    );
                }
                {
                    let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(v, c_text(c"floor_sale_count")),
                        tmp_9.create(|dst| {
                            ffi::init_value_7(dst, *sale.add(FLOOR_SALE_COUNT).cast::<i32>());
                        }),
                    );
                }
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"seconds_left")),
                    tmp_10.create(|dst| {
                        ffi::init_value_7(
                            dst,
                            ffi::friendly_progression_anonymous_namespace_seconds_left(),
                        );
                    }),
                );
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"final")),
                    tmp_11.create(|dst| {
                        ffi::init_value_8(dst, *ffi::global_run().add(RUN_FINAL).cast::<bool>());
                    }),
                );
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"loop")),
                    tmp_12.create(|dst| {
                        ffi::init_value_8(dst, *ffi::global_run().add(RUN_LOOP).cast::<bool>());
                    }),
                );
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"can_loop")),
                    tmp_13.create(|dst| {
                        ffi::init_value_8(
                            dst,
                            *ffi::global_run().add(RUN_FINAL).cast::<bool>()
                                && ffi::online_is_lobby_host(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    actor,
                                ),
                        );
                    }),
                );
            }
        }
        let mut subject: Ptr = if *ffi::global_run().add(RUN_OPEN).cast::<bool>() {
            ffi::friendly_progression_anonymous_namespace_seat(target)
        } else {
            buyer
        };
        if !ffi::friendly_progression_anonymous_namespace_can_target(buyer, subject) {
            subject = buyer;
        }
        let payer: Ptr = if ffi::friendly_progression_anonymous_namespace_shared() {
            subject
        } else {
            buyer
        };
        let w: Ptr = ffi::friendly_progression_anonymous_namespace_balance(payer);
        {
            let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"held")),
                tmp_14.create(|dst| {
                    ffi::init_value_2(dst, *w.add(WALLET_HELD).cast::<f64>());
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"pooled")),
                tmp_15.create(|dst| {
                    ffi::init_value_2(dst, *w.add(WALLET_POOLED).cast::<f64>());
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"commit_amount")),
                tmp_16.create(|dst| {
                    ffi::init_value_2(dst, *w.add(WALLET_COMMIT_AMOUNT).cast::<f64>());
                }),
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"commit_serial")),
                tmp_17.create(|dst| {
                    ffi::init_value_6(dst, *w.add(WALLET_COMMIT_SERIAL).cast::<u32>());
                }),
            );
        }
        let scale_storage = std::pin::pin!(Storage::<8>::new(None));
        let scale = scale_storage.create(|dst| {
            ffi::map_find_4(
                dst,
                ffi::global_run().add(RUN_XP_SCALES),
                (&raw mut actor).cast::<u8>(),
            );
        });
        if {
            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_13(
                scale,
                tmp_18.create(|dst| {
                    ffi::map_end_9(dst, ffi::global_run().add(RUN_XP_SCALES));
                }),
            )
        } {
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"xp_scale")),
                ffi::rb_tree_iterator_get_5(scale).add(PAIR_SECOND_13),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"stats")),
                tmp_19.create(|dst| {
                    friendly_progression_anonymous_namespace_player_stats(dst, subject);
                }),
            );
        }
        let card_view_storage = std::pin::pin!(Storage::<8>::new(None));
        let card_view = card_view_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = payer;
            };
        });
        let mut hand: u32 = 0i32 as u32;
        {
            let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"reward_cards")),
                tmp_20.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let range1: Ptr = tmp_21.create(|dst| {
                ffi::friendly_progression_anonymous_namespace_reward_cards(
                    dst,
                    buyer,
                    (&raw mut hand).cast::<u8>(),
                );
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<160>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<160>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let offer: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at_2(v, c_text(c"reward_cards")),
                                tmp_22.create(|dst| {
                                    friendly_progression_view_card_view(
                                        dst, card_view, offer, true,
                                    );
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 160);
            }
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"reward_pending")),
                tmp_23.create(|dst| {
                    ffi::init_value_8(dst, hand != (0i32 as u32));
                }),
            );
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"reward_generation")),
                tmp_24.create(|dst| {
                    ffi::init_value_6(dst, hand);
                }),
            );
        }
        if !(*ffi::global_run().add(RUN_OPEN).cast::<bool>()) {
            ffi::init_value_5(output, v);
            return output;
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"shared")),
                tmp_25.create(|dst| {
                    ffi::init_value_8(dst, ffi::friendly_progression_anonymous_namespace_shared());
                }),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"purchase_serial")),
                tmp_26.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        *ffi::global_run().add(RUN_PURCHASE_SERIAL).cast::<u32>(),
                    );
                }),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"purchase_key")),
                tmp_27.create(|dst| {
                    ffi::init_value_4(dst, ffi::global_run().add(RUN_PURCHASE_KEY));
                }),
            );
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"purchase_label")),
                tmp_28.create(|dst| {
                    ffi::init_value_4(dst, ffi::global_run().add(RUN_PURCHASE_LABEL));
                }),
            );
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"can_buy")),
                tmp_29.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        ffi::friendly_progression_anonymous_namespace_paid_shop()
                            && (!ffi::friendly_progression_anonymous_namespace_shared()
                                || ffi::online_is_lobby_host(
                                    ffi::friendly_progression_anonymous_namespace_net(),
                                    actor,
                                )),
                    );
                }),
            );
        }
        if ffi::value_as_bool(ffi::value_at_2(v, c_text(c"can_buy")))
            && ffi::friendly_progression_shop_healing_enabled()
        {
            let ceiling: i32 = ffi::friendly_progression_anonymous_namespace_heal_ceiling(
                *ffi::global_run().add(RUN_COMPLETED_ROUNDS).cast::<u32>(),
            );
            let mut total: f64 = 0i32 as f64;
            {
                let tmp_30 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let range2: Ptr = tmp_30.create(|dst| {
                    ffi::friendly_progression_anonymous_namespace_healing_team(dst, payer);
                });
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
                        let id: u32 = *view::cursor(begin2).cast::<u32>();
                        {
                            total = total
                                + (ffi::friendly_progression_anonymous_namespace_heal_price(
                                    id, ceiling,
                                ) as f64);
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            {
                let tmp_31 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"heal_all_price")),
                    tmp_33.create(|dst| {
                        ffi::init_value_2(
                            dst,
                            *(ffi::std_min_2(
                                (&raw mut total).cast::<u8>(),
                                ffi::std_max_2(
                                    tmp_31.put(0.0f64),
                                    tmp_32.put(
                                        ffi::friendly_progression_anonymous_namespace_spendable(
                                            payer,
                                        ),
                                    ),
                                ),
                            ))
                            .cast::<f64>(),
                        );
                    }),
                );
            }
        }
        if *ffi::global_run().add(RUN_RESTRICT_UPGRADES).cast::<bool>() {
            {
                let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(v, c_text(c"map_unlock_count")),
                    tmp_34.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            ffi::set_size(ffi::global_run().add(RUN_MAP_UPGRADES)) as u32,
                        );
                    }),
                );
            }
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"targets")),
                tmp_35.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::unordered_map_end_2(dst, range1_2);
            });
            while ffi::std_detail_different(begin1_2, end1_2) {
                {
                    let entry: Ptr = ffi::node_iterator_star(begin1_2);
                    {
                        let id_2: u32 = *entry.add(PAIR_FIRST).cast::<u32>();
                        let p: Ptr = entry.add(PAIR_SECOND);
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"id")),
                                tmp_36.create(|dst| {
                                    ffi::init_value_6(dst, id_2);
                                }),
                            );
                        }
                        {
                            let tmp_37 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"name")),
                                tmp_37.create(|dst| {
                                    ffi::init_value_4(dst, p.add(PLAYER_STATE_PLAYERNAME));
                                }),
                            );
                        }
                        {
                            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"bot")),
                                tmp_38.create(|dst| {
                                    ffi::init_value_8(
                                        dst,
                                        *p.add(PLAYER_STATE_IS_BOT).cast::<bool>(),
                                    );
                                }),
                            );
                        }
                        if ffi::friendly_progression_anonymous_namespace_can_target(buyer, p) {
                            ffi::value_append(ffi::value_at_2(v, c_text(c"targets")), row);
                        }
                    }
                }
                ffi::node_iterator_next(begin1_2);
            }
        }
        ffi::friendly_progression_equipment_view(
            v,
            subject,
            ffi::friendly_progression_anonymous_namespace_can_target(buyer, subject),
        );
        let roster_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let roster = roster_storage.create(|dst| {
            ffi::friendly_progression_anonymous_namespace_healing_team(dst, buyer);
        });
        if ffi::friendly_progression_anonymous_namespace_shared()
            && ffi::online_is_lobby_host(ffi::friendly_progression_anonymous_namespace_net(), actor)
        {
            {
                let range2_2: Ptr = (*ffi::friendly_progression_anonymous_namespace_net()
                    .add(ONLINE_ONLINE_SESSION)
                    .cast::<Ptr>())
                .add(ONLINE_SESSION_PLAYER_STATES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::unordered_map_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::unordered_map_end_2(dst, range2_2);
                });
                while ffi::std_detail_different(begin2_2, end2_2) {
                    {
                        let entry_2: Ptr = ffi::node_iterator_star(begin2_2);
                        {
                            if {
                                let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_40 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_41 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_42 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::friendly_progression_anonymous_namespace_can_target(
                                    buyer,
                                    entry_2.add(PAIR_SECOND),
                                ) && (view::cursor(tmp_41.create(|dst| {
                                    ffi::std_find(
                                        dst,
                                        tmp_39.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(roster).first,
                                            );
                                        }),
                                        tmp_40.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(roster).last,
                                            );
                                        }),
                                        entry_2.add(PAIR_FIRST),
                                    );
                                })) == view::cursor(tmp_42.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(roster).last);
                                })))
                            } {
                                ffi::vector_push_back(roster, entry_2.add(PAIR_FIRST));
                            }
                        }
                    }
                    ffi::node_iterator_next(begin2_2);
                }
            }
        }
        {
            let range1_3: Ptr = roster;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let id_3: u32 = *view::cursor(begin1_3).cast::<u32>();
                    {
                        let member: Ptr = ffi::friendly_progression_anonymous_namespace_seat(id_3);
                        let equipment_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let equipment = equipment_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        ffi::friendly_progression_equipment_view(
                            equipment,
                            member,
                            ffi::friendly_progression_anonymous_namespace_can_target(buyer, member),
                        );
                        if ffi::friendly_progression_anonymous_namespace_shared() {
                            {
                                let tmp_43 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                let range3: Ptr = tmp_43.create(|dst| {
                                    ffi::friendly_progression_anonymous_namespace_members(
                                        dst,
                                        ffi::friendly_progression_anonymous_namespace_shop_team(
                                            member,
                                        ),
                                        true,
                                    );
                                });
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
                                        let mut ally: u32 = *view::cursor(begin3).cast::<u32>();
                                        {
                                            {
                                                let range4: Ptr = (ffi::map_at_2(
                                                    ffi::global_run().add(RUN_PLAYERS),
                                                    (&raw mut ally).cast::<u8>(),
                                                ))
                                                .add(ACCOUNT_WEAPONS);
                                                let begin4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin4 = begin4_storage.create(|dst| {
                                                    ffi::set_begin(dst, range4);
                                                });
                                                let end4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end4 = end4_storage.create(|dst| {
                                                    ffi::set_end(dst, range4);
                                                });
                                                while ffi::std_different_6(begin4, end4) {
                                                    {
                                                        let weapon: Ptr =
                                                            ffi::rb_tree_const_iterator_star(
                                                                begin4,
                                                            );
                                                        {
                                                            {
                                                                let tmp_44 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                let tmp_45 = std::pin::pin!(
                                                                    Storage::<24>::new(Some(
                                                                        ffi::drop_value
                                                                    ),)
                                                                );
                                                                ffi::value_assign(
                                                                    ffi::value_at_3(
                                                                        equipment,
                                                                        tmp_44.create(|dst| {
                                                                            ffi::std_add_6(
                                                                                dst,
                                                                                c_text(c"owned_"),
                                                                                weapon,
                                                                            );
                                                                        }),
                                                                    ),
                                                                    tmp_45.create(|dst| {
                                                                        ffi::init_value_8(
                                                                            dst, true,
                                                                        );
                                                                    }),
                                                                );
                                                            }
                                                        }
                                                    }
                                                    ffi::rb_tree_const_iterator_next(begin4);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 4);
                                }
                            }
                        }
                        {
                            let tmp_46 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_47 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(equipment, c_text(c"name")),
                                tmp_47.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        tmp_46.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                member.add(PLAYER_STATE_PLAYERNAME),
                                                if *member.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                                                    c_text(c" (bot)")
                                                } else {
                                                    c_text(c"")
                                                },
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        if ffi::value_is_member(v, c_text(c"heal_all_price")) {
                            {
                                let tmp_48 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(equipment, c_text(c"heal_funds")),
                                     tmp_48.create(|dst|{
                                        ffi::init_value_2(
                                            dst,
                                             ffi::friendly_progression_anonymous_namespace_spendable(
                                                if ffi::friendly_progression_anonymous_namespace_shared() {member} else {buyer}
                                            )
                                        );
                                    })
                                );
                            }
                            {
                                let tmp_49 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(equipment, c_text(c"heal_quote")),
                                     tmp_49.create(|dst|{
                                        ffi::init_value_7(
                                            dst,
                                             ffi::friendly_progression_anonymous_namespace_heal_price(
                                                id_3,
                                                 ffi::friendly_progression_anonymous_namespace_heal_ceiling(
                                                    *ffi::global_run().add(RUN_COMPLETED_ROUNDS).cast::<u32>()
                                                )
                                            )
                                        );
                                    })
                                );
                            }
                            {
                                let tmp_50 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(equipment, c_text(c"heal_max")),
                                     tmp_50.create(|dst|{
                                        ffi::init_value_7(
                                            dst,
                                             ffi::friendly_progression_anonymous_namespace_heal_ceiling(
                                                *ffi::global_run().add(RUN_COMPLETED_ROUNDS).cast::<u32>()
                                            )
                                        );
                                    })
                                );
                            }
                        }
                        ffi::value_append(ffi::value_at_2(v, c_text(c"equipment")), equipment);
                    }
                }
                view::advance_cursor(begin1_3, 4);
            }
        }
        {
            let tmp_51 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(v, c_text(c"cards")),
                tmp_51.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        if ffi::value_as_bool(ffi::value_at_2(v, c_text(c"can_buy"))) {
            {
                let tmp_52 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                let range2_3: Ptr = tmp_52.create(|dst| {
                    ffi::friendly_progression_anonymous_namespace_catalog(dst, payer, subject);
                });
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<160>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<160>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let offer_2: Ptr = view::cursor(begin2_3);
                        {
                            {
                                let tmp_53 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    ffi::value_at_2(v, c_text(c"cards")),
                                    tmp_53.create(|dst| {
                                        friendly_progression_view_card_view(
                                            dst, card_view, offer_2, false,
                                        );
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 160);
                }
            }
        }
        if (ffi::friendly_progression_anonymous_namespace_shared() && (actor == target))
            && ffi::value_as_bool(ffi::value_at_2(v, c_text(c"can_buy")))
        {
            let shown_teams_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let shown_teams = {
                let tmp_54 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_55 = std::pin::pin!(Storage::<16>::new(None));
                shown_teams_storage.create(|dst| {
                    ffi::init_set_5(
                        dst,
                        tmp_55.create(|dst| {
                            {
                                let items = tmp_54.create(|dst| {
                                    {
                                        zero_bytes(dst, 4);
                                        *dst.add(0).cast::<i32>() =
                                            ffi::friendly_progression_anonymous_namespace_shop_team(
                                                buyer,
                                            );
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 1;
                            };
                        }),
                    );
                })
            };
            {
                let range2_4: Ptr = roster;
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    'body_9: {
                        let id_4: u32 = *view::cursor(begin2_4).cast::<u32>();
                        {
                            if id_4 == actor {
                                break 'body_9;
                            }
                            let member_2: Ptr =
                                ffi::friendly_progression_anonymous_namespace_seat(id_4);
                            let mut team: i32 =
                                ffi::friendly_progression_anonymous_namespace_shop_team(member_2);
                            let team_catalog: bool = {
                                let tmp_56 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                let tmp_57 = std::pin::pin!(Storage::<16>::new(None));
                                (!(*member_2.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                                    || view::elements::<4>(tmp_56.create(|dst| {
                                        ffi::friendly_progression_anonymous_namespace_members_2(
                                            dst, team,
                                        );
                                    }))
                                    .is_empty())
                                    && *((tmp_57.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            shown_teams,
                                            (&raw mut team).cast::<u8>(),
                                        );
                                    }))
                                    .add(PAIR_SECOND_4))
                                    .cast::<bool>()
                            };
                            if !team_catalog {
                                break 'body_9;
                            }
                            {
                                let tmp_58 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                                let range3_2: Ptr = tmp_58.create(|dst| {
                                    ffi::friendly_progression_anonymous_namespace_catalog(
                                        dst, member_2, member_2,
                                    );
                                });
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<160>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<160>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    'body_10: {
                                        let offer_3: Ptr = view::cursor(begin3_2);
                                        {
                                            if ffi::std_equal(
                                                offer_3.add(OFFER_ID),
                                                c_text(c"restore_health"),
                                            ) {
                                                break 'body_10;
                                            }
                                            let card_storage = std::pin::pin!(Storage::<24>::new(
                                                Some(ffi::drop_value)
                                            ));
                                            let card = card_storage.create(|dst| {
                                                friendly_progression_view_card_view(
                                                    dst, card_view, offer_3, false,
                                                );
                                            });
                                            {
                                                let tmp_59 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_60 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_61 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_2(card, c_text(c"label")),
                                                     tmp_61.create(|dst|{
                                                        ffi::init_value_4(
                                                            dst,
                                                             tmp_60.create(|dst|{
                                                                ffi::std_add_3(
                                                                    dst,
                                                                     tmp_59.create(|dst|{
                                                                        ffi::std_add(dst, member_2.add(PLAYER_STATE_PLAYERNAME), c_text(c" / "));
                                                                    }),
                                                                     offer_3.add(OFFER_LABEL)
                                                                );
                                                            })
                                                        );
                                                    })
                                                );
                                            }
                                            {
                                                let tmp_62 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_2(card, c_text(c"available")),
                                                     tmp_62.create(|dst|{
                                                        ffi::init_value_8(
                                                            dst,
                                                             *offer_3.add(OFFER_RECIPIENT).cast::<u32>() != u32::MAX && ffi::friendly_progression_anonymous_namespace_spendable(member_2) >= *offer_3.add(OFFER_COST).cast::<f64>()
                                                        );
                                                    })
                                                );
                                            }
                                            {
                                                let tmp_63 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_2(card, c_text(c"shop_target")),
                                                    tmp_63.create(|dst| {
                                                        ffi::init_value_6(dst, id_4);
                                                    }),
                                                );
                                            }
                                            ffi::value_append(
                                                ffi::value_at_2(v, c_text(c"cards")),
                                                card,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 160);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_4, 4);
                }
            }
        }
        ffi::init_value_5(output, v);
        output
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_view_card_view(
    output: Ptr,
    environment: Ptr,
    offer: Ptr,
    free: bool,
) -> Ptr {
    unsafe {
        let payer = *environment.add(0).cast::<Ptr>();
        {
            let card_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let card = card_storage.create(|dst| {
                ffi::init_value(dst);
            });
            if *offer.add(OFFER_ARMOR_MATERIAL).cast::<i32>() != 0i32 {
                {
                    let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(card, c_text(c"armor_material")),
                        tmp.create(|dst| {
                            ffi::init_value_7(dst, *offer.add(OFFER_ARMOR_MATERIAL).cast::<i32>());
                        }),
                    );
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(card, c_text(c"id")),
                    tmp_2.create(|dst| {
                        ffi::init_value_4(dst, offer.add(OFFER_ID));
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(card, c_text(c"label")),
                    tmp_3.create(|dst| {
                        ffi::init_value_4(dst, offer.add(OFFER_LABEL));
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(card, c_text(c"description")),
                    tmp_4.create(|dst| {
                        ffi::init_value_4(dst, offer.add(OFFER_DESCRIPTION));
                    }),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(card, c_text(c"rarity")),
                    tmp_5.create(|dst| {
                        ffi::init_value_7(dst, *offer.add(OFFER_RARITY).cast::<i32>());
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(card, c_text(c"cost")),
                    tmp_6.create(|dst| {
                        ffi::init_value_2(dst, *offer.add(OFFER_COST).cast::<f64>());
                    }),
                );
            }
            if *offer.add(OFFER_TIER_TOTAL).cast::<i32>() != 0i32 {
                {
                    let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(card, c_text(c"tier_owned")),
                        tmp_7.create(|dst| {
                            ffi::init_value_7(dst, *offer.add(OFFER_TIER_OWNED).cast::<i32>());
                        }),
                    );
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(card, c_text(c"tier_total")),
                        tmp_8.create(|dst| {
                            ffi::init_value_7(dst, *offer.add(OFFER_TIER_TOTAL).cast::<i32>());
                        }),
                    );
                }
            }
            if *offer.add(OFFER_FULL_COST).cast::<i32>() != 0i32 {
                {
                    let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(card, c_text(c"full_cost")),
                        tmp_9.create(|dst| {
                            ffi::init_value_7(dst, *offer.add(OFFER_FULL_COST).cast::<i32>());
                        }),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(card, c_text(c"heal_quote")),
                        tmp_10.create(|dst| {
                            ffi::init_value_7(dst, *offer.add(OFFER_HEAL_QUOTE).cast::<i32>());
                        }),
                    );
                }
                {
                    let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                    ffi::value_assign(
                        ffi::value_at_2(card, c_text(c"heal_fraction")),
                        tmp_11.create(|dst| {
                            ffi::init_value_2(
                                dst,
                                if *offer.add(OFFER_HEAL_QUOTE).cast::<i32>() != 0i32 {
                                    *offer.add(OFFER_COST).cast::<f64>()
                                        / (*offer.add(OFFER_HEAL_QUOTE).cast::<i32>() as f64)
                                } else {
                                    0.0f64
                                },
                            );
                        }),
                    );
                }
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(card, c_text(c"available")),
                    tmp_12.create(|dst| {
                        ffi::init_value_8(
                            dst,
                            free || (*offer.add(OFFER_RECIPIENT).cast::<u32>() != u32::MAX
                                && (!(*offer.add(OFFER_FULL_COST).cast::<i32>() != 0i32)
                                    || (*offer.add(OFFER_COST).cast::<f64>() > (0i32 as f64)))
                                && (ffi::friendly_progression_anonymous_namespace_spendable(
                                    payer,
                                ) >= *offer.add(OFFER_COST).cast::<f64>())),
                        );
                    }),
                );
            }
            ffi::init_value_5(output, card);
            output
        }
    }
}

// FriendlyProgression::ReceiveAction
pub(crate) unsafe extern "C" fn friendly_progression_receive_action(
    mut actor: u32,
    m: Ptr,
) -> bool {
    unsafe {
        let buyer: Ptr = ffi::friendly_progression_anonymous_namespace_seat(actor);
        if {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ((((((((((!ffi::friendly_progression_enabled()
                || ffi::online_lobby_waiting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                ))
                || !(ffi::online_is_hosting(
                    ffi::friendly_progression_anonymous_namespace_net(),
                )))
                || buyer.is_null())
                || *buyer.add(PLAYER_STATE_IS_BOT).cast::<bool>())
                || !(*buyer.add(PLAYER_STATE_CONNECTED).cast::<bool>()))
                || ffi::value_different(
                    ffi::value_at(m, c_text(c"run")),
                    tmp.create(|dst| {
                        ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_RUN_ID));
                    }),
                ))
                || !(ffi::value_is_u_int(ffi::value_at(m, c_text(c"generation")))))
                || !(ffi::value_is_u_int(ffi::value_at(m, c_text(c"seq")))))
                || !(ffi::value_is_string(ffi::value_at(m, c_text(c"command")))))
                || !(ffi::value_is_string(ffi::value_at(m, c_text(c"key")))))
                || !(ffi::value_is_u_int(ffi::value_at(m, c_text(c"target"))))
        } {
            return false;
        }
        let action_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let action = action_storage.create(|dst| {
            ffi::value_as_string(dst, ffi::value_at(m, c_text(c"command")));
        });
        let key_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let key_value = key_value_storage.create(|dst| {
            ffi::value_as_string(dst, ffi::value_at(m, c_text(c"key")));
        });
        let mut target: u32 = ffi::value_as_u_int(ffi::value_at(m, c_text(c"target")));
        if ffi::std_equal(action, c_text(c"reward")) {
            if (target != actor)
                || (ffi::friendly_progression_anonymous_namespace_shared()
                    && !(ffi::online_is_lobby_host(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        actor,
                    )))
            {
                return false;
            }
            let mut hand: u32 = 0u32;
            let mut owner: u32 = 4294967295u32;
            let rewards_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let rewards = rewards_storage.create(|dst| {
                ffi::friendly_progression_anonymous_namespace_reward_cards_2(
                    dst,
                    buyer,
                    (&raw mut hand).cast::<u8>(),
                    (&raw mut owner).cast::<u8>(),
                );
            });
            if !(hand != 0u32)
                || (ffi::value_as_u_int(ffi::value_at(m, c_text(c"generation"))) != hand)
            {
                return false;
            }
            let offer_storage = std::pin::pin!(Storage::<8>::new(None));
            let offer = {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                offer_storage.create(|dst| {
                    ffi::std_find_if_4(
                        dst,
                        tmp_2.create(|dst| {
                            view::set_pointer(dst, view::elements::<160>(rewards).first);
                        }),
                        tmp_3.create(|dst| {
                            view::set_pointer(dst, view::elements::<160>(rewards).last);
                        }),
                        tmp_4.create(|dst| {
                            {
                                zero_bytes(dst, 8);
                                *dst.add(0).cast::<Ptr>() = key_value;
                            };
                        }),
                    );
                })
            };
            if {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                (view::cursor(offer)
                    == view::cursor(tmp_5.create(|dst| {
                        view::set_pointer(dst, view::elements::<160>(rewards).last);
                    })))
                    || !(ffi::friendly_progression_anonymous_namespace_claim_reward(
                        buyer,
                        view::cursor(offer),
                        hand,
                        owner,
                    ))
            } {
                return false;
            }
            if ffi::friendly_progression_anonymous_namespace_paid_shop() {
                ffi::set_erase(
                    ffi::global_run().add(RUN_READY),
                    (&raw mut actor).cast::<u8>(),
                );
            }
            ffi::friendly_progression_anonymous_namespace_publish();
            return true;
        }
        if (!(*ffi::global_run().add(RUN_OPEN).cast::<bool>())
            || (ffi::value_as_u_int(ffi::value_at(m, c_text(c"generation")))
                != *ffi::global_run().add(RUN_SHOP_GENERATION).cast::<u32>()))
            || (ffi::value_as_u_int(ffi::value_at(m, c_text(c"seq")))
                <= *(ffi::map_at_11(ffi::global_last_action(), (&raw mut actor).cast::<u8>()))
                    .cast::<u32>())
        {
            return false;
        }
        if ffi::friendly_progression_anonymous_namespace_shared()
            && !(ffi::online_is_lobby_host(
                ffi::friendly_progression_anonymous_namespace_net(),
                actor,
            ))
        {
            return false;
        }
        *(ffi::map_at_11(ffi::global_last_action(), (&raw mut actor).cast::<u8>())).cast::<u32>() =
            ffi::value_as_u_int(ffi::value_at(m, c_text(c"seq")));
        if ffi::std_equal(action, c_text(c"force_finish")) {
            if !(ffi::online_is_lobby_host(
                ffi::friendly_progression_anonymous_namespace_net(),
                actor,
            )) {
                return false;
            }
            ffi::friendly_progression_anonymous_namespace_finish_remote_restores();
            ffi::friendly_progression_finish_shop();
            return true;
        }
        let subject: Ptr = ffi::friendly_progression_anonymous_namespace_seat(target);
        let may_buy: bool = !ffi::friendly_progression_anonymous_namespace_shared()
            || ffi::online_is_lobby_host(
                ffi::friendly_progression_anonymous_namespace_net(),
                actor,
            );
        if ffi::std_equal(action, c_text(c"ready")) {
            if ffi::set_count_5(
                ffi::global_run().add(RUN_READY),
                (&raw mut actor).cast::<u8>(),
            ) != 0u64
            {
                ffi::set_erase(
                    ffi::global_run().add(RUN_READY),
                    (&raw mut actor).cast::<u8>(),
                );
            } else {
                {
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_6.create(|dst| {
                        ffi::set_insert_6(
                            dst,
                            ffi::global_run().add(RUN_READY),
                            (&raw mut actor).cast::<u8>(),
                        );
                    });
                }
            }
        } else {
            if ((ffi::std_equal(action, c_text(c"loop"))
                && *ffi::global_run().add(RUN_FINAL).cast::<bool>())
                && ffi::online_is_lobby_host(
                    ffi::friendly_progression_anonymous_namespace_net(),
                    actor,
                ))
                && (ffi::std_equal(key_value, c_text(c"yes"))
                    || ffi::std_equal(key_value, c_text(c"no")))
            {
                *ffi::global_run().add(RUN_LOOP).cast::<bool>() =
                    ffi::std_equal(key_value, c_text(c"yes"));
            } else {
                if !ffi::friendly_progression_anonymous_namespace_paid_shop() {
                    return false;
                } else {
                    if ffi::std_equal(action, c_text(c"heal_member"))
                        || (ffi::std_equal(action, c_text(c"buy"))
                            && ffi::std_equal(key_value, c_text(c"heal_all")))
                    {
                        let shared_member: bool =
                            ((ffi::friendly_progression_anonymous_namespace_shared()
                                && !subject.is_null())
                                && ffi::friendly_progression_anonymous_namespace_can_target(
                                    buyer, subject,
                                ))
                                && ffi::std_equal(action, c_text(c"heal_member"));
                        let payer: Ptr = if shared_member { subject } else { buyer };
                        let team_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let team = team_storage.create(|dst| {
                            ffi::friendly_progression_anonymous_namespace_healing_team(dst, payer);
                        });
                        if {
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                            (!may_buy || !ffi::friendly_progression_shop_healing_enabled())
                                || (view::cursor(tmp_9.create(|dst| {
                                    ffi::std_find_2(
                                        dst,
                                        tmp_7.create(|dst| {
                                            view::set_pointer(dst, view::elements::<4>(team).first);
                                        }),
                                        tmp_8.create(|dst| {
                                            view::set_pointer(dst, view::elements::<4>(team).last);
                                        }),
                                        (&raw mut target).cast::<u8>(),
                                    );
                                })) == view::cursor(tmp_10.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(team).last);
                                })))
                        } {
                            return false;
                        }
                        if !(ffi::friendly_progression_anonymous_namespace_heal_members(
                            payer,
                            team,
                            if ffi::std_equal(action, c_text(c"heal_member")) {
                                target
                            } else {
                                4294967295u32
                            },
                        )) {
                            return false;
                        }
                    } else {
                        if !ffi::friendly_progression_anonymous_namespace_can_target(buyer, subject)
                        {
                            return false;
                        } else {
                            if ffi::std_equal(action, c_text(c"buy")) && may_buy {
                                let payer_2: Ptr =
                                    if ffi::friendly_progression_anonymous_namespace_shared() {
                                        subject
                                    } else {
                                        buyer
                                    };
                                if !ffi::friendly_progression_anonymous_namespace_buy(
                                    payer_2, subject, key_value,
                                ) {
                                    return false;
                                }
                            } else {
                                if ffi::std_equal(action, c_text(c"drop")) && may_buy {
                                    if !drop_carried(subject, crate::text::bytes(key_value)) {
                                        return false;
                                    }
                                } else if ffi::std_equal(action, c_text(c"sell")) && may_buy {
                                    if !(ffi::friendly_progression_anonymous_namespace_sell(
                                        if ffi::friendly_progression_anonymous_namespace_shared() {
                                            subject
                                        } else {
                                            buyer
                                        },
                                        subject,
                                        key_value,
                                    )) {
                                        return false;
                                    }
                                } else {
                                    if ffi::std_equal(action, c_text(c"sell_floor")) {
                                        if !(ffi::online_is_lobby_host(ffi::friendly_progression_anonymous_namespace_net(), actor)) || !ffi::friendly_progression_anonymous_namespace_sell_floor_trash(buyer) {return false;}
                                    } else {
                                        if ffi::std_equal(action, c_text(c"equip_race")) && ((target == actor) || ((*subject.add(PLAYER_STATE_IS_BOT).cast::<bool>() || ffi::friendly_progression_anonymous_namespace_shared()) && may_buy)) {
                                            let account:Ptr=ffi::map_at_2(ffi::global_run().add(RUN_PLAYERS), (&raw mut target).cast::<u8>());
                                            let highest:i32=ffi::friendly_progression_anonymous_namespace_highest_race(subject);
                                            let owned = bodies::mask(subject);
                                            let Some(tier) = (0..=highest).find(|&tier| {
                                                owned & (1 << tier) != 0 && crate::text::bytes(key_value) == races::RACES[tier as usize].species.to_bytes()
                                            }) else { return false };
                                            *account.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>() = if tier == highest {1i32.wrapping_neg()} else {tier};
                                        } else {
                                            if ffi::std_equal(action, c_text(c"equip_slot")) && ((target == actor) || ((*subject.add(PLAYER_STATE_IS_BOT).cast::<bool>() || ffi::friendly_progression_anonymous_namespace_shared()) && may_buy)) {
                                                if (((view::characters(key_value).len() < (3i32 as u64)) || ((*(view::characters(key_value).get(0i32 as u64)).cast::<i8>() as i32) < (48i8 as i32))) || ((*(view::characters(key_value).get(0i32 as u64)).cast::<i8>() as i32) > (51i8 as i32))) || ((*(view::characters(key_value).get(1i32 as u64)).cast::<i8>() as i32) != (58i8 as i32)) {return false;}
                                                let slot_2:i32=(*(view::characters(key_value).get(0i32 as u64)).cast::<i8>() as i32).wrapping_sub(48i8 as i32);
                                                let category_storage=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                let category=category_storage.create(|dst|{ffi::basic_string_substr(dst, key_value, 2i32 as u64);});
                                                let build:Ptr=(ffi::map_at_2(ffi::global_run().add(RUN_PLAYERS), (&raw mut target).cast::<u8>())).add(ACCOUNT_BUILD);
                                                if ffi::std_equal(category, c_text(c"none")) {
                                                    {
                                                        let tmp_11=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                        ffi::friendly_progression_anonymous_namespace_assign_weapon_2(
                                                            target,
                                                             slot_2,
                                                             tmp_11.create(|dst|{ffi::init_basic_string(dst, c_text(c""));})
                                                        );
                                                    }
                                                } else {
                                                    let weapon:Ptr=ffi::weapon_categories_find(category);
                                                    if ((weapon.is_null() || !(*weapon.add(CATEGORY_SHOP).cast::<bool>())) || !ffi::friendly_progression_anonymous_namespace_can_carry_shop_weapons(subject)) || !ffi::friendly_progression_anonymous_namespace_assignment_fits(build, slot_2, weapon) {return false;}
                                                    if ffi::std_equal_2(
                                                        (build.add(BUILD_WEAPONS).wrapping_add(((slot_2 as u64) as usize).wrapping_mul(40))).add(ASSIGNED_WEAPON_CATEGORY),
                                                         category
                                                    ) {return true;}
                                                    let copy:u32=ffi::friendly_progression_anonymous_namespace_available_copy(subject, category);
                                                    if copy == 4294967295u32 {return false;}
                                                    ffi::friendly_progression_anonymous_namespace_assign_weapon(
                                                        target,
                                                         slot_2,
                                                         category,
                                                         copy
                                                    );
                                                }
                                            } else {
                                                if ffi::std_equal(action, c_text(c"equip")) && ((target == actor) || ((*subject.add(PLAYER_STATE_IS_BOT).cast::<bool>() || ffi::friendly_progression_anonymous_namespace_shared()) && may_buy)) {
// Older callers select one main weapon and toggle one dagger. Collapse
// that group only; the socket API can assign several categories at once.
let build_2:Ptr=(ffi::map_at_2(ffi::global_run().add(RUN_PLAYERS), (&raw mut target).cast::<u8>())).add(ACCOUNT_BUILD);
                                                    let weapon_2:Ptr=ffi::weapon_categories_find(key_value);
                                                    if ffi::std_different_8(key_value, c_text(c"none")) && ((weapon_2.is_null() || !(*weapon_2.add(CATEGORY_SHOP).cast::<bool>())) || !ffi::friendly_progression_anonymous_namespace_can_carry_shop_weapons(subject)) {return false;}
                                                    let offhand:bool=!weapon_2.is_null() && *weapon_2.add(CATEGORY_OFFHAND).cast::<bool>();
                                                    let remaining_storage=std::pin::pin!(Storage::<256>::new(Some(ffi::drop_build)));
                                                    let remaining=remaining_storage.create(|dst|{ffi::init_build_2(dst, build_2);});
                                                    let group_storage=std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                                    let group=group_storage.create(|dst|{ffi::init_vector_4(dst);});
                                                    let mut previous_value:i32=1i32.wrapping_neg();
                                                    {
                                                        let mut i:i32=0i32;
                                                        while i < 4i32 {
                                                            'body_2:{
                                                                let slot_3:Ptr=build_2.add(BUILD_WEAPONS).wrapping_add(((i as u64) as usize).wrapping_mul(40));
                                                                let selected:Ptr=ffi::weapon_categories_find(slot_3.add(ASSIGNED_WEAPON_CATEGORY));
                                                                if selected.is_null() || ((*selected.add(CATEGORY_OFFHAND).cast::<bool>() as i32) != (offhand as i32)) {break 'body_2;}
                                                                if ffi::std_equal_2(slot_3.add(ASSIGNED_WEAPON_CATEGORY), key_value) {previous_value = i;}
                                                                {
                                                                    let tmp_12=std::pin::pin!(Storage::<40>::new(Some(ffi::drop_assigned_weapon)));
                                                                    ffi::assigned_weapon_assign(
                                                                        remaining.add(BUILD_WEAPONS).wrapping_add(((i as u64) as usize).wrapping_mul(40)),
                                                                         tmp_12.create(|dst|{
                                                                            {
                                                                                zero_bytes(dst,40);
                                                                                ffi::init_basic_string_3(dst.add(ASSIGNED_WEAPON_CATEGORY));
                                                                                *dst.add(ASSIGNED_WEAPON_PURCHASE).cast::<u32>() = 4294967295u32;
                                                                            };
                                                                        })
                                                                    );
                                                                }
                                                                ffi::vector_push_back_14(group, (&raw mut i).cast::<u8>());
                                                            }
                                                            i = i.wrapping_add(1i32);
                                                        }
                                                    }
                                                    if weapon_2.is_null() || (offhand && (previous_value >= 0i32)) {
                                                        {
                                                            let range13:Ptr=group;
                                                            let begin13_storage=std::pin::pin!(Storage::<8>::new(None));
                                                            let begin13=begin13_storage.create(|dst|{
                                                                view::set_pointer(dst,view::elements::<4>(range13).first);
                                                            });
                                                            let end13_storage=std::pin::pin!(Storage::<8>::new(None));
                                                            let end13=end13_storage.create(|dst|{
                                                                view::set_pointer(dst,view::elements::<4>(range13).last);
                                                            });
                                                            while view::cursor(begin13) != view::cursor(end13) {
                                                                {
                                                                    let i_2:i32=*view::cursor(begin13).cast::<i32>();
                                                                    {
                                                                        let tmp_13=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        ffi::friendly_progression_anonymous_namespace_assign_weapon_2(
                                                                            target,
                                                                             i_2,
                                                                             tmp_13.create(|dst|{ffi::init_basic_string(dst, c_text(c""));})
                                                                        );
                                                                    }
                                                                }
                                                                view::advance_cursor(begin13,4);
                                                            }
                                                        }
                                                    } else {
                                                        let slot_4:i32=if previous_value >= 0i32 {previous_value} else {
                                                            ffi::friendly_progression_anonymous_namespace_automatic_socket(
                                                                subject,
                                                                 remaining,
                                                                 weapon_2
                                                            )
                                                        };
                                                        if slot_4 < 0i32 {return false;}
                                                        let mut copy_2:u32=if previous_value >= 0i32 {
                                                            *((build_2.add(BUILD_WEAPONS).wrapping_add(((previous_value as u64) as usize).wrapping_mul(40))).add(ASSIGNED_WEAPON_PURCHASE)).cast::<u32>()
                                                        } else {
                                                            ffi::friendly_progression_anonymous_namespace_available_copy(subject, key_value)
                                                        };
                                                        if (copy_2 == 4294967295u32) && ffi::friendly_progression_anonymous_namespace_shared() {
                                                            {
                                                                let tmp_14=std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                                                let range14:Ptr=tmp_14.create(|dst|{
                                                                    ffi::friendly_progression_anonymous_namespace_members(
                                                                        dst,
                                                                         ffi::friendly_progression_anonymous_namespace_shop_team(subject),
                                                                         true
                                                                    );
                                                                });
                                                                let begin14_storage=std::pin::pin!(Storage::<8>::new(None));
                                                                let begin14=begin14_storage.create(|dst|{
                                                                    view::set_pointer(dst,view::elements::<4>(range14).first);
                                                                });
                                                                let end14_storage=std::pin::pin!(Storage::<8>::new(None));
                                                                let end14=end14_storage.create(|dst|{
                                                                    view::set_pointer(dst,view::elements::<4>(range14).last);
                                                                });
                                                                'cycle_4: while view::cursor(begin14) != view::cursor(end14) {
                                                                    {
                                                                        let mut member:u32=*view::cursor(begin14).cast::<u32>();
                                                                        {
                                                                            let assignments:Ptr=((ffi::map_at_2(ffi::global_run().add(RUN_PLAYERS), (&raw mut member).cast::<u8>())).add(ACCOUNT_BUILD)).add(BUILD_WEAPONS);
                                                                            {
                                                                                let mut i_3:i32=0i32;
                                                                                'cycle_5: while i_3 < 4i32 {
                                                                                    if ffi::std_equal_2(
                                                                                        (assignments.wrapping_add(((i_3 as u64) as usize).wrapping_mul(40))).add(ASSIGNED_WEAPON_CATEGORY),
                                                                                         key_value
                                                                                    ) {
                                                                                        copy_2 = *((assignments.wrapping_add(((i_3 as u64) as usize).wrapping_mul(40))).add(ASSIGNED_WEAPON_PURCHASE)).cast::<u32>();
                                                                                        {
                                                                                            let tmp_15=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                                            ffi::friendly_progression_anonymous_namespace_assign_weapon_2(
                                                                                                member,
                                                                                                 i_3,
                                                                                                 tmp_15.create(|dst|{ffi::init_basic_string(dst, c_text(c""));})
                                                                                            );
                                                                                        }
                                                                                        break 'cycle_5;
                                                                                    }
                                                                                     i_3 = i_3.wrapping_add(1i32);
                                                                                }
                                                                            }
                                                                            if copy_2 != 4294967295u32 {break 'cycle_4;}
                                                                        }
                                                                    }
                                                                    view::advance_cursor(begin14,4);
                                                                }
                                                            }
                                                        }
                                                        if copy_2 == 4294967295u32 {return false;}
                                                        {
                                                            let range13_2:Ptr=group;
                                                            let begin13_2_storage=std::pin::pin!(Storage::<8>::new(None));
                                                            let begin13_2=begin13_2_storage.create(|dst|{
                                                                view::set_pointer(dst,view::elements::<4>(range13_2).first);
                                                            });
                                                            let end13_2_storage=std::pin::pin!(Storage::<8>::new(None));
                                                            let end13_2=end13_2_storage.create(|dst|{
                                                                view::set_pointer(dst,view::elements::<4>(range13_2).last);
                                                            });
                                                            while view::cursor(begin13_2) != view::cursor(end13_2) {
                                                                {
                                                                    let i_4:i32=*view::cursor(begin13_2).cast::<i32>();
                                                                    if i_4 != previous_value {
                                                                        {
                                                                            let tmp_16=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            ffi::friendly_progression_anonymous_namespace_assign_weapon_2(
                                                                                target,
                                                                                 i_4,
                                                                                 tmp_16.create(|dst|{ffi::init_basic_string(dst, c_text(c""));})
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                view::advance_cursor(begin13_2,4);
                                                            }
                                                        }
                                                        if previous_value < 0i32 {
                                                            ffi::friendly_progression_anonymous_namespace_assign_weapon(
                                                                target,
                                                                 slot_4,
                                                                 key_value,
                                                                 copy_2
                                                            );
                                                        }
                                                    }
                                                } else {return false;}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if ffi::std_different_8(action, c_text(c"ready")) {
            ffi::set_erase(
                ffi::global_run().add(RUN_READY),
                (&raw mut actor).cast::<u8>(),
            );
        }
        ffi::friendly_progression_anonymous_namespace_publish();
        true
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_receive_action_callback(
    environment: Ptr,
    o: Ptr,
) -> bool {
    unsafe {
        let key_value = *environment.add(0).cast::<Ptr>();
        ffi::std_equal_2(o.add(OFFER_ID), key_value)
    }
}

// FriendlyProgression::Act
pub(crate) unsafe extern "C" fn friendly_progression_act(
    actor: u32,
    target: u32,
    action: Ptr,
    key_value: Ptr,
    expected_reward_generation: u32,
) -> bool {
    unsafe {
        let owner: Ptr = ffi::friendly_progression_anonymous_namespace_seat(actor);
        if (((!ffi::friendly_progression_enabled()
            || ffi::online_lobby_waiting(ffi::friendly_progression_anonymous_namespace_net()))
            || owner.is_null())
            || ((*owner.add(PLAYER_STATE_PEER_ID).cast::<u8>() as i32)
                != (ffi::online_local_peer_id(ffi::friendly_progression_anonymous_namespace_net())
                    as i32)))
            || *owner.add(PLAYER_STATE_IS_BOT).cast::<bool>()
        {
            return false;
        }
        if (ffi::std_equal(action, c_text(c"force_finish"))
            || ffi::std_equal(action, c_text(c"sell_floor")))
            && !(ffi::online_is_lobby_host(
                ffi::friendly_progression_anonymous_namespace_net(),
                actor,
            ))
        {
            return false;
        }
        let mut generation: u32 = *ffi::global_run().add(RUN_SHOP_GENERATION).cast::<u32>();
        if ffi::std_equal(action, c_text(c"reward")) {
            if (target != actor)
                || (ffi::friendly_progression_anonymous_namespace_shared()
                    && !(ffi::online_is_lobby_host(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        actor,
                    )))
            {
                return false;
            }
            if expected_reward_generation != 0u32 {
                generation = expected_reward_generation;
            } else {
                {
                    let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                    tmp.create(|dst| {
                        ffi::friendly_progression_anonymous_namespace_reward_cards(
                            dst,
                            owner,
                            (&raw mut generation).cast::<u8>(),
                        );
                    });
                }
                if !(generation != 0u32) {
                    return false;
                }
            }
        } else {
            if !(*ffi::global_run().add(RUN_OPEN).cast::<bool>())
                || (ffi::friendly_progression_anonymous_namespace_shared()
                    && !(ffi::online_is_lobby_host(
                        ffi::friendly_progression_anonymous_namespace_net(),
                        actor,
                    )))
            {
                return false;
            }
        }
        if crate::timeline::current_tick().is_some() {
            let read = |s| std::str::from_utf8(crate::text::bytes(s)).ok();
            let (Some(verb), Some(key)) = (read(action), read(key_value)) else {
                return false;
            };
            let Some(order) =
                crate::timeline::orders::Order::new(actor, target, generation, verb, key)
            else {
                return false;
            };
            let seat = *owner
                .add(super::lobby::PLAYER_STATE_LOCAL_INDEX)
                .cast::<u32>();
            return crate::timeline::orders::enqueue(seat, order);
        }
        dispatch_order(actor, target, action, key_value, generation)
    }
}

pub(crate) unsafe fn resolve_order(
    seat: u32,
    actor: u32,
    target: u32,
    generation: u32,
    verb: &str,
    key: &str,
) -> bool {
    unsafe {
        let owner = ffi::friendly_progression_anonymous_namespace_seat(actor);
        if owner.is_null()
            || *owner.add(PLAYER_STATE_IS_BOT).cast::<bool>()
            || *owner
                .add(super::lobby::PLAYER_STATE_LOCAL_INDEX)
                .cast::<u32>()
                != seat
            || *owner.add(PLAYER_STATE_PEER_ID).cast::<u8>()
                != ffi::online_local_peer_id(ffi::friendly_progression_anonymous_namespace_net())
        {
            return false;
        }
        // Generation, actor permissions, balances, inventory and ownership
        // are re-checked in ReceiveAction, including after a correction.
        let (Ok(action), Ok(key)) = (std::ffi::CString::new(verb), std::ffi::CString::new(key))
        else {
            return false;
        };
        let a = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let k = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let action = a.create(|p| ffi::init_basic_string(p, action.as_ptr().cast_mut().cast()));
        let key = k.create(|p| ffi::init_basic_string(p, key.as_ptr().cast_mut().cast()));
        dispatch_order(actor, target, action, key, generation)
    }
}

unsafe fn dispatch_order(
    actor: u32,
    target: u32,
    action: Ptr,
    key_value: Ptr,
    generation: u32,
) -> bool {
    unsafe {
        let m_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let m = m_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"action")),
                tmp_2.create(|dst| {
                    ffi::init_value_3(dst, c_text(c"progress_action"));
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"command")),
                tmp_3.create(|dst| {
                    ffi::init_value_4(dst, action);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"key")),
                tmp_4.create(|dst| {
                    ffi::init_value_4(dst, key_value);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"actor")),
                tmp_5.create(|dst| {
                    ffi::init_value_6(dst, actor);
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"target")),
                tmp_6.create(|dst| {
                    ffi::init_value_6(dst, target);
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"generation")),
                tmp_7.create(|dst| {
                    ffi::init_value_6(dst, generation);
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"run")),
                tmp_8.create(|dst| {
                    ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_RUN_ID));
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(m, c_text(c"seq")),
                tmp_9.create(|dst| {
                    ffi::init_value_6(dst, {
                        let place = ffi::global_next_action();
                        *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
                        *place.cast::<u32>()
                    });
                }),
            );
        }
        if ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()) {
            return ffi::friendly_progression_receive_action(actor, m);
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_send_2(
                ffi::friendly_progression_anonymous_namespace_net(),
                tmp_11.create(|dst| {
                    ffi::fast_writer_write(dst, m);
                }),
            );
        }
        true
    }
}

// FriendlyProgression::(anonymous namespace)::WriteWallet
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_write_wallet(
    output: Ptr,
    w: Ptr,
) -> Ptr {
    unsafe {
        let j_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let j = j_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"held")),
                tmp.create(|dst| {
                    ffi::init_value_2(dst, *w.add(WALLET_HELD).cast::<f64>());
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"pooled")),
                tmp_2.create(|dst| {
                    ffi::init_value_2(dst, *w.add(WALLET_POOLED).cast::<f64>());
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"serial")),
                tmp_3.create(|dst| {
                    ffi::init_value_6(dst, *w.add(WALLET_COMMIT_SERIAL).cast::<u32>());
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"amount")),
                tmp_4.create(|dst| {
                    ffi::init_value_2(dst, *w.add(WALLET_COMMIT_AMOUNT).cast::<f64>());
                }),
            );
        }
        ffi::init_value_5(output, j);
        output
    }
}

// FriendlyProgression::(anonymous namespace)::ReadWallet
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_read_wallet(
    j: Ptr,
    w: Ptr,
) -> bool {
    unsafe {
        if (((!ffi::value_is_object(j)
            || !(ffi::value_is_numeric(ffi::value_at(j, c_text(c"held")))))
            || !(ffi::value_is_numeric(ffi::value_at(j, c_text(c"pooled")))))
            || !(ffi::value_is_numeric(ffi::value_at(j, c_text(c"amount")))))
            || !(ffi::value_is_u_int(ffi::value_at(j, c_text(c"serial"))))
        {
            return false;
        }
        let balance_storage = std::pin::pin!(Storage::<1>::new(None));
        let balance = balance_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
            };
        });
        *w.add(WALLET_HELD).cast::<f64>() = ffi::value_as_double(ffi::value_at(j, c_text(c"held")));
        *w.add(WALLET_POOLED).cast::<f64>() =
            ffi::value_as_double(ffi::value_at(j, c_text(c"pooled")));
        *w.add(WALLET_COMMIT_AMOUNT).cast::<f64>() =
            ffi::value_as_double(ffi::value_at(j, c_text(c"amount")));
        *w.add(WALLET_COMMIT_SERIAL).cast::<u32>() =
            ffi::value_as_u_int(ffi::value_at(j, c_text(c"serial")));
        (friendly_progression_anonymous_namespace_read_wallet_balance(
            balance,
            *w.add(WALLET_HELD).cast::<f64>(),
        ) && friendly_progression_anonymous_namespace_read_wallet_balance(
            balance,
            *w.add(WALLET_POOLED).cast::<f64>(),
        )) && friendly_progression_anonymous_namespace_read_wallet_balance(
            balance,
            *w.add(WALLET_COMMIT_AMOUNT).cast::<f64>(),
        )
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_read_wallet_balance(
    _environment: Ptr,
    v: f64,
) -> bool {
    v.is_finite() && (0.0..=9_007_199_254_740_991.0).contains(&v)
}

// FriendlyProgression::(anonymous namespace)::ReadInt
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_read_int(
    v: Ptr,
    min: i32,
    max: i32,
    result_2: Ptr,
) -> bool {
    unsafe {
        if (!ffi::value_is_int(v) || (ffi::value_as_int(v) < min)) || (ffi::value_as_int(v) > max) {
            return false;
        }
        *result_2.cast::<i32>() = ffi::value_as_int(v);
        true
    }
}

// FriendlyProgression::(anonymous namespace)::ReadRewardOrder
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_read_reward_order(
    order: Ptr,
    keys: Ptr,
) -> bool {
    unsafe {
        // All weapons plus stats, recovery, armor, race, recruit and ally training.
        if !ffi::value_is_array(order) || (ffi::value_size(order) > (4096i32 as u32)) {
            return false;
        }
        let unique_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_3)));
        let unique = unique_storage.create(|dst| {
            ffi::init_set_6(dst);
        });
        let categories_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_3)));
        let categories = categories_storage.create(|dst| {
            ffi::init_set_6(dst);
        });
        {
            let range2: Ptr = order;
            let begin2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::value_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::value_end(dst, range2);
            });
            while ffi::value_iterator_base_different(begin2, end2) {
                {
                    let key_value: Ptr = ffi::value_const_iterator_star(begin2);
                    {
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            ((!ffi::value_is_string(key_value)
                                || view::characters(tmp.create(|dst| {
                                    ffi::value_as_string(dst, key_value);
                                }))
                                .is_empty())
                                || (view::characters(tmp_2.create(|dst| {
                                    ffi::value_as_string(dst, key_value);
                                }))
                                .len()
                                    > (96i32 as u64)))
                                || !(*((tmp_4.create(|dst| {
                                    ffi::set_insert_7(
                                        dst,
                                        unique,
                                        tmp_3.create(|dst| {
                                            ffi::value_as_string(dst, key_value);
                                        }),
                                    );
                                }))
                                .add(PAIR_SECOND_14))
                                .cast::<bool>())
                        } {
                            return false;
                        }
                        let category_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let category = {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            category_storage.create(|dst| {
                                ffi::weapon_categories_old_purchase(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::value_as_string(dst, key_value);
                                    }),
                                );
                            })
                        };
                        if ffi::std_equal(category, c_text(c"bone_damage"))
                            || ffi::std_equal(category, c_text(c"flesh_damage"))
                        {
                            ffi::basic_string_assign_3(category, c_text(c"damage"));
                        }
                        if ffi::std_equal(category, c_text(c"health")) {
                            ffi::basic_string_assign_3(category, c_text(c"bone_health"));
                        }
                        if {
                            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                            *((tmp_6.create(|dst| {
                                ffi::set_insert_3(dst, categories, category);
                            }))
                            .add(PAIR_SECOND_14))
                            .cast::<bool>()
                        } {
                            ffi::vector_push_back_11(keys, category);
                        }
                    }
                }
                ffi::value_const_iterator_next(begin2);
            }
        }
        true
    }
}

// FriendlyProgression::(anonymous namespace)::ReadCombatRanks
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_read_combat_ranks(
    row: Ptr,
    ranks: Ptr,
) -> bool {
    unsafe {
        if ffi::value_is_member(row, c_text(c"bone_health")) {
            return (ffi::friendly_progression_anonymous_namespace_read_int(
                ffi::value_at(row, c_text(c"bone_health")),
                0i32,
                50i32,
                ranks.add(STAT_RANKS_BONE_HEALTH),
            ) && ffi::friendly_progression_anonymous_namespace_read_int(
                ffi::value_at(row, c_text(c"flesh_health")),
                0i32,
                50i32,
                ranks.add(STAT_RANKS_FLESH_HEALTH),
            )) && ffi::friendly_progression_anonymous_namespace_read_int(
                ffi::value_at(row, c_text(c"damage")),
                0i32,
                50i32,
                ranks.add(STAT_RANKS_DAMAGE),
            );
        }
        if !(ffi::friendly_progression_anonymous_namespace_read_int(
            ffi::value_at(row, c_text(c"health")),
            0i32,
            50i32,
            ranks.add(STAT_RANKS_BONE_HEALTH),
        )) {
            return false;
        }
        *ranks.add(STAT_RANKS_FLESH_HEALTH).cast::<i32>() =
            *ranks.add(STAT_RANKS_BONE_HEALTH).cast::<i32>();
        if !(ffi::value_is_member(row, c_text(c"bone_damage"))) {
            return ffi::friendly_progression_anonymous_namespace_read_int(
                ffi::value_at(row, c_text(c"damage")),
                0i32,
                50i32,
                ranks.add(STAT_RANKS_DAMAGE),
            );
        }
        let mut bone: i32 = 0i32;
        let mut flesh: i32 = 0i32;
        if !(ffi::friendly_progression_anonymous_namespace_read_int(
            ffi::value_at(row, c_text(c"bone_damage")),
            0i32,
            50i32,
            (&raw mut bone).cast::<u8>(),
        )) || !(ffi::friendly_progression_anonymous_namespace_read_int(
            ffi::value_at(row, c_text(c"flesh_damage")),
            0i32,
            50i32,
            (&raw mut flesh).cast::<u8>(),
        )) {
            return false;
        }
        *ranks.add(STAT_RANKS_DAMAGE).cast::<i32>() =
            crate::math::scalar::maximum::<i32>(bone, flesh);
        true
    }
}

// FriendlyProgression::Snapshot
pub(crate) unsafe extern "C" fn friendly_progression_snapshot(
    output: Ptr,
    include_purchase_notice: bool,
) -> Ptr {
    unsafe {
        if ffi::online_is_hosting(ffi::friendly_progression_anonymous_namespace_net()) {
            ffi::friendly_progression_anonymous_namespace_finish_remote_restores();
        }
        let j_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let j = j_storage.create(|dst| {
            ffi::init_value(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"checkpoints")),
                tmp.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1: Ptr = ffi::global_run().add(RUN_CHECKPOINTS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_10(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_10(dst, range1);
            });
            while ffi::std_different_14(begin1, end1) {
                {
                    let mark: Ptr = ffi::rb_tree_iterator_star_6(begin1);
                    {
                        let row_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row = row_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"source")),
                                tmp_2.create(|dst| {
                                    ffi::init_value_7(dst, *mark.add(PAIR_FIRST_10).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row, c_text(c"step")),
                                tmp_3.create(|dst| {
                                    ffi::init_value_7(dst, *mark.add(PAIR_SECOND_15).cast::<i32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(j, c_text(c"checkpoints")), row);
                    }
                }
                ffi::rb_tree_iterator_next_7(begin1);
            }
        }
        {
            let range1_2: Ptr = ffi::global_run().add(RUN_SOLD_AUTHORED);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin_7(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_7(dst, range1_2);
            });
            while ffi::std_different_10(begin1_2, end1_2) {
                {
                    let sale: Ptr = ffi::rb_tree_iterator_star_5(begin1_2);
                    {
                        let row_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row_2 = row_2_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row_2, c_text(c"item")),
                                tmp_4.create(|dst| {
                                    ffi::init_value_7(dst, *sale.add(PAIR_FIRST_7).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row_2, c_text(c"weapon")),
                                tmp_5.create(|dst| {
                                    ffi::init_value_4(dst, sale.add(PAIR_SECOND_12));
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(j, c_text(c"sold_map_weapons")), row_2);
                    }
                }
                ffi::rb_tree_iterator_next_5(begin1_2);
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"v")),
                tmp_6.create(|dst| {
                    ffi::init_value_7(dst, 4i32);
                }),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"shop")),
                tmp_7.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        *ffi::global_run().add(RUN_SHOP_GENERATION).cast::<u32>(),
                    );
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"attempt")),
                tmp_8.create(|dst| {
                    ffi::init_value_6(dst, *ffi::global_run().add(RUN_ATTEMPT).cast::<u32>());
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"profile_run")),
                tmp_9.create(|dst| {
                    ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_RUN_ID));
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"profile_event")),
                tmp_10.create(|dst| {
                    ffi::init_value_4(dst, ffi::global_run().add(RUN_PROFILE_EVENT));
                }),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"profile_completion")),
                tmp_11.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        *ffi::global_run().add(RUN_PROFILE_COMPLETION).cast::<u32>(),
                    );
                }),
            );
        }
        if *ffi::global_run().add(RUN_RESTRICT_UPGRADES).cast::<bool>() {
            {
                let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"map_upgrades")),
                    tmp_12.create(|dst| {
                        ffi::init_value_9(dst, ARRAY_VALUE);
                    }),
                );
            }
            {
                let range2: Ptr = ffi::global_run().add(RUN_MAP_UPGRADES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::set_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::set_end(dst, range2);
                });
                while ffi::std_different_6(begin2, end2) {
                    {
                        let key_value: Ptr = ffi::rb_tree_const_iterator_star(begin2);
                        {
                            {
                                let tmp_13 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    ffi::value_at_2(j, c_text(c"map_upgrades")),
                                    tmp_13.create(|dst| {
                                        ffi::init_value_4(dst, key_value);
                                    }),
                                );
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next(begin2);
                }
            }
        }
        if (include_purchase_notice && *ffi::global_run().add(RUN_OPEN).cast::<bool>())
            && (*ffi::global_run().add(RUN_PURCHASE_SERIAL).cast::<u32>() != 0u32)
        {
            {
                let tmp_14 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"purchase_serial")),
                    tmp_14.create(|dst| {
                        ffi::init_value_6(
                            dst,
                            *ffi::global_run().add(RUN_PURCHASE_SERIAL).cast::<u32>(),
                        );
                    }),
                );
            }
            {
                let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"purchase_key")),
                    tmp_15.create(|dst| {
                        ffi::init_value_4(dst, ffi::global_run().add(RUN_PURCHASE_KEY));
                    }),
                );
            }
            {
                let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"purchase_label")),
                    tmp_16.create(|dst| {
                        ffi::init_value_4(dst, ffi::global_run().add(RUN_PURCHASE_LABEL));
                    }),
                );
            }
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"completed_rounds")),
                tmp_17.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        *ffi::global_run().add(RUN_COMPLETED_ROUNDS).cast::<u32>(),
                    );
                }),
            );
        }
        {
            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"reward_generation")),
                tmp_18.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        *ffi::global_run().add(RUN_REWARD_GENERATION).cast::<u32>(),
                    );
                }),
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"round_completed")),
                tmp_19.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        *ffi::global_run().add(RUN_ROUND_COMPLETED).cast::<bool>(),
                    );
                }),
            );
        }
        {
            let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"match_completed")),
                tmp_20.create(|dst| {
                    ffi::init_value_8(
                        dst,
                        *ffi::global_run().add(RUN_MATCH_COMPLETED).cast::<bool>(),
                    );
                }),
            );
        }
        if *ffi::global_run().add(RUN_SURVIVAL_BATTERY).cast::<i32>() > 0i32 {
            {
                let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"survival_battery")),
                    tmp_21.create(|dst| {
                        ffi::init_value_7(
                            dst,
                            *ffi::global_run().add(RUN_SURVIVAL_BATTERY).cast::<i32>(),
                        );
                    }),
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"survival_clears")),
                    tmp_22.create(|dst| {
                        ffi::init_value_9(dst, ARRAY_VALUE);
                    }),
                );
            }
            {
                let range2_2: Ptr = ffi::global_run().add(RUN_SURVIVAL_CLEARS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::set_begin_2(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::set_end_2(dst, range2_2);
                });
                while ffi::std_different_15(begin2_2, end2_2) {
                    {
                        let clear: Ptr = ffi::rb_tree_const_iterator_star_4(begin2_2);
                        {
                            let row_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let row_3 = row_3_storage.create(|dst| {
                                ffi::init_value(dst);
                            });
                            {
                                let tmp_23 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"team")),
                                    tmp_23.create(|dst| {
                                        ffi::init_value_7(
                                            dst,
                                            *clear.add(PAIR_FIRST_11).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_24 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(row_3, c_text(c"wave")),
                                    tmp_24.create(|dst| {
                                        ffi::init_value_7(
                                            dst,
                                            *clear.add(PAIR_SECOND_9).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                            ffi::value_append(
                                ffi::value_at_2(j, c_text(c"survival_clears")),
                                row_3,
                            );
                        }
                    }
                    ffi::rb_tree_const_iterator_next_4(begin2_2);
                }
            }
        }
        if *ffi::global_run()
            .add(RUN_COMPETITIVE_FREE_ONLY)
            .cast::<bool>()
        {
            {
                let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_2(j, c_text(c"competitive_free_only")),
                    tmp_25.create(|dst| {
                        ffi::init_value_8(dst, true);
                    }),
                );
            }
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"open")),
                tmp_26.create(|dst| {
                    ffi::init_value_8(dst, *ffi::global_run().add(RUN_OPEN).cast::<bool>());
                }),
            );
        }
        {
            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"final")),
                tmp_27.create(|dst| {
                    ffi::init_value_8(dst, *ffi::global_run().add(RUN_FINAL).cast::<bool>());
                }),
            );
        }
        {
            let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"loop")),
                tmp_28.create(|dst| {
                    ffi::init_value_8(dst, *ffi::global_run().add(RUN_LOOP).cast::<bool>());
                }),
            );
        }
        {
            let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"ms_left")),
                tmp_31.create(|dst| {
                    ffi::init_value_2(
                        dst,
                        if *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>() > (0i32 as f64) {
                            crate::math::scalar::maximum::<f64>(
                                0.0f64,
                                *ffi::global_run().add(RUN_DEADLINE_MS).cast::<f64>()
                                    - ffi::online_clock_ms(),
                            )
                        } else {
                            -1.0f64
                        },
                    );
                }),
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"ready")),
                tmp_32.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_3: Ptr = ffi::global_run().add(RUN_READY);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::set_begin_3(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::set_end_3(dst, range1_3);
            });
            while ffi::std_different_16(begin1_3, end1_3) {
                {
                    let id: u32 = *ffi::rb_tree_const_iterator_star_5(begin1_3).cast::<u32>();
                    {
                        {
                            let tmp_33 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_append(
                                ffi::value_at_2(j, c_text(c"ready")),
                                tmp_33.create(|dst| {
                                    ffi::init_value_6(dst, id);
                                }),
                            );
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_5(begin1_3);
            }
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"xp_scales")),
                tmp_34.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_4: Ptr = ffi::global_run().add(RUN_XP_SCALES);
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                ffi::map_begin_11(dst, range1_4);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                ffi::map_end_9(dst, range1_4);
            });
            while ffi::std_different_13(begin1_4, end1_4) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_7(begin1_4);
                    {
                        let row_4_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let row_4 = row_4_storage.create(|dst| {
                            ffi::init_value_5(dst, entry.add(PAIR_SECOND_13));
                        });
                        {
                            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(row_4, c_text(c"player")),
                                tmp_35.create(|dst| {
                                    ffi::init_value_6(dst, *entry.add(PAIR_FIRST_12).cast::<u32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(j, c_text(c"xp_scales")), row_4);
                    }
                }
                ffi::rb_tree_iterator_next_8(begin1_4);
            }
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"players")),
                tmp_36.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_5: Ptr = ffi::global_run().add(RUN_PLAYERS);
            let begin1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_5 = begin1_5_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_5);
            });
            let end1_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_5 = end1_5_storage.create(|dst| {
                ffi::map_end(dst, range1_5);
            });
            while ffi::std_different(begin1_5, end1_5) {
                {
                    let p: Ptr = ffi::rb_tree_iterator_star_2(begin1_5);
                    {
                        let a: Ptr = p.add(PAIR_SECOND_2);
                        let b: Ptr = a.add(ACCOUNT_BUILD);
                        let r_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let r = r_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_37 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"id")),
                                tmp_37.create(|dst| {
                                    ffi::init_value_6(dst, *p.add(PAIR_FIRST_3).cast::<u32>());
                                }),
                            );
                        }
                        {
                            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"w")),
                                tmp_38.create(|dst| {
                                    friendly_progression_anonymous_namespace_write_wallet(
                                        dst,
                                        a.add(ACCOUNT_WALLET),
                                    );
                                }),
                            );
                        }
                        if *a.add(ACCOUNT_HANDICAP).cast::<bool>() {
                            {
                                let tmp_39 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(r, c_text(c"handicap")),
                                    tmp_39.create(|dst| {
                                        ffi::init_value_8(dst, true);
                                    }),
                                );
                            }
                        }
                        let owned = *a.add(ACCOUNT_UNLOCKED_RACES).cast::<i32>();
                        if owned != 0 {
                            let value = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"unlocked_races")),
                                value.create(|dst| ffi::init_value_7(dst, owned)),
                            );
                        }
                        if *a.add(ACCOUNT_RACE).cast::<i32>() >= 0i32 {
                            {
                                let tmp_40 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(r, c_text(c"race")),
                                    tmp_40.create(|dst| {
                                        ffi::init_value_7(dst, *a.add(ACCOUNT_RACE).cast::<i32>());
                                    }),
                                );
                            }
                        }
                        if *a.add(ACCOUNT_FIRST_RACE).cast::<i32>() >= 0i32 {
                            {
                                let tmp_41 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(r, c_text(c"first_race")),
                                    tmp_41.create(|dst| {
                                        ffi::init_value_7(
                                            dst,
                                            *a.add(ACCOUNT_FIRST_RACE).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                        }
                        if *a.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>() >= 0i32 {
                            {
                                let tmp_42 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_2(r, c_text(c"equipped_race")),
                                    tmp_42.create(|dst| {
                                        ffi::init_value_7(
                                            dst,
                                            *a.add(ACCOUNT_EQUIPPED_RACE).cast::<i32>(),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let range2_3: Ptr = a.add(ACCOUNT_REWARD_HANDS);
                            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_3 = begin2_3_storage.create(|dst| {
                                ffi::map_begin_5(dst, range2_3);
                            });
                            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_3 = end2_3_storage.create(|dst| {
                                ffi::map_end_5(dst, range2_3);
                            });
                            while ffi::std_different_7(begin2_3, end2_3) {
                                {
                                    let hand: Ptr = ffi::rb_tree_const_iterator_star_2(begin2_3);
                                    {
                                        let saved_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(ffi::drop_value)
                                        ));
                                        let saved = saved_storage.create(|dst| {
                                            ffi::init_value(dst);
                                        });
                                        {
                                            let tmp_43 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            ffi::value_assign(
                                                ffi::value_at_2(saved, c_text(c"generation")),
                                                tmp_43.create(|dst| {
                                                    ffi::init_value_6(
                                                        dst,
                                                        *hand.add(PAIR_FIRST_5).cast::<u32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        let choices = *hand
                                            .add(PAIR_SECOND_8)
                                            .add(REWARD_HAND_CHOICES)
                                            .cast::<i32>();
                                        *(*saved.cast::<crate::json::jsoncpp::Value>())
                                            .member(b"choices") =
                                            crate::json::jsoncpp::Value::integer(choices);
                                        if *hand
                                            .add(PAIR_SECOND_8)
                                            .add(REWARD_HAND_TEAM)
                                            .cast::<i32>()
                                            != 0i32
                                        {
                                            {
                                                let tmp_44 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_2(saved, c_text(c"team")),
                                                    tmp_44.create(|dst| {
                                                        ffi::init_value_7(
                                                            dst,
                                                            *hand
                                                                .add(PAIR_SECOND_8)
                                                                .add(REWARD_HAND_TEAM)
                                                                .cast::<i32>(),
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        {
                                            let range3: Ptr =
                                                hand.add(PAIR_SECOND_8).add(REWARD_HAND_ORDER);
                                            let begin3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin3 = begin3_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(range3).first,
                                                );
                                            });
                                            let end3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end3 = end3_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<32>(range3).last,
                                                );
                                            });
                                            while view::cursor(begin3) != view::cursor(end3) {
                                                {
                                                    let key_value_2: Ptr = view::cursor(begin3);
                                                    {
                                                        {
                                                            let tmp_45 =
                                                                std::pin::pin!(Storage::<24>::new(
                                                                    Some(ffi::drop_value),
                                                                ));
                                                            ffi::value_append(
                                                                ffi::value_at_2(
                                                                    saved,
                                                                    c_text(c"order"),
                                                                ),
                                                                tmp_45.create(|dst| {
                                                                    ffi::init_value_4(
                                                                        dst,
                                                                        key_value_2,
                                                                    );
                                                                }),
                                                            );
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin3, 32);
                                            }
                                        }
                                        ffi::value_append(
                                            ffi::value_at_2(r, c_text(c"reward_hands")),
                                            saved,
                                        );
                                    }
                                }
                                ffi::rb_tree_const_iterator_next_2(begin2_3);
                            }
                        }
                        {
                            let tmp_46 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"bone_health")),
                                tmp_46.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_BONE_HEALTH).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_47 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"flesh_health")),
                                tmp_47.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_FLESH_HEALTH).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_48 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"damage")),
                                tmp_48.create(|dst| {
                                    ffi::init_value_7(dst, *b.add(STAT_RANKS_DAMAGE).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_49 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"speed")),
                                tmp_49.create(|dst| {
                                    ffi::init_value_7(dst, *b.add(STAT_RANKS_SPEED).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_50 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"throw_distance")),
                                tmp_50.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_THROW_DISTANCE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_51 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"throw_speed")),
                                tmp_51.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_THROW_SPEED).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_52 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"fall_resistance")),
                                tmp_52.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_FALL_RESISTANCE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_53 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"stealth_passive")),
                                tmp_53.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_STEALTH_PASSIVE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_54 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"stealth_active")),
                                tmp_54.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *b.add(STAT_RANKS_STEALTH_ACTIVE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_55 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"luck")),
                                tmp_55.create(|dst| {
                                    ffi::init_value_7(dst, *b.add(STAT_RANKS_LUCK).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let range2_4: Ptr = b.add(BUILD_ARMOR);
                            let mut begin2_4: Ptr = range2_4;
                            let end2_4: Ptr = ffi::array_end_4(range2_4);
                            while begin2_4 != end2_4 {
                                {
                                    let tier: i32 = *begin2_4.cast::<i32>();
                                    {
                                        {
                                            let tmp_56 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            ffi::value_append(
                                                ffi::value_at_2(r, c_text(c"armor")),
                                                tmp_56.create(|dst| {
                                                    ffi::init_value_7(dst, tier);
                                                }),
                                            );
                                        }
                                    }
                                }
                                begin2_4 = begin2_4.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        let mut mask: u64 = 0i32 as u64;
                        {
                            let range2_5: Ptr = a.add(ACCOUNT_WEAPONS);
                            let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_5 = begin2_5_storage.create(|dst| {
                                ffi::set_begin(dst, range2_5);
                            });
                            let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_5 = end2_5_storage.create(|dst| {
                                ffi::set_end(dst, range2_5);
                            });
                            while ffi::std_different_6(begin2_5, end2_5) {
                                {
                                    let category: Ptr = ffi::rb_tree_const_iterator_star(begin2_5);
                                    {
                                        let old: i32 = ffi::weapon_categories_to_legacy(category);
                                        if old >= 0i32 {
                                            mask = mask | (1i32 as u64).wrapping_shl(old as u32);
                                        } else {
                                            {
                                                let tmp_57 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_append(
                                                    ffi::value_at_2(r, c_text(c"extra_weapons")),
                                                    tmp_57.create(|dst| {
                                                        ffi::init_value_4(dst, category);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_const_iterator_next(begin2_5);
                            }
                        }
                        {
                            let tmp_58 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"weapons")),
                                tmp_58.create(|dst| {
                                    ffi::init_value_10(dst, mask);
                                }),
                            );
                        }
                        let main: Ptr =
                            ffi::friendly_progression_anonymous_namespace_first_category(b, false);
                        let off: Ptr =
                            ffi::friendly_progression_anonymous_namespace_first_category(b, true);
                        {
                            let tmp_61 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"big")),
                                tmp_61.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        if !main.is_null() {
                                            crate::math::scalar::maximum::<i32>(
                                                0i32,
                                                ffi::weapon_categories_to_legacy(
                                                    main.add(ASSIGNED_WEAPON_CATEGORY),
                                                ),
                                            )
                                        } else {
                                            0i32
                                        },
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_64 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"dagger_variant")),
                                tmp_64.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        if !off.is_null() {
                                            crate::math::scalar::maximum::<i32>(
                                                0i32,
                                                ffi::weapon_categories_to_legacy(
                                                    off.add(ASSIGNED_WEAPON_CATEGORY),
                                                ),
                                            )
                                        } else {
                                            0i32
                                        },
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_65 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"dagger")),
                                tmp_65.create(|dst| {
                                    ffi::init_value_8(dst, off != NULL);
                                }),
                            );
                        }
                        {
                            let range2_6: Ptr = b.add(BUILD_WEAPONS);
                            let mut begin2_6: Ptr = range2_6;
                            let end2_6: Ptr = ffi::array_end_2(range2_6);
                            while begin2_6 != end2_6 {
                                {
                                    let slot_2: Ptr = begin2_6;
                                    {
                                        let selection_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(ffi::drop_value)
                                        ));
                                        let selection = selection_storage.create(|dst| {
                                            ffi::init_value(dst);
                                        });
                                        if !(view::characters(slot_2.add(ASSIGNED_WEAPON_CATEGORY))
                                            .is_empty())
                                        {
                                            {
                                                let tmp_66 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_2(selection, c_text(c"category")),
                                                    tmp_66.create(|dst| {
                                                        ffi::init_value_4(
                                                            dst,
                                                            slot_2.add(ASSIGNED_WEAPON_CATEGORY),
                                                        );
                                                    }),
                                                );
                                            }
                                            {
                                                let tmp_67 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_assign(
                                                    ffi::value_at_2(selection, c_text(c"purchase")),
                                                    tmp_67.create(|dst| {
                                                        ffi::init_value_6(
                                                            dst,
                                                            *slot_2
                                                                .add(ASSIGNED_WEAPON_PURCHASE)
                                                                .cast::<u32>(),
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        ffi::value_append(
                                            ffi::value_at_2(r, c_text(c"assigned_weapons")),
                                            selection,
                                        );
                                    }
                                }
                                begin2_6 = begin2_6.wrapping_offset((1i32 as isize) * 40);
                            }
                        }
                        {
                            let tmp_68 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"ai")),
                                tmp_68.create(|dst| {
                                    ffi::init_value_7(dst, *b.add(BUILD_AI).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_69 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"trained")),
                                tmp_69.create(|dst| {
                                    ffi::init_value_8(dst, *b.add(BUILD_TRAINED).cast::<bool>());
                                }),
                            );
                        }
                        {
                            let tmp_70 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"recruited")),
                                tmp_70.create(|dst| {
                                    ffi::init_value_8(dst, *b.add(BUILD_RECRUITED).cast::<bool>());
                                }),
                            );
                        }
                        {
                            let tmp_71 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r, c_text(c"owner")),
                                tmp_71.create(|dst| {
                                    ffi::init_value_6(dst, *b.add(BUILD_OWNER).cast::<u32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(j, c_text(c"players")), r);
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_5);
            }
        }
        {
            let tmp_72 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_2(j, c_text(c"teams")),
                tmp_72.create(|dst| {
                    ffi::init_value_9(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let range1_6: Ptr = ffi::global_run().add(RUN_TEAMS);
            let begin1_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_6 = begin1_6_storage.create(|dst| {
                ffi::map_begin_3(dst, range1_6);
            });
            let end1_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_6 = end1_6_storage.create(|dst| {
                ffi::map_end_3(dst, range1_6);
            });
            while ffi::std_different_4(begin1_6, end1_6) {
                {
                    let row_5: Ptr = ffi::rb_tree_iterator_star_3(begin1_6);
                    {
                        let t: Ptr = row_5.add(PAIR_SECOND_6);
                        let r_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let r_2 = r_2_storage.create(|dst| {
                            ffi::init_value(dst);
                        });
                        {
                            let tmp_73 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"team")),
                                tmp_73.create(|dst| {
                                    ffi::init_value_7(dst, *row_5.add(PAIR_FIRST_13).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_74 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"w")),
                                tmp_74.create(|dst| {
                                    friendly_progression_anonymous_namespace_write_wallet(
                                        dst,
                                        t.add(TEAM_WALLET),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_75 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"recipient")),
                                tmp_75.create(|dst| {
                                    ffi::init_value_6(
                                        dst,
                                        *t.add(TEAM_LAST_RECIPIENT).cast::<u32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_76 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"recruits")),
                                tmp_76.create(|dst| {
                                    ffi::init_value_7(dst, *t.add(TEAM_RECRUITS).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_77 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"bone_health")),
                                tmp_77.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_BONE_HEALTH).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_78 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"flesh_health")),
                                tmp_78.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_FLESH_HEALTH).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_79 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"damage")),
                                tmp_79.create(|dst| {
                                    ffi::init_value_7(dst, *t.add(STAT_RANKS_DAMAGE).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_80 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"speed")),
                                tmp_80.create(|dst| {
                                    ffi::init_value_7(dst, *t.add(STAT_RANKS_SPEED).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_81 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"throw_distance")),
                                tmp_81.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_THROW_DISTANCE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_82 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"throw_speed")),
                                tmp_82.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_THROW_SPEED).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_83 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"fall_resistance")),
                                tmp_83.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_FALL_RESISTANCE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_84 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"stealth_passive")),
                                tmp_84.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_STEALTH_PASSIVE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_85 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"stealth_active")),
                                tmp_85.create(|dst| {
                                    ffi::init_value_7(
                                        dst,
                                        *t.add(STAT_RANKS_STEALTH_ACTIVE).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_86 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_2(r_2, c_text(c"luck")),
                                tmp_86.create(|dst| {
                                    ffi::init_value_7(dst, *t.add(STAT_RANKS_LUCK).cast::<i32>());
                                }),
                            );
                        }
                        ffi::value_append(ffi::value_at_2(j, c_text(c"teams")), r_2);
                    }
                }
                ffi::rb_tree_iterator_next_3(begin1_6);
            }
        }
        ffi::init_value_5(output, j);
        output
    }
}

// FriendlyProgression::Restore
pub(crate) unsafe extern "C" fn friendly_progression_restore(j: Ptr, validate_only: bool) -> bool {
    unsafe {
        if ((((((((((((((!ffi::value_is_object(j)
            || !(ffi::value_is_int(ffi::value_at(j, c_text(c"v")))))
            || (ffi::value_as_int(ffi::value_at(j, c_text(c"v"))) < 1i32))
            || (ffi::value_as_int(ffi::value_at(j, c_text(c"v"))) > 4i32))
            || !(ffi::value_is_array(ffi::value_at(j, c_text(c"players")))))
            || (ffi::value_size(ffi::value_at(j, c_text(c"players"))) > (8192i32 as u32)))
            || !(ffi::value_is_array(ffi::value_at(j, c_text(c"teams")))))
            || (ffi::value_size(ffi::value_at(j, c_text(c"teams"))) > (8192i32 as u32)))
            || !(ffi::value_is_array(ffi::value_at(j, c_text(c"ready")))))
            || (ffi::value_size(ffi::value_at(j, c_text(c"ready"))) > (8192i32 as u32)))
            || !(ffi::value_is_u_int(ffi::value_at(j, c_text(c"shop")))))
            || !(ffi::value_is_u_int(ffi::value_at(j, c_text(c"attempt")))))
            || !(ffi::value_is_bool(ffi::value_at(j, c_text(c"open")))))
            || !(ffi::value_is_bool(ffi::value_at(j, c_text(c"final")))))
            || !(ffi::value_is_bool(ffi::value_at(j, c_text(c"loop")))))
            || !(ffi::value_is_numeric(ffi::value_at(j, c_text(c"ms_left"))))
        {
            return false;
        }
        let next_storage = std::pin::pin!(Storage::<576>::new(Some(ffi::drop_run)));
        let next = next_storage.create(|dst| {
            ffi::init_run(dst);
        });
        if ffi::value_is_member(j, c_text(c"purchase_serial")) {
            if (!(ffi::value_is_u_int(ffi::value_at(j, c_text(c"purchase_serial"))))
                || !(ffi::value_is_string(ffi::value_at(j, c_text(c"purchase_key")))))
                || !(ffi::value_is_string(ffi::value_at(j, c_text(c"purchase_label"))))
            {
                return false;
            }
            *next.add(RUN_PURCHASE_SERIAL).cast::<u32>() =
                ffi::value_as_u_int(ffi::value_at(j, c_text(c"purchase_serial")));
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    next.add(RUN_PURCHASE_KEY),
                    tmp.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(j, c_text(c"purchase_key")));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    next.add(RUN_PURCHASE_LABEL),
                    tmp_2.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(j, c_text(c"purchase_label")));
                    }),
                );
            }
        }
        if ffi::value_is_member(j, c_text(c"map_upgrades")) {
            let keys: Ptr = ffi::value_at(j, c_text(c"map_upgrades"));
            if !ffi::value_is_array(keys) || (ffi::value_size(keys) > (8192i32 as u32)) {
                return false;
            }
            {
                let range2: Ptr = keys;
                let begin2_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::value_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::value_end(dst, range2);
                });
                while ffi::value_iterator_base_different(begin2, end2) {
                    {
                        let key_value: Ptr = ffi::value_const_iterator_star(begin2);
                        {
                            if !ffi::value_is_string(key_value) {
                                return false;
                            }
                            let id_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let id = id_storage.create(|dst| {
                                ffi::value_as_string(dst, key_value);
                            });
                            if {
                                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                ((view::characters(id).is_empty() || (view::characters(id).len() > (80i32 as u64))) || (ffi::basic_string_find_first_not_of(
                                    id,
                                     c_text(c"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789._-:")
                                ) != 18446744073709551615u64)) || !(*((tmp_3.create(|dst|{ffi::set_insert_3(dst, next.add(RUN_MAP_UPGRADES), id);})).add(PAIR_SECOND_14)).cast::<bool>())
                            } {
                                return false;
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2);
                }
            }
            *next.add(RUN_RESTRICT_UPGRADES).cast::<bool>() = true;
            if {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::set_erase_2(
                    next.add(RUN_MAP_UPGRADES),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"bone_damage"));
                    }),
                ) != 0u64
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_6.create(|dst| {
                        ffi::set_insert_7(
                            dst,
                            next.add(RUN_MAP_UPGRADES),
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"damage"));
                            }),
                        );
                    });
                }
            }
            if {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::set_erase_2(
                    next.add(RUN_MAP_UPGRADES),
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"flesh_damage"));
                    }),
                ) != 0u64
            } {
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_9.create(|dst| {
                        ffi::set_insert_7(
                            dst,
                            next.add(RUN_MAP_UPGRADES),
                            tmp_8.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"damage"));
                            }),
                        );
                    });
                }
            }
            if {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::set_erase_2(
                    next.add(RUN_MAP_UPGRADES),
                    tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"health"));
                    }),
                ) != 0u64
            } {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_12.create(|dst| {
                        ffi::set_insert_7(
                            dst,
                            next.add(RUN_MAP_UPGRADES),
                            tmp_11.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"bone_health"));
                            }),
                        );
                    });
                }
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                    tmp_14.create(|dst| {
                        ffi::set_insert_7(
                            dst,
                            next.add(RUN_MAP_UPGRADES),
                            tmp_13.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"flesh_health"));
                            }),
                        );
                    });
                }
            }
        }
        if ffi::value_is_member(j, c_text(c"profile_run")) {
            if {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (((!(ffi::value_is_string(ffi::value_at(j, c_text(c"profile_run"))))
                    || (view::characters(tmp_15.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(j, c_text(c"profile_run")));
                    }))
                    .len()
                        > (96i32 as u64)))
                    || !(ffi::value_is_string(ffi::value_at(j, c_text(c"profile_event")))))
                    || (view::characters(tmp_16.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(j, c_text(c"profile_event")));
                    }))
                    .len()
                        > (96i32 as u64)))
                    || !(ffi::value_is_u_int(ffi::value_at(j, c_text(c"profile_completion"))))
            } {
                return false;
            }
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    next.add(RUN_PROFILE_RUN_ID),
                    tmp_17.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(j, c_text(c"profile_run")));
                    }),
                );
            }
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    next.add(RUN_PROFILE_EVENT),
                    tmp_18.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(j, c_text(c"profile_event")));
                    }),
                );
            }
            *next.add(RUN_PROFILE_COMPLETION).cast::<u32>() =
                ffi::value_as_u_int(ffi::value_at(j, c_text(c"profile_completion")));
        }
        if ffi::value_is_member(j, c_text(c"survival_battery"))
            || ffi::value_is_member(j, c_text(c"survival_clears"))
        {
            let waves: Ptr = ffi::value_at(j, c_text(c"survival_clears"));
            if ((!(ffi::value_is_int(ffi::value_at(j, c_text(c"survival_battery"))))
                || (ffi::value_as_int(ffi::value_at(j, c_text(c"survival_battery"))) < 1i32))
                || !ffi::value_is_array(waves))
                || (ffi::value_size(waves) > (8193i32 as u32))
            {
                return false;
            }
            *next.add(RUN_SURVIVAL_BATTERY).cast::<i32>() =
                ffi::value_as_int(ffi::value_at(j, c_text(c"survival_battery")));
            {
                let range2_2: Ptr = waves;
                let begin2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    ffi::value_begin(dst, range2_2);
                });
                let end2_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    ffi::value_end(dst, range2_2);
                });
                while ffi::value_iterator_base_different(begin2_2, end2_2) {
                    {
                        let clear: Ptr = ffi::value_const_iterator_star(begin2_2);
                        {
                            if {
                                let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                                (((((!ffi::value_is_object(clear)
                                    || !(ffi::value_is_int(ffi::value_at(
                                        clear,
                                        c_text(c"team"),
                                    ))))
                                    || (ffi::value_as_int(ffi::value_at(
                                        clear,
                                        c_text(c"team"),
                                    )) < 0i32))
                                    || !(ffi::value_is_int(ffi::value_at(
                                        clear,
                                        c_text(c"wave"),
                                    ))))
                                    || (ffi::value_as_int(ffi::value_at(clear, c_text(c"wave")))
                                        < 0i32))
                                    || (ffi::value_as_int(ffi::value_at(clear, c_text(c"wave")))
                                        > 8192i32))
                                    || !(*((tmp_21.create(|dst| {
                                        ffi::set_emplace_2(
                                            dst,
                                            next.add(RUN_SURVIVAL_CLEARS),
                                            tmp_19.put(ffi::value_as_int(ffi::value_at(
                                                clear,
                                                c_text(c"team"),
                                            ))),
                                            tmp_20.put(ffi::value_as_int(ffi::value_at(
                                                clear,
                                                c_text(c"wave"),
                                            ))),
                                        );
                                    }))
                                    .add(PAIR_SECOND_10))
                                    .cast::<bool>())
                            } {
                                return false;
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2_2);
                }
            }
        }
        if ffi::value_is_member(j, c_text(c"checkpoints")) {
            let marks: Ptr = ffi::value_at(j, c_text(c"checkpoints"));
            if !ffi::value_is_array(marks) || (ffi::value_size(marks) > (8192i32 as u32)) {
                return false;
            }
            {
                let range2_3: Ptr = marks;
                let begin2_3_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    ffi::value_begin(dst, range2_3);
                });
                let end2_3_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    ffi::value_end(dst, range2_3);
                });
                while ffi::value_iterator_base_different(begin2_3, end2_3) {
                    {
                        let mark: Ptr = ffi::value_const_iterator_star(begin2_3);
                        {
                            let mut step: i32 = 0i32;
                            if {
                                let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                                (((!ffi::value_is_object(mark)
                                    || !(ffi::value_is_int(ffi::value_at(
                                        mark,
                                        c_text(c"source"),
                                    ))))
                                    || (ffi::value_as_int(ffi::value_at(mark, c_text(c"source")))
                                        < 1i32.wrapping_neg()))
                                    || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                        ffi::value_at(mark, c_text(c"step")),
                                        1i32,
                                        4096i32,
                                        (&raw mut step).cast::<u8>(),
                                    )))
                                    || !(*((tmp_23.create(|dst| {
                                        ffi::map_emplace_3(
                                            dst,
                                            next.add(RUN_CHECKPOINTS),
                                            tmp_22.put(ffi::value_as_int(ffi::value_at(
                                                mark,
                                                c_text(c"source"),
                                            ))),
                                            (&raw mut step).cast::<u8>(),
                                        );
                                    }))
                                    .add(PAIR_SECOND_16))
                                    .cast::<bool>())
                            } {
                                return false;
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2_3);
                }
            }
        }
        *next.add(RUN_SHOP_GENERATION).cast::<u32>() =
            ffi::value_as_u_int(ffi::value_at(j, c_text(c"shop")));
        *next.add(RUN_ATTEMPT).cast::<u32>() =
            ffi::value_as_u_int(ffi::value_at(j, c_text(c"attempt")));
        // Older saves counted completed levels/matches/batteries, but not individual rounds.
        if ffi::value_is_member(j, c_text(c"completed_rounds"))
            && !(ffi::value_is_u_int(ffi::value_at(j, c_text(c"completed_rounds"))))
        {
            return false;
        }
        {
            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *next.add(RUN_COMPLETED_ROUNDS).cast::<u32>() =
                ffi::value_as_u_int(tmp_25.create(|dst| {
                    ffi::value_get(
                        dst,
                        j,
                        c_text(c"completed_rounds"),
                        tmp_24.create(|dst| {
                            ffi::init_value_6(dst, *next.add(RUN_SHOP_GENERATION).cast::<u32>());
                        }),
                    );
                }));
        }
        let legacy_rewards: bool = ffi::value_as_int(ffi::value_at(j, c_text(c"v"))) < 3i32;
        if legacy_rewards {
            *next.add(RUN_REWARD_GENERATION).cast::<u32>() =
                *next.add(RUN_SHOP_GENERATION).cast::<u32>();
        } else {
            if (!(ffi::value_is_u_int(ffi::value_at(j, c_text(c"reward_generation"))))
                || !(ffi::value_is_bool(ffi::value_at(j, c_text(c"round_completed")))))
                || !(ffi::value_is_bool(ffi::value_at(j, c_text(c"match_completed"))))
            {
                return false;
            }
            *next.add(RUN_REWARD_GENERATION).cast::<u32>() =
                ffi::value_as_u_int(ffi::value_at(j, c_text(c"reward_generation")));
            *next.add(RUN_ROUND_COMPLETED).cast::<bool>() =
                ffi::value_as_bool(ffi::value_at(j, c_text(c"round_completed")));
            *next.add(RUN_MATCH_COMPLETED).cast::<bool>() =
                ffi::value_as_bool(ffi::value_at(j, c_text(c"match_completed")));
        }
        if ffi::value_is_member(j, c_text(c"competitive_free_only"))
            && !(ffi::value_is_bool(ffi::value_at(j, c_text(c"competitive_free_only"))))
        {
            return false;
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *next.add(RUN_COMPETITIVE_FREE_ONLY).cast::<bool>() =
                ffi::value_as_bool(ffi::value_at(j, c_text(c"open")))
                    && ffi::value_as_bool(tmp_27.create(|dst| {
                        ffi::value_get(
                            dst,
                            j,
                            c_text(c"competitive_free_only"),
                            tmp_26.create(|dst| {
                                ffi::init_value_8(dst, false);
                            }),
                        );
                    }));
        }
        *next.add(RUN_OPEN).cast::<bool>() = ffi::value_as_bool(ffi::value_at(j, c_text(c"open")));
        *next.add(RUN_FINAL).cast::<bool>() =
            ffi::value_as_bool(ffi::value_at(j, c_text(c"final")));
        *next.add(RUN_LOOP).cast::<bool>() = ffi::value_as_bool(ffi::value_at(j, c_text(c"loop")));
        if ffi::value_is_member(j, c_text(c"rolls_only"))
            && !(ffi::value_is_bool(ffi::value_at(j, c_text(c"rolls_only"))))
        {
            return false;
        }
        let left: f64 = ffi::value_as_double(ffi::value_at(j, c_text(c"ms_left")));
        if (!ffi::std_isfinite_2(left) || (left < (1i32.wrapping_neg() as f64)))
            || (left > 120001_f64)
        {
            return false;
        }
        if left >= (0i32 as f64) {
            *next.add(RUN_DEADLINE_MS).cast::<f64>() = ffi::online_clock_ms() + left;
        }
        {
            let range1: Ptr = ffi::value_at(j, c_text(c"ready"));
            let begin1_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::value_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::value_end(dst, range1);
            });
            while ffi::value_iterator_base_different(begin1, end1) {
                {
                    let seat: Ptr = ffi::value_const_iterator_star(begin1);
                    {
                        if !ffi::value_is_u_int(seat) {
                            return false;
                        }
                        {
                            let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_29 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_29.create(|dst| {
                                ffi::set_insert_8(
                                    dst,
                                    next.add(RUN_READY),
                                    tmp_28.put(ffi::value_as_u_int(seat)),
                                );
                            });
                        }
                    }
                }
                ffi::value_const_iterator_next(begin1);
            }
        }
        if ffi::value_is_member(j, c_text(c"xp_scales")) {
            let scales: Ptr = ffi::value_at(j, c_text(c"xp_scales"));
            if !ffi::value_is_array(scales) || (ffi::value_size(scales) > (8192i32 as u32)) {
                return false;
            }
            {
                let range2_4: Ptr = scales;
                let begin2_4_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    ffi::value_begin(dst, range2_4);
                });
                let end2_4_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    ffi::value_end(dst, range2_4);
                });
                while ffi::value_iterator_base_different(begin2_4, end2_4) {
                    {
                        let row: Ptr = ffi::value_const_iterator_star(begin2_4);
                        {
                            if (((!ffi::value_is_object(row)
                                || !(ffi::value_is_u_int(ffi::value_at(row, c_text(c"player")))))
                                || (ffi::value_as_u_int(ffi::value_at(row, c_text(c"player")))
                                    == 4294967295u32))
                                || !(ffi::value_is_numeric(ffi::value_at(
                                    row,
                                    c_text(c"world_remaining"),
                                ))))
                                || !(ffi::value_is_numeric(ffi::value_at(
                                    row,
                                    c_text(c"encounter_expected"),
                                )))
                            {
                                return false;
                            }
                            let world: f64 = ffi::value_as_double(ffi::value_at(
                                row,
                                c_text(c"world_remaining"),
                            ));
                            let encounter: f64 = ffi::value_as_double(ffi::value_at(
                                row,
                                c_text(c"encounter_expected"),
                            ));
                            if {
                                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                                (((((!ffi::std_isfinite_2(world)
                                    || !ffi::std_isfinite_2(encounter))
                                    || (world < (0i32 as f64)))
                                    || (encounter < (0i32 as f64)))
                                    || !(ffi::value_is_string(ffi::value_at(
                                        row,
                                        c_text(c"encounter_label"),
                                    ))))
                                    || (view::characters(tmp_30.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(row, c_text(c"encounter_label")),
                                        );
                                    }))
                                    .len()
                                        > (128i32 as u64)))
                                    || (ffi::map_count_2(
                                        next.add(RUN_XP_SCALES),
                                        tmp_31.put(ffi::value_as_u_int(ffi::value_at(
                                            row,
                                            c_text(c"player"),
                                        ))),
                                    ) != 0u64)
                            } {
                                return false;
                            }
                            let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                            let scale: Ptr = ffi::map_at_12(
                                next.add(RUN_XP_SCALES),
                                tmp_32.put(ffi::value_as_u_int(ffi::value_at(
                                    row,
                                    c_text(c"player"),
                                ))),
                            );
                            ffi::value_assign(scale, row);
                            {
                                let tmp_33 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                tmp_33.create(|dst| {
                                    ffi::value_remove_member(dst, scale, c_text(c"player"));
                                });
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2_4);
                }
            }
        }
        {
            let range1_2: Ptr = ffi::value_at(j, c_text(c"players"));
            let begin1_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::value_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::value_end(dst, range1_2);
            });
            while ffi::value_iterator_base_different(begin1_2, end1_2) {
                {
                    let r: Ptr = ffi::value_const_iterator_star(begin1_2);
                    {
                        if ((((((((!ffi::value_is_object(r)
                            || !(ffi::value_is_u_int(ffi::value_at(r, c_text(c"id")))))
                            || !(ffi::value_is_u_int64(ffi::value_at(r, c_text(c"weapons")))))
                            || (ffi::value_as_u_int64(ffi::value_at(r, c_text(c"weapons")))
                                >= (1i32 as u64).wrapping_shl(36i32 as u32)))
                            || !(ffi::value_is_bool(ffi::value_at(r, c_text(c"dagger")))))
                            || !(ffi::value_is_bool(ffi::value_at(r, c_text(c"trained")))))
                            || !(ffi::value_is_bool(ffi::value_at(r, c_text(c"recruited")))))
                            || !(ffi::value_is_u_int(ffi::value_at(r, c_text(c"owner")))))
                            || !(ffi::value_is_array(ffi::value_at(r, c_text(c"armor")))))
                            || (ffi::value_size(ffi::value_at(r, c_text(c"armor")))
                                != (9i32 as u32))
                        {
                            return false;
                        }
                        let tmp_34 = std::pin::pin!(Storage::<4>::new(None));
                        let a: Ptr = ffi::map_at_13(
                            next.add(RUN_PLAYERS),
                            tmp_34.put(ffi::value_as_u_int(ffi::value_at(r, c_text(c"id")))),
                        );
                        let b: Ptr = a.add(ACCOUNT_BUILD);
                        if ffi::value_is_member(r, c_text(c"handicap"))
                            && !(ffi::value_is_bool(ffi::value_at(r, c_text(c"handicap"))))
                        {
                            return false;
                        }
                        {
                            let tmp_35 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_36 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            *a.add(ACCOUNT_HANDICAP).cast::<bool>() =
                                ffi::value_as_bool(tmp_36.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        r,
                                        c_text(c"handicap"),
                                        tmp_35.create(|dst| {
                                            ffi::init_value_8(dst, false);
                                        }),
                                    );
                                }));
                        }
                        if {
                            let tmp_37 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_38 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            !(ffi::friendly_progression_anonymous_namespace_read_int(
                                tmp_38.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        r,
                                        c_text(c"race"),
                                        tmp_37.create(|dst| {
                                            ffi::init_value_7(dst, 1i32.wrapping_neg());
                                        }),
                                    );
                                }),
                                1i32.wrapping_neg(),
                                4i32,
                                a.add(ACCOUNT_RACE),
                            ))
                        } {
                            return false;
                        }
                        if ffi::value_is_member(r, c_text(c"first_race"))
                            && !(ffi::friendly_progression_anonymous_namespace_read_int(
                                ffi::value_at(r, c_text(c"first_race")),
                                0i32,
                                *a.add(ACCOUNT_RACE).cast::<i32>(),
                                a.add(ACCOUNT_FIRST_RACE),
                            ))
                        {
                            return false;
                        }
                        let first = *a.add(ACCOUNT_FIRST_RACE).cast::<i32>();
                        let high = *a.add(ACCOUNT_RACE).cast::<i32>();
                        let mask = a.add(ACCOUNT_UNLOCKED_RACES);
                        if ffi::value_is_member(r, c_text(c"unlocked_races")) {
                            if first < 0
                                || !ffi::friendly_progression_anonymous_namespace_read_int(
                                    ffi::value_at(r, c_text(c"unlocked_races")),
                                    1,
                                    (2 << high) - 1,
                                    mask,
                                )
                                || *mask.cast::<i32>() & (1 << first) == 0
                                || *mask.cast::<i32>() & (1 << high) == 0
                            {
                                return false;
                            }
                        }
                        if ffi::value_is_member(r, c_text(c"equipped_race")) {
                            let bits = *mask.cast::<i32>();
                            let selected = a.add(ACCOUNT_EQUIPPED_RACE);
                            if first < 0
                                || !ffi::friendly_progression_anonymous_namespace_read_int(
                                    ffi::value_at(r, c_text(c"equipped_race")),
                                    if bits == 0 { first } else { 0 },
                                    high,
                                    selected,
                                )
                                || (bits != 0 && bits & (1 << *selected.cast::<i32>()) == 0)
                            {
                                return false;
                            }
                        }
                        if legacy_rewards && ffi::value_is_member(r, c_text(c"free_rewards")) {
                            // Older versions offered one hand per shop. Keep a pending choice
                            // when resuming an old save and leave already-claimed hands empty.
                            let keys_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
                            let keys_2 = keys_2_storage.create(|dst| {
                                ffi::init_vector_13(dst);
                            });
                            if (!(*next.add(RUN_OPEN).cast::<bool>()) || !(*next.add(RUN_SHOP_GENERATION).cast::<u32>() != 0u32)) || !(ffi::friendly_progression_anonymous_namespace_read_reward_order(
                                ffi::value_at(r, c_text(c"free_rewards")),
                                 keys_2
                            )) {return false;}
                            if !(view::elements::<32>(keys_2).is_empty()) {
                                {
                                    let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_reward_hand
                                    )));
                                    let tmp_40 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_40.create(|dst| {
                                        ffi::map_emplace_4(
                                            dst,
                                            a.add(ACCOUNT_REWARD_HANDS),
                                            next.add(RUN_SHOP_GENERATION),
                                            tmp_39.create(|dst| {
                                                {
                                                    zero_bytes(dst, 32);
                                                    ffi::init_vector_17(
                                                        dst.add(REWARD_HAND_ORDER),
                                                        ffi::std_move_4(keys_2),
                                                    );
                                                    *dst.add(REWARD_HAND_TEAM).cast::<i32>() = 0i32;
                                                    *dst.add(REWARD_HAND_CHOICES).cast::<i32>() = 4;
                                                };
                                            }),
                                        );
                                    });
                                }
                            }
                        } else {
                            if !legacy_rewards && ffi::value_is_member(r, c_text(c"reward_hands")) {
                                if !(ffi::value_is_array(ffi::value_at(r, c_text(c"reward_hands"))))
                                    || (ffi::value_size(ffi::value_at(r, c_text(c"reward_hands")))
                                        > *next.add(RUN_REWARD_GENERATION).cast::<u32>())
                                {
                                    return false;
                                }
                                {
                                    let range4: Ptr = ffi::value_at(r, c_text(c"reward_hands"));
                                    let begin4_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        ffi::value_begin(dst, range4);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        ffi::value_end(dst, range4);
                                    });
                                    while ffi::value_iterator_base_different(begin4, end4) {
                                        {
                                            let hand: Ptr = ffi::value_const_iterator_star(begin4);
                                            let choices = match (*hand
                                                .cast::<crate::json::jsoncpp::Value>())
                                            .lookup(b"choices")
                                            {
                                                Some(value) => match value.int() {
                                                    Some(n @ 1..=4) => n,
                                                    _ => return false,
                                                },
                                                None => 4, // Legacy four-card hands.
                                            };
                                            {
                                                if !ffi::value_is_object(hand)
                                                    || !(ffi::value_is_u_int(ffi::value_at(
                                                        hand,
                                                        c_text(c"generation"),
                                                    )))
                                                {
                                                    return false;
                                                }
                                                let mut generation: u32 = ffi::value_as_u_int(
                                                    ffi::value_at(hand, c_text(c"generation")),
                                                );
                                                let keys_3_storage = std::pin::pin!(
                                                    Storage::<24>::new(Some(ffi::drop_vector_10))
                                                );
                                                let keys_3 = keys_3_storage.create(|dst| {
                                                    ffi::init_vector_13(dst);
                                                });
                                                if ((!(generation != 0u32) || (generation > *next.add(RUN_REWARD_GENERATION).cast::<u32>())) || !(ffi::friendly_progression_anonymous_namespace_read_reward_order(
                                                    ffi::value_at(hand, c_text(c"order")),
                                                     keys_3
                                                ))) || view::elements::<32>(keys_3).is_empty() {return false;}
                                                let mut team: i32 = 0i32;
                                                if {
                                                    let tmp_41 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_42 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    let tmp_43 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_reward_hand,
                                                        )));
                                                    let tmp_44 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    !(ffi::friendly_progression_anonymous_namespace_read_int(
                                                        tmp_42.create(|dst|{
                                                            ffi::value_get(
                                                                dst,
                                                                 hand,
                                                                 c_text(c"team"),
                                                                 tmp_41.create(|dst|{ffi::init_value_7(dst, 0i32);})
                                                            );
                                                        }),
                                                         0i32,
                                                         4096u32 as i32,
                                                         (&raw mut team).cast::<u8>()
                                                    )) || !(*((tmp_44.create(|dst|{
                                                        ffi::map_emplace_5(
                                                            dst,
                                                             a.add(ACCOUNT_REWARD_HANDS),
                                                             (&raw mut generation).cast::<u8>(),
                                                             tmp_43.create(|dst|{
                                                                {
                                                                    zero_bytes(dst,32);
                                                                    ffi::init_vector_17(dst.add(REWARD_HAND_ORDER), ffi::std_move_4(keys_3));
                                                                    *dst.add(REWARD_HAND_TEAM).cast::<i32>() = team;
                                                                    *dst.add(REWARD_HAND_CHOICES).cast::<i32>() = choices;
                                                                };
                                                            })
                                                        );
                                                    })).add(PAIR_SECOND_17)).cast::<bool>())
                                                } {
                                                    return false;
                                                }
                                            }
                                        }
                                        ffi::value_const_iterator_next(begin4);
                                    }
                                }
                            }
                        }
                        let mut old_main: i32 = 0i32;
                        let mut old_offhand: i32 = 0i32;
                        if {
                            let tmp_45 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_46 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_47 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_48 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_49 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_50 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_51 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_52 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_53 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_54 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_55 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_56 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_57 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_58 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ((((((((((!(ffi::friendly_progression_anonymous_namespace_read_wallet(
                                ffi::value_at(r, c_text(c"w")),
                                a.add(ACCOUNT_WALLET),
                            ))
                                || !ffi::friendly_progression_anonymous_namespace_read_combat_ranks(
                                    r, b,
                                ))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    ffi::value_at(r, c_text(c"speed")),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_SPEED),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_46.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"throw_distance"),
                                            tmp_45.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_THROW_DISTANCE),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_48.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"throw_speed"),
                                            tmp_47.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_THROW_SPEED),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_50.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"fall_resistance"),
                                            tmp_49.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_FALL_RESISTANCE),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_52.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"stealth_passive"),
                                            tmp_51.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_STEALTH_PASSIVE),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_54.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"stealth_active"),
                                            tmp_53.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_STEALTH_ACTIVE),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_56.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"luck"),
                                            tmp_55.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    b.add(STAT_RANKS_LUCK),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_58.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r,
                                            c_text(c"dagger_variant"),
                                            tmp_57.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    36i32.wrapping_sub(1i32),
                                    (&raw mut old_offhand).cast::<u8>(),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    ffi::value_at(r, c_text(c"big")),
                                    0i32,
                                    36i32.wrapping_sub(1i32),
                                    (&raw mut old_main).cast::<u8>(),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    ffi::value_at(r, c_text(c"ai")),
                                    0i32,
                                    3i32,
                                    b.add(BUILD_AI),
                                ))
                        } {
                            return false;
                        }
                        {
                            let mut i: u32 = 0i32 as u32;
                            while (i as u64) < ffi::array_size(b.add(BUILD_ARMOR)) {
                                {
                                    let mut value: i32 = 0i32;
                                    if !(ffi::friendly_progression_anonymous_namespace_read_int(
                                        ffi::value_at_4(ffi::value_at(r, c_text(c"armor")), i),
                                        0i32,
                                        (if ffi::value_as_int(ffi::value_at(j, c_text(c"v")))
                                            == 1i32
                                        {
                                            DOG
                                        } else {
                                            GREY
                                        }) as i32,
                                        (&raw mut value).cast::<u8>(),
                                    )) {
                                        return false;
                                    }
                                    *(b.add(BUILD_ARMOR)
                                        .wrapping_add(((i as u64) as usize).wrapping_mul(4)))
                                    .cast::<i32>() = ffi::armor_protection_restored_shop_material(
                                        i,
                                        value,
                                        ffi::value_as_int(ffi::value_at(j, c_text(c"v"))) == 1i32,
                                    );
                                }
                                i = i.wrapping_add(1u32);
                            }
                        }
                        {
                            let mut bit: i32 = 0i32;
                            while bit < 36i32 {
                                {
                                    if (ffi::value_as_u_int64(ffi::value_at(r, c_text(c"weapons")))
                                        & (1i32 as u64).wrapping_shl(bit as u32))
                                        != 0u64
                                    {
                                        {
                                            let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_60 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_60.create(|dst| {
                                                ffi::set_insert_7(
                                                    dst,
                                                    a.add(ACCOUNT_WEAPONS),
                                                    tmp_59.create(|dst| {
                                                        ffi::weapon_categories_from_legacy(
                                                            dst, bit,
                                                        );
                                                    }),
                                                );
                                            });
                                        }
                                    }
                                }
                                bit = bit.wrapping_add(1i32);
                            }
                        }
                        if ffi::value_is_member(r, c_text(c"extra_weapons")) {
                            let extra: Ptr = ffi::value_at(r, c_text(c"extra_weapons"));
                            if !ffi::value_is_array(extra)
                                || (ffi::value_size(extra) > (4096i32 as u32))
                            {
                                return false;
                            }
                            {
                                let range3: Ptr = extra;
                                let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    ffi::value_begin(dst, range3);
                                });
                                let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    ffi::value_end(dst, range3);
                                });
                                while ffi::value_iterator_base_different(begin3, end3) {
                                    {
                                        let category: Ptr = ffi::value_const_iterator_star(begin3);
                                        {
                                            if {
                                                let tmp_61 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_62 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                (!ffi::value_is_string(category)
                                                    || view::characters(tmp_61.create(|dst| {
                                                        ffi::value_as_string(dst, category);
                                                    }))
                                                    .is_empty())
                                                    || (view::characters(tmp_62.create(|dst| {
                                                        ffi::value_as_string(dst, category);
                                                    }))
                                                    .len()
                                                        > (80i32 as u64))
                                            } {
                                                return false;
                                            }
                                            {
                                                let tmp_63 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_64 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                tmp_64.create(|dst| {
                                                    ffi::set_insert_7(
                                                        dst,
                                                        a.add(ACCOUNT_WEAPONS),
                                                        tmp_63.create(|dst| {
                                                            ffi::value_as_string(dst, category);
                                                        }),
                                                    );
                                                });
                                            }
                                        }
                                    }
                                    ffi::value_const_iterator_next(begin3);
                                }
                            }
                        }
                        if ffi::value_is_member(r, c_text(c"assigned_weapons")) {
                            let slots: Ptr = ffi::value_at(r, c_text(c"assigned_weapons"));
                            if !ffi::value_is_array(slots)
                                || (ffi::value_size(slots) != (4i32 as u32))
                            {
                                return false;
                            }
                            {
                                let mut i_2: u32 = 0i32 as u32;
                                while i_2 < (4i32 as u32) {
                                    'body_11: {
                                        let slot_2: Ptr = ffi::value_at_4(slots, i_2);
                                        if ffi::value_is_null(slot_2) {
                                            break 'body_11;
                                        }
                                        if {
                                            let tmp_65 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_66 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            (((!ffi::value_is_object(slot_2)
                                                || !(ffi::value_is_string(ffi::value_at(
                                                    slot_2,
                                                    c_text(c"category"),
                                                ))))
                                                || view::characters(tmp_65.create(|dst| {
                                                    ffi::value_as_string(
                                                        dst,
                                                        ffi::value_at(slot_2, c_text(c"category")),
                                                    );
                                                }))
                                                .is_empty())
                                                || (view::characters(tmp_66.create(|dst| {
                                                    ffi::value_as_string(
                                                        dst,
                                                        ffi::value_at(slot_2, c_text(c"category")),
                                                    );
                                                }))
                                                .len()
                                                    > (80i32 as u64)))
                                                || !(ffi::value_is_u_int(ffi::value_at(
                                                    slot_2,
                                                    c_text(c"purchase"),
                                                )))
                                        } {
                                            return false;
                                        }
                                        {
                                            let tmp_67 = std::pin::pin!(Storage::<40>::new(Some(
                                                ffi::drop_assigned_weapon
                                            )));
                                            ffi::assigned_weapon_assign(
                                                b.add(BUILD_WEAPONS).wrapping_add(
                                                    ((i_2 as u64) as usize).wrapping_mul(40),
                                                ),
                                                tmp_67.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 40);
                                                        ffi::value_as_string(
                                                            dst.add(ASSIGNED_WEAPON_CATEGORY),
                                                            ffi::value_at(
                                                                slot_2,
                                                                c_text(c"category"),
                                                            ),
                                                        );
                                                        *dst.add(ASSIGNED_WEAPON_PURCHASE)
                                                            .cast::<u32>() =
                                                            ffi::value_as_u_int(ffi::value_at(
                                                                slot_2,
                                                                c_text(c"purchase"),
                                                            ));
                                                    };
                                                }),
                                            );
                                        }
                                    }
                                    i_2 = i_2.wrapping_add(1u32);
                                }
                            }
                        } else {
                            if (ffi::value_is_member(r, c_text(c"main_category"))
                                && !(ffi::value_is_string(ffi::value_at(
                                    r,
                                    c_text(c"main_category"),
                                ))))
                                || (ffi::value_is_member(r, c_text(c"offhand_category"))
                                    && !(ffi::value_is_string(ffi::value_at(
                                        r,
                                        c_text(c"offhand_category"),
                                    ))))
                            {
                                return false;
                            }
                            let main_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let main = {
                                let tmp_68 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_69 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_70 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_71 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                main_storage.create(|dst| {
                                    ffi::value_as_string(
                                        dst,
                                        tmp_71.create(|dst| {
                                            ffi::value_get(
                                                dst,
                                                r,
                                                c_text(c"main_category"),
                                                tmp_70.create(|dst| {
                                                    ffi::init_value_4(
                                                        dst,
                                                        if old_main != 0i32 {
                                                            tmp_68.create(|dst| {
                                                                ffi::weapon_categories_from_legacy(
                                                                    dst, old_main,
                                                                );
                                                            })
                                                        } else {
                                                            tmp_69.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(c""),
                                                                );
                                                            })
                                                        },
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                })
                            };
                            let off_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let off = {
                                let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_73 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_74 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                let tmp_75 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                off_storage.create(|dst| {
                                    ffi::value_as_string(
                                        dst,
                                        tmp_75.create(|dst| {
                                            ffi::value_get(
                                                dst,
                                                r,
                                                c_text(c"offhand_category"),
                                                tmp_74.create(|dst| {
                                                    ffi::init_value_4(
                                                        dst,
                                                        if ffi::value_as_bool(ffi::value_at(
                                                            r,
                                                            c_text(c"dagger"),
                                                        )) {
                                                            tmp_72.create(|dst| {
                                                                ffi::weapon_categories_from_legacy(
                                                                    dst,
                                                                    old_offhand,
                                                                );
                                                            })
                                                        } else {
                                                            tmp_73.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    c_text(c""),
                                                                );
                                                            })
                                                        },
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                })
                            };
                            {
                                let tmp_76 = std::pin::pin!(Storage::<64>::new({
                                    unsafe extern "C" fn destroy_values(base: Ptr) {
                                        for i in (0..2).rev() {
                                            unsafe { ffi::drop_basic_string(base.add(i * 32)) }
                                        }
                                    }
                                    Some(destroy_values)
                                }));
                                let tmp_77 = std::pin::pin!(Storage::<16>::new(None));
                                let range3_2: Ptr = tmp_77.create(|dst| {
                                    {
                                        let items = tmp_76.create(|dst| {
                                            {
                                                zero_bytes(dst, 64);
                                                ffi::init_basic_string_2(dst.add(0), main);
                                                ffi::init_basic_string_2(dst.add(32), off);
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 2;
                                    };
                                });
                                let mut begin3_2: Ptr = ffi::initializer_list_begin_3(range3_2);
                                let end3_2: Ptr = ffi::initializer_list_end_3(range3_2);
                                while begin3_2 != end3_2 {
                                    'body_12: {
                                        let id_2: Ptr = begin3_2;
                                        {
                                            if view::characters(id_2).is_empty() {
                                                break 'body_12;
                                            }
                                            if !(ffi::set_count_2(a.add(ACCOUNT_WEAPONS), id_2)
                                                != 0u64)
                                            {
                                                return false;
                                            }
                                            let cat: Ptr = ffi::weapon_categories_find(id_2);
                                            let slot_3: i32 = if ffi::std_equal_2(id_2, off) {
                                                3i32
                                            } else {
                                                if !cat.is_null()
                                                    && *cat.add(CATEGORY_CAN_SHEATHE).cast::<bool>()
                                                {
                                                    2i32
                                                } else {
                                                    1i32
                                                }
                                            };
                                            {
                                                let tmp_78 = std::pin::pin!(Storage::<40>::new(
                                                    Some(ffi::drop_assigned_weapon,)
                                                ));
                                                ffi::assigned_weapon_assign(
                                                    b.add(BUILD_WEAPONS).wrapping_add(
                                                        ((slot_3 as u64) as usize).wrapping_mul(40),
                                                    ),
                                                    tmp_78.create(|dst| {
                                                        {
                                                            zero_bytes(dst, 40);
                                                            ffi::init_basic_string_2(
                                                                dst.add(ASSIGNED_WEAPON_CATEGORY),
                                                                id_2,
                                                            );
                                                            *dst.add(ASSIGNED_WEAPON_PURCHASE)
                                                                .cast::<u32>() =
                                                                ffi::value_as_u_int(ffi::value_at(
                                                                    r,
                                                                    c_text(c"id"),
                                                                ));
                                                        };
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    begin3_2 = begin3_2.wrapping_offset((1i32 as isize) * 32);
                                }
                            }
                        }
                        *b.add(BUILD_TRAINED).cast::<bool>() =
                            ffi::value_as_bool(ffi::value_at(r, c_text(c"trained")));
                        *b.add(BUILD_RECRUITED).cast::<bool>() =
                            ffi::value_as_bool(ffi::value_at(r, c_text(c"recruited")));
                        *b.add(BUILD_OWNER).cast::<u32>() =
                            ffi::value_as_u_int(ffi::value_at(r, c_text(c"owner")));
                    }
                }
                ffi::value_const_iterator_next(begin1_2);
            }
        }
        let used_weapons_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set_2)));
        let used_weapons = used_weapons_storage.create(|dst| {
            ffi::init_set_2(dst);
        });
        {
            let range1_3: Ptr = next.add(RUN_PLAYERS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin_2(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end(dst, range1_3);
            });
            while ffi::std_different(begin1_3, end1_3) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin1_3);
                    {
                        {
                            let range2_5: Ptr = entry
                                .add(PAIR_SECOND_2)
                                .add(ACCOUNT_BUILD)
                                .add(BUILD_WEAPONS);
                            let mut begin2_5: Ptr = range2_5;
                            let end2_5: Ptr = ffi::array_end_2(range2_5);
                            while begin2_5 != end2_5 {
                                'body_14: {
                                    let assignment: Ptr = begin2_5;
                                    {
                                        if view::characters(
                                            assignment.add(ASSIGNED_WEAPON_CATEGORY),
                                        )
                                        .is_empty()
                                        {
                                            break 'body_14;
                                        }
                                        let source_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let source = source_storage.create(|dst| {
                                            ffi::map_find(
                                                dst,
                                                next.add(RUN_PLAYERS),
                                                assignment.add(ASSIGNED_WEAPON_PURCHASE),
                                            );
                                        });
                                        if {
                                            let tmp_79 = std::pin::pin!(Storage::<8>::new(None));
                                            let tmp_80 = std::pin::pin!(Storage::<16>::new(None));
                                            (ffi::std_equal_4(
                                                source,
                                                tmp_79.create(|dst| {
                                                    ffi::map_end(dst, next.add(RUN_PLAYERS));
                                                }),
                                            ) || !(ffi::set_count_2(
                                                ffi::rb_tree_iterator_get(source)
                                                    .add(PAIR_SECOND_2)
                                                    .add(ACCOUNT_WEAPONS),
                                                assignment.add(ASSIGNED_WEAPON_CATEGORY),
                                            ) != 0u64))
                                                || !(*((tmp_80.create(|dst| {
                                                    ffi::set_emplace(
                                                        dst,
                                                        used_weapons,
                                                        assignment.add(ASSIGNED_WEAPON_PURCHASE),
                                                        assignment.add(ASSIGNED_WEAPON_CATEGORY),
                                                    );
                                                }))
                                                .add(PAIR_SECOND_18))
                                                .cast::<bool>())
                                        } {
                                            return false;
                                        }
                                    }
                                }
                                begin2_5 = begin2_5.wrapping_offset((1i32 as isize) * 40);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1_3);
            }
        }
        {
            let range1_4: Ptr = ffi::value_at(j, c_text(c"teams"));
            let begin1_4_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                ffi::value_begin(dst, range1_4);
            });
            let end1_4_storage = std::pin::pin!(Storage::<16>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                ffi::value_end(dst, range1_4);
            });
            while ffi::value_iterator_base_different(begin1_4, end1_4) {
                {
                    let r_2: Ptr = ffi::value_const_iterator_star(begin1_4);
                    {
                        if ((!ffi::value_is_object(r_2)
                            || !(ffi::value_is_int(ffi::value_at(r_2, c_text(c"team")))))
                            || (ffi::value_as_int(ffi::value_at(r_2, c_text(c"team"))) < 1i32))
                            || !(ffi::value_is_u_int(ffi::value_at(r_2, c_text(c"recipient"))))
                        {
                            return false;
                        }
                        let tmp_81 = std::pin::pin!(Storage::<4>::new(None));
                        let t: Ptr = ffi::map_at(
                            next.add(RUN_TEAMS),
                            tmp_81.put(ffi::value_as_int(ffi::value_at(r_2, c_text(c"team")))),
                        );
                        if {
                            let tmp_82 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_83 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_84 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_85 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_86 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_87 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            (((((!(ffi::friendly_progression_anonymous_namespace_read_wallet(
                                ffi::value_at(r_2, c_text(c"w")),
                                t.add(TEAM_WALLET),
                            )) || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                ffi::value_at(r_2, c_text(c"recruits")),
                                0i32,
                                100000i32,
                                t.add(TEAM_RECRUITS),
                            )))
                                || !ffi::friendly_progression_anonymous_namespace_read_combat_ranks(
                                    r_2, t,
                                ))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    ffi::value_at(r_2, c_text(c"speed")),
                                    0i32,
                                    50i32,
                                    t.add(STAT_RANKS_SPEED),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_83.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r_2,
                                            c_text(c"throw_distance"),
                                            tmp_82.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    t.add(STAT_RANKS_THROW_DISTANCE),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_85.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r_2,
                                            c_text(c"throw_speed"),
                                            tmp_84.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    t.add(STAT_RANKS_THROW_SPEED),
                                )))
                                || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                    tmp_87.create(|dst| {
                                        ffi::value_get(
                                            dst,
                                            r_2,
                                            c_text(c"fall_resistance"),
                                            tmp_86.create(|dst| {
                                                ffi::init_value_7(dst, 0i32);
                                            }),
                                        );
                                    }),
                                    0i32,
                                    50i32,
                                    t.add(STAT_RANKS_FALL_RESISTANCE),
                                ))
                        } {
                            return false;
                        }
                        if {
                            let tmp_88 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_89 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_90 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_91 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_92 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            let tmp_93 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            (!(ffi::friendly_progression_anonymous_namespace_read_int(
                                tmp_89.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        r_2,
                                        c_text(c"stealth_passive"),
                                        tmp_88.create(|dst| {
                                            ffi::init_value_7(dst, 0i32);
                                        }),
                                    );
                                }),
                                0i32,
                                50i32,
                                t.add(STAT_RANKS_STEALTH_PASSIVE),
                            )) || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                tmp_91.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        r_2,
                                        c_text(c"stealth_active"),
                                        tmp_90.create(|dst| {
                                            ffi::init_value_7(dst, 0i32);
                                        }),
                                    );
                                }),
                                0i32,
                                50i32,
                                t.add(STAT_RANKS_STEALTH_ACTIVE),
                            ))) || !(ffi::friendly_progression_anonymous_namespace_read_int(
                                tmp_93.create(|dst| {
                                    ffi::value_get(
                                        dst,
                                        r_2,
                                        c_text(c"luck"),
                                        tmp_92.create(|dst| {
                                            ffi::init_value_7(dst, 0i32);
                                        }),
                                    );
                                }),
                                0i32,
                                50i32,
                                t.add(STAT_RANKS_LUCK),
                            ))
                        } {
                            return false;
                        }
                        *t.add(TEAM_LAST_RECIPIENT).cast::<u32>() =
                            ffi::value_as_u_int(ffi::value_at(r_2, c_text(c"recipient")));
                    }
                }
                ffi::value_const_iterator_next(begin1_4);
            }
        }
        if ffi::value_is_member(j, c_text(c"sold_map_weapons")) {
            let sales: Ptr = ffi::value_at(j, c_text(c"sold_map_weapons"));
            if !ffi::value_is_array(sales) || (ffi::value_size(sales) > (65536i32 as u32)) {
                return false;
            }
            {
                let range2_6: Ptr = sales;
                let begin2_6_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    ffi::value_begin(dst, range2_6);
                });
                let end2_6_storage = std::pin::pin!(Storage::<16>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    ffi::value_end(dst, range2_6);
                });
                while ffi::value_iterator_base_different(begin2_6, end2_6) {
                    {
                        let sale: Ptr = ffi::value_const_iterator_star(begin2_6);
                        {
                            if {
                                let tmp_94 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_95 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_96 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_97 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_98 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_99 = std::pin::pin!(Storage::<16>::new(None));
                                ((((!ffi::value_is_object(sale)
                                    || !(ffi::value_is_int(ffi::value_at(
                                        sale,
                                        c_text(c"item"),
                                    ))))
                                    || (ffi::value_as_int(ffi::value_at(sale, c_text(c"item")))
                                        < 0i32))
                                    || !(ffi::value_is_string(ffi::value_at(
                                        sale,
                                        c_text(c"weapon"),
                                    ))))
                                    || (!(ffi::online_utility_is_safe_asset_path(tmp_94.create(
                                        |dst| {
                                            ffi::value_as_string(
                                                dst,
                                                ffi::value_at(sale, c_text(c"weapon")),
                                            );
                                        },
                                    ))) && view::characters(tmp_96.create(|dst| {
                                        ffi::weapon_categories_old_item_path(
                                            dst,
                                            tmp_95.create(|dst| {
                                                ffi::value_as_string(
                                                    dst,
                                                    ffi::value_at(sale, c_text(c"weapon")),
                                                );
                                            }),
                                        );
                                    }))
                                    .is_empty()))
                                    || !(*((tmp_99.create(|dst| {
                                        ffi::map_emplace_6(
                                            dst,
                                            next.add(RUN_SOLD_AUTHORED),
                                            tmp_97.put(ffi::value_as_int(ffi::value_at(
                                                sale,
                                                c_text(c"item"),
                                            ))),
                                            tmp_98.create(|dst| {
                                                ffi::value_as_string(
                                                    dst,
                                                    ffi::value_at(sale, c_text(c"weapon")),
                                                );
                                            }),
                                        );
                                    }))
                                    .add(PAIR_SECOND_19))
                                    .cast::<bool>())
                            } {
                                return false;
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin2_6);
                }
            }
        }
        // Older builds also paused for profile rolls. Only a final campaign
        // decision or a pending Survival reward still needs that intermission.
        if {
            let tmp_100 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            let tmp_101 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            *next.add(RUN_OPEN).cast::<bool>()
                && ffi::value_as_bool(tmp_101.create(|dst| {
                    ffi::value_get(
                        dst,
                        j,
                        c_text(c"rolls_only"),
                        tmp_100.create(|dst| {
                            ffi::init_value_8(dst, false);
                        }),
                    );
                }))
        } {
            let pending_reward: bool = {
                let tmp_102 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_103 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_104 = std::pin::pin!(Storage::<1>::new(None));
                (*next.add(RUN_SURVIVAL_BATTERY).cast::<i32>() > 0i32)
                    && ffi::std_any_of_2(
                        tmp_102.create(|dst| {
                            ffi::map_begin_2(dst, next.add(RUN_PLAYERS));
                        }),
                        tmp_103.create(|dst| {
                            ffi::map_end(dst, next.add(RUN_PLAYERS));
                        }),
                        tmp_104.create(|dst| {
                            {
                                zero_bytes(dst, 1);
                            };
                        }),
                    )
            };
            *next.add(RUN_OPEN).cast::<bool>() =
                *next.add(RUN_FINAL).cast::<bool>() || pending_reward;
            if !(*next.add(RUN_OPEN).cast::<bool>()) {
                ffi::set_clear_2(next.add(RUN_READY));
                *next.add(RUN_DEADLINE_MS).cast::<f64>() = 0i32 as f64;
            }
        }
        if !validate_only {
            ffi::map_clear_3(ffi::global_pending_restores());
            ffi::run_assign(ffi::global_run(), ffi::std_move_3(next));
            *ffi::global_restore_sales().cast::<bool>() =
                !(ffi::map_empty_2(ffi::global_run().add(RUN_SOLD_AUTHORED)));
        }
        true
    }
}
pub(crate) unsafe extern "C" fn friendly_progression_restore_callback(
    _environment: Ptr,
    player: Ptr,
) -> bool {
    unsafe { !(ffi::map_empty(player.add(PAIR_SECOND_2).add(ACCOUNT_REWARD_HANDS))) }
}
