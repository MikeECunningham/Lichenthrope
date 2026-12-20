//! Internal/modloading from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: modloading.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/modloading.rs"]
mod ffi;
#[path = "modloading/catalog.rs"]
pub(crate) mod catalog;
#[path = "modloading/identifier.rs"]
mod identifier;
pub(crate) mod lifetime;
#[path = "modloading/priority.rs"]
mod priority;
#[path = "modloading/providers.rs"]
mod providers;
#[path = "modloading/session.rs"]
mod session;
pub(crate) mod translations;
pub(crate) mod validity;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const PARAMETER_NAME: usize = 0;
const PARAMETER_TYPE: usize = 33;
const PARAMETER_VALUE: usize = 50;
const PARAMETER_PARAMETERS: usize = 184;
const MOD_INSTANCE_SESSION: usize = 0;
const MOD_INSTANCE_VALID: usize = 192;
const MOD_INSTANCE_ACTIVE: usize = 209;
const MOD_INSTANCE_SID: usize = 216;
const MOD_INSTANCE_UGC_ID: usize = 220;
const MOD_INSTANCE_INVALID_ITEM_PATHS: usize = 232;
const MOD_INSTANCE_MODSOURCE: usize = 256;
const MOD_INSTANCE_PATH: usize = 264;
const MOD_INSTANCE_ID: usize = 296;
const MOD_INSTANCE_NAME: usize = 361;
const MOD_INSTANCE_CATEGORY: usize = 490;
const MOD_INSTANCE_VERSION: usize = 555;
const MOD_INSTANCE_AUTHOR: usize = 588;
const MOD_INSTANCE_DESCRIPTION: usize = 717;
const MOD_INSTANCE_THUMBNAIL: usize = 8717;
const MOD_INSTANCE_PREVIEW_IMAGES: usize = 8848;
const MOD_INSTANCE_TAGS: usize = 8872;
const MOD_INSTANCE_SUPPORTED_VERSIONS: usize = 8920;
const MOD_INSTANCE_LEVEL_HOOK_FILES: usize = 8944;
const MOD_INSTANCE_MOD_DEPENDENCIES: usize = 8968;
const MOD_INSTANCE_MAIN_MENU_ITEMS: usize = 8992;
const MOD_INSTANCE_ITEMS: usize = 9016;
const MOD_INSTANCE_LEVELS: usize = 9040;
const MOD_INSTANCE_CAMPAIGNS: usize = 9064;
const MOD_INSTANCE_POSES: usize = 9088;
const MOD_INSTANCE_OVERLOAD_FILES: usize = 9112;
const MOD_INSTANCE_MANIFEST: usize = 9136;
const MOD_INSTANCE_LANGUAGE_DATA: usize = 9160;
const MOD_INSTANCE_HAS_BEEN_ACTIVATED: usize = 224;
const MOD_LOADING_ACP: usize = 48;
const LEVEL_PATH: usize = 355;
const LEVEL_TITLE: usize = 33;
const LEVEL_ID: usize = 0;
const LEVEL_THUMBNAIL: usize = 98;
const LEVEL_SUPPORTS_ONLINE: usize = 613;
const LEVEL_REQUIRES_ONLINE: usize = 614;
const LEVEL_COMPLETION_OPTIONAL: usize = 612;
const LEVEL_PARAMETER: usize = 616;
const SESSION_CONTRACT_NETWORK_VERSION: usize = 0;
const SESSION_CONTRACT_SAVE_VERSION: usize = 32;
const SESSION_CONTRACT_FEATURE: usize = 64;
const ONLINE_ADAPTER_MOD_ID: usize = 0;
const ONLINE_ADAPTER_VERSION: usize = 32;
const SESSION_CONTRACT_ADAPTERS: usize = 96;
const ONLINE_ADAPTER_HOST_LEVEL_HOOKS: usize = 64;
const SESSION_CONTRACT_RULES: usize = 144;
const LOBBY_SETTING_KEY: usize = 0;
const LOBBY_SETTING_LABEL: usize = 32;
const LOBBY_SETTING_PATH: usize = 240;
const LOBBY_SETTING_TRAIT: usize = 272;
const LOBBY_SETTING_DESCRIPTION: usize = 64;
const LOBBY_SETTING_MODES: usize = 96;
const LOBBY_SETTING_DEPENDS_ON: usize = 128;
const LOBBY_SETTING_PLACEMENT: usize = 160;
const PAIR_SECOND_2: usize = 8;
const LOBBY_SETTING_LIVE: usize = 232;
const LOBBY_SETTING_DEFAULT_VALUE: usize = 224;
const LOBBY_SETTING_CHOICES: usize = 192;
const LOBBY_SETTING_ALL_MODE_CHOICES: usize = 216;
const LOBBY_SETTING_EVEN_TEAM_DEFAULT: usize = 228;
const SESSION_CONTRACT_LOBBY_SETTINGS: usize = 120;
const PATH_VALID: usize = 4104;
const MENU_ITEM_TITLE: usize = 0;
const MENU_ITEM_CATEGORY: usize = 65;
const MENU_ITEM_THUMBNAIL: usize = 355;
const MENU_ITEM_PATH: usize = 98;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_TITLE: usize = 65;
const CAMPAIGN_THUMBNAIL: usize = 130;
const CAMPAIGN_MENU_SCRIPT: usize = 387;
const CAMPAIGN_SUPPORTS_ONLINE: usize = 1160;
const CAMPAIGN_REQUIRES_ONLINE: usize = 1161;
const CAMPAIGN_MAIN_SCRIPT: usize = 644;
const CAMPAIGN_PARAMETER: usize = 952;
const CAMPAIGN_LEVELS: usize = 928;
const ATTRIBUTE_ID: usize = 0;
const ATTRIBUTE_VALUE: usize = 33;
const CAMPAIGN_ATTRIBUTES: usize = 904;
const MOD_INSTANCE_NEEDS_RESTART: usize = 210;
const MOD_ID_ID: usize = 0;
const MOD_INSTANCE_SUPPORTS_ONLINE: usize = 211;
const MOD_DEPENDENCY_ID: usize = 0;
const MOD_DEPENDENCY_VERSIONS: usize = 32;
const ITEM_TITLE: usize = 0;
const ITEM_CATEGORY: usize = 129;
const ITEM_PATH: usize = 258;
const ITEM_THUMBNAIL: usize = 515;
const POSE_NAME: usize = 0;
const POSE_COMMAND: usize = 33;
const POSE_PATH: usize = 66;
const LANGUAGE_DATA_LANGUAGE: usize = 0;
const LANGUAGE_DATA_LOCAL_LANGUAGE: usize = 32;
const LANGUAGE_DATA_PER_LEVEL_DATA: usize = 64;
const LEVEL_LOCALIZATION_DATA_LOADING_SCREEN_TIP: usize = 32;
const LEVEL_LOCALIZATION_DATA_NAME: usize = 0;
const MOD_INSTANCE_EXPLICIT_VERSION_SUPPORT: usize = 212;
const MOD_INSTANCE_IS_CORE: usize = 208;
const MOD_INSTANCE_ACTIVATED: usize = 72;
const MOD_LOADING_MODS: usize = 0;
const MOD_LOADING_CALLBACKS: usize = 24;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_3: usize = 32;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_4: usize = 32;
const MOD_SOURCE_LOCAL_MOD_FOLDER: u32 = 1u32;
const MOD_SOURCE_STEAMWORKS: u32 = 2u32;
const INFO: u32 = 4u32;
const ERROR: u32 = 16u32;
const K_ABS_PATH: u32 = 8u32;
const WARNING: u32 = 8u32;
const K_ANY_PATH: u32 = 31u32;
const MOD_SOURCE_UNKNOWN: u32 = 0u32;
const K_MOD_PATHS: u32 = 4u32;
const K_VOTE_UNKNOWN: u32 = 0u32;

// ModValidityString
pub(crate) unsafe extern "C" fn mod_validity_string(value: Ptr) -> Ptr {
    unsafe {
        if test_mask(ffi::global_k_validity_valid(), value) {
            return c_text(c"kValidityValid");
        }
        if test_mask(ffi::global_k_validity_broken_xml(), value) {
            return c_text(c"kValidityBrokenXml");
        }
        if test_mask(ffi::global_k_validity_invalid_version(), value) {
            return c_text(c"kValidityInvalidVersion");
        }
        if test_mask(ffi::global_k_validity_missing_read_rights(), value) {
            return c_text(c"kValidityMissingReadRights");
        }
        if test_mask(ffi::global_k_validity_missing_xml(), value) {
            return c_text(c"kValidityMissingXml");
        }
        if test_mask(ffi::global_k_validity_unloaded(), value) {
            return c_text(c"kValidityUnloaded");
        }
        if test_mask(
            ffi::global_k_validity_unsupported_overgrowth_version(),
            value,
        ) {
            return c_text(c"kValidityUnsupportedOvergrowthVersion");
        }
        if test_mask(ffi::global_k_validity_no_data_on_disk(), value) {
            return c_text(c"kValidityNoDataOnDisk");
        }
        if test_mask(ffi::global_k_validity_steamworks_error(), value) {
            return c_text(c"kValiditySteamworksError");
        }
        if test_mask(ffi::global_k_validity_not_installed(), value) {
            return c_text(c"kValidityNotInstalled");
        }
        if test_mask(ffi::global_k_validity_not_subscribed(), value) {
            return c_text(c"kValidityNotSubscribed");
        }
        if test_mask(ffi::global_k_validity_id_too_long(), value) {
            return c_text(c"kValidityIDTooLong");
        }
        if test_mask(ffi::global_k_validity_id_missing(), value) {
            return c_text(c"kValidityIDMissing");
        }
        if test_mask(ffi::global_k_validity_id_invalid(), value) {
            return c_text(c"kValidityIDInvalid");
        }
        if test_mask(ffi::global_k_validity_name_too_long(), value) {
            return c_text(c"kValidityNameTooLong");
        }
        if test_mask(ffi::global_k_validity_version_too_long(), value) {
            return c_text(c"kValidityVersionTooLong");
        }
        if test_mask(ffi::global_k_validity_author_too_long(), value) {
            return c_text(c"kValidityAuthorTooLong");
        }
        if test_mask(ffi::global_k_validity_description_too_long(), value) {
            return c_text(c"kValidityDescriptionTooLong");
        }
        if test_mask(ffi::global_k_validity_thumbnail_max_length(), value) {
            return c_text(c"kValidityThumbnailMaxLength");
        }
        if test_mask(ffi::global_k_validity_tags_list_too_long(), value) {
            return c_text(c"kValidityTagsListTooLong");
        }
        if test_mask(ffi::global_k_validity_menu_item_title_too_long(), value) {
            return c_text(c"kValidityMenuItemTitleTooLong");
        }
        if test_mask(ffi::global_k_validity_menu_item_title_missing(), value) {
            return c_text(c"kValidityMenuItemTitleMissing");
        }
        if test_mask(ffi::global_k_validity_menu_item_category_too_long(), value) {
            return c_text(c"kValidityMenuItemCategoryTooLong");
        }
        if test_mask(ffi::global_k_validity_menu_item_category_missing(), value) {
            return c_text(c"kValidityMenuItemCategoryMissing");
        }
        if test_mask(ffi::global_k_validity_menu_item_path_too_long(), value) {
            return c_text(c"kValidityMenuItemPathTooLong");
        }
        if test_mask(ffi::global_k_validity_menu_item_path_missing(), value) {
            return c_text(c"kValidityMenuItemPathMissing");
        }
        if test_mask(ffi::global_k_validity_menu_item_path_invalid(), value) {
            return c_text(c"kValidityMenuItemPathInvalid");
        }
        if test_mask(ffi::global_k_validity_invalid_tag(), value) {
            return c_text(c"kValidityInvalidTag");
        }
        if test_mask(ffi::global_k_validity_id_collision(), value) {
            return c_text(c"kValidityIDCollision");
        }
        if test_mask(ffi::global_k_validity_active_mod_collision(), value) {
            return c_text(c"kValidityActiveModCollision");
        }
        if test_mask(ffi::global_k_validity_missing_name(), value) {
            return c_text(c"kValidityMissingName");
        }
        if test_mask(ffi::global_k_validity_missing_author(), value) {
            return c_text(c"kValidityMissingAuthor");
        }
        if test_mask(ffi::global_k_validity_missing_description(), value) {
            return c_text(c"kValidityMissingDescription");
        }
        if test_mask(ffi::global_k_validity_missing_thumbnail(), value) {
            return c_text(c"kValidityMissingThumbnail");
        }
        if test_mask(ffi::global_k_validity_missing_thumbnail_file(), value) {
            return c_text(c"kValidityMissingThumbnailFile");
        }
        if test_mask(ffi::global_k_validity_missing_version(), value) {
            return c_text(c"kValidityMissingVersion");
        }
        if test_mask(ffi::global_k_validity_campaign_title_too_long(), value) {
            return c_text(c"kValidityCampaignTitleTooLong");
        }
        if test_mask(ffi::global_k_validity_campaign_title_missing(), value) {
            return c_text(c"kValidityCampaignTitleMissing");
        }
        if test_mask(ffi::global_k_validity_campaign_type_too_long(), value) {
            return c_text(c"kValidityCampaignTypeTooLong");
        }
        if test_mask(ffi::global_k_validity_campaign_type_missing(), value) {
            return c_text(c"kValidityCampaignTypeMissing");
        }
        if test_mask(
            ffi::global_k_validity_campaign_is_linear_invalid_enum(),
            value,
        ) {
            return c_text(c"kValidityCampaignIsLinearInvalidEnum");
        }
        if test_mask(ffi::global_k_validity_level_title_too_long(), value) {
            return c_text(c"kValidityLevelTitleTooLong");
        }
        if test_mask(ffi::global_k_validity_level_title_missing(), value) {
            return c_text(c"kValidityLevelTitleMissing");
        }
        if test_mask(ffi::global_k_validity_level_path_too_long(), value) {
            return c_text(c"kValidityLevelPathTooLong");
        }
        if test_mask(ffi::global_k_validity_level_path_missing(), value) {
            return c_text(c"kValidityLevelPathMissing");
        }
        if test_mask(ffi::global_k_validity_level_path_invalid(), value) {
            return c_text(c"kValidityLevelPathInvalid");
        }
        if test_mask(ffi::global_k_validity_level_thumbnail_too_long(), value) {
            return c_text(c"kValidityLevelThumbnailTooLong");
        }
        if test_mask(ffi::global_k_validity_level_thumbnail_missing(), value) {
            return c_text(c"kValidityLevelThumbnailMissing");
        }
        if test_mask(ffi::global_k_validity_level_thumbnail_invalid(), value) {
            return c_text(c"kValidityLevelThumbnailInvalid");
        }
        if test_mask(ffi::global_k_validity_invalid_preview_image(), value) {
            return c_text(c"kValidityInvalidPreviewImage");
        }
        if test_mask(ffi::global_k_validity_invalid_supported_version(), value) {
            return c_text(c"kValidityInvalidSupportedVersion");
        }
        if test_mask(ffi::global_k_validity_invalid_level_hook_file(), value) {
            return c_text(c"kValidityInvalidLevelHookFile");
        }
        if test_mask(ffi::global_k_validity_invalid_need_restart(), value) {
            return c_text(c"kValidityInvalidNeedRestart");
        }
        if test_mask(ffi::global_k_validity_item_title_too_long(), value) {
            return c_text(c"kValidityItemTitleTooLong");
        }
        if test_mask(ffi::global_k_validity_item_title_missing(), value) {
            return c_text(c"kValidityItemTitleMissing");
        }
        if test_mask(ffi::global_k_validity_item_category_too_long(), value) {
            return c_text(c"kValidityItemCategoryTooLong");
        }
        if test_mask(ffi::global_k_validity_item_category_missing(), value) {
            return c_text(c"kValidityItemCategoryMissing");
        }
        if test_mask(ffi::global_k_validity_item_path_too_long(), value) {
            return c_text(c"kValidityItemPathTooLong");
        }
        if test_mask(ffi::global_k_validity_item_path_missing(), value) {
            return c_text(c"kValidityItemPathMissing");
        }
        if test_mask(ffi::global_k_validity_item_path_file_missing(), value) {
            return c_text(c"kValidityItemPathFileMissing");
        }
        if test_mask(ffi::global_k_validity_item_thumbnail_too_long(), value) {
            return c_text(c"kValidityItemThumbnailTooLong");
        }
        if test_mask(ffi::global_k_validity_item_thumbnail_missing(), value) {
            return c_text(c"kValidityItemThumbnailMissing");
        }
        if test_mask(ffi::global_k_validity_item_thumbnail_file_missing(), value) {
            return c_text(c"kValidityItemThumbnailFileMissing");
        }
        if test_mask(ffi::global_k_validity_category_too_long(), value) {
            return c_text(c"kValidityCategoryTooLong");
        }
        if test_mask(ffi::global_k_validity_category_missing(), value) {
            return c_text(c"kValidityCategoryMissing");
        }
        if test_mask(ffi::global_k_validity_campaign_thumbnail_missing(), value) {
            return c_text(c"kValidityCampaignThumbnailMissing");
        }
        if test_mask(ffi::global_k_validity_campaign_thumbnail_too_long(), value) {
            return c_text(c"kValidityCampaignThumbnailTooLong");
        }
        if test_mask(ffi::global_k_validity_campaign_thumbnail_invalid(), value) {
            return c_text(c"kValidityCampaignThumbnailInvalid");
        }
        if test_mask(ffi::global_k_validity_menu_item_thumbnail_too_long(), value) {
            return c_text(c"kValidityMenuItemThumbnailTooLong");
        }
        if test_mask(ffi::global_k_validity_menu_item_thumbnail_invalid(), value) {
            return c_text(c"kValidityMenuItemThumbnailInvalid");
        }
        if test_mask(ffi::global_k_validity_campaign_menu_music_too_long(), value) {
            return c_text(c"kValidityCampaignMenuMusicTooLong");
        }
        if test_mask(ffi::global_k_validity_campaign_menu_music_missing(), value) {
            return c_text(c"kValidityCampaignMenuMusicMissing");
        }
        if test_mask(
            ffi::global_k_validity_campaign_menu_script_too_long(),
            value,
        ) {
            return c_text(c"kValidityCampaignMenuScriptTooLong");
        }
        if test_mask(ffi::global_k_validity_main_script_too_long(), value) {
            return c_text(c"kValidityMainScriptTooLong");
        }
        if test_mask(ffi::global_k_validity_attribute_id_too_long(), value) {
            return c_text(c"kValidityAttributeIdTooLong");
        }
        if test_mask(ffi::global_k_validity_attribute_id_invalid(), value) {
            return c_text(c"kValidityAttributeIdInvalid");
        }
        if test_mask(ffi::global_k_validity_attribute_value_too_long(), value) {
            return c_text(c"kValidityAttributeValueTooLong");
        }
        if test_mask(ffi::global_k_validity_attribute_value_invalid(), value) {
            return c_text(c"kValidityAttributeValueInvalid");
        }
        if test_mask(ffi::global_k_validity_level_id_too_long(), value) {
            return c_text(c"kValidityLevelIdTooLong");
        }
        if test_mask(ffi::global_k_validity_campaign_id_too_long(), value) {
            return c_text(c"kValidityCampaignIDTooLong");
        }
        if test_mask(ffi::global_k_validity_campaign_id_missing(), value) {
            return c_text(c"kValidityCampaignIDMissing");
        }
        if test_mask(
            ffi::global_k_validity_level_parameter_name_too_long(),
            value,
        ) {
            return c_text(c"kValidityLevelParameterNameTooLong");
        }
        if test_mask(ffi::global_k_validity_level_parameter_name_missing(), value) {
            return c_text(c"kValidityLevelParameterNameMissing");
        }
        if test_mask(
            ffi::global_k_validity_level_parameter_value_too_long(),
            value,
        ) {
            return c_text(c"kValidityLevelParameterValueTooLong");
        }
        if test_mask(
            ffi::global_k_validity_level_parameter_value_missing(),
            value,
        ) {
            return c_text(c"kValidityLevelParameterValueMissing");
        }
        if test_mask(
            ffi::global_k_validity_level_parameter_type_too_long(),
            value,
        ) {
            return c_text(c"kValidityLevelParameterTypeTooLong");
        }
        c_text(c"UNKNOWN")
    }
}

// ModInstance::Parameter::Parameter
pub(crate) unsafe extern "C" fn initialize_parameter_parameter(this: Ptr) {
    unsafe {
        ffi::init_fixed_string(this.add(PARAMETER_NAME));
        ffi::init_fixed_string_2(this.add(PARAMETER_TYPE), c_text(c"empty"));
        ffi::init_fixed_string_3(this.add(PARAMETER_VALUE));
        ffi::init_vector(this.add(PARAMETER_PARAMETERS));
    }
}

// ModInstance::ModInstance
pub(crate) unsafe fn initialize_mod_instance_mod_instance(this: Ptr, path: Ptr) {
    unsafe {
        lifetime::initialize_instance(this);
        ffi::basic_string_assign(this.add(MOD_INSTANCE_PATH), path);
        *this.add(MOD_INSTANCE_HAS_BEEN_ACTIVATED).cast::<bool>() = false;
        ffi::mod_instance_reload(this);
    }
}

// ModInstance::Level::AssetPath
pub(crate) unsafe extern "C" fn level_asset_path(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file = file_storage.create(|dst| {
            ffi::fixed_string_str(dst, this.add(LEVEL_PATH));
        });
        (if ffi::basic_string_compare(file, 0i32 as u64, 12i32 as u64, c_text(c"Data/Levels/"))
            == 0i32
        {
            ffi::init_basic_string_2(output, file)
        } else {
            ffi::std_add(output, c_text(c"Data/Levels/"), file)
        });
        output
    }
}

// ModInstance::ParseLevel
pub(crate) unsafe extern "C" fn mod_instance_parse_level(
    this: Ptr,
    level: Ptr,
    p_elem_level: Ptr,
    fallback_id: u32,
) {
    unsafe {
        let mut err: i32 = ffi::fixed_string_set(
            level.add(LEVEL_TITLE),
            ffi::ti_xml_element_attribute(p_elem_level, c_text(c"title")),
        );
        if err == 1i32 {
            loop {
                {
                    let v: Ptr = p_elem_level;
                    if !v.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 534)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_title_too_long(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 534)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_title_too_long(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_level_title_too_long(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if err == 2i32 {
                loop {
                    {
                        let v_2: Ptr = p_elem_level;
                        if !v_2.is_null() {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 536)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_level_title_missing(),
                                    ))
                                    .bytes(b" on row ")
                                    .number((ffi::ti_xml_base_row(v_2)) as i32)
                                    .newline();
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 536)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_level_title_missing(),
                                    ))
                                    .newline();
                            }
                        }
                        append_mask(
                            this.add(MOD_INSTANCE_VALID),
                            ffi::global_k_validity_level_title_missing(),
                        );
                    }
                    if !false {
                        break;
                    }
                }
            }
        }
        err = ffi::fixed_string_set_2(
            level.add(LEVEL_ID),
            ffi::ti_xml_element_attribute(p_elem_level, c_text(c"id")),
        );
        if err == 1i32 {
            loop {
                {
                    let v_3: Ptr = p_elem_level;
                    if !v_3.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 541)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_id_too_long(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v_3)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 541)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_id_too_long(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_level_id_too_long(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if err == 2i32 {
                let temp_2_storage = std::pin::pin!(Storage::<33>::new(None));
                let temp_2 = temp_2_storage.zeroed();
                ffi::format_string(temp_2, 33u64 as i32, c_text(c"%u"), fallback_id);
                *(array_element::<1>(temp_2, 33u64.wrapping_sub(1i32 as u64) as isize))
                    .cast::<i8>() = 0i8;
                ffi::fixed_string_set_2(level.add(LEVEL_ID), temp_2);
            }
        }
        err = ffi::fixed_string_set_3(
            level.add(LEVEL_THUMBNAIL),
            ffi::ti_xml_element_attribute(p_elem_level, c_text(c"thumbnail")),
        );
        if err == 1i32 {
            loop {
                {
                    let v_4: Ptr = p_elem_level;
                    if !v_4.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 551)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_thumbnail_too_long(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v_4)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 551)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_thumbnail_too_long(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_level_thumbnail_too_long(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if err == 2i32 {
                ffi::fixed_string_set_3(
                    level.add(LEVEL_THUMBNAIL),
                    c_text(c"Images/thumb_fallback.png"),
                );
            } else {
                if ffi::strmtch(
                    ffi::fixed_string_as_const_char_2(level.add(LEVEL_THUMBNAIL)),
                    c_text(c""),
                ) {
                    ffi::fixed_string_set_3(
                        level.add(LEVEL_THUMBNAIL),
                        c_text(c"Images/thumb_fallback.png"),
                    );
                }
            }
        }
        let supports_online: Ptr =
            ffi::ti_xml_element_attribute(p_elem_level, c_text(c"supports_online"));
        *level.add(LEVEL_SUPPORTS_ONLINE).cast::<bool>() = false;
        if supports_online != NULL {
            if ffi::strcmp(supports_online, c_text(c"true")) == 0i32 {
                *level.add(LEVEL_SUPPORTS_ONLINE).cast::<bool>() = true;
            }
        }
        let requires_online: Ptr =
            ffi::ti_xml_element_attribute(p_elem_level, c_text(c"requires_online"));
        *level.add(LEVEL_REQUIRES_ONLINE).cast::<bool>() = false;
        if requires_online != NULL {
            if ffi::strcmp(requires_online, c_text(c"true")) == 0i32 {
                *level.add(LEVEL_REQUIRES_ONLINE).cast::<bool>() = true;
            }
        }
        let optional: Ptr =
            ffi::ti_xml_element_attribute(p_elem_level, c_text(c"completion_optional"));
        *level.add(LEVEL_COMPLETION_OPTIONAL).cast::<bool>() = false;
        if optional != NULL {
            if ffi::strcmp(optional, c_text(c"true")) == 0i32 {
                *level.add(LEVEL_COMPLETION_OPTIONAL).cast::<bool>() = true;
            } else {
                if ffi::strcmp(optional, c_text(c"false")) != 0i32 {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 584)
                            .bytes(b"Error when parsing ")
                            .text(this.add(MOD_INSTANCE_PATH))
                            .bytes(b"/mod.xml: invalid completion_optional value (can only be true/false)")
                            .newline();
                    }
                    loop {
                        {
                            let v_5: Ptr = NULL;
                            if !v_5.is_null() {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 585)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_broken_xml(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_5)) as i32)
                                        .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 585)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_broken_xml(),
                                        ))
                                        .newline();
                                }
                            }
                            append_mask(
                                this.add(MOD_INSTANCE_VALID),
                                ffi::global_k_validity_broken_xml(),
                            );
                        }
                        if !false {
                            break;
                        }
                    }
                }
            }
        }
        if !(ffi::ti_xml_element_attribute(p_elem_level, c_text(c"path"))).is_null() {
            err = ffi::fixed_string_set_3(
                level.add(LEVEL_PATH),
                ffi::ti_xml_element_attribute(p_elem_level, c_text(c"path")),
            );
            if err == 1i32 {
                loop {
                    {
                        let v_6: Ptr = p_elem_level;
                        if !v_6.is_null() {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 592)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_level_path_too_long(),
                                    ))
                                    .bytes(b" on row ")
                                    .number((ffi::ti_xml_base_row(v_6)) as i32)
                                    .newline();
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 592)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_level_path_too_long(),
                                    ))
                                    .newline();
                            }
                        }
                        append_mask(
                            this.add(MOD_INSTANCE_VALID),
                            ffi::global_k_validity_level_path_too_long(),
                        );
                    }
                    if !false {
                        break;
                    }
                }
            } else {
                if err == 2i32 {
                    loop {
                        {
                            let v_7: Ptr = p_elem_level;
                            if !v_7.is_null() {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 594)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_path_missing(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_7)) as i32)
                                        .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 594)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_path_missing(),
                                        ))
                                        .newline();
                                }
                            }
                            append_mask(
                                this.add(MOD_INSTANCE_VALID),
                                ffi::global_k_validity_level_path_missing(),
                            );
                        }
                        if !false {
                            break;
                        }
                    }
                }
            }
            let p_elem_parameter: Ptr =
                ffi::ti_xml_node_first_child_element(p_elem_level, c_text(c"Parameter"));
            if !p_elem_parameter.is_null() {
                ffi::mod_instance_parse_parameter(
                    this,
                    level.add(LEVEL_PARAMETER),
                    p_elem_parameter,
                    c_text(c""),
                );
            } else {
                ffi::fixed_string_set_4(
                    level.add(LEVEL_PARAMETER).add(PARAMETER_TYPE),
                    c_text(c"empty"),
                );
            }
        } else {
            err = ffi::fixed_string_set_3(
                level.add(LEVEL_PATH),
                ffi::ti_xml_element_get_text(p_elem_level),
            );
            if err == 1i32 {
                loop {
                    {
                        let v_8: Ptr = p_elem_level;
                        if !v_8.is_null() {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 608)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_level_path_too_long(),
                                    ))
                                    .bytes(b" on row ")
                                    .number((ffi::ti_xml_base_row(v_8)) as i32)
                                    .newline();
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 608)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_level_path_too_long(),
                                    ))
                                    .newline();
                            }
                        }
                        append_mask(
                            this.add(MOD_INSTANCE_VALID),
                            ffi::global_k_validity_level_path_too_long(),
                        );
                    }
                    if !false {
                        break;
                    }
                }
            } else {
                if err == 2i32 {
                    loop {
                        {
                            let v_9: Ptr = p_elem_level;
                            if !v_9.is_null() {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 610)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_path_missing(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_9)) as i32)
                                        .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 610)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_path_missing(),
                                        ))
                                        .newline();
                                }
                            }
                            append_mask(
                                this.add(MOD_INSTANCE_VALID),
                                ffi::global_k_validity_level_path_missing(),
                            );
                        }
                        if !false {
                            break;
                        }
                    }
                }
            }
            ffi::fixed_string_set_4(
                level.add(LEVEL_PARAMETER).add(PARAMETER_TYPE),
                c_text(c"empty"),
            );
        }
    }
}

// ModInstance::ParseParameter
pub(crate) unsafe extern "C" fn mod_instance_parse_parameter(
    this: Ptr,
    parameter: Ptr,
    p_elem_parameter: Ptr,
    parent_type: Ptr,
) {
    unsafe {
        let mut err: i32 = ffi::fixed_string_set_4(
            parameter.add(PARAMETER_TYPE),
            ffi::ti_xml_element_attribute(p_elem_parameter, c_text(c"type")),
        );
        if err == 1i32 {
            loop {
                {
                    let v: Ptr = p_elem_parameter;
                    if !v.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 622)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_parameter_type_too_long(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 622)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_parameter_type_too_long(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_level_parameter_type_too_long(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if err == 2i32 {
                ffi::fixed_string_set_4(parameter.add(PARAMETER_TYPE), c_text(c"string"));
            } else {
                if ffi::strmtch(
                    ffi::fixed_string_as_const_char_3(parameter.add(PARAMETER_TYPE)),
                    c_text(c""),
                ) {
                    ffi::fixed_string_set_4(parameter.add(PARAMETER_TYPE), c_text(c"string"));
                }
            }
        }
        err = ffi::fixed_string_set_2(
            parameter.add(PARAMETER_NAME),
            ffi::ti_xml_element_attribute(p_elem_parameter, c_text(c"name")),
        );
        if err == 1i32 {
            loop {
                {
                    let v_2: Ptr = p_elem_parameter;
                    if !v_2.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 631)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_parameter_name_too_long(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v_2)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 631)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_parameter_name_too_long(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_level_parameter_name_too_long(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if err == 2i32 {
                if (ffi::strmtch(parent_type, c_text(c"array")) as i32) == (false as i32) {
                    loop {
                        {
                            let v_3: Ptr = p_elem_parameter;
                            if !v_3.is_null() {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 634)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_parameter_name_missing(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_3)) as i32)
                                        .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 634)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_parameter_name_missing(),
                                        ))
                                        .newline();
                                }
                            }
                            append_mask(
                                this.add(MOD_INSTANCE_VALID),
                                ffi::global_k_validity_level_parameter_name_missing(),
                            );
                        }
                        if !false {
                            break;
                        }
                    }
                }
            }
        }
        err = ffi::fixed_string_set_5(
            parameter.add(PARAMETER_VALUE),
            ffi::ti_xml_element_attribute(p_elem_parameter, c_text(c"value")),
        );
        if err == 1i32 {
            loop {
                {
                    let v_4: Ptr = p_elem_parameter;
                    if !v_4.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 640)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_parameter_value_too_long(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v_4)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 640)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_level_parameter_value_too_long(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_level_parameter_value_too_long(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if err == 2i32 {
                if ((ffi::strmtch(
                    ffi::fixed_string_as_const_char_3(parameter.add(PARAMETER_TYPE)),
                    c_text(c"array"),
                ) as i32)
                    == (false as i32))
                    && ((ffi::strmtch(
                        ffi::fixed_string_as_const_char_3(parameter.add(PARAMETER_TYPE)),
                        c_text(c"table"),
                    ) as i32)
                        == (false as i32))
                {
                    loop {
                        {
                            let v_5: Ptr = p_elem_parameter;
                            if !v_5.is_null() {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 643)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_parameter_value_missing(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_5)) as i32)
                                        .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 643)
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_level_parameter_value_missing(),
                                        ))
                                        .newline();
                                }
                            }
                            append_mask(
                                this.add(MOD_INSTANCE_VALID),
                                ffi::global_k_validity_level_parameter_value_missing(),
                            );
                        }
                        if !false {
                            break;
                        }
                    }
                }
            }
        }
        let mut p_elem_parameter_sub: Ptr =
            ffi::ti_xml_node_first_child_element(p_elem_parameter, c_text(c"Parameter"));
        while !p_elem_parameter_sub.is_null() {
            ffi::vector_resize(
                parameter.add(PARAMETER_PARAMETERS),
                (view::elements::<208>(parameter.add(PARAMETER_PARAMETERS)).len())
                    .wrapping_add(1i32 as u64),
            );
            ffi::mod_instance_parse_parameter(
                this,
                view::elements::<208>(parameter.add(PARAMETER_PARAMETERS)).get(
                    (view::elements::<208>(parameter.add(PARAMETER_PARAMETERS)).len())
                        .wrapping_sub(1i32 as u64),
                ),
                p_elem_parameter_sub,
                ffi::fixed_string_as_const_char_3(parameter.add(PARAMETER_TYPE)),
            );
            p_elem_parameter_sub =
                ffi::ti_xml_node_next_sibling_element(p_elem_parameter_sub, c_text(c"Parameter"));
        }
    }
}

// (anonymous namespace)::SessionContractLocked
pub(crate) unsafe extern "C" fn anonymous_namespace_session_contract_locked(
    mod_value: Ptr,
) -> bool {
    unsafe {
        (ffi::online_is_active(ffi::online_instance()) || ffi::session_saves_loading())
            && ((!(view::characters(
                mod_value
                    .add(MOD_INSTANCE_SESSION)
                    .add(SESSION_CONTRACT_NETWORK_VERSION),
            )
            .is_empty())
                || !(view::characters(
                    mod_value
                        .add(MOD_INSTANCE_SESSION)
                        .add(SESSION_CONTRACT_SAVE_VERSION),
                )
                .is_empty()))
                || !(ffi::mod_loading_online_adapter_for(ffi::mod_loading_instance(), mod_value))
                    .is_null())
    }
}

// (anonymous namespace)::IsBundledMod
pub(crate) unsafe extern "C" fn anonymous_namespace_is_bundled_mod(path: Ptr) -> bool {
    unsafe {
        let bytes = crate::text::bytes(path);
        let delimiter = |&b: &u8| matches!(b, b'/' | b'\\');
        let Some(last) = bytes.iter().rposition(|b| !delimiter(b)) else {
            return false;
        };
        let start = bytes[..last]
            .iter()
            .rposition(delimiter)
            .map_or(0, |i| i + 1) as u64;
        let end = last as u64;
        let relative_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let relative = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            relative_storage.create(|dst| {
                ffi::assemble_path(
                    dst,
                    tmp.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Data/Mods"));
                    }),
                    tmp_2.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            path,
                            start,
                            (end.wrapping_add(1i32 as u64)).wrapping_sub(start),
                        );
                    }),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"mod.xml"));
                    }),
                );
            })
        };
        let manifest_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let manifest = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            manifest_storage.create(|dst| {
                ffi::assemble_path_2(
                    dst,
                    path,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"mod.xml"));
                    }),
                );
            })
        };
        {
            for root in &crate::internal::filesystem::mounts().data {
                {
                    let installed_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let installed = installed_storage.create(|dst| {
                        ffi::assemble_path_3(
                            dst,
                            root.path.as_ptr().cast_mut().cast(),
                            view::characters(relative).first,
                        );
                    });
                    if ffi::check_file_access(view::characters(installed).first)
                        && ffi::are_same(
                            view::characters(manifest).first,
                            view::characters(installed).first,
                        )
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
}

// ModInstance::Reload
pub(crate) unsafe extern "C" fn mod_instance_reload(this: Ptr) {
    unsafe {
        // Active peers and save restoration already agreed on this schema.
        if *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>()
            && ffi::anonymous_namespace_session_contract_locked(this)
        {
            return;
        }
        ffi::weapon_categories_invalidate();
        ffi::pv_p_rules_invalidate();
        ffi::mod_validity_assign(this.add(MOD_INSTANCE_VALID), ffi::global_k_validity_valid());
        let mut load_from_disk: bool = false;
        let mut enabled_by_default: bool = false;
        session::reset(this.add(MOD_INSTANCE_SESSION));
        ffi::fixed_string_set(this.add(MOD_INSTANCE_ID), c_text(c""));
        ffi::fixed_string_set_5(this.add(MOD_INSTANCE_NAME), c_text(c""));
        ffi::fixed_string_set(this.add(MOD_INSTANCE_CATEGORY), c_text(c""));
        ffi::fixed_string_set_2(this.add(MOD_INSTANCE_VERSION), c_text(c""));
        ffi::fixed_string_set_5(this.add(MOD_INSTANCE_AUTHOR), c_text(c""));
        ffi::fixed_string_set_6(this.add(MOD_INSTANCE_DESCRIPTION), c_text(c""));
        ffi::fixed_string_set_5(this.add(MOD_INSTANCE_THUMBNAIL), c_text(c""));
        ffi::vector_clear(this.add(MOD_INSTANCE_CAMPAIGNS));
        ffi::set_clear(this.add(MOD_INSTANCE_TAGS));
        ffi::vector_clear_2(this.add(MOD_INSTANCE_PREVIEW_IMAGES));
        ffi::vector_clear_2(this.add(MOD_INSTANCE_SUPPORTED_VERSIONS));
        ffi::vector_clear_2(this.add(MOD_INSTANCE_LEVEL_HOOK_FILES));
        ffi::vector_clear_3(this.add(MOD_INSTANCE_MOD_DEPENDENCIES));
        ffi::vector_clear_4(this.add(MOD_INSTANCE_MAIN_MENU_ITEMS));
        ffi::vector_clear_5(this.add(MOD_INSTANCE_ITEMS));
        ffi::vector_clear_6(this.add(MOD_INSTANCE_LEVELS));
        ffi::vector_clear_2(this.add(MOD_INSTANCE_INVALID_ITEM_PATHS));
        ffi::vector_clear_7(this.add(MOD_INSTANCE_POSES));
        ffi::vector_clear_2(this.add(MOD_INSTANCE_OVERLOAD_FILES));
        ffi::vector_clear_2(this.add(MOD_INSTANCE_MANIFEST));
        if (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
            == (MOD_SOURCE_STEAMWORKS as i32)
        {
            {
                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 860)
                    .bytes(b"Game was not compiled with Steamworks support.")
                    .newline();
            }
            loop {
                {
                    let v: Ptr = NULL;
                    if !v.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 861)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_steamworks_error(),
                                ))
                                .bytes(b" on row ")
                                .number((ffi::ti_xml_base_row(v)) as i32)
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 861)
                                .bytes(b"Error when parsing mod.xml for mod ")
                                .c_string(this.add(MOD_INSTANCE_ID))
                                .bytes(b" error ")
                                .c_string(ffi::mod_validity_string(
                                    ffi::global_k_validity_steamworks_error(),
                                ))
                                .newline();
                        }
                    }
                    append_mask(
                        this.add(MOD_INSTANCE_VALID),
                        ffi::global_k_validity_steamworks_error(),
                    );
                }
                if !false {
                    break;
                }
            }
        } else {
            if (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                == (MOD_SOURCE_LOCAL_MOD_FOLDER as i32)
            {
                load_from_disk = true;
            }
        }
        if load_from_disk {
            let modxmlpath_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let modxmlpath = modxmlpath_storage.create(|dst| {
                ffi::std_add_2(dst, this.add(MOD_INSTANCE_PATH), c_text(c"/mod.xml"));
            });
            ffi::generate_manifest(
                view::characters(this.add(MOD_INSTANCE_PATH)).first,
                this.add(MOD_INSTANCE_MANIFEST),
            );
            // We need to sort to allow intersectiontests
            {
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort(
                    tmp_7.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<32>(this.add(MOD_INSTANCE_MANIFEST)).first,
                        );
                    }),
                    tmp_8.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<32>(this.add(MOD_INSTANCE_MANIFEST)).last,
                        );
                    }),
                );
            }
            if ffi::file_exist(view::characters(modxmlpath).first) {
                let mut err: i32 = 0i32;
                if ffi::file_readable(view::characters(modxmlpath).first) {
                    let doc_storage =
                        std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
                    let doc = doc_storage.create(|dst| {
                        ffi::init_ti_xml_document(dst, view::characters(modxmlpath).first);
                    });
                    ffi::ti_xml_document_load_file(doc);
                    if ffi::ti_xml_document_error(doc) {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 883)
                                .bytes(b"Error when parsing ")
                                .text(this.add(MOD_INSTANCE_PATH))
                                .bytes(b"/mod.xml: ")
                                .c_string(ffi::ti_xml_document_error_desc(doc))
                                .newline();
                        }
                        loop {
                            {
                                let v_2: Ptr = NULL;
                                if !v_2.is_null() {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"modloading.cpp",
                                            884,
                                        )
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_broken_xml(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_2)) as i32)
                                        .newline();
                                    }
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"modloading.cpp",
                                            884,
                                        )
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_broken_xml(),
                                        ))
                                        .newline();
                                    }
                                }
                                append_mask(
                                    this.add(MOD_INSTANCE_VALID),
                                    ffi::global_k_validity_broken_xml(),
                                );
                            }
                            if !false {
                                break;
                            }
                        }
                    }
                    let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
                    let h_doc = h_doc_storage.create(|dst| {
                        ffi::init_ti_xml_handle(dst, doc);
                    });
                    let mut p_elem: Ptr = NULL;
                    let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                    let h_root = h_root_storage.create(|dst| {
                        ffi::init_ti_xml_handle(dst, NULL);
                    });
                    {
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        p_elem = ffi::ti_xml_handle_element(tmp_13.create(|dst| {
                            ffi::ti_xml_handle_first_child_element(dst, h_doc);
                        }));
                    }
                    if p_elem.is_null() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 893)
                                .bytes(b"Unable to load mod.xml ")
                                .text(modxmlpath)
                                .bytes(b" broken xml file.")
                                .newline();
                        }
                        loop {
                            {
                                let v_3: Ptr = NULL;
                                if !v_3.is_null() {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"modloading.cpp",
                                            894,
                                        )
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_broken_xml(),
                                        ))
                                        .bytes(b" on row ")
                                        .number((ffi::ti_xml_base_row(v_3)) as i32)
                                        .newline();
                                    }
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"modloading.cpp",
                                            894,
                                        )
                                        .bytes(b"Error when parsing mod.xml for mod ")
                                        .c_string(this.add(MOD_INSTANCE_ID))
                                        .bytes(b" error ")
                                        .c_string(ffi::mod_validity_string(
                                            ffi::global_k_validity_broken_xml(),
                                        ))
                                        .newline();
                                    }
                                }
                                append_mask(
                                    this.add(MOD_INSTANCE_VALID),
                                    ffi::global_k_validity_broken_xml(),
                                );
                            }
                            if !false {
                                break;
                            }
                        }
                    } else {
                        {
                            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_19.create(|dst| {
                                ffi::ti_xml_handle_assign(
                                    dst,
                                    h_root,
                                    tmp_18.create(|dst| {
                                        ffi::init_ti_xml_handle(dst, p_elem);
                                    }),
                                );
                            });
                        }
                        {
                            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_20.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Id"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set(
                                this.add(MOD_INSTANCE_ID),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_4: Ptr = p_elem;
                                        if !v_4.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    903,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_id_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_4)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    903,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_id_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_id_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_5: Ptr = p_elem;
                                            if !v_5.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        905,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_id_missing(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_5)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        905,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_id_missing(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_id_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                } else {
                                    if !identifier::id(
                                        std::ffi::CStr::from_ptr(this.add(MOD_INSTANCE_ID).cast())
                                            .to_bytes(),
                                    ) {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                907,
                                            )
                                            .bytes(b"Mod name: ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" is illegal, mod is invalid.")
                                            .newline();
                                        }
                                        loop {
                                            {
                                                let v_6: Ptr = p_elem;
                                                if !v_6.is_null() {
                                                    {
                                                        crate::logging::Line::new(
                                                            ERROR,
                                                            b"__",
                                                            b"modloading.cpp",
                                                            908,
                                                        )
                                                        .bytes(
                                                            b"Error when parsing mod.xml for mod ",
                                                        )
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(
                                                            ffi::global_k_validity_id_invalid(),
                                                        ))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_6)) as i32)
                                                        .newline();
                                                    }
                                                } else {
                                                    {
                                                        crate::logging::Line::new(
                                                            ERROR,
                                                            b"__",
                                                            b"modloading.cpp",
                                                            908,
                                                        )
                                                        .bytes(
                                                            b"Error when parsing mod.xml for mod ",
                                                        )
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(
                                                            ffi::global_k_validity_id_invalid(),
                                                        ))
                                                        .newline();
                                                    }
                                                }
                                                append_mask(
                                                    this.add(MOD_INSTANCE_VALID),
                                                    ffi::global_k_validity_id_invalid(),
                                                );
                                            }
                                            if !false {
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_7: Ptr = p_elem;
                                    if !v_7.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                911,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_id_missing(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_7)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                911,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_id_missing(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_id_missing(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_34 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_34.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Name"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set_5(
                                this.add(MOD_INSTANCE_NAME),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_8: Ptr = p_elem;
                                        if !v_8.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    921,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_name_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_8)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    921,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_name_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_name_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_9: Ptr = p_elem;
                                            if !v_9.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        923,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_name(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_9)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        923,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_name(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_missing_name(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_10: Ptr = p_elem;
                                    if !v_10.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                926,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_name(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_10)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                926,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_name(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_missing_name(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_45.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Category"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set(
                                this.add(MOD_INSTANCE_CATEGORY),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_11: Ptr = p_elem;
                                        if !v_11.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    936,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_category_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_11)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    936,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_category_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_category_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_12: Ptr = p_elem;
                                            if !v_12.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        938,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_category_missing(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_12)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        938,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_category_missing(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_category_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_13: Ptr = p_elem;
                                    if !v_13.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                941,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_category_missing(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_13)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                941,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_category_missing(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_category_missing(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_56 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_56.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Author"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set_5(
                                this.add(MOD_INSTANCE_AUTHOR),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_14: Ptr = p_elem;
                                        if !v_14.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    948,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_author_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_14)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    948,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_author_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_author_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_15: Ptr = p_elem;
                                            if !v_15.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        950,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_author(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_15)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        950,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_author(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_missing_author(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_16: Ptr = p_elem;
                                    if !v_16.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                953,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_author(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_16)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                953,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_author(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_missing_author(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_66 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_66.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Description"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set_6(
                                this.add(MOD_INSTANCE_DESCRIPTION),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_17: Ptr = p_elem;
                                        if !v_17.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    962,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_description_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_17)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    962,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_description_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_description_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_18: Ptr = p_elem;
                                            if !v_18.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        964,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_description(
                                                        ),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_18)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        964,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_description(
                                                        ),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_missing_description(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_19: Ptr = p_elem;
                                    if !v_19.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                967,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_description(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_19)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                967,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_description(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_missing_description(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_76 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_76.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Version"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set_2(
                                this.add(MOD_INSTANCE_VERSION),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_20: Ptr = p_elem;
                                        if !v_20.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    975,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_version_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_20)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    975,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_version_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_version_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_21: Ptr = p_elem;
                                            if !v_21.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        977,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_version(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_21)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        977,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_version(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_missing_version(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                } else {
                                    if !identifier::version(
                                        std::ffi::CStr::from_ptr(
                                            this.add(MOD_INSTANCE_VERSION).cast(),
                                        )
                                        .to_bytes(),
                                    ) {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                979,
                                            )
                                            .bytes(b"Mod version: ")
                                            .c_string(this.add(MOD_INSTANCE_VERSION))
                                            .bytes(b" is illegal, mod is invalid")
                                            .newline();
                                        }
                                        loop {
                                            {
                                                let v_22: Ptr = p_elem;
                                                if !v_22.is_null() {
                                                    {
                                                        crate::logging::Line::new(
                                                            ERROR,
                                                            b"__",
                                                            b"modloading.cpp",
                                                            980,
                                                        )
                                                        .bytes(
                                                            b"Error when parsing mod.xml for mod ",
                                                        )
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(
                                                            ffi::global_k_validity_invalid_version(
                                                            ),
                                                        ))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_22)) as i32)
                                                        .newline();
                                                    }
                                                } else {
                                                    {
                                                        crate::logging::Line::new(
                                                            ERROR,
                                                            b"__",
                                                            b"modloading.cpp",
                                                            980,
                                                        )
                                                        .bytes(
                                                            b"Error when parsing mod.xml for mod ",
                                                        )
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(
                                                            ffi::global_k_validity_invalid_version(
                                                            ),
                                                        ))
                                                        .newline();
                                                    }
                                                }
                                                append_mask(
                                                    this.add(MOD_INSTANCE_VALID),
                                                    ffi::global_k_validity_invalid_version(),
                                                );
                                            }
                                            if !false {
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_23: Ptr = p_elem;
                                    if !v_23.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                983,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_version(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_23)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                983,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_version(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_missing_version(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_90 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_90.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Thumbnail"));
                            }));
                        }
                        if !p_elem.is_null() {
                            err = ffi::fixed_string_set_5(
                                this.add(MOD_INSTANCE_THUMBNAIL),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_24: Ptr = p_elem;
                                        if !v_24.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    990,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_thumbnail_max_length(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_24)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    990,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_thumbnail_max_length(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_thumbnail_max_length(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_25: Ptr = p_elem;
                                            if !v_25.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        992,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_thumbnail(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_25)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        992,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_missing_thumbnail(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_missing_thumbnail(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                } else {
                                    let mut thumbpath_storage =
                                        Box::pin(Storage::<4108>::new(None));
                                    let thumbpath_storage = thumbpath_storage.as_mut();
                                    let thumbpath = {
                                        let tmp_97 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        thumbpath_storage.create(|dst| {
                                            ffi::find_file_path(
                                                dst,
                                                view::characters(tmp_97.create(|dst| {
                                                    ffi::assemble_path_3(
                                                        dst,
                                                        view::characters(
                                                            this.add(MOD_INSTANCE_PATH),
                                                        )
                                                        .first,
                                                        ffi::fixed_string_c_str(
                                                            this.add(MOD_INSTANCE_THUMBNAIL),
                                                        ),
                                                    );
                                                }))
                                                .first,
                                                K_ABS_PATH as i32,
                                                true,
                                            );
                                        })
                                    };
                                    if (*thumbpath.add(PATH_VALID).cast::<bool>() as i32)
                                        == (false as i32)
                                    {
                                        loop {
                                            {
                                                let v_26: Ptr = p_elem;
                                                if !v_26.is_null() {
                                                    {
                                                        crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 996)
                                                            .bytes(b"Error when parsing mod.xml for mod ")
                                                            .c_string(this.add(MOD_INSTANCE_ID))
                                                            .bytes(b" error ")
                                                            .c_string(ffi::mod_validity_string(ffi::global_k_validity_missing_thumbnail_file()))
                                                            .bytes(b" on row ")
                                                            .number((ffi::ti_xml_base_row(v_26)) as i32)
                                                            .newline();
                                                    }
                                                } else {
                                                    {
                                                        crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 996)
                                                            .bytes(b"Error when parsing mod.xml for mod ")
                                                            .c_string(this.add(MOD_INSTANCE_ID))
                                                            .bytes(b" error ")
                                                            .c_string(ffi::mod_validity_string(ffi::global_k_validity_missing_thumbnail_file()))
                                                            .newline();
                                                    }
                                                }
                                                append_mask(
                                                    this.add(MOD_INSTANCE_VALID),
                                                    ffi::global_k_validity_missing_thumbnail_file(),
                                                );
                                            }
                                            if !false {
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            loop {
                                {
                                    let v_27: Ptr = p_elem;
                                    if !v_27.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1000,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_thumbnail(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_27)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1000,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_missing_thumbnail(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_missing_thumbnail(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_104 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_104.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"PreviewImage"),
                                );
                            }));
                        }
                        while !p_elem.is_null() {
                            if !ffi::ti_xml_element_get_text(p_elem).is_null() {
                                {
                                    let tmp_105 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        this.add(MOD_INSTANCE_PREVIEW_IMAGES),
                                        tmp_105.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                ffi::ti_xml_element_get_text(p_elem),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"modloading.cpp",
                                        1008,
                                    )
                                    .bytes(b"Got a <PreviewImage> with invalid body")
                                    .newline();
                                }
                                loop {
                                    {
                                        let v_28: Ptr = p_elem;
                                        if !v_28.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1009,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_preview_image(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_28)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1009,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_preview_image(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_invalid_preview_image(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(
                                p_elem,
                                c_text(c"PreviewImage"),
                            );
                        }
                        {
                            let tmp_110 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_110.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Tag"));
                            }));
                        }
                        while !p_elem.is_null() {
                            let tag: Ptr = ffi::ti_xml_element_get_text(p_elem);
                            if !tag.is_null() {
                                if (false as i32) == (ffi::strcont(tag, c_text(c",")) as i32) {
                                    {
                                        let tmp_111 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_112 = std::pin::pin!(Storage::<16>::new(None));
                                        tmp_112.create(|dst| {
                                            ffi::set_insert_2(
                                                dst,
                                                this.add(MOD_INSTANCE_TAGS),
                                                tmp_111.create(|dst| {
                                                    ffi::init_basic_string_3(dst, tag);
                                                }),
                                            );
                                        });
                                    }
                                } else {
                                    loop {
                                        {
                                            let v_29: Ptr = p_elem;
                                            if !v_29.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1021,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_invalid_tag(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_29)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1021,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_invalid_tag(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_invalid_tag(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            } else {
                                loop {
                                    {
                                        let v_30: Ptr = p_elem;
                                        if !v_30.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1026,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_tag(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_30)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1026,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_tag(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_invalid_tag(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"Tag"));
                        }
                        if {
                            let tmp_120 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            view::characters(tmp_120.create(|dst| {
                                ffi::mod_instance_get_tags_list_string(dst, this);
                            }))
                            .len()
                                > 1025u64.wrapping_sub(1i32 as u64)
                        } {
                            loop {
                                {
                                    let v_31: Ptr = p_elem;
                                    if !v_31.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1032,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_tags_list_too_long(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_31)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1032,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_tags_list_too_long(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_tags_list_too_long(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_124 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_124.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"SupportedVersion"),
                                );
                            }));
                        }
                        while !p_elem.is_null() {
                            if !ffi::ti_xml_element_get_text(p_elem).is_null() {
                                {
                                    let tmp_125 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        this.add(MOD_INSTANCE_SUPPORTED_VERSIONS),
                                        tmp_125.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                ffi::ti_xml_element_get_text(p_elem),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                loop {
                                    {
                                        let v_32: Ptr = p_elem;
                                        if !v_32.is_null() {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1040)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_invalid_supported_version()))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_32)) as i32)
                                                    .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1040)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_invalid_supported_version()))
                                                    .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_invalid_supported_version(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(
                                p_elem,
                                c_text(c"SupportedVersion"),
                            );
                        }
                        {
                            let tmp_130 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_130.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"LevelHookFile"),
                                );
                            }));
                        }
                        while !p_elem.is_null() {
                            if !ffi::ti_xml_element_get_text(p_elem).is_null() {
                                {
                                    let tmp_131 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        this.add(MOD_INSTANCE_LEVEL_HOOK_FILES),
                                        tmp_131.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                ffi::ti_xml_element_get_text(p_elem),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                loop {
                                    {
                                        let v_33: Ptr = p_elem;
                                        if !v_33.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1051,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_level_hook_file(
                                                    ),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_33)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1051,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_level_hook_file(
                                                    ),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_invalid_level_hook_file(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(
                                p_elem,
                                c_text(c"LevelHookFile"),
                            );
                        }
                        {
                            let tmp_136 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_136.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"MenuItem"));
                            }));
                        }
                        while !p_elem.is_null() {
                            let mut mi_storage = Box::pin(Storage::<612>::new(None));
                            let mi_storage = mi_storage.as_mut();
                            let mi = mi_storage.create(|dst| {
                                ffi::init_menu_item(dst);
                            });
                            err = ffi::fixed_string_set(
                                mi.add(MENU_ITEM_TITLE),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"title")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_34: Ptr = p_elem;
                                        if !v_34.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1064,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_menu_item_title_too_long(
                                                    ),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_34)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1064,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_menu_item_title_too_long(
                                                    ),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_menu_item_title_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_35: Ptr = p_elem;
                                            if !v_35.is_null() {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1066)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_title_missing()))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_35)) as i32)
                                                        .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1066)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_title_missing()))
                                                        .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_menu_item_title_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_2(
                                mi.add(MENU_ITEM_CATEGORY),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"category")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_36: Ptr = p_elem;
                                        if !v_36.is_null() {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1071)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_category_too_long()))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_36)) as i32)
                                                    .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1071)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_category_too_long()))
                                                    .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_menu_item_category_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_37: Ptr = p_elem;
                                            if !v_37.is_null() {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1073)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_category_missing()))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_37)) as i32)
                                                        .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1073)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_category_missing()))
                                                        .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_menu_item_category_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                mi.add(MENU_ITEM_THUMBNAIL),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"thumbnail")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_38: Ptr = p_elem;
                                        if !v_38.is_null() {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1078)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_thumbnail_too_long()))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_38)) as i32)
                                                    .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1078)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_thumbnail_too_long()))
                                                    .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_menu_item_thumbnail_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {}
                            }
                            err = ffi::fixed_string_set_3(
                                mi.add(MENU_ITEM_PATH),
                                ffi::ti_xml_element_get_text(p_elem),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_39: Ptr = p_elem;
                                        if !v_39.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1087,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_menu_item_path_too_long(
                                                    ),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_39)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1087,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_menu_item_path_too_long(
                                                    ),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_menu_item_path_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_40: Ptr = p_elem;
                                            if !v_40.is_null() {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1089)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_path_missing()))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_40)) as i32)
                                                        .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1089)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_menu_item_path_missing()))
                                                        .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_menu_item_path_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            ffi::vector_push_back_4(this.add(MOD_INSTANCE_MAIN_MENU_ITEMS), mi);
                            p_elem =
                                ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"MenuItem"));
                        }
                        let mut require_id: bool = false;
                        {
                            let mut campaign_elem: Ptr = {
                                let tmp_158 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::ti_xml_handle_element(tmp_158.create(|dst| {
                                    ffi::ti_xml_handle_first_child(
                                        dst,
                                        h_root,
                                        c_text(c"Campaign"),
                                    );
                                }))
                            };
                            if !campaign_elem.is_null() {
                                campaign_elem = ffi::ti_xml_node_next_sibling_element(
                                    campaign_elem,
                                    c_text(c"Campaign"),
                                );
                                if !campaign_elem.is_null() {
                                    require_id = true;
                                }
                            }
                        }
                        {
                            let tmp_159 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_159.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Campaign"));
                            }));
                        }
                        while !p_elem.is_null() {
                            let mut campaign_storage =
                                Box::pin(Storage::<1168>::new(Some(ffi::drop_campaign)));
                            let campaign_storage = campaign_storage.as_mut();
                            let campaign = campaign_storage.create(|dst| {
                                ffi::init_campaign(dst);
                            });
                            err = ffi::fixed_string_set(
                                campaign.add(CAMPAIGN_ID),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"id")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_41: Ptr = p_elem;
                                        if !v_41.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1110,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_campaign_id_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_41)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1110,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_campaign_id_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_campaign_id_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    if require_id {
                                        loop {
                                            {
                                                let v_42: Ptr = p_elem;
                                                if !v_42.is_null() {
                                                    {
                                                        crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1113)
                                                            .bytes(b"Error when parsing mod.xml for mod ")
                                                            .c_string(this.add(MOD_INSTANCE_ID))
                                                            .bytes(b" error ")
                                                            .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_id_missing()))
                                                            .bytes(b" on row ")
                                                            .number((ffi::ti_xml_base_row(v_42)) as i32)
                                                            .newline();
                                                    }
                                                } else {
                                                    {
                                                        crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1113)
                                                            .bytes(b"Error when parsing mod.xml for mod ")
                                                            .c_string(this.add(MOD_INSTANCE_ID))
                                                            .bytes(b" error ")
                                                            .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_id_missing()))
                                                            .newline();
                                                    }
                                                }
                                                append_mask(
                                                    this.add(MOD_INSTANCE_VALID),
                                                    ffi::global_k_validity_campaign_id_missing(),
                                                );
                                            }
                                            if !false {
                                                break;
                                            }
                                        }
                                    } else {
                                        ffi::fixed_string_set(
                                            campaign.add(CAMPAIGN_ID),
                                            ffi::fixed_string_as_const_char(
                                                this.add(MOD_INSTANCE_ID),
                                            ),
                                        );
                                    }
                                }
                            }
                            err = ffi::fixed_string_set(
                                campaign.add(CAMPAIGN_TITLE),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"title")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_43: Ptr = p_elem;
                                        if !v_43.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1120,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_campaign_title_too_long(
                                                    ),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_43)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1120,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_campaign_title_too_long(
                                                    ),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_campaign_title_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_44: Ptr = p_elem;
                                            if !v_44.is_null() {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1122)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_title_missing()))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_44)) as i32)
                                                        .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1122)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_title_missing()))
                                                        .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_campaign_title_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                campaign.add(CAMPAIGN_THUMBNAIL),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"thumbnail")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_45: Ptr = p_elem;
                                        if !v_45.is_null() {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1127)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_thumbnail_too_long()))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_45)) as i32)
                                                    .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1127)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_thumbnail_too_long()))
                                                    .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_campaign_thumbnail_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    ffi::fixed_string_set_3(
                                        campaign.add(CAMPAIGN_THUMBNAIL),
                                        c_text(c"Images/thumb_fallback.png"),
                                    );
                                } else {
                                    if ffi::strmtch(
                                        ffi::fixed_string_as_const_char_2(
                                            campaign.add(CAMPAIGN_THUMBNAIL),
                                        ),
                                        c_text(c""),
                                    ) {
                                        ffi::fixed_string_set_3(
                                            campaign.add(CAMPAIGN_THUMBNAIL),
                                            c_text(c"Images/thumb_fallback.png"),
                                        );
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                campaign.add(CAMPAIGN_MENU_SCRIPT),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"menu_script")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_46: Ptr = p_elem;
                                        if !v_46.is_null() {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1141)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_menu_script_too_long()))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_46)) as i32)
                                                    .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1141)
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_campaign_menu_script_too_long()))
                                                    .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_campaign_menu_script_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    ffi::fixed_string_set_3(
                                        campaign.add(CAMPAIGN_MENU_SCRIPT),
                                        c_text(c"standard_campaign_menu.as"),
                                    );
                                }
                            }
                            let supports_online: Ptr =
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"supports_online"));
                            *campaign.add(CAMPAIGN_SUPPORTS_ONLINE).cast::<bool>() = false;
                            if supports_online != NULL {
                                if ffi::strcmp(supports_online, c_text(c"true")) == 0i32 {
                                    *campaign.add(CAMPAIGN_SUPPORTS_ONLINE).cast::<bool>() = true;
                                }
                            }
                            let requires_online: Ptr =
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"requires_online"));
                            *campaign.add(CAMPAIGN_REQUIRES_ONLINE).cast::<bool>() = false;
                            if requires_online != NULL {
                                if ffi::strcmp(requires_online, c_text(c"true")) == 0i32 {
                                    *campaign.add(CAMPAIGN_REQUIRES_ONLINE).cast::<bool>() = true;
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                campaign.add(CAMPAIGN_MAIN_SCRIPT),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"main_script")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_47: Ptr = p_elem;
                                        if !v_47.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1164,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_main_script_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_47)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1164,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_main_script_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_main_script_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    ffi::fixed_string_set_3(
                                        campaign.add(CAMPAIGN_MAIN_SCRIPT),
                                        c_text(c"campaign/overgrowth_campaign.as"),
                                    );
                                }
                            }
                            ffi::fixed_string_set_4(
                                campaign.add(CAMPAIGN_PARAMETER).add(PARAMETER_TYPE),
                                c_text(c"empty"),
                            );
                            let mut p_elem_sub: Ptr =
                                ffi::ti_xml_node_first_child_element_3(p_elem);
                            while !p_elem_sub.is_null() {
                                if ffi::strmtch(
                                    ffi::ti_xml_node_value(p_elem_sub),
                                    c_text(c"Parameter"),
                                ) {
                                    if !p_elem_sub.is_null() {
                                        ffi::mod_instance_parse_parameter(
                                            this,
                                            campaign.add(CAMPAIGN_PARAMETER),
                                            p_elem_sub,
                                            c_text(c""),
                                        );
                                    }
                                } else {
                                    if ffi::strmtch(
                                        ffi::ti_xml_node_value(p_elem_sub),
                                        c_text(c"Level"),
                                    ) {
                                        ffi::vector_resize_2(
                                            campaign.add(CAMPAIGN_LEVELS),
                                            (view::elements::<824>(campaign.add(CAMPAIGN_LEVELS))
                                                .len())
                                            .wrapping_add(1i32 as u64),
                                        );
                                        ffi::mod_instance_parse_level(
                                            this,
                                            view::elements::<824>(campaign.add(CAMPAIGN_LEVELS))
                                                .get(
                                                    (view::elements::<824>(
                                                        campaign.add(CAMPAIGN_LEVELS),
                                                    )
                                                    .len())
                                                    .wrapping_sub(1i32 as u64),
                                                ),
                                            p_elem_sub,
                                            view::elements::<824>(campaign.add(CAMPAIGN_LEVELS))
                                                .len()
                                                as u32,
                                        );
                                    } else {
                                        if ffi::strmtch(
                                            ffi::ti_xml_node_value(p_elem_sub),
                                            c_text(c"Attribute"),
                                        ) {
                                            let mut attribute_storage =
                                                Box::pin(Storage::<290>::new(None));
                                            let attribute_storage = attribute_storage.as_mut();
                                            let attribute = attribute_storage.create(|dst| {
                                                ffi::init_attribute(dst);
                                            });
                                            err = ffi::fixed_string_set_2(
                                                attribute.add(ATTRIBUTE_ID),
                                                ffi::ti_xml_element_attribute(
                                                    p_elem_sub,
                                                    c_text(c"id"),
                                                ),
                                            );
                                            if err == 1i32 {
                                                loop {
                                                    {
                                                        let v_48: Ptr = p_elem_sub;
                                                        if !v_48.is_null() {
                                                            {
                                                                let tmp_182 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1185)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_id_too_long()))
                                                                    .bytes(b" on row ")
                                                                    .number((tmp_182.put(ffi::ti_xml_base_row(v_48))).cast::<i32>().read())
                                                                    .newline();
                                                            }
                                                        } else {
                                                            {
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1185)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_id_too_long()))
                                                                    .newline();
                                                            }
                                                        }
                                                        append_mask(
                                                            this.add(MOD_INSTANCE_VALID),
                                                             ffi::global_k_validity_attribute_id_too_long()
                                                        );
                                                    }
                                                    if !false {
                                                        break;
                                                    }
                                                }
                                            } else {
                                                if err == 2i32 {
                                                    loop {
                                                        {
                                                            let v_49: Ptr = p_elem_sub;
                                                            if !v_49.is_null() {
                                                                {
                                                                    let tmp_185 = std::pin::pin!(
                                                                        Storage::<4>::new(None)
                                                                    );
                                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1187)
                                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                                        .bytes(b" error ")
                                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_id_invalid()))
                                                                        .bytes(b" on row ")
                                                                        .number((tmp_185.put(ffi::ti_xml_base_row(v_49))).cast::<i32>().read())
                                                                        .newline();
                                                                }
                                                            } else {
                                                                {
                                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1187)
                                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                                        .bytes(b" error ")
                                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_id_invalid()))
                                                                        .newline();
                                                                }
                                                            }
                                                            append_mask(
                                                                this.add(MOD_INSTANCE_VALID),
                                                                 ffi::global_k_validity_attribute_id_invalid()
                                                            );
                                                        }
                                                        if !false {
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                            err = ffi::fixed_string_set_3(
                                                attribute.add(ATTRIBUTE_VALUE),
                                                ffi::ti_xml_element_attribute(
                                                    p_elem_sub,
                                                    c_text(c"value"),
                                                ),
                                            );
                                            if err == 1i32 {
                                                loop {
                                                    {
                                                        let v_50: Ptr = p_elem_sub;
                                                        if !v_50.is_null() {
                                                            {
                                                                let tmp_188 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1192)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_value_too_long()))
                                                                    .bytes(b" on row ")
                                                                    .number((tmp_188.put(ffi::ti_xml_base_row(v_50))).cast::<i32>().read())
                                                                    .newline();
                                                            }
                                                        } else {
                                                            {
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1192)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_value_too_long()))
                                                                    .newline();
                                                            }
                                                        }
                                                        append_mask(
                                                            this.add(MOD_INSTANCE_VALID),
                                                             ffi::global_k_validity_attribute_value_too_long()
                                                        );
                                                    }
                                                    if !false {
                                                        break;
                                                    }
                                                }
                                            } else {
                                                if err == 2i32 {
                                                    loop {
                                                        {
                                                            let v_51: Ptr = p_elem_sub;
                                                            if !v_51.is_null() {
                                                                {
                                                                    let tmp_191 = std::pin::pin!(
                                                                        Storage::<4>::new(None)
                                                                    );
                                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1194)
                                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                                        .bytes(b" error ")
                                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_value_invalid()))
                                                                        .bytes(b" on row ")
                                                                        .number((tmp_191.put(ffi::ti_xml_base_row(v_51))).cast::<i32>().read())
                                                                        .newline();
                                                                }
                                                            } else {
                                                                {
                                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1194)
                                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                                        .bytes(b" error ")
                                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_attribute_value_invalid()))
                                                                        .newline();
                                                                }
                                                            }
                                                            append_mask(
                                                                this.add(MOD_INSTANCE_VALID),
                                                                 ffi::global_k_validity_attribute_value_invalid()
                                                            );
                                                        }
                                                        if !false {
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                            ffi::vector_push_back_5(
                                                campaign.add(CAMPAIGN_ATTRIBUTES),
                                                attribute,
                                            );
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    WARNING,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1199,
                                                )
                                                .bytes(b"Unknown element name in campaign: ")
                                                .c_string(ffi::ti_xml_node_value(p_elem_sub))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(p_elem_sub)) as i32)
                                                .newline();
                                            }
                                        }
                                    }
                                }
                                p_elem_sub = ffi::ti_xml_node_next_sibling_element_3(p_elem_sub);
                            }
                            p_elem =
                                ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"Campaign"));
                            ffi::vector_push_back_6(this.add(MOD_INSTANCE_CAMPAIGNS), campaign);
                        }
                        {
                            let tmp_195 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_195.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Level"));
                            }));
                        }
                        while !p_elem.is_null() {
                            ffi::vector_resize_2(
                                this.add(MOD_INSTANCE_LEVELS),
                                (view::elements::<824>(this.add(MOD_INSTANCE_LEVELS)).len())
                                    .wrapping_add(1i32 as u64),
                            );
                            ffi::mod_instance_parse_level(
                                this,
                                view::elements::<824>(this.add(MOD_INSTANCE_LEVELS)).get(
                                    (view::elements::<824>(this.add(MOD_INSTANCE_LEVELS)).len())
                                        .wrapping_sub(1i32 as u64),
                                ),
                                p_elem,
                                view::elements::<824>(this.add(MOD_INSTANCE_LEVELS)).len() as u32,
                            );
                            p_elem =
                                ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"Level"));
                        }
                        {
                            let tmp_196 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_196.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"NeedsRestart"),
                                );
                            }));
                        }
                        if !p_elem.is_null() {
                            if !ffi::ti_xml_element_get_text(p_elem).is_null() {
                                let v_52: i32 =
                                    ffi::says_true(ffi::ti_xml_element_get_text(p_elem));
                                if v_52 != 1i32.wrapping_neg() {
                                    *this.add(MOD_INSTANCE_NEEDS_RESTART).cast::<bool>() =
                                        v_52 == 1i32;
                                } else {
                                    {
                                        crate::logging::Line::new(WARNING, b"__", b"modloading.cpp", 1225)
                                            .bytes(b"NeedsRestart contains invalid value, needs to be true or false, is \x22")
                                            .c_string(ffi::ti_xml_element_get_text(p_elem))
                                            .bytes(b"\x22")
                                            .newline();
                                    }
                                    *this.add(MOD_INSTANCE_NEEDS_RESTART).cast::<bool>() = true;
                                }
                            } else {
                                loop {
                                    {
                                        let v_53: Ptr = p_elem;
                                        if !v_53.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1229,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_need_restart(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_53)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1229,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_need_restart(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_invalid_need_restart(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            }
                        } else {
                            *this.add(MOD_INSTANCE_NEEDS_RESTART).cast::<bool>() = true;
                        }
                        {
                            let tmp_201 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_201.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"EnabledByDefault"),
                                );
                            }));
                        }
                        if !p_elem.is_null() {
                            if ffi::ti_xml_element_get_text(p_elem).is_null()
                                || (ffi::says_true(ffi::ti_xml_element_get_text(p_elem))
                                    == 1i32.wrapping_neg())
                            {
                                loop {
                                    {
                                        let v_54: Ptr = p_elem;
                                        if !v_54.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1237,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_broken_xml(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_54)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1237,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_broken_xml(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_broken_xml(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                enabled_by_default =
                                    ffi::says_true(ffi::ti_xml_element_get_text(p_elem)) == 1i32;
                            }
                        }
                        if {
                            let tmp_205 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_206 = std::pin::pin!(Storage::<8>::new(None));
                            !(ffi::local_profiles_register_mod(
                                *this.add(MOD_INSTANCE_SID).add(MOD_ID_ID).cast::<i32>(),
                                ffi::ti_xml_handle_element(tmp_205.create(|dst| {
                                    ffi::ti_xml_handle_first_child(
                                        dst,
                                        h_root,
                                        c_text(c"ModSettings"),
                                    );
                                })),
                                ffi::ti_xml_handle_element(tmp_206.create(|dst| {
                                    ffi::ti_xml_handle_first_child(
                                        dst,
                                        h_root,
                                        c_text(c"ProfileLayers"),
                                    );
                                })),
                            ))
                        } {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1241)
                                    .bytes(b"Invalid profile or system settings declaration in ")
                                    .text(modxmlpath)
                                    .newline();
                            }
                            loop {
                                {
                                    let v_55: Ptr = ffi::ti_xml_handle_element(h_root);
                                    if !v_55.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1242,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_broken_xml(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_55)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1242,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_broken_xml(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_broken_xml(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_211 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_211.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Session"));
                            }));
                        }
                        if !p_elem.is_null() && !session::load(p_elem, this) {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1246)
                                    .bytes(b"Invalid session contract or lobby setting declaration in ")
                                    .text(modxmlpath)
                                    .newline();
                            }
                            loop {
                                {
                                    let v_56: Ptr = p_elem;
                                    if !v_56.is_null() {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1247,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_broken_xml(),
                                            ))
                                            .bytes(b" on row ")
                                            .number((ffi::ti_xml_base_row(v_56)) as i32)
                                            .newline();
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"modloading.cpp",
                                                1247,
                                            )
                                            .bytes(b"Error when parsing mod.xml for mod ")
                                            .c_string(this.add(MOD_INSTANCE_ID))
                                            .bytes(b" error ")
                                            .c_string(ffi::mod_validity_string(
                                                ffi::global_k_validity_broken_xml(),
                                            ))
                                            .newline();
                                        }
                                    }
                                    append_mask(
                                        this.add(MOD_INSTANCE_VALID),
                                        ffi::global_k_validity_broken_xml(),
                                    );
                                }
                                if !false {
                                    break;
                                }
                            }
                        }
                        {
                            let tmp_218 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_218.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"SupportsOnline"),
                                );
                            }));
                        }
                        if !p_elem.is_null() {
                            if !ffi::ti_xml_element_get_text(p_elem).is_null() {
                                let v_57: i32 =
                                    ffi::says_true(ffi::ti_xml_element_get_text(p_elem));
                                if v_57 != 1i32.wrapping_neg() {
                                    *this.add(MOD_INSTANCE_SUPPORTS_ONLINE).cast::<bool>() =
                                        v_57 == 1i32;
                                } else {
                                    {
                                        crate::logging::Line::new(WARNING, b"__", b"modloading.cpp", 1258)
                                            .bytes(b"SupportsOnline contains invalid value, needs to be true or false, is \x22")
                                            .c_string(ffi::ti_xml_element_get_text(p_elem))
                                            .bytes(b"\x22")
                                            .newline();
                                    }
                                    *this.add(MOD_INSTANCE_SUPPORTS_ONLINE).cast::<bool>() = true;
                                }
                            } else {
                                loop {
                                    {
                                        let v_58: Ptr = p_elem;
                                        if !v_58.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1262,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_need_restart(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_58)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1262,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_invalid_need_restart(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_invalid_need_restart(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            }
                        } else {
                            *this.add(MOD_INSTANCE_SUPPORTS_ONLINE).cast::<bool>() = false;
                        }
                        {
                            let tmp_223 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_223.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"ModDependency"),
                                );
                            }));
                        }
                        while !p_elem.is_null() {
                            let mut p_mod_dep_elem: Ptr = NULL;
                            let moddep_storage =
                                std::pin::pin!(Storage::<56>::new(Some(ffi::drop_mod_dependency)));
                            let moddep = moddep_storage.create(|dst| {
                                ffi::init_mod_dependency(dst);
                            });
                            p_mod_dep_elem =
                                ffi::ti_xml_node_first_child_element(p_elem, c_text(c"Id"));
                            if !p_mod_dep_elem.is_null() {
                                if !ffi::ti_xml_element_get_text(p_mod_dep_elem).is_null() {
                                    ffi::basic_string_assign_3(
                                        moddep.add(MOD_DEPENDENCY_ID),
                                        ffi::ti_xml_element_get_text(p_mod_dep_elem),
                                    );
                                }
                            }
                            p_mod_dep_elem =
                                ffi::ti_xml_node_first_child_element(p_elem, c_text(c"Version"));
                            while !p_mod_dep_elem.is_null() {
                                if !ffi::ti_xml_element_get_text(p_mod_dep_elem).is_null() {
                                    {
                                        let tmp_224 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::vector_push_back_3(
                                            moddep.add(MOD_DEPENDENCY_VERSIONS),
                                            tmp_224.create(|dst| {
                                                ffi::init_basic_string_3(
                                                    dst,
                                                    ffi::ti_xml_element_get_text(p_mod_dep_elem),
                                                );
                                            }),
                                        );
                                    }
                                }
                                p_mod_dep_elem = ffi::ti_xml_node_next_sibling_element(
                                    p_mod_dep_elem,
                                    c_text(c"Version"),
                                );
                            }
                            ffi::vector_push_back_7(
                                this.add(MOD_INSTANCE_MOD_DEPENDENCIES),
                                moddep,
                            );
                            p_elem = ffi::ti_xml_node_next_sibling_element(
                                p_elem,
                                c_text(c"ModDependency"),
                            );
                        }
                        {
                            let tmp_225 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_225.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    h_root,
                                    c_text(c"OverloadFile"),
                                );
                            }));
                        }
                        while !p_elem.is_null() {
                            if !ffi::ti_xml_element_get_text(p_elem).is_null() {
                                {
                                    let tmp_226 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        this.add(MOD_INSTANCE_OVERLOAD_FILES),
                                        tmp_226.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                ffi::ti_xml_element_get_text(p_elem),
                                            );
                                        }),
                                    );
                                }
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(
                                p_elem,
                                c_text(c"OverloadFile"),
                            );
                        }
                        {
                            let tmp_227 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_227.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Item"));
                            }));
                        }
                        while !p_elem.is_null() {
                            let mut item_storage = Box::pin(Storage::<772>::new(None));
                            let item_storage = item_storage.as_mut();
                            let item = item_storage.create(|dst| {
                                ffi::init_item(dst);
                            });
                            err = ffi::fixed_string_set_5(
                                item.add(ITEM_TITLE),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"title")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_59: Ptr = p_elem;
                                        if !v_59.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1310,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_title_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_59)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1310,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_title_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_item_title_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_60: Ptr = p_elem;
                                            if !v_60.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1312,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_item_title_missing(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_60)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1312,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_item_title_missing(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_item_title_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_5(
                                item.add(ITEM_CATEGORY),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"category")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_61: Ptr = p_elem;
                                        if !v_61.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1317,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_category_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_61)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1317,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_category_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_item_category_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_62: Ptr = p_elem;
                                            if !v_62.is_null() {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1319)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_item_category_missing()))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_62)) as i32)
                                                        .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1319)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_item_category_missing()))
                                                        .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_item_category_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                item.add(ITEM_PATH),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"path")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_63: Ptr = p_elem;
                                        if !v_63.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1324,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_path_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_63)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1324,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_path_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_item_path_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                                {
                                    let tmp_243 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        this.add(MOD_INSTANCE_INVALID_ITEM_PATHS),
                                        tmp_243.create(|dst| {
                                            ffi::fixed_string_str(dst, item.add(ITEM_PATH));
                                        }),
                                    );
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_64: Ptr = p_elem;
                                            if !v_64.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1327,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_item_path_missing(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_64)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1327,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_item_path_missing(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_item_path_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                item.add(ITEM_THUMBNAIL),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"thumbnail")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_65: Ptr = p_elem;
                                        if !v_65.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1335,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_thumbnail_too_long(
                                                    ),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_65)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1335,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_item_thumbnail_too_long(
                                                    ),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_item_thumbnail_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_66: Ptr = p_elem;
                                            if !v_66.is_null() {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1337)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_item_thumbnail_missing()))
                                                        .bytes(b" on row ")
                                                        .number((ffi::ti_xml_base_row(v_66)) as i32)
                                                        .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1337)
                                                        .bytes(b"Error when parsing mod.xml for mod ")
                                                        .c_string(this.add(MOD_INSTANCE_ID))
                                                        .bytes(b" error ")
                                                        .c_string(ffi::mod_validity_string(ffi::global_k_validity_item_thumbnail_missing()))
                                                        .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_item_thumbnail_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"Item"));
                            ffi::vector_push_back_8(this.add(MOD_INSTANCE_ITEMS), item);
                        }
                        {
                            let tmp_253 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_253.create(|dst| {
                                ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Pose"));
                            }));
                        }
                        while !p_elem.is_null() {
                            let mut pose_storage = Box::pin(Storage::<323>::new(None));
                            let pose_storage = pose_storage.as_mut();
                            let pose = pose_storage.create(|dst| {
                                ffi::init_pose(dst);
                            });
                            err = ffi::fixed_string_set_2(
                                pose.add(POSE_NAME),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"name")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_67: Ptr = p_elem;
                                        if !v_67.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1356,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_pose_name_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_67)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1356,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_pose_name_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_pose_name_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_68: Ptr = p_elem;
                                            if !v_68.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1358,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_pose_name_missing(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_68)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1358,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_pose_name_missing(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_pose_name_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_2(
                                pose.add(POSE_COMMAND),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"command")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_69: Ptr = p_elem;
                                        if !v_69.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1363,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_pose_command_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_69)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1363,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_pose_command_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_pose_command_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_70: Ptr = p_elem;
                                            if !v_70.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1365,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_pose_command_missing(
                                                        ),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_70)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1365,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_pose_command_missing(
                                                        ),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_pose_command_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            err = ffi::fixed_string_set_3(
                                pose.add(POSE_PATH),
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"path")),
                            );
                            if err == 1i32 {
                                loop {
                                    {
                                        let v_71: Ptr = p_elem;
                                        if !v_71.is_null() {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1370,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_pose_path_too_long(),
                                                ))
                                                .bytes(b" on row ")
                                                .number((ffi::ti_xml_base_row(v_71)) as i32)
                                                .newline();
                                            }
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"modloading.cpp",
                                                    1370,
                                                )
                                                .bytes(b"Error when parsing mod.xml for mod ")
                                                .c_string(this.add(MOD_INSTANCE_ID))
                                                .bytes(b" error ")
                                                .c_string(ffi::mod_validity_string(
                                                    ffi::global_k_validity_pose_path_too_long(),
                                                ))
                                                .newline();
                                            }
                                        }
                                        append_mask(
                                            this.add(MOD_INSTANCE_VALID),
                                            ffi::global_k_validity_pose_path_too_long(),
                                        );
                                    }
                                    if !false {
                                        break;
                                    }
                                }
                            } else {
                                if err == 2i32 {
                                    loop {
                                        {
                                            let v_72: Ptr = p_elem;
                                            if !v_72.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1372,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_pose_path_missing(),
                                                    ))
                                                    .bytes(b" on row ")
                                                    .number((ffi::ti_xml_base_row(v_72)) as i32)
                                                    .newline();
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1372,
                                                    )
                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                    .bytes(b" error ")
                                                    .c_string(ffi::mod_validity_string(
                                                        ffi::global_k_validity_pose_path_missing(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                            append_mask(
                                                this.add(MOD_INSTANCE_VALID),
                                                ffi::global_k_validity_pose_path_missing(),
                                            );
                                        }
                                        if !false {
                                            break;
                                        }
                                    }
                                }
                            }
                            let mut animation_path_storage = Box::pin(Storage::<4108>::new(None));
                            let animation_path_storage = animation_path_storage.as_mut();
                            let animation_path = animation_path_storage.create(|dst| {
                                ffi::find_file_path(
                                    dst,
                                    ffi::fixed_string_as_const_char_2(pose.add(POSE_PATH)),
                                    K_ANY_PATH as i32,
                                    true,
                                );
                            });
                            if (*animation_path.add(PATH_VALID).cast::<bool>() as i32)
                                == (false as i32)
                            {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"modloading.cpp",
                                        1376,
                                    )
                                    .bytes(b"Path to animation is invalid ")
                                    .c_string(pose.add(POSE_PATH))
                                    .bytes(b", file is missing.")
                                    .newline();
                                }
                            } else {
                                ffi::vector_push_back_9(this.add(MOD_INSTANCE_POSES), pose);
                            }
                            p_elem = ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"Pose"));
                        }
                        {
                            let tmp_273 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_274 = std::pin::pin!(Storage::<8>::new(None));
                            p_elem = ffi::ti_xml_handle_element(tmp_274.create(|dst| {
                                ffi::ti_xml_handle_first_child(
                                    dst,
                                    tmp_273.create(|dst| {
                                        ffi::ti_xml_handle_first_child(
                                            dst,
                                            h_root,
                                            c_text(c"Languages"),
                                        );
                                    }),
                                    c_text(c"Language"),
                                );
                            }));
                        }
                        while !p_elem.is_null() {
                            let shortcode_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let shortcode = shortcode_storage.create(|dst| {
                                ffi::init_basic_string_3(
                                    dst,
                                    ffi::ti_xml_element_attribute(p_elem, c_text(c"shortcode")),
                                );
                            });
                            let name_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let name = name_storage.create(|dst| {
                                ffi::init_basic_string_3(
                                    dst,
                                    ffi::ti_xml_element_attribute(p_elem, c_text(c"name")),
                                );
                            });
                            let local_name: Ptr =
                                ffi::ti_xml_element_attribute(p_elem, c_text(c"local_name"));
                            let local_name_str_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let local_name_str = local_name_str_storage.create(|dst| {
                                ffi::init_basic_string_3(
                                    dst,
                                    if !local_name.is_null() {
                                        local_name
                                    } else {
                                        c_text(c"")
                                    },
                                );
                            });
                            let new_data_storage =
                                std::pin::pin!(Storage::<112>::new(Some(ffi::drop_language_data)));
                            let new_data = new_data_storage.create(|dst| {
                                ffi::init_language_data(dst);
                            });
                            ffi::basic_string_assign(new_data.add(LANGUAGE_DATA_LANGUAGE), name);
                            ffi::basic_string_assign(
                                new_data.add(LANGUAGE_DATA_LOCAL_LANGUAGE),
                                local_name_str,
                            );
                            ffi::language_data_assign(
                                ffi::map_at(this.add(MOD_INSTANCE_LANGUAGE_DATA), shortcode),
                                new_data,
                            );
                            p_elem =
                                ffi::ti_xml_node_next_sibling_element(p_elem, c_text(c"Language"));
                        }
                    }
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1397)
                            .bytes(b"Unable to load mod.xml ")
                            .text(modxmlpath)
                            .bytes(b", missing readable rights.")
                            .newline();
                    }
                    loop {
                        {
                            let v_73: Ptr = NULL;
                            if !v_73.is_null() {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"modloading.cpp",
                                        1398,
                                    )
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_missing_read_rights(),
                                    ))
                                    .bytes(b" on row ")
                                    .number((ffi::ti_xml_base_row(v_73)) as i32)
                                    .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"modloading.cpp",
                                        1398,
                                    )
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_missing_read_rights(),
                                    ))
                                    .newline();
                                }
                            }
                            append_mask(
                                this.add(MOD_INSTANCE_VALID),
                                ffi::global_k_validity_missing_read_rights(),
                            );
                        }
                        if !false {
                            break;
                        }
                    }
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1401)
                        .bytes(b"Unable to load mod.xml ")
                        .text(modxmlpath)
                        .bytes(b", file is missing.")
                        .newline();
                }
                loop {
                    {
                        let v_74: Ptr = NULL;
                        if !v_74.is_null() {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1402)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_missing_xml(),
                                    ))
                                    .bytes(b" on row ")
                                    .number((ffi::ti_xml_base_row(v_74)) as i32)
                                    .newline();
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1402)
                                    .bytes(b"Error when parsing mod.xml for mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" error ")
                                    .c_string(ffi::mod_validity_string(
                                        ffi::global_k_validity_missing_xml(),
                                    ))
                                    .newline();
                            }
                        }
                        append_mask(
                            this.add(MOD_INSTANCE_VALID),
                            ffi::global_k_validity_missing_xml(),
                        );
                    }
                    if !false {
                        break;
                    }
                }
            }
            // Check if mod has files in root folder we don't like.
            {
                let range2: Ptr = this.add(MOD_INSTANCE_MANIFEST);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let str_value: Ptr = view::cursor(begin2);
                        {
                            let mut is_root: bool = true;
                            {
                                let range3: Ptr = str_value;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::characters(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::characters(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let k: i8 = *view::cursor(begin3).cast::<i8>();
                                        {
                                            if (k as i32) == (47i8 as i32) {
                                                is_root = false;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 1);
                                }
                            }
                            static ONCE_LOC_LENGTH: OnceValue<8> = OnceValue::new(None);
                            let loc_length = ONCE_LOC_LENGTH.get(|dst| {
                                *dst.cast::<u64>() = ffi::strlen(c_text(c"Localized/"));
                            });
                            if ffi::memcmp(
                                c_text(c"Localized/"),
                                view::characters(str_value).first,
                                *loc_length.cast::<u64>(),
                            ) == 0i32
                            {
                                if (view::characters(str_value).len() > (9i32 as u64))
                                    && (ffi::strcmp(
                                        ((view::characters(str_value).first).wrapping_offset(
                                            view::characters(str_value).len() as isize,
                                        ))
                                        .wrapping_offset(-(9i32 as isize)),
                                        c_text(c"_meta.xml"),
                                    ) == 0i32)
                                {
                                    let second_slash: u64 = ffi::basic_string_find_3(
                                        str_value,
                                        47i8,
                                        *loc_length.cast::<u64>(),
                                    );
                                    let shortcode_2_storage = std::pin::pin!(Storage::<32>::new(
                                        Some(ffi::drop_basic_string)
                                    ));
                                    let shortcode_2 = shortcode_2_storage.create(|dst| {
                                        ffi::basic_string_substr(
                                            dst,
                                            str_value,
                                            *loc_length.cast::<u64>(),
                                            second_slash.wrapping_sub(*loc_length.cast::<u64>()),
                                        );
                                    });
                                    let level_storage = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let level = level_storage.create(|dst| {
                                        ffi::basic_string_substr(
                                            dst,
                                            str_value,
                                            second_slash.wrapping_add(1i32 as u64),
                                            view::characters(str_value).len().wrapping_sub(
                                                second_slash.wrapping_add(1i32 as u64),
                                            ),
                                        );
                                    });
                                    ffi::basic_string_replace(
                                        level,
                                        view::characters(level)
                                            .len()
                                            .wrapping_sub(ffi::strlen(c_text(c"_meta.xml"))),
                                        ffi::strlen(c_text(c"_meta.xml")),
                                        c_text(c".xml"),
                                    );
                                    let xml_path_storage = std::pin::pin!(Storage::<32>::new(
                                        Some(ffi::drop_basic_string)
                                    ));
                                    let xml_path = {
                                        let tmp_283 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        xml_path_storage.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_283.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        this.add(MOD_INSTANCE_PATH),
                                                        c_text(c"/"),
                                                    );
                                                }),
                                                str_value,
                                            );
                                        })
                                    };
                                    if ffi::file_exist(view::characters(xml_path).first) {
                                        let _err_2: i32 = 0i32;
                                        if ffi::file_readable(view::characters(xml_path).first) {
                                            let doc_2_storage =
                                                std::pin::pin!(Storage::<160>::new(Some(
                                                    ffi::drop_ti_xml_document,
                                                )));
                                            let doc_2 = doc_2_storage.create(|dst| {
                                                ffi::init_ti_xml_document(
                                                    dst,
                                                    view::characters(xml_path).first,
                                                );
                                            });
                                            ffi::ti_xml_document_load_file(doc_2);
                                            if ffi::ti_xml_document_error(doc_2) {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1433,
                                                    )
                                                    .bytes(b"Error when parsing ")
                                                    .text(xml_path)
                                                    .c_string(ffi::ti_xml_document_error_desc(
                                                        doc_2,
                                                    ))
                                                    .newline();
                                                }
                                                loop {
                                                    {
                                                        let v_75: Ptr = NULL;
                                                        if !v_75.is_null() {
                                                            {
                                                                let tmp_286 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1434)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_broken_xml()))
                                                                    .bytes(b" on row ")
                                                                    .number((tmp_286.put(ffi::ti_xml_base_row(v_75))).cast::<i32>().read())
                                                                    .newline();
                                                            }
                                                        } else {
                                                            {
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1434)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_broken_xml()))
                                                                    .newline();
                                                            }
                                                        }
                                                        append_mask(
                                                            this.add(MOD_INSTANCE_VALID),
                                                            ffi::global_k_validity_broken_xml(),
                                                        );
                                                    }
                                                    if !false {
                                                        break;
                                                    }
                                                }
                                            }
                                            let h_doc_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let h_doc_2 = h_doc_2_storage.create(|dst| {
                                                ffi::init_ti_xml_handle(dst, doc_2);
                                            });
                                            let mut p_elem_2: Ptr = NULL;
                                            let h_root_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let h_root_2 = h_root_2_storage.create(|dst| {
                                                ffi::init_ti_xml_handle(dst, NULL);
                                            });
                                            {
                                                let tmp_288 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                p_elem_2 = ffi::ti_xml_handle_element(
                                                    tmp_288.create(|dst| {
                                                        ffi::ti_xml_handle_first_child_element(
                                                            dst, h_doc_2,
                                                        );
                                                    }),
                                                );
                                            }
                                            if p_elem_2.is_null() {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"modloading.cpp",
                                                        1443,
                                                    )
                                                    .bytes(b"Unable to load level metadata file ")
                                                    .text(xml_path)
                                                    .bytes(b" broken xml file.")
                                                    .newline();
                                                }
                                                loop {
                                                    {
                                                        let v_76: Ptr = NULL;
                                                        if !v_76.is_null() {
                                                            {
                                                                let tmp_291 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1444)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_broken_xml()))
                                                                    .bytes(b" on row ")
                                                                    .number((tmp_291.put(ffi::ti_xml_base_row(v_76))).cast::<i32>().read())
                                                                    .newline();
                                                            }
                                                        } else {
                                                            {
                                                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1444)
                                                                    .bytes(b"Error when parsing mod.xml for mod ")
                                                                    .c_string(this.add(MOD_INSTANCE_ID))
                                                                    .bytes(b" error ")
                                                                    .c_string(ffi::mod_validity_string(ffi::global_k_validity_broken_xml()))
                                                                    .newline();
                                                            }
                                                        }
                                                        append_mask(
                                                            this.add(MOD_INSTANCE_VALID),
                                                            ffi::global_k_validity_broken_xml(),
                                                        );
                                                    }
                                                    if !false {
                                                        break;
                                                    }
                                                }
                                            } else {
                                                {
                                                    let tmp_293 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_294 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    tmp_294.create(|dst| {
                                                        ffi::ti_xml_handle_assign(
                                                            dst,
                                                            h_root_2,
                                                            tmp_293.create(|dst| {
                                                                ffi::init_ti_xml_handle(
                                                                    dst, p_elem_2,
                                                                );
                                                            }),
                                                        );
                                                    });
                                                }
                                                {
                                                    let tmp_295 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    p_elem_2 = ffi::ti_xml_handle_element(
                                                        tmp_295.create(|dst| {
                                                            ffi::ti_xml_handle_first_child(
                                                                dst,
                                                                h_root_2,
                                                                c_text(c"LoadTip"),
                                                            );
                                                        }),
                                                    );
                                                }
                                                if !p_elem_2.is_null() {
                                                    ffi::basic_string_assign_3(
                                                        (ffi::map_at_2(
                                                            (ffi::map_at(this.add(MOD_INSTANCE_LANGUAGE_DATA), shortcode_2)).add(LANGUAGE_DATA_PER_LEVEL_DATA),
                                                             level
                                                        )).add(LEVEL_LOCALIZATION_DATA_LOADING_SCREEN_TIP),
                                                         ffi::ti_xml_element_get_text(p_elem_2)
                                                    );
                                                }
                                                {
                                                    let tmp_296 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    p_elem_2 = ffi::ti_xml_handle_element(
                                                        tmp_296.create(|dst| {
                                                            ffi::ti_xml_handle_first_child(
                                                                dst,
                                                                h_root_2,
                                                                c_text(c"Title"),
                                                            );
                                                        }),
                                                    );
                                                }
                                                if !p_elem_2.is_null() {
                                                    ffi::basic_string_assign_3(
                                                        (ffi::map_at_2(
                                                            (ffi::map_at(
                                                                this.add(
                                                                    MOD_INSTANCE_LANGUAGE_DATA,
                                                                ),
                                                                shortcode_2,
                                                            ))
                                                            .add(LANGUAGE_DATA_PER_LEVEL_DATA),
                                                            level,
                                                        ))
                                                        .add(LEVEL_LOCALIZATION_DATA_NAME),
                                                        ffi::ti_xml_element_get_text(p_elem_2),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if (((is_root && ffi::std_different(str_value, c_text(c"Data")))
                                && ffi::std_different(str_value, c_text(c"mod.xml")))
                                && ffi::std_different(str_value, c_text(c"Localized")))
                                && ffi::std_different(str_value, c_text(c"weapon_categories.xml"))
                            {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"modloading.cpp",
                                        1462,
                                    )
                                    .bytes(b"Mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b" has an unexpected file in its root: ")
                                    .text(str_value)
                                    .newline();
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
            let versions = view::elements::<32>(this.add(MOD_INSTANCE_SUPPORTED_VERSIONS));
            if (0..versions.len())
                .any(|i| crate::version::version::supports(crate::text::bytes(versions.get(i))))
            {
                *this
                    .add(MOD_INSTANCE_EXPLICIT_VERSION_SUPPORT)
                    .cast::<bool>() = true;
            }
        }
        if ffi::strmtch(
            c_text(c"com-wolfire-lugaru-campaign"),
            ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
        ) {
            *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
        } else {
            if ffi::strmtch(
                c_text(c"com-wolfire-overgrowth-campaign"),
                ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
            ) {
                *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
            } else {
                if ffi::strmtch(
                    c_text(c"com-wolfire-overgrowth-core"),
                    ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                ) {
                    *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                } else {
                    if ffi::strmtch(
                        c_text(c"com-wolfire-timbles-therium"),
                        ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                    ) {
                        *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                    } else {
                        if ffi::strmtch(
                            c_text(c"com-wolfire-drika"),
                            ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                        ) {
                            *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                        } else {
                            if ffi::strmtch(
                                c_text(c"com-wolfire-versus"),
                                ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                            ) {
                                *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                            } else {
                                if ffi::strmtch(
                                    c_text(c"com-wolfire-versus-online"),
                                    ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                                ) {
                                    *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                                } else {
                                    if ffi::strmtch(
                                        c_text(c"com-wolfire-sandbox-levels"),
                                        ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                                    ) {
                                        *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                                    } else {
                                        if ffi::strmtch(
                                            c_text(c"com-wolfire-arena"),
                                            ffi::fixed_string_as_const_char(
                                                this.add(MOD_INSTANCE_ID),
                                            ),
                                        ) {
                                            *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = true;
                                        } else {
                                            *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() = false;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() {
            if !ffi::mod_instance_activate(this, true) {
                {
                    crate::logging::Line::new(WARNING, b"__", b"modloading.cpp", 1516)
                        .bytes(b"FAILED ACTIVATING CORE MOD \x22")
                        .c_string(this.add(MOD_INSTANCE_ID))
                        .bytes(b"\x22")
                        .newline();
                }
            }
        } else {
            if ffi::mod_instance_can_activate(this) {
                if ffi::active_mods_parser_has_mod_instance(
                    ffi::mod_loading_instance().add(MOD_LOADING_ACP),
                    ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                    *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>(),
                ) {
                    let mi_2_storage = std::pin::pin!(Storage::<108>::new(None));
                    let mi_2 = mi_2_storage.create(|dst| {
                        ffi::active_mods_parser_get_mod_instance(
                            dst,
                            ffi::mod_loading_instance().add(MOD_LOADING_ACP),
                            ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                            *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>(),
                        );
                    });
                    ffi::mod_instance_activate(
                        this,
                        *mi_2.add(MOD_INSTANCE_ACTIVATED).cast::<bool>(),
                    );
                } else {
                    let mut active_index_ss_storage =
                        Box::pin(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                    let active_index_ss_storage = active_index_ss_storage.as_mut();
                    let active_index_ss = active_index_ss_storage.create(|dst| {
                        ffi::init_basic_stringstream(dst);
                    });
                    if (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                        == (MOD_SOURCE_STEAMWORKS as i32)
                    {
                        ffi::std_append(
                            ffi::std_append(
                                ffi::std_append(
                                    ffi::std_append(
                                        ffi::std_append(
                                            active_index_ss.add(16),
                                            c_text(c"mod_activated["),
                                        ),
                                        ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                                    ),
                                    c_text(c"_"),
                                ),
                                ffi::fixed_string_as_const_char_4(this.add(MOD_INSTANCE_VERSION)),
                            ),
                            c_text(c"_steam]"),
                        );
                    } else {
                        ffi::std_append(
                            ffi::std_append(
                                ffi::std_append(
                                    ffi::std_append(
                                        ffi::std_append(
                                            active_index_ss.add(16),
                                            c_text(c"mod_activated["),
                                        ),
                                        ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
                                    ),
                                    c_text(c"_"),
                                ),
                                ffi::fixed_string_as_const_char_4(this.add(MOD_INSTANCE_VERSION)),
                            ),
                            c_text(c"]"),
                        );
                    }
                    let active_index_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let active_index = active_index_storage.create(|dst| {
                        ffi::basic_stringstream_str(dst, active_index_ss);
                    });
                    // If we don't have anything in the state file, pull in from config.
                    // Then remove value from old config.
                    if ffi::config_has_key(ffi::global_config(), active_index) {
                        ffi::mod_instance_activate(
                            this,
                            ffi::string_variant_to_bool(ffi::config_at(
                                ffi::global_config(),
                                active_index,
                            )),
                        );
                        // Save to file immediately to ensure that the information isn't lost.
                        // Purging the value as it shouldn't be in the config.txt file in the long run.
                        {
                            let tmp_309 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::config_remove_config(
                                ffi::global_config(),
                                tmp_309.create(|dst| {
                                    ffi::init_basic_string_2(dst, active_index);
                                }),
                            );
                        }
                        {
                            let tmp_310 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_311 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_312 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_313 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::active_mods_parser_save(
                                ffi::mod_loading_instance().add(MOD_LOADING_ACP),
                                tmp_313.create(|dst| {
                                    ffi::assemble_path_2(
                                        dst,
                                        tmp_311.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                view::characters(tmp_310.create(|dst| {
                                                    ffi::get_write_path(
                                                        dst,
                                                        ffi::global_core_game_mod_id(),
                                                    );
                                                }))
                                                .first,
                                            );
                                        }),
                                        tmp_312.create(|dst| {
                                            ffi::init_basic_string_3(dst, c_text(c"modconfig.xml"));
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        {
                            match *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32 {
                                key if key == (MOD_SOURCE_LOCAL_MOD_FOLDER as i32) => {
                                    ffi::mod_instance_activate(
                                        this,
                                        enabled_by_default
                                            && ffi::anonymous_namespace_is_bundled_mod(
                                                this.add(MOD_INSTANCE_PATH),
                                            ),
                                    );
                                }
                                key if key == (MOD_SOURCE_STEAMWORKS as i32) => {
                                    ffi::mod_instance_activate(this, true);
                                }
                                key if key == (MOD_SOURCE_UNKNOWN as i32) => {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"modloading.cpp",
                                        1548,
                                    )
                                    .bytes(b"Unhandled mod source")
                                    .newline();
                                }
                                _ => {}
                            }
                        }
                    }
                }
            } else {
                // Don't call Activate because we might not own our id and version, basically we are perpertually deactivated.
                *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() = false;
            }
        }
    }
}

// ModInstance::IsValid
pub(crate) unsafe extern "C" fn mod_instance_is_valid(this: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            view::elements::<32>(tmp.create(|dst| {
                ffi::mod_instance_get_validity_errors_arr(dst, this);
            }))
            .is_empty()
        }
    }
}

// ModInstance::CanActivate
pub(crate) unsafe extern "C" fn mod_instance_can_activate(this: Ptr) -> bool {
    unsafe {
        !mod_instance_get_validity(this)
            .intersects(mask(ffi::global_k_validity_activation_breaking_error_mask()))
    }
}

// ModInstance::IsActive
pub(crate) unsafe extern "C" fn mod_instance_is_active(this: Ptr) -> bool {
    unsafe { *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() }
}

// ModInstance::IsCore
pub(crate) unsafe extern "C" fn mod_instance_is_core(this: Ptr) -> bool {
    unsafe { *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() }
}

// ModInstance::GetSid
/// The installed manifest owns these fixed, terminated strings. Read both
/// during the current pass, before the mod list can be reloaded.
pub(crate) unsafe fn profile_identity<'a>(item: Ptr) -> Option<(&'a str, &'a str)> {
    unsafe {
        let id = std::ffi::CStr::from_ptr(item.add(MOD_INSTANCE_ID).cast());
        let name = std::ffi::CStr::from_ptr(item.add(MOD_INSTANCE_NAME).cast());
        Some((id.to_str().ok()?, name.to_str().ok()?))
    }
}

pub(crate) unsafe extern "C" fn mod_instance_get_sid(this: Ptr) -> i32 {
    unsafe { this.add(MOD_INSTANCE_SID).cast::<i32>().read() }
}

// ModInstance::Activate
pub(crate) unsafe extern "C" fn mod_instance_activate(this: Ptr, mut value: bool) -> bool {
    unsafe {
        let mut ret_value: bool = false;
        let prev_active: bool = *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>();
        if *this.add(MOD_INSTANCE_IS_CORE).cast::<bool>() {
            value = true;
        }
        if ((value as i32) != (*this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() as i32))
            && ffi::anonymous_namespace_session_contract_locked(this)
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"modloading.cpp", 1588)
                    .bytes(b"Leave the current session before changing ")
                    .c_string(this.add(MOD_INSTANCE_NAME))
                    .newline();
            }
            return false;
        }
        if (value as i32) == (*this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() as i32) {
            ret_value = true;
        } else {
            if (value as i32) == (false as i32) {
                ffi::remove_path(
                    view::characters(this.add(MOD_INSTANCE_PATH)).first,
                    K_MOD_PATHS,
                );
                *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() = false;
                ret_value = true;
            } else {
                if ffi::mod_instance_can_activate(this) {
                    if ffi::add_mod_path(
                        std::ffi::CStr::from_ptr(
                            view::characters(this.add(MOD_INSTANCE_PATH)).first.cast(),
                        ),
                        ffi::mod_instance_get_sid(this),
                        std::ffi::CStr::from_ptr(this.add(MOD_INSTANCE_ID).cast()),
                    ) {
                        {
                            crate::logging::Line::new(INFO, b"__", b"modloading.cpp", 1599)
                                .bytes(b"Added mod path to filesystem")
                                .newline();
                        }
                        *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() = true;
                        ret_value = true;
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1603)
                                .bytes(b"Can't activate mod, can't add path to filesystem")
                                .newline();
                        }
                        *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() = false;
                        ret_value = false;
                    }
                } else {
                    {
                        match *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32 {
                            key if key == (MOD_SOURCE_LOCAL_MOD_FOLDER as i32) => {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1610)
                                    .bytes(b"Can't activate invalid local mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b"_")
                                    .c_string(this.add(MOD_INSTANCE_VERSION))
                                    .newline();
                            }
                            key if key == (MOD_SOURCE_STEAMWORKS as i32) => {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1613)
                                    .bytes(b"Can't activate invalid steam mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b"_")
                                    .c_string(this.add(MOD_INSTANCE_VERSION))
                                    .newline();
                            }
                            key if key == (MOD_SOURCE_UNKNOWN as i32) => {
                                crate::logging::Line::new(ERROR, b"__", b"modloading.cpp", 1616)
                                    .bytes(b"Can't activate invalid unknown mod ")
                                    .c_string(this.add(MOD_INSTANCE_ID))
                                    .bytes(b"_")
                                    .c_string(this.add(MOD_INSTANCE_VERSION))
                                    .newline();
                            }
                            _ => {}
                        }
                    }
                    ret_value = false;
                }
            }
        }
        ffi::active_mods_parser_set_mod_instance_active(
            ffi::mod_loading_instance().add(MOD_LOADING_ACP),
            ffi::fixed_string_as_const_char(this.add(MOD_INSTANCE_ID)),
            *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>(),
            *this.add(MOD_INSTANCE_ACTIVE).cast::<bool>(),
            ffi::fixed_string_as_const_char_4(this.add(MOD_INSTANCE_VERSION)),
        );
        if (*this.add(MOD_INSTANCE_ACTIVE).cast::<bool>() as i32) != (prev_active as i32) {
            let loader = ffi::mod_loading_instance();
            priority::mounts(loader, Some(this));
            ffi::mod_loading_trigger_mod_activation_callback(loader, this);
            ffi::mod_loading_rebuild_localization(ffi::mod_loading_instance());
        }
        ret_value
    }
}

// ModInstance::NeedsRestart
pub(crate) unsafe extern "C" fn mod_instance_needs_restart(this: Ptr) -> bool {
    unsafe { *this.add(MOD_INSTANCE_NEEDS_RESTART).cast::<bool>() }
}

// ModInstance::SupportsOnline
pub(crate) unsafe extern "C" fn mod_instance_supports_online(this: Ptr) -> bool {
    unsafe {
        *this.add(MOD_INSTANCE_SUPPORTS_ONLINE).cast::<bool>()
            || !(ffi::mod_loading_online_adapter_for(ffi::mod_loading_instance(), this)).is_null()
    }
}

// ModInstance::SessionVersion
pub(crate) unsafe extern "C" fn mod_instance_session_version(this: Ptr, network: bool) -> Ptr {
    unsafe {
        let own_version: Ptr = if network {
            this.add(MOD_INSTANCE_SESSION)
                .add(SESSION_CONTRACT_NETWORK_VERSION)
        } else {
            this.add(MOD_INSTANCE_SESSION)
                .add(SESSION_CONTRACT_SAVE_VERSION)
        };
        if view::characters(own_version).is_empty() {
            let adapter: Ptr =
                ffi::mod_loading_online_adapter_for(ffi::mod_loading_instance(), this);
            if !adapter.is_null() {
                return adapter.add(ONLINE_ADAPTER_VERSION);
            }
        }
        own_version
    }
}

// ModInstance::ExplicitVersionSupport
pub(crate) unsafe extern "C" fn mod_instance_explicit_version_support(this: Ptr) -> bool {
    unsafe {
        *this
            .add(MOD_INSTANCE_EXPLICIT_VERSION_SUPPORT)
            .cast::<bool>()
    }
}

// ModInstance::IsOwnedByCurrentUser
pub(crate) unsafe extern "C" fn mod_instance_is_owned_by_current_user(this: Ptr) -> bool {
    unsafe {
        if (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
            == (MOD_SOURCE_STEAMWORKS as i32)
        {
            false
        } else {
            false
        }
    }
}

// ModInstance::IsSubscribed
pub(crate) unsafe extern "C" fn mod_instance_is_subscribed(this: Ptr) -> bool {
    unsafe {
        (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32) != (MOD_SOURCE_STEAMWORKS as i32)
    }
}

// ModInstance::IsInstalled
pub(crate) unsafe extern "C" fn mod_instance_is_installed(this: Ptr) -> bool {
    unsafe {
        (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32) != (MOD_SOURCE_STEAMWORKS as i32)
    }
}

// ModInstance::IsFavorite
pub(crate) unsafe extern "C" fn mod_instance_is_favorite(this: Ptr) -> bool {
    unsafe {
        if (*this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
            == (MOD_SOURCE_STEAMWORKS as i32)
        {
            false
        } else {
            false
        }
    }
}

// ModInstance::GetUserVote
pub(crate) unsafe extern "C" fn mod_instance_get_user_vote(_this: Ptr) -> u32 {
    K_VOTE_UNKNOWN
}

// ModInstance::RequestUnsubscribe
pub(crate) unsafe extern "C" fn mod_instance_request_unsubscribe(_this: Ptr) {
    {}
}

// ModInstance::RequestSubscribe
pub(crate) unsafe extern "C" fn mod_instance_request_subscribe(_this: Ptr) {
    {}
}

// ModInstance::RequestVoteSet
pub(crate) unsafe extern "C" fn mod_instance_request_vote_set(_this: Ptr, _voteup: bool) {
    {}
}

// ModInstance::RequestFavoriteSet
pub(crate) unsafe extern "C" fn mod_instance_request_favorite_set(_this: Ptr, _fav: bool) {
    {}
}

// ModInstance::GetModsourceString
pub(crate) unsafe extern "C" fn mod_instance_get_modsource_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32 {
                key if key == (MOD_SOURCE_LOCAL_MOD_FOLDER as i32) => {
                    return c_text(c"Local Mod");
                }
                key if key == (MOD_SOURCE_STEAMWORKS as i32) => {
                    return c_text(c"Steam Workshop");
                }
                key if key == (MOD_SOURCE_UNKNOWN as i32) => {
                    return c_text(c"Unknown");
                }
                _ => {}
            }
        }
        c_text(c"")
    }
}

// ModInstance::GetTagsListString
pub(crate) unsafe extern "C" fn mod_instance_get_tags_list_string(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let ss_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let ss = ss_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        let tag_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let tag_it = tag_it_storage.create(|dst| {
            ffi::set_begin(dst, this.add(MOD_INSTANCE_TAGS));
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tag_it,
                tmp.create(|dst| {
                    ffi::set_end(dst, this.add(MOD_INSTANCE_TAGS));
                }),
            )
        } {
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_equal_3(
                    tag_it,
                    tmp_2.create(|dst| {
                        ffi::set_begin(dst, this.add(MOD_INSTANCE_TAGS));
                    }),
                )
            } {
                ffi::std_append_2(ss.add(16), ffi::rb_tree_const_iterator_star(tag_it));
            } else {
                ffi::std_append_2(
                    ffi::std_append(ss.add(16), c_text(c",")),
                    ffi::rb_tree_const_iterator_star(tag_it),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::rb_tree_const_iterator_next(dst, tag_it, 0i32);
                });
            }
        }
        ffi::basic_stringstream_str(output, ss);
        output
    }
}

// ModInstance::GetFileCollisions
pub(crate) unsafe extern "C" fn mod_instance_get_file_collisions(
    output: Ptr,
    lhs: Ptr,
    rhs: Ptr,
) -> Ptr {
    unsafe { providers::files(output, lhs, rhs) }
}

pub(crate) use crate::ModValidity as Validity;
unsafe fn mask(p: Ptr) -> Validity {
    unsafe { p.cast::<Validity>().read() }
}
unsafe fn append_mask(p: Ptr, q: Ptr) -> Ptr {
    unsafe {
        p.cast::<Validity>().write(mask(p).union(mask(q)));
    }
    p
}
unsafe fn test_mask(p: Ptr, q: Ptr) -> bool {
    unsafe { mask(p).intersects(mask(q)) }
}

// ModInstance::GetValidity
pub(crate) unsafe extern "C" fn mod_instance_get_validity(this: Ptr) -> Validity {
    unsafe { providers::validity(this, providers::catalog(mod_loading_instance())) }
}

// ModInstance::GenerateValidityErrorsArr
pub(crate) unsafe extern "C" fn mod_instance_generate_validity_errors_arr(
    output: Ptr,
    val: Ptr,
    instance: Ptr,
) -> Ptr {
    unsafe {
        let e_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let e = e_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        if test_mask(val, ffi::global_k_validity_id_collision()) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"ID Collision"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_active_mod_collision()) {
            if instance.is_null() {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::vector_push_back_3(
                        e,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_3(
                                dst,
                                c_text(c"File collisions with another active mod"),
                            );
                        }),
                    );
                }
            } else {
                let modit_storage = std::pin::pin!(Storage::<8>::new(None));
                let modit = modit_storage.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<8>(ffi::mod_loading_instance().add(MOD_LOADING_MODS))
                            .first,
                    );
                });
                while {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    view::cursor(modit)
                        != view::cursor(tmp_4.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<8>(
                                    ffi::mod_loading_instance().add(MOD_LOADING_MODS),
                                )
                                .last,
                            );
                        }))
                } {
                    {
                        if mod_instance_get_sid(*view::cursor(modit).cast::<Ptr>())
                            != mod_instance_get_sid(instance)
                        {
                            // Files that don't collide.
                            let intersection_cleaned_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            let intersection_cleaned = intersection_cleaned_storage.create(|dst| {
                                ffi::mod_instance_get_file_collisions(
                                    dst,
                                    instance,
                                    *view::cursor(modit).cast::<Ptr>(),
                                );
                            });
                            if (view::elements::<32>(intersection_cleaned).len() > (0i32 as u64))
                                && *((*view::cursor(modit).cast::<Ptr>()).add(MOD_INSTANCE_ACTIVE))
                                    .cast::<bool>()
                            {
                                let text_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let text = {
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    text_storage.create(|dst|{
                                        ffi::std_add_4(
                                            dst,
                                             tmp_8.create(|dst|{
                                                ffi::std_add_4(
                                                    dst,
                                                     tmp_7.create(|dst|{
                                                        ffi::std_add_4(
                                                            dst,
                                                             tmp_6.create(|dst|{
                                                                ffi::std_add_4(
                                                                    dst,
                                                                     tmp_5.create(|dst|{
                                                                        ffi::init_basic_string_3(dst, c_text(c"File collisions with mod \x22"));
                                                                    }),
                                                                     ffi::fixed_string_c_str((*view::cursor(modit).cast::<Ptr>()).add(MOD_INSTANCE_NAME))
                                                                );
                                                            }),
                                                             c_text(c"\x22 (")
                                                        );
                                                    }),
                                                     ffi::fixed_string_c_str_2((*view::cursor(modit).cast::<Ptr>()).add(MOD_INSTANCE_ID))
                                                );
                                            }),
                                             c_text(c"): ")
                                        );
                                    })
                                };
                                {
                                    let mut i: u32 = 0i32 as u32;
                                    while (i as u64)
                                        < view::elements::<32>(intersection_cleaned).len()
                                    {
                                        {
                                            ffi::basic_string_add_assign(
                                                text,
                                                view::elements::<32>(intersection_cleaned)
                                                    .get(i as u64),
                                            );
                                            if (i as u64)
                                                != (view::elements::<32>(intersection_cleaned)
                                                    .len())
                                                .wrapping_sub(1i32 as u64)
                                            {
                                                ffi::basic_string_add_assign_2(text, c_text(c", "));
                                            }
                                        }
                                        i = i.wrapping_add(1u32);
                                    }
                                }
                                ffi::vector_push_back_11(e, text);
                            }
                        }
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_3.create(|dst| {
                            ffi::normal_iterator_next_2(dst, modit, 0i32);
                        });
                    }
                }
            }
        }
        if test_mask(val, ffi::global_k_validity_broken_xml()) {
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Mod Xml Is Broken"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_invalid_version()) {
            {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_10.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Version Invalid"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_read_rights()) {
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_11.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"MissingReadRights"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_xml()) {
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_12.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Mod Xml"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_unloaded()) {
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_13.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Unloaded"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_unsupported_overgrowth_version()) {
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_14.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Current version of the game not explicitly supported"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_no_data_on_disk()) {
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_15.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"No Data On Disk"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_steamworks_error()) {
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_16.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Steamworks error"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_not_installed()) {
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_17.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Not Installed"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_not_subscribed()) {
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_18.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Not Subscribed"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_id_too_long()) {
            {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_19.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"ID Is Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_id_missing()) {
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_20.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"ID Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_id_invalid()) {
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                     tmp_21.create(|dst|{
                        ffi::init_basic_string_3(
                            dst,
                             c_text(c"ID Invalid, it must only contain lower-case characters, numbers, or dashes")
                        );
                    })
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_name_too_long()) {
            {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_22.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Name Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_version_too_long()) {
            {
                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_23.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Version Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_author_too_long()) {
            {
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_24.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Author Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_description_too_long()) {
            {
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_25.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Description Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_thumbnail_max_length()) {
            {
                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_26.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Thumbnail Max Length"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_tags_list_too_long()) {
            {
                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_27.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Tags List Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_title_too_long()) {
            {
                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_28.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Title Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_title_missing()) {
            {
                let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_29.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Title Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_path_too_long()) {
            {
                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_30.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Path Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_path_missing()) {
            {
                let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_31.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Path Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_path_invalid()) {
            {
                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_32.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Path Invalid"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_category_too_long()) {
            {
                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_33.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Category Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_category_missing()) {
            {
                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_34.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Menu Item Category Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_invalid_tag()) {
            {
                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_35.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Invalid Tag"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_name()) {
            {
                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_36.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Name"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_author()) {
            {
                let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_37.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Author"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_description()) {
            {
                let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_38.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Description"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_thumbnail()) {
            {
                let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_39.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Thumbnail"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_thumbnail_file()) {
            {
                let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_40.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Thumbnail File"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_missing_version()) {
            {
                let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_41.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Missing Version"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_title_too_long()) {
            {
                let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_42.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Campaign Title Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_title_missing()) {
            {
                let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_43.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Campaign Title Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_type_too_long()) {
            {
                let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_44.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Campaign Type Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_type_missing()) {
            {
                let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_45.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Campaign Type Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_title_too_long()) {
            {
                let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_46.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Title Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_title_missing()) {
            {
                let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_47.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Title Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_path_too_long()) {
            {
                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_48.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Path Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_path_missing()) {
            {
                let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_49.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Path Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_path_invalid()) {
            {
                let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_50.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Path Invalid"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_thumbnail_too_long()) {
            {
                let tmp_51 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_51.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Thumbnail Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_thumbnail_missing()) {
            {
                let tmp_52 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_52.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Thumbnail Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_level_thumbnail_invalid()) {
            {
                let tmp_53 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_53.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Level Thumbnail Invalid"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_title_too_long()) {
            {
                let tmp_54 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_54.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Title Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_title_missing()) {
            {
                let tmp_55 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_55.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Title Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_category_too_long()) {
            {
                let tmp_56 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_56.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Category Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_category_missing()) {
            {
                let tmp_57 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_57.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Category Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_path_too_long()) {
            {
                let tmp_58 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_58.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Path Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_path_missing()) {
            {
                let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_59.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Path Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_path_file_missing()) {
            {
                let tmp_60 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_60.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Path File Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_thumbnail_too_long()) {
            {
                let tmp_61 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_61.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Thumbnail Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_thumbnail_missing()) {
            {
                let tmp_62 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_62.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Thumbnail Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_item_thumbnail_file_missing()) {
            {
                let tmp_63 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_63.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Item Thumbnail File Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_category_too_long()) {
            {
                let tmp_64 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_64.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Category Too Long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_category_missing()) {
            {
                let tmp_65 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_65.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Category Missing"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_invalid_preview_image()) {
            {
                let tmp_66 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_66.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Invalid Preview Image"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_invalid_supported_version()) {
            {
                let tmp_67 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_67.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Invalid Supported Version"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_invalid_level_hook_file()) {
            {
                let tmp_68 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_68.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Invalid Level Hook File"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_invalid_need_restart()) {
            {
                let tmp_69 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_69.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Invalid Need Restart"));
                    }),
                );
            }
        }
        if test_mask(
            val,
            ffi::global_k_validity_campaign_is_linear_invalid_enum(),
        ) {
            {
                let tmp_70 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_70.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Invalid is_linear Campaign Attribute"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_thumbnail_missing()) {
            {
                let tmp_71 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_71.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Campaign Thumbnail Attribute Missing"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_thumbnail_too_long()) {
            {
                let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_72.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Campaign Thumbnail Attribute Too Long"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_thumbnail_invalid()) {
            {
                let tmp_73 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_73.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Campaign Thumbnail Attribute Invalid"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_thumbnail_too_long()) {
            {
                let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_74.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Menu Item Thumbnail Attribute Too Long"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_menu_item_thumbnail_invalid()) {
            {
                let tmp_75 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_75.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            c_text(c"Menu Item Thumbnail Attribute Invalid"),
                        );
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_id_too_long()) {
            {
                let tmp_76 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_76.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Campaign ID too long"));
                    }),
                );
            }
        }
        if test_mask(val, ffi::global_k_validity_campaign_id_missing()) {
            {
                let tmp_77 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back_3(
                    e,
                    tmp_77.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"Campaign IDs are missing"));
                    }),
                );
            }
        }
        // These metadata checks were added without their corresponding UI errors.
        static ONCE_METADATA_ERRORS: OnceValue<320> = OnceValue::new(None);
        let metadata_errors = ONCE_METADATA_ERRORS.get(|dst| {
            {
                zero_bytes(dst, 320);
                {
                    zero_bytes(dst.add(0), 16);
                    *dst.add(0).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_campaign_menu_music_too_long();
                    *dst.add(0).add(8).cast::<Ptr>() = c_text(c"Campaign menu music path too long");
                };
                {
                    zero_bytes(dst.add(16), 16);
                    *dst.add(16).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_campaign_menu_music_missing();
                    *dst.add(16).add(8).cast::<Ptr>() = c_text(c"Campaign menu music missing");
                };
                {
                    zero_bytes(dst.add(32), 16);
                    *dst.add(32).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_campaign_menu_script_too_long();
                    *dst.add(32).add(8).cast::<Ptr>() =
                        c_text(c"Campaign menu script path too long");
                };
                {
                    zero_bytes(dst.add(48), 16);
                    *dst.add(48).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_main_script_too_long();
                    *dst.add(48).add(8).cast::<Ptr>() = c_text(c"Main script path too long");
                };
                {
                    zero_bytes(dst.add(64), 16);
                    *dst.add(64).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_attribute_id_too_long();
                    *dst.add(64).add(8).cast::<Ptr>() = c_text(c"Attribute ID too long");
                };
                {
                    zero_bytes(dst.add(80), 16);
                    *dst.add(80).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_attribute_id_invalid();
                    *dst.add(80).add(8).cast::<Ptr>() = c_text(c"Invalid attribute ID");
                };
                {
                    zero_bytes(dst.add(96), 16);
                    *dst.add(96).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_attribute_value_too_long();
                    *dst.add(96).add(8).cast::<Ptr>() = c_text(c"Attribute value too long");
                };
                {
                    zero_bytes(dst.add(112), 16);
                    *dst.add(112).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_attribute_value_invalid();
                    *dst.add(112).add(8).cast::<Ptr>() = c_text(c"Invalid attribute value");
                };
                {
                    zero_bytes(dst.add(128), 16);
                    *dst.add(128).add(0).cast::<Ptr>() = ffi::global_k_validity_level_id_too_long();
                    *dst.add(128).add(8).cast::<Ptr>() = c_text(c"Level ID too long");
                };
                {
                    zero_bytes(dst.add(144), 16);
                    *dst.add(144).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_level_parameter_name_too_long();
                    *dst.add(144).add(8).cast::<Ptr>() = c_text(c"Level parameter name too long");
                };
                {
                    zero_bytes(dst.add(160), 16);
                    *dst.add(160).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_level_parameter_name_missing();
                    *dst.add(160).add(8).cast::<Ptr>() = c_text(c"Level parameter name missing");
                };
                {
                    zero_bytes(dst.add(176), 16);
                    *dst.add(176).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_level_parameter_value_too_long();
                    *dst.add(176).add(8).cast::<Ptr>() = c_text(c"Level parameter value too long");
                };
                {
                    zero_bytes(dst.add(192), 16);
                    *dst.add(192).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_level_parameter_value_missing();
                    *dst.add(192).add(8).cast::<Ptr>() = c_text(c"Level parameter value missing");
                };
                {
                    zero_bytes(dst.add(208), 16);
                    *dst.add(208).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_level_parameter_type_too_long();
                    *dst.add(208).add(8).cast::<Ptr>() = c_text(c"Level parameter type too long");
                };
                {
                    zero_bytes(dst.add(224), 16);
                    *dst.add(224).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_pose_name_too_long();
                    *dst.add(224).add(8).cast::<Ptr>() = c_text(c"Pose name too long");
                };
                {
                    zero_bytes(dst.add(240), 16);
                    *dst.add(240).add(0).cast::<Ptr>() = ffi::global_k_validity_pose_name_missing();
                    *dst.add(240).add(8).cast::<Ptr>() = c_text(c"Pose name missing");
                };
                {
                    zero_bytes(dst.add(256), 16);
                    *dst.add(256).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_pose_path_too_long();
                    *dst.add(256).add(8).cast::<Ptr>() = c_text(c"Pose path too long");
                };
                {
                    zero_bytes(dst.add(272), 16);
                    *dst.add(272).add(0).cast::<Ptr>() = ffi::global_k_validity_pose_path_missing();
                    *dst.add(272).add(8).cast::<Ptr>() = c_text(c"Pose path missing");
                };
                {
                    zero_bytes(dst.add(288), 16);
                    *dst.add(288).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_pose_command_too_long();
                    *dst.add(288).add(8).cast::<Ptr>() = c_text(c"Pose command too long");
                };
                {
                    zero_bytes(dst.add(304), 16);
                    *dst.add(304).add(0).cast::<Ptr>() =
                        ffi::global_k_validity_pose_command_missing();
                    *dst.add(304).add(8).cast::<Ptr>() = c_text(c"Pose command missing");
                };
            };
        });
        {
            let range1: Ptr = metadata_errors;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((20i64 as isize) * 16);
            while begin1 != end1 {
                {
                    let error: Ptr = begin1;
                    {
                        if test_mask(val, *error.add(0).cast::<Ptr>()) {
                            {
                                let tmp_78 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::vector_push_back_3(
                                    e,
                                    tmp_78.create(|dst| {
                                        ffi::init_basic_string_3(dst, *error.add(8).cast::<Ptr>());
                                    }),
                                );
                            }
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 16);
            }
        }
        ffi::init_vector_11(output, e);
        output
    }
}

// ModInstance::GetValidityErrorsArr
pub(crate) unsafe extern "C" fn mod_instance_get_validity_errors_arr(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::mod_instance_generate_validity_errors_arr(
                output,
                tmp.put(ffi::mod_instance_get_validity(this)),
                this,
            );
            output
        }
    }
}

// ModInstance::GetFullAbsThumbnailPath
pub(crate) unsafe extern "C" fn mod_instance_get_full_abs_thumbnail_path(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::find_file_path(
                output,
                view::characters(tmp.create(|dst| {
                    ffi::assemble_path_3(
                        dst,
                        view::characters(this.add(MOD_INSTANCE_PATH)).first,
                        ffi::fixed_string_c_str(this.add(MOD_INSTANCE_THUMBNAIL)),
                    );
                }))
                .first,
                K_ABS_PATH as i32,
                true,
            );
            output
        }
    }
}

// ModInstance::GetValidityErrors
pub(crate) unsafe extern "C" fn mod_instance_get_validity_errors(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::mod_instance_generate_validity_errors(
                output,
                tmp.put(ffi::mod_instance_get_validity(this)),
                this,
            );
            output
        }
    }
}

// ModInstance::GenerateValidityErrors
pub(crate) unsafe extern "C" fn mod_instance_generate_validity_errors(
    output: Ptr,
    v: Ptr,
    instance: Ptr,
) -> Ptr {
    unsafe {
        let e_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let e = e_storage.create(|dst| {
            ffi::mod_instance_generate_validity_errors_arr(dst, v, instance);
        });
        let ss_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let ss = ss_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<32>(e).len() {
                {
                    ffi::std_append_2(ss.add(16), view::elements::<32>(e).get(i));
                    if i < (view::elements::<32>(e).len()).wrapping_sub(1i32 as u64) {
                        ffi::std_append(ss.add(16), c_text(c", "));
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        ffi::basic_stringstream_str(output, ss);
        output
    }
}

// ModLoading::GetMod
pub(crate) unsafe extern "C" fn mod_loading_get_mod(this: Ptr, path: Ptr) -> Ptr {
    unsafe {
        view::elements::<8>(this.add(MOD_LOADING_MODS)).find(|entry| {
            let instance = entry.cast::<Ptr>().read();
            ffi::std_equal_2(instance.add(MOD_INSTANCE_PATH), path)
        })
    }
}

// ModLoading::GetMod
pub(crate) unsafe extern "C" fn mod_loading_get_mod_2(this: Ptr, sid: i32) -> Ptr {
    // Discovery order matters for inactive duplicates.
    unsafe {
        providers::catalog(this)
            .iter()
            .copied()
            .find(|&item| mod_instance_get_sid(item) == sid)
            .unwrap_or(NULL)
    }
}

pub(crate) unsafe extern "C" fn mod_loading_get_mod_name(output: Ptr, this: Ptr, sid: i32) -> Ptr {
    unsafe {
        if sid == ffi::global_core_game_mod_id().cast::<i32>().read() {
            ffi::init_basic_string_3(output, c_text(c"Core Engine"));
        } else {
            let item = mod_loading_get_mod_2(this, sid);
            if item.is_null() {
                ffi::init_basic_string_3(output, c_text(c"Unknown"));
            } else {
                ffi::fixed_string_str_4(output, item.add(MOD_INSTANCE_NAME));
            }
        }
    }
    output
}

pub(crate) unsafe extern "C" fn mod_loading_get_mod_id(output: Ptr, this: Ptr, sid: i32) -> Ptr {
    unsafe {
        if sid != ffi::global_core_game_mod_id().cast::<i32>().read() {
            let item = mod_loading_get_mod_2(this, sid);
            if !item.is_null() {
                ffi::fixed_string_str_2(output, item.add(MOD_INSTANCE_ID));
                return output;
            }
            crate::logging::Line::new(WARNING, b"__", b"modloading.cpp", 2527)
                .bytes(b"Got an invalid mod id, returning core id")
                .newline();
        }
        crate::text::empty(output);
    }
    output
}

// ModLoading::IsActive
pub(crate) unsafe extern "C" fn mod_loading_is_active(this: Ptr, sid: i32) -> bool {
    unsafe { providers::active(this, |item| mod_instance_get_sid(item) == sid) }
}

// ModLoading::OnlineAdapterFor
pub(crate) unsafe extern "C" fn mod_loading_online_adapter_for(this: Ptr, target: Ptr) -> Ptr {
    unsafe { providers::adapter(this, target) }
}

// ModLoading::GetSessionFeature
pub(crate) unsafe extern "C" fn mod_loading_get_session_feature(this: Ptr, feature: Ptr) -> Ptr {
    unsafe { provider(this, crate::text::bytes(feature)) }
}

// ModLoading::GetCampaign
pub(crate) unsafe extern "C" fn mod_loading_get_campaign(
    output: Ptr,
    this: Ptr,
    campaign_id: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(MOD_LOADING_MODS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        if ffi::mod_instance_is_active(*mod_value.cast::<Ptr>()) {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while (j as u64)
                                    < view::elements::<1168>(
                                        (*mod_value.cast::<Ptr>()).add(MOD_INSTANCE_CAMPAIGNS),
                                    )
                                    .len()
                                {
                                    {
                                        if ffi::strmtch_2(
                                            ffi::fixed_string_as_const_char(
                                                (view::elements::<1168>(
                                                    (*mod_value.cast::<Ptr>())
                                                        .add(MOD_INSTANCE_CAMPAIGNS),
                                                )
                                                .get(j as u64))
                                                .add(CAMPAIGN_ID),
                                            ),
                                            campaign_id,
                                        ) {
                                            ffi::init_campaign_2(
                                                output,
                                                view::elements::<1168>(
                                                    (*mod_value.cast::<Ptr>())
                                                        .add(MOD_INSTANCE_CAMPAIGNS),
                                                )
                                                .get(j as u64),
                                            );
                                            return output;
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_campaign(output);
        output
    }
}

// ModLoading::GetCampaigns
pub(crate) unsafe extern "C" fn mod_loading_get_campaigns(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let campaigns_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let campaigns = campaigns_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        {
            let range1: Ptr = this.add(MOD_LOADING_MODS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        if ffi::mod_instance_is_active(*mod_value.cast::<Ptr>()) {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while (j as u64)
                                    < view::elements::<1168>(
                                        (*mod_value.cast::<Ptr>()).add(MOD_INSTANCE_CAMPAIGNS),
                                    )
                                    .len()
                                {
                                    {
                                        if ffi::strlen(ffi::fixed_string_as_const_char(
                                            (view::elements::<1168>(
                                                (*mod_value.cast::<Ptr>())
                                                    .add(MOD_INSTANCE_CAMPAIGNS),
                                            )
                                            .get(j as u64))
                                            .add(CAMPAIGN_TITLE),
                                        )) > (0i32 as u64)
                                        {
                                            ffi::vector_push_back_6(
                                                campaigns,
                                                view::elements::<1168>(
                                                    (*mod_value.cast::<Ptr>())
                                                        .add(MOD_INSTANCE_CAMPAIGNS),
                                                )
                                                .get(j as u64),
                                            );
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_vector_15(output, campaigns);
        output
    }
}

// ModLoading::GetAllMods
pub(crate) unsafe extern "C" fn mod_loading_get_all_mods(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let lmods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let lmods = lmods_storage.create(|dst| {
            ffi::init_vector_16(dst);
        });
        {
            let range1: Ptr = this.add(MOD_LOADING_MODS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_push_back_12(lmods, mod_value);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_vector_17(output, lmods);
        output
    }
}

// ModLoading::AddMod
pub(crate) unsafe extern "C" fn mod_loading_add_mod(this: Ptr, path: Ptr) {
    unsafe {
        let modit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modit = modit_storage.put(ffi::mod_loading_get_mod(this, path));
        {
            crate::logging::Line::new(INFO, b"__", b"modloading.cpp", 2672)
                .bytes(b"Added mod: ")
                .text(path)
                .newline();
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modit)
                == view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).last);
                }))
        } {
            let mut mod_instance: Ptr = ffi::new_mod_instance(path);
            ffi::vector_push_back_12(
                this.add(MOD_LOADING_MODS),
                (&raw mut mod_instance).cast::<u8>(),
            );
        }
    }
}

// ModLoading::WhichCampaignLevelBelongsTo
pub(crate) unsafe extern "C" fn mod_loading_which_campaign_level_belongs_to(
    output: Ptr,
    this: Ptr,
    level_path: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = this.add(MOD_LOADING_MODS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        if ffi::mod_instance_is_active(*mod_value.cast::<Ptr>()) {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while (j as u64)
                                    < view::elements::<1168>(
                                        (*mod_value.cast::<Ptr>()).add(MOD_INSTANCE_CAMPAIGNS),
                                    )
                                    .len()
                                {
                                    {
                                        {
                                            let range4: Ptr = (view::elements::<1168>(
                                                (*mod_value.cast::<Ptr>())
                                                    .add(MOD_INSTANCE_CAMPAIGNS),
                                            )
                                            .get(j as u64))
                                            .add(CAMPAIGN_LEVELS);
                                            let begin4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin4 = begin4_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<824>(range4).first,
                                                );
                                            });
                                            let end4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end4 = end4_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<824>(range4).last,
                                                );
                                            });
                                            while view::cursor(begin4) != view::cursor(end4) {
                                                {
                                                    let level: Ptr = view::cursor(begin4);
                                                    {
                                                        if {
                                                            let tmp =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string,)
                                                                ));
                                                            let tmp_2 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            let tmp_3 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::std_equal_2(
                                                                tmp_3.create(|dst|{
                                                                    ffi::std_add_5(
                                                                        dst,
                                                                         tmp.create(|dst|{ffi::init_basic_string_3(dst, c_text(c"Data/Levels/"));}),
                                                                         tmp_2.create(|dst|{ffi::fixed_string_str(dst, level.add(LEVEL_PATH));})
                                                                    );
                                                                }),
                                                                 level_path
                                                            )
                                                        } {
                                                            ffi::fixed_string_str_2(
                                                                output,
                                                                (view::elements::<1168>(
                                                                    (*mod_value.cast::<Ptr>()).add(
                                                                        MOD_INSTANCE_CAMPAIGNS,
                                                                    ),
                                                                )
                                                                .get(j as u64))
                                                                .add(CAMPAIGN_ID),
                                                            );
                                                            return output;
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin4, 824);
                                            }
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_basic_string_3(output, c_text(c""));
        output
    }
}

// ModLoading::RemoveMod
pub(crate) unsafe extern "C" fn mod_loading_remove_mod(this: Ptr, path: Ptr) {
    unsafe {
        let modit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modit = modit_storage.put(ffi::mod_loading_get_mod(this, path));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modit)
                != view::cursor(tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).last);
                }))
        } {
            let removed: Ptr = *view::cursor(modit).cast::<Ptr>();
            if ffi::mod_instance_is_active(removed)
                && ffi::anonymous_namespace_session_contract_locked(removed)
            {
                return;
            }
            {
                crate::logging::Line::new(INFO, b"__", b"modloading.cpp", 2700)
                    .bytes(b"Removed mod: ")
                    .text(path)
                    .newline();
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        this.add(MOD_LOADING_MODS),
                        tmp_3.create(|dst| {
                            ffi::init_normal_iterator_2(dst, modit);
                        }),
                    );
                });
            }
            // The installation may have moved. Drop the old mount while retaining
            // the activation preference for the replacement with the same ID.
            if ffi::mod_instance_is_active(removed) {
                ffi::remove_path(view::characters(path).first, K_MOD_PATHS);
                ffi::mod_loading_trigger_mod_activation_callback(this, removed);
                ffi::mod_loading_rebuild_localization(this);
            }
            ffi::delete_mod_instance(removed);
        }
    }
}

// ModLoading::ReloadMod
pub(crate) unsafe extern "C" fn mod_loading_reload_mod(this: Ptr, path: Ptr) {
    unsafe {
        let modit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modit = modit_storage.put(ffi::mod_loading_get_mod(this, path));
        {
            crate::logging::Line::new(INFO, b"__", b"modloading.cpp", 2715)
                .bytes(b"Reload mod: ")
                .text(path)
                .newline();
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).last);
                }))
        } {
            ffi::mod_instance_reload(*view::cursor(modit).cast::<Ptr>());
        }
    }
}

// ModLoading::Reload
pub(crate) unsafe extern "C" fn mod_loading_reload(this: Ptr) {
    unsafe {
        ffi::mod_loading_detect_mods(this);
        let modit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modit = modit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).first);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).last);
                }))
        } {
            {
                ffi::mod_instance_reload(*view::cursor(modit).cast::<Ptr>());
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next_2(dst, modit, 0i32);
                });
            }
        }
    }
}

// ModLoading::InitMods
pub(crate) unsafe extern "C" fn mod_loading_init_mods(this: Ptr) {
    unsafe {
        ffi::mod_loading_detect_mods(this);
    }
}

// LocalManifestID
unsafe fn local_manifest_id(output: Ptr, directory: Ptr) -> Ptr {
    unsafe {
        let document_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let document = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            document_storage.create(|dst| {
                ffi::init_ti_xml_document(
                    dst,
                    view::characters(tmp_2.create(|dst| {
                        ffi::assemble_path_2(
                            dst,
                            directory,
                            tmp.create(|dst| {
                                ffi::init_basic_string_3(dst, c_text(c"mod.xml"));
                            }),
                        );
                    }))
                    .first,
                );
            })
        };
        if !ffi::ti_xml_document_load_file(document) {
            ffi::init_basic_string(output);
            return output;
        }
        let id: Ptr = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_element(tmp_5.create(|dst| {
                ffi::ti_xml_handle_first_child(
                    dst,
                    tmp_4.create(|dst| {
                        ffi::ti_xml_handle_first_child_element(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::init_ti_xml_handle(dst, document);
                            }),
                        );
                    }),
                    c_text(c"Id"),
                );
            }))
        };
        ffi::init_basic_string_3(
            output,
            if !id.is_null() && !ffi::ti_xml_element_get_text(id).is_null() {
                ffi::ti_xml_element_get_text(id)
            } else {
                c_text(c"")
            },
        );
        output
    }
}

// ModLoading::DetectMods
pub(crate) unsafe extern "C" fn mod_loading_detect_mods(this: Ptr) {
    unsafe {
        let new_mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let new_mods = new_mods_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        let source_mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let source_mods = source_mods_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            for root in &crate::internal::filesystem::mounts().data {
                {
                    // Source checkouts keep optional, separately installable mods here.
                    let source_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let source = source_storage.create(|dst| {
                        ffi::assemble_path_3(
                            dst,
                            root.path.as_ptr().cast_mut().cast(),
                            c_text(c"mod"),
                        );
                    });
                    if ffi::check_file_access(view::characters(source).first) {
                        ffi::get_subdirectories(view::characters(source).first, source_mods);
                    }
                    let ss_storage =
                        std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                    let ss = ss_storage.create(|dst| {
                        ffi::init_basic_stringstream(dst);
                    });
                    ffi::std_append(ss.add(16), root.path.as_ptr().cast_mut().cast());
                    // TODO: Use config var instead.
                    ffi::std_append(ss.add(16), c_text(c"Data/Mods/"));
                    let path_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let path = path_storage.create(|dst| {
                        ffi::init_basic_string(dst);
                    });
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign_2(
                            path,
                            tmp_2.create(|dst| {
                                ffi::case_correct(
                                    dst,
                                    tmp.create(|dst| {
                                        ffi::basic_stringstream_str(dst, ss);
                                    }),
                                );
                            }),
                        );
                    }
                    if ffi::check_file_access(view::characters(path).first) {
                        ffi::get_subdirectories(view::characters(path).first, new_mods);
                    }
                }
            }
        }
        let ss_2_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let ss_2 = ss_2_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::std_append(ss_2.add(16), ffi::global_write_path());
        // TODO: Use config var instead.
        ffi::std_append(ss_2.add(16), c_text(c"Data/Mods/"));
        let path_2_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path_2 = path_2_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                path_2,
                tmp_4.create(|dst| {
                    ffi::case_correct(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::basic_stringstream_str(dst, ss_2);
                        }),
                    );
                }),
            );
        }
        {
            crate::logging::Line::new(INFO, b"__", b"modloading.cpp", 2769)
                .bytes(b"Looking for mods in ")
                .text(path_2)
                .newline();
        }
        if ffi::check_file_access(view::characters(path_2).first) {
            ffi::get_subdirectories(view::characters(path_2).first, new_mods);
        }
        let verified_mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let verified_mods = verified_mods_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let range1: Ptr = new_mods;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let new_mod: Ptr = view::cursor(begin1);
                    {
                        let mut already_in_list: bool = false;
                        let mut has_mod_xml: bool = false;
                        if {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::check_file_access(
                                view::characters(tmp_6.create(|dst| {
                                    ffi::std_add_2(dst, new_mod, c_text(c"/mod.xml"));
                                }))
                                .first,
                            )
                        } {
                            has_mod_xml = true;
                        }
                        if has_mod_xml {
                            {
                                let range3: Ptr = verified_mods;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let verified_mod: Ptr = view::cursor(begin3);
                                        {
                                            if {
                                                let tmp_7 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_8 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::are_same(
                                                    view::characters(tmp_7.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            new_mod,
                                                            c_text(c"/mod.xml"),
                                                        );
                                                    }))
                                                    .first,
                                                    view::characters(tmp_8.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            verified_mod,
                                                            c_text(c"/mod.xml"),
                                                        );
                                                    }))
                                                    .first,
                                                )
                                            } {
                                                already_in_list = true;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 32);
                                }
                            }
                            if (already_in_list as i32) == (false as i32) {
                                ffi::vector_push_back_11(verified_mods, new_mod);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        if !(view::elements::<32>(source_mods).is_empty()) {
            // An installed copy may be renamed, modified or linked to the tree.
            // It owns the menu row and the saved activation choice in all cases.
            let installed_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let installed = installed_storage.create(|dst| {
                ffi::init_set(dst);
            });
            {
                let range2: Ptr = verified_mods;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let directory: Ptr = view::cursor(begin2);
                        {
                            {
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_10.create(|dst| {
                                    ffi::set_insert_2(
                                        dst,
                                        installed,
                                        tmp_9.create(|dst| {
                                            local_manifest_id(dst, directory);
                                        }),
                                    );
                                });
                            }
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
            {
                let range2_2: Ptr = source_mods;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let directory_2: Ptr = view::cursor(begin2_2);
                        {
                            let id_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let id = id_storage.create(|dst| {
                                local_manifest_id(dst, directory_2);
                            });
                            if {
                                let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                                !view::characters(id).is_empty()
                                    && *((tmp_11.create(|dst| {
                                        ffi::set_insert(dst, installed, id);
                                    }))
                                    .add(PAIR_SECOND_2))
                                    .cast::<bool>()
                            } {
                                ffi::vector_push_back_11(verified_mods, directory_2);
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 32);
                }
            }
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            ffi::mod_loading_set_mods(
                this,
                tmp_12.create(|dst| {
                    ffi::init_vector_14(dst, verified_mods);
                }),
            );
        }
    }
}

// ModLoading::SetMods
pub(crate) unsafe extern "C" fn mod_loading_set_mods(this: Ptr, modpaths: Ptr) {
    unsafe { priority::reconcile(this, modpaths) }
}

// ModLoading::TriggerModActivationCallback
pub(crate) unsafe extern "C" fn mod_loading_trigger_mod_activation_callback(
    this: Ptr,
    mod_value: Ptr,
) {
    unsafe {
        ffi::local_profiles_mods_changed();
        ffi::weapon_categories_invalidate();
        ffi::pv_p_rules_invalidate();
        ffi::clear_file_lookups();
        let callbackit_storage = std::pin::pin!(Storage::<8>::new(None));
        let callbackit = callbackit_storage.create(|dst| {
            ffi::init_normal_iterator_3(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign_2(
                    callbackit,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(MOD_LOADING_CALLBACKS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(callbackit)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(MOD_LOADING_CALLBACKS)).last,
                        );
                    }))
            } {
                {
                    ffi::mod_loading_callback_mod_activation_change(
                        *view::cursor(callbackit).cast::<Ptr>(),
                        mod_value,
                    );
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next_3(dst, callbackit, 0i32);
                    });
                }
            }
        }
    }
}

// ModLoading::GetMods
pub(crate) unsafe extern "C" fn mod_loading_get_mods(this: Ptr) -> Ptr {
    unsafe { this.add(MOD_LOADING_MODS) }
}

// ModLoading::GetModsSid
pub(crate) unsafe extern "C" fn mod_loading_get_mods_sid(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let vals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let vals = vals_storage.create(|dst| {
            ffi::init_vector_12(dst);
        });
        {
            let range1: Ptr = this.add(MOD_LOADING_MODS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_13(
                                vals,
                                tmp.put(ffi::mod_instance_get_sid(*mod_value.cast::<Ptr>())),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_vector_13(output, vals);
        output
    }
}

// ModLoading::RegisterCallback
pub(crate) unsafe extern "C" fn mod_loading_register_callback(this: Ptr, mut callback: Ptr) {
    unsafe {
        ffi::vector_push_back_14(
            this.add(MOD_LOADING_CALLBACKS),
            (&raw mut callback).cast::<u8>(),
        );
    }
}

// ModLoading::DeRegisterCallback
pub(crate) unsafe extern "C" fn mod_loading_de_register_callback(this: Ptr, mut callback: Ptr) {
    unsafe {
        let callbackit_storage = std::pin::pin!(Storage::<8>::new(None));
        let callbackit = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            callbackit_storage.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(MOD_LOADING_CALLBACKS)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(MOD_LOADING_CALLBACKS)).last,
                        );
                    }),
                    (&raw mut callback).cast::<u8>(),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(callbackit)
                != view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<8>(this.add(MOD_LOADING_CALLBACKS)).last,
                    );
                }))
        } {
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                tmp_5.create(|dst| {
                    ffi::vector_erase_2(
                        dst,
                        this.add(MOD_LOADING_CALLBACKS),
                        tmp_4.create(|dst| {
                            ffi::init_normal_iterator_4(dst, callbackit);
                        }),
                    );
                });
            }
        }
    }
}

// ModLoading::Instance
pub(crate) unsafe extern "C" fn mod_loading_instance() -> Ptr {
    unsafe { ffi::global_instance() }
}

// ModLoading::Initialize
pub(crate) unsafe extern "C" fn mod_loading_initialize(this: Ptr) {
    unsafe {
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::assemble_path_2(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_3(
                            dst,
                            view::characters(tmp.create(|dst| {
                                ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                            }))
                            .first,
                        );
                    }),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_3(dst, c_text(c"modconfig.xml"));
                    }),
                );
            })
        };
        if (ffi::is_file(view::characters(path).first) as i32) == (false as i32) {
            ffi::active_mods_parser_save(this.add(MOD_LOADING_ACP), path);
        } else {
            ffi::active_mods_parser_load(this.add(MOD_LOADING_ACP), path);
        }
    }
}

// ModLoading::Dispose
pub(crate) unsafe extern "C" fn mod_loading_dispose(this: Ptr) {
    unsafe {
        ffi::mod_loading_save_mod_config(this);
    }
}

// ModLoading::SaveModConfig
pub(crate) unsafe extern "C" fn mod_loading_save_mod_config(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::active_mods_parser_save(
                this.add(MOD_LOADING_ACP),
                tmp_4.create(|dst| {
                    ffi::assemble_path_2(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_3(
                                dst,
                                view::characters(tmp.create(|dst| {
                                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                }))
                                .first,
                            );
                        }),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_3(dst, c_text(c"modconfig.xml"));
                        }),
                    );
                }),
            );
        }
    }
}

// ModLoading::ActiveLevelHooks
pub(crate) unsafe extern "C" fn mod_loading_active_level_hooks(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let modit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modit = modit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).first);
        });
        let files_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let files = files_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).last);
                }))
        } {
            'body_1: {
                if ffi::mod_instance_is_active(*view::cursor(modit).cast::<Ptr>()) {
                    if ffi::online_is_client(ffi::online_instance()) {
                        let adapter: Ptr = ffi::mod_loading_online_adapter_for(
                            this,
                            *view::cursor(modit).cast::<Ptr>(),
                        );
                        if !adapter.is_null()
                            && *adapter.add(ONLINE_ADAPTER_HOST_LEVEL_HOOKS).cast::<bool>()
                        {
                            break 'body_1;
                        }
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_7.create(|dst| {
                            ffi::vector_insert(
                                dst,
                                files,
                                tmp_4.create(|dst| {
                                    ffi::init_normal_iterator_5(
                                        dst,
                                        tmp_3.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(files).last,
                                            );
                                        }),
                                    );
                                }),
                                tmp_5.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<32>(
                                            (*view::cursor(modit).cast::<Ptr>())
                                                .add(MOD_INSTANCE_LEVEL_HOOK_FILES),
                                        )
                                        .first,
                                    );
                                }),
                                tmp_6.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<32>(
                                            (*view::cursor(modit).cast::<Ptr>())
                                                .add(MOD_INSTANCE_LEVEL_HOOK_FILES),
                                        )
                                        .last,
                                    );
                                }),
                            );
                        });
                    }
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next_2(dst, modit, 0i32);
                });
            }
        }
        ffi::init_vector_11(output, files);
        output
    }
}

// ModLoading::RebuildLocalization
pub(crate) unsafe extern "C" fn mod_loading_rebuild_localization(this: Ptr) {
    unsafe {
        let modit_storage = std::pin::pin!(Storage::<8>::new(None));
        let modit = modit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).first);
        });
        ffi::clear_locale();
        let current_language_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let _current_language = {
            current_language_storage.create(|dst| {
                ffi::string_variant_str(
                    dst,
                    crate::internal::config::lookup::global_value("language"),
                );
            })
        };
        while {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(modit)
                != view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(MOD_LOADING_MODS)).last);
                }))
        } {
            {
                if ffi::mod_instance_is_active(*view::cursor(modit).cast::<Ptr>()) {
                    let lditer_storage = std::pin::pin!(Storage::<8>::new(None));
                    let lditer = lditer_storage.create(|dst| {
                        ffi::map_begin(
                            dst,
                            (*view::cursor(modit).cast::<Ptr>()).add(MOD_INSTANCE_LANGUAGE_DATA),
                        );
                    });
                    while {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_4(
                            lditer,
                            tmp_4.create(|dst| {
                                ffi::map_end(
                                    dst,
                                    (*view::cursor(modit).cast::<Ptr>())
                                        .add(MOD_INSTANCE_LANGUAGE_DATA),
                                );
                            }),
                        )
                    } {
                        {
                            ffi::add_locale(
                                view::characters(ffi::rb_tree_iterator_get(lditer).add(PAIR_FIRST))
                                    .first,
                                view::characters(
                                    ffi::rb_tree_iterator_get(lditer)
                                        .add(PAIR_SECOND_3)
                                        .add(LANGUAGE_DATA_LANGUAGE),
                                )
                                .first,
                                view::characters(
                                    ffi::rb_tree_iterator_get(lditer)
                                        .add(PAIR_SECOND_3)
                                        .add(LANGUAGE_DATA_LOCAL_LANGUAGE),
                                )
                                .first,
                            );
                            let per_level_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                            let per_level_iter = per_level_iter_storage.create(|dst| {
                                ffi::map_begin_2(
                                    dst,
                                    ffi::rb_tree_iterator_get(lditer)
                                        .add(PAIR_SECOND_3)
                                        .add(LANGUAGE_DATA_PER_LEVEL_DATA),
                                );
                            });
                            while {
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different_5(
                                    per_level_iter,
                                    tmp_5.create(|dst| {
                                        ffi::map_end_2(
                                            dst,
                                            ffi::rb_tree_iterator_get(lditer)
                                                .add(PAIR_SECOND_3)
                                                .add(LANGUAGE_DATA_PER_LEVEL_DATA),
                                        );
                                    }),
                                )
                            } {
                                {
                                    ffi::add_level_name(
                                        view::characters(
                                            ffi::rb_tree_iterator_get(lditer).add(PAIR_FIRST),
                                        )
                                        .first,
                                        view::characters(
                                            ffi::rb_tree_iterator_get_2(per_level_iter)
                                                .add(PAIR_FIRST_2),
                                        )
                                        .first,
                                        view::characters(
                                            ffi::rb_tree_iterator_get_2(per_level_iter)
                                                .add(PAIR_SECOND_4)
                                                .add(LEVEL_LOCALIZATION_DATA_NAME),
                                        )
                                        .first,
                                    );
                                    ffi::add_level_tip(
                                        view::characters(
                                            ffi::rb_tree_iterator_get(lditer).add(PAIR_FIRST),
                                        )
                                        .first,
                                        view::characters(
                                            ffi::rb_tree_iterator_get_2(per_level_iter)
                                                .add(PAIR_FIRST_2),
                                        )
                                        .first,
                                        view::characters(
                                            ffi::rb_tree_iterator_get_2(per_level_iter)
                                                .add(PAIR_SECOND_4)
                                                .add(LEVEL_LOCALIZATION_DATA_LOADING_SCREEN_TIP),
                                        )
                                        .first,
                                    );
                                }
                                ffi::rb_tree_iterator_next_2(per_level_iter);
                            }
                        }
                        ffi::rb_tree_iterator_next(lditer);
                    }
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                tmp_2.create(|dst| {
                    ffi::normal_iterator_next_2(dst, modit, 0i32);
                });
            }
        }
    }
}

// operator<<

// operator<<

// Resolve in load order. Multiple installed providers may advertise the
// same feature. Only the first *active* provider supplies the session rules.
unsafe fn provider(loader: Ptr, feature: &[u8]) -> Ptr {
    if feature.is_empty() {
        return NULL;
    }
    unsafe {
        for &instance in providers::catalog(loader) {
            let session = instance.add(MOD_INSTANCE_SESSION);
            if mod_instance_is_active(instance)
                && crate::text::bytes(session.add(SESSION_CONTRACT_FEATURE)) == feature
            {
                return session;
            }
        }
    }
    NULL
}

/// Resolve the contract once and copy out scalar rules. No SDK string or
/// pointer to a mod survives the next catalog change. Absent rules are zero,
/// while an absent provider leaves the caller's feature defaults in effect.
pub(crate) unsafe fn rules<const N: usize>(feature: &str, keys: [&[u8]; N]) -> Option<[f64; N]> {
    unsafe {
        let session = provider(mod_loading_instance(), feature.as_bytes());
        if session.is_null() {
            return None;
        }
        let table = session.add(SESSION_CONTRACT_RULES);
        Some(keys.map(|key| {
            view::tree::lookup::Key::text_pair(table, key)
                .map_or(0.0, |pair| pair.add(32).cast::<f64>().read())
        }))
    }
}

// Copy a small family of rules while the mod catalogue is pinned. No
// reference crosses a script callback or a subsequent mod refresh.
pub(crate) unsafe fn prefixed_rules(feature: &str, prefix: &[u8]) -> Vec<(Vec<u8>, f64)> {
    let mut result = Vec::new();
    unsafe {
        let session = provider(mod_loading_instance(), feature.as_bytes());
        if !session.is_null() {
            view::tree::visit(session.add(SESSION_CONTRACT_RULES), |pair| {
                if let Some(key) = crate::text::bytes(pair).strip_prefix(prefix) {
                    result.push((key.to_vec(), pair.add(32).cast::<f64>().read()));
                }
            });
        }
    }
    result
}

pub(crate) unsafe fn enabled(feature: &str) -> bool {
    unsafe { !provider(mod_loading_instance(), feature.as_bytes()).is_null() }
}

pub(crate) unsafe fn has_feature(loader: Ptr, feature: Ptr) -> bool {
    unsafe { !mod_loading_get_session_feature(loader, feature).is_null() }
}

// Resolve names in the same loaded mod catalog that supplies the campaign
// menu. GetCampaign takes a mutable argument, so pass a private copy. Keep
// the campaign alive until every borrowed name has been consumed.
pub(crate) unsafe fn lich_catalog_levels(
    campaign: Ptr,
    context: Ptr,
    emit: unsafe extern "C" fn(Ptr, Ptr, Ptr),
) {
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        let request = name.create(|p| crate::text::copy(p, campaign));
        let owner = std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
        let data = owner.create(|p| mod_loading_get_campaign(p, mod_loading_instance(), request));
        let levels = view::elements::<824>(data.add(CAMPAIGN_LEVELS));
        for i in 0..levels.len() {
            let level = levels.get(i);
            let path = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
            let id = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
            emit(
                context,
                path.create(|p| crate::text::from_c(p, level.add(LEVEL_PATH))),
                id.create(|p| crate::text::from_c(p, level.add(LEVEL_ID))),
            );
        }
    }
}

// Take a snapshot of active contracts before the first callback. Adapter
// versions are valid handshake requirements but never imply script access.
pub(crate) unsafe fn session_contracts(
    only: Option<&[u8]>,
) -> crate::online::session_mods::registry::Registry {
    use crate::online::session_mods::registry::{Provider, Registry};
    use crate::text::bytes;
    unsafe {
        let list = crate::view::elements::<8>(mod_loading_get_mods(mod_loading_instance()));
        let mut active = Vec::new();
        for i in 0..list.len() {
            let m = list.get(i).cast::<Ptr>().read();
            if !mod_instance_is_active(m) {
                continue;
            }
            let id = std::ffi::CStr::from_ptr(m.add(MOD_INSTANCE_ID).cast()).to_bytes();
            if only.is_some_and(|key| key != id) {
                continue;
            }
            let session = m.add(MOD_INSTANCE_SESSION);
            let sends = !bytes(session.add(SESSION_CONTRACT_NETWORK_VERSION)).is_empty();
            let script = sends || !bytes(session.add(SESSION_CONTRACT_SAVE_VERSION)).is_empty();
            let contract_string = |p| String::from_utf8_lossy(bytes(p)).into_owned();
            active.push(Provider {
                id: String::from_utf8_lossy(id).into_owned(),
                feature: contract_string(session.add(SESSION_CONTRACT_FEATURE)),
                network: contract_string(mod_instance_session_version(m, true)),
                save: contract_string(mod_instance_session_version(m, false)),
                sends,
                script,
            });
            if only.is_some() {
                break;
            }
        }
        Registry(active)
    }
}

// The SDK declares the activation callback before its virtual destructor.
pub(crate) mod callback_base {
    use crate::Ptr;
    crate::class::root_class!("18ModLoadingCallback";lichenthrope_storage::abstract_method,complete,delete);
    pub(crate) unsafe extern "C" fn complete(p: Ptr) {
        unsafe { p.cast::<*const ()>().write(VIRTUALS) }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<8>(p) }
    }
}

/// An empty mod handle has no assigned slot.
pub(crate) unsafe fn init_empty_id(p: crate::Ptr) {
    unsafe { p.cast::<i32>().write(-1) }
}
