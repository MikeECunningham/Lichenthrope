//! Mod validation bits use the same upper-word-first representation as
//! the original manifest API. Bit 0 belongs to the second word.
//! Source/Internal/modloading.cpp, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use crate::Ptr;
const fn words(mask: u128) -> [u64; 2] {
    [(mask >> 64) as u64, mask as u64]
}
macro_rules! flag {
    ($name:ident, $get:ident, $mask:expr) => {
        const $name: u128 = $mask;
        pub(crate) unsafe extern "C" fn $get() -> Ptr {
            static MASK: [u64; 2] = words($name);
            MASK.as_ptr().cast_mut().cast()
        }
    };
}
flag!(VALID, global_k_validity_valid, 0);
flag!(BROKEN_XML, global_k_validity_broken_xml, 1 << 0);
flag!(INVALID_VERSION, global_k_validity_invalid_version, 1 << 1);
flag!(
    MISSING_READ_RIGHTS,
    global_k_validity_missing_read_rights,
    1 << 2
);
flag!(MISSING_XML, global_k_validity_missing_xml, 1 << 3);
flag!(UNLOADED, global_k_validity_unloaded, 1 << 4);
flag!(
    UNSUPPORTED_OVERGROWTH_VERSION,
    global_k_validity_unsupported_overgrowth_version,
    1 << 5
);
flag!(NO_DATA_ON_DISK, global_k_validity_no_data_on_disk, 1 << 6);
flag!(STEAMWORKS_ERROR, global_k_validity_steamworks_error, 1 << 7);
flag!(NOT_INSTALLED, global_k_validity_not_installed, 1 << 8);
flag!(NOT_SUBSCRIBED, global_k_validity_not_subscribed, 1 << 9);
flag!(ID_TOO_LONG, global_k_validity_id_too_long, 1 << 10);
flag!(ID_MISSING, global_k_validity_id_missing, 1 << 11);
flag!(ID_INVALID, global_k_validity_id_invalid, 1 << 12);
flag!(NAME_TOO_LONG, global_k_validity_name_too_long, 1 << 13);
flag!(
    VERSION_TOO_LONG,
    global_k_validity_version_too_long,
    1 << 14
);
flag!(AUTHOR_TOO_LONG, global_k_validity_author_too_long, 1 << 15);
flag!(
    DESCRIPTION_TOO_LONG,
    global_k_validity_description_too_long,
    1 << 16
);
flag!(
    THUMBNAIL_MAX_LENGTH,
    global_k_validity_thumbnail_max_length,
    1 << 17
);
flag!(
    TAGS_LIST_TOO_LONG,
    global_k_validity_tags_list_too_long,
    1 << 18
);
flag!(
    MENU_ITEM_TITLE_TOO_LONG,
    global_k_validity_menu_item_title_too_long,
    1 << 19
);
flag!(
    MENU_ITEM_TITLE_MISSING,
    global_k_validity_menu_item_title_missing,
    1 << 20
);
flag!(
    MENU_ITEM_CATEGORY_TOO_LONG,
    global_k_validity_menu_item_category_too_long,
    1 << 21
);
flag!(
    MENU_ITEM_CATEGORY_MISSING,
    global_k_validity_menu_item_category_missing,
    1 << 22
);
flag!(
    MENU_ITEM_PATH_TOO_LONG,
    global_k_validity_menu_item_path_too_long,
    1 << 23
);
flag!(
    MENU_ITEM_PATH_MISSING,
    global_k_validity_menu_item_path_missing,
    1 << 24
);
flag!(
    MENU_ITEM_PATH_INVALID,
    global_k_validity_menu_item_path_invalid,
    1 << 25
);
flag!(INVALID_TAG, global_k_validity_invalid_tag, 1 << 26);
flag!(ID_COLLISION, global_k_validity_id_collision, 1 << 27);
flag!(
    ACTIVE_MOD_COLLISION,
    global_k_validity_active_mod_collision,
    1 << 28
);
flag!(MISSING_NAME, global_k_validity_missing_name, 1 << 29);
flag!(MISSING_AUTHOR, global_k_validity_missing_author, 1 << 30);
flag!(
    MISSING_DESCRIPTION,
    global_k_validity_missing_description,
    1 << 31
);
flag!(
    MISSING_THUMBNAIL,
    global_k_validity_missing_thumbnail,
    1 << 32
);
flag!(
    MISSING_THUMBNAIL_FILE,
    global_k_validity_missing_thumbnail_file,
    1 << 33
);
flag!(MISSING_VERSION, global_k_validity_missing_version, 1 << 34);
flag!(
    CAMPAIGN_TITLE_TOO_LONG,
    global_k_validity_campaign_title_too_long,
    1 << 35
);
flag!(
    CAMPAIGN_TITLE_MISSING,
    global_k_validity_campaign_title_missing,
    1 << 36
);
flag!(
    CAMPAIGN_TYPE_TOO_LONG,
    global_k_validity_campaign_type_too_long,
    1 << 37
);
flag!(
    CAMPAIGN_TYPE_MISSING,
    global_k_validity_campaign_type_missing,
    1 << 38
);
flag!(
    CAMPAIGN_IS_LINEAR_INVALID_ENUM,
    global_k_validity_campaign_is_linear_invalid_enum,
    1 << 39
);
flag!(
    LEVEL_TITLE_TOO_LONG,
    global_k_validity_level_title_too_long,
    1 << 40
);
flag!(
    LEVEL_TITLE_MISSING,
    global_k_validity_level_title_missing,
    1 << 41
);
flag!(
    LEVEL_PATH_TOO_LONG,
    global_k_validity_level_path_too_long,
    1 << 42
);
flag!(
    LEVEL_PATH_MISSING,
    global_k_validity_level_path_missing,
    1 << 43
);
flag!(
    LEVEL_PATH_INVALID,
    global_k_validity_level_path_invalid,
    1 << 44
);
flag!(
    LEVEL_THUMBNAIL_TOO_LONG,
    global_k_validity_level_thumbnail_too_long,
    1 << 45
);
flag!(
    LEVEL_THUMBNAIL_MISSING,
    global_k_validity_level_thumbnail_missing,
    1 << 46
);
flag!(
    LEVEL_THUMBNAIL_INVALID,
    global_k_validity_level_thumbnail_invalid,
    1 << 47
);
flag!(
    INVALID_PREVIEW_IMAGE,
    global_k_validity_invalid_preview_image,
    1 << 48
);
flag!(
    INVALID_SUPPORTED_VERSION,
    global_k_validity_invalid_supported_version,
    1 << 49
);
flag!(
    INVALID_LEVEL_HOOK_FILE,
    global_k_validity_invalid_level_hook_file,
    1 << 50
);
flag!(
    INVALID_NEED_RESTART,
    global_k_validity_invalid_need_restart,
    1 << 51
);
flag!(
    ITEM_TITLE_TOO_LONG,
    global_k_validity_item_title_too_long,
    1 << 52
);
flag!(
    ITEM_TITLE_MISSING,
    global_k_validity_item_title_missing,
    1 << 53
);
flag!(
    ITEM_CATEGORY_TOO_LONG,
    global_k_validity_item_category_too_long,
    1 << 54
);
flag!(
    ITEM_CATEGORY_MISSING,
    global_k_validity_item_category_missing,
    1 << 55
);
flag!(
    ITEM_PATH_TOO_LONG,
    global_k_validity_item_path_too_long,
    1 << 56
);
flag!(
    ITEM_PATH_MISSING,
    global_k_validity_item_path_missing,
    1 << 57
);
flag!(
    ITEM_PATH_FILE_MISSING,
    global_k_validity_item_path_file_missing,
    1 << 58
);
flag!(
    ITEM_THUMBNAIL_TOO_LONG,
    global_k_validity_item_thumbnail_too_long,
    1 << 59
);
flag!(
    ITEM_THUMBNAIL_MISSING,
    global_k_validity_item_thumbnail_missing,
    1 << 60
);
flag!(
    ITEM_THUMBNAIL_FILE_MISSING,
    global_k_validity_item_thumbnail_file_missing,
    1 << 61
);
flag!(
    CATEGORY_TOO_LONG,
    global_k_validity_category_too_long,
    1 << 62
);
flag!(
    CATEGORY_MISSING,
    global_k_validity_category_missing,
    1 << 63
);
flag!(
    CAMPAIGN_THUMBNAIL_MISSING,
    global_k_validity_campaign_thumbnail_missing,
    1 << 64
);
flag!(
    CAMPAIGN_THUMBNAIL_TOO_LONG,
    global_k_validity_campaign_thumbnail_too_long,
    1 << 65
);
flag!(
    CAMPAIGN_THUMBNAIL_INVALID,
    global_k_validity_campaign_thumbnail_invalid,
    1 << 66
);
flag!(
    MENU_ITEM_THUMBNAIL_TOO_LONG,
    global_k_validity_menu_item_thumbnail_too_long,
    1 << 67
);
flag!(
    MENU_ITEM_THUMBNAIL_INVALID,
    global_k_validity_menu_item_thumbnail_invalid,
    1 << 68
);
flag!(
    CAMPAIGN_MENU_MUSIC_TOO_LONG,
    global_k_validity_campaign_menu_music_too_long,
    1 << 69
);
flag!(
    CAMPAIGN_MENU_MUSIC_MISSING,
    global_k_validity_campaign_menu_music_missing,
    1 << 70
);
flag!(
    CAMPAIGN_MENU_SCRIPT_TOO_LONG,
    global_k_validity_campaign_menu_script_too_long,
    1 << 71
);
flag!(
    MAIN_SCRIPT_TOO_LONG,
    global_k_validity_main_script_too_long,
    1 << 72
);
flag!(
    ATTRIBUTE_ID_TOO_LONG,
    global_k_validity_attribute_id_too_long,
    1 << 73
);
flag!(
    ATTRIBUTE_ID_INVALID,
    global_k_validity_attribute_id_invalid,
    1 << 74
);
flag!(
    ATTRIBUTE_VALUE_TOO_LONG,
    global_k_validity_attribute_value_too_long,
    1 << 75
);
flag!(
    ATTRIBUTE_VALUE_INVALID,
    global_k_validity_attribute_value_invalid,
    1 << 76
);
flag!(
    LEVEL_ID_TOO_LONG,
    global_k_validity_level_id_too_long,
    1 << 77
);
flag!(
    CAMPAIGN_ID_TOO_LONG,
    global_k_validity_campaign_id_too_long,
    1 << 78
);
flag!(
    CAMPAIGN_ID_MISSING,
    global_k_validity_campaign_id_missing,
    1 << 79
);
flag!(
    LEVEL_PARAMETER_NAME_TOO_LONG,
    global_k_validity_level_parameter_name_too_long,
    1 << 80
);
flag!(
    LEVEL_PARAMETER_NAME_MISSING,
    global_k_validity_level_parameter_name_missing,
    1 << 81
);
flag!(
    LEVEL_PARAMETER_VALUE_TOO_LONG,
    global_k_validity_level_parameter_value_too_long,
    1 << 82
);
flag!(
    LEVEL_PARAMETER_VALUE_MISSING,
    global_k_validity_level_parameter_value_missing,
    1 << 83
);
flag!(
    LEVEL_PARAMETER_TYPE_TOO_LONG,
    global_k_validity_level_parameter_type_too_long,
    1 << 84
);
flag!(
    POSE_NAME_TOO_LONG,
    global_k_validity_pose_name_too_long,
    1 << 85
);
flag!(
    POSE_NAME_MISSING,
    global_k_validity_pose_name_missing,
    1 << 86
);
flag!(
    POSE_PATH_TOO_LONG,
    global_k_validity_pose_path_too_long,
    1 << 87
);
flag!(
    POSE_PATH_MISSING,
    global_k_validity_pose_path_missing,
    1 << 88
);
flag!(
    POSE_COMMAND_TOO_LONG,
    global_k_validity_pose_command_too_long,
    1 << 89
);
flag!(
    POSE_COMMAND_MISSING,
    global_k_validity_pose_command_missing,
    1 << 90
);
flag!(
    UPLOAD_STEAMWORKS_BLOCKING_MASK,
    global_k_validity_upload_steamworks_blocking_mask,
    !(ID_COLLISION | ACTIVE_MOD_COLLISION)
);
flag!(
    ACTIVATION_BREAKING_ERROR_MASK,
    global_k_validity_activation_breaking_error_mask,
    BROKEN_XML
        | INVALID_VERSION
        | MISSING_READ_RIGHTS
        | MISSING_XML
        | NO_DATA_ON_DISK
        | STEAMWORKS_ERROR
        | NOT_INSTALLED
        | NOT_SUBSCRIBED
        | ID_TOO_LONG
        | ID_MISSING
        | ID_INVALID
        | NAME_TOO_LONG
        | VERSION_TOO_LONG
        | AUTHOR_TOO_LONG
        | DESCRIPTION_TOO_LONG
        | TAGS_LIST_TOO_LONG
        | MENU_ITEM_TITLE_TOO_LONG
        | MENU_ITEM_CATEGORY_TOO_LONG
        | MENU_ITEM_PATH_TOO_LONG
        | ID_COLLISION
        | ACTIVE_MOD_COLLISION
        | MISSING_NAME
        | MISSING_AUTHOR
        | MISSING_DESCRIPTION
        | MISSING_VERSION
        | CAMPAIGN_TITLE_TOO_LONG
        | CAMPAIGN_TYPE_TOO_LONG
        | CAMPAIGN_IS_LINEAR_INVALID_ENUM
        | CAMPAIGN_MENU_MUSIC_TOO_LONG
        | LEVEL_TITLE_TOO_LONG
        | LEVEL_PATH_TOO_LONG
        | LEVEL_THUMBNAIL_TOO_LONG
        | INVALID_SUPPORTED_VERSION
        | ITEM_TITLE_TOO_LONG
        | ITEM_CATEGORY_TOO_LONG
        | ITEM_PATH_TOO_LONG
        | ITEM_THUMBNAIL_TOO_LONG
        | CAMPAIGN_MENU_SCRIPT_TOO_LONG
        | MAIN_SCRIPT_TOO_LONG
        | ATTRIBUTE_ID_TOO_LONG
        | ATTRIBUTE_ID_INVALID
        | ATTRIBUTE_VALUE_TOO_LONG
        | ATTRIBUTE_VALUE_INVALID
        | LEVEL_ID_TOO_LONG
        | CAMPAIGN_ID_TOO_LONG
        | CAMPAIGN_ID_MISSING
        | LEVEL_PARAMETER_NAME_TOO_LONG
        | LEVEL_PARAMETER_NAME_MISSING
        | LEVEL_PARAMETER_VALUE_TOO_LONG
        | LEVEL_PARAMETER_VALUE_MISSING
        | LEVEL_PARAMETER_TYPE_TOO_LONG
        | POSE_NAME_TOO_LONG
        | POSE_NAME_MISSING
        | POSE_PATH_TOO_LONG
        | POSE_PATH_MISSING
        | POSE_COMMAND_TOO_LONG
        | POSE_COMMAND_MISSING
);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_bits_cross_the_word_boundary() {
        assert_eq!(words(1 << 63), [0, 1 << 63]);
        assert_eq!(words(1 << 64), [1, 0]);
        assert_eq!(words(POSE_COMMAND_MISSING), [1 << 26, 0]);
        assert_ne!(ACTIVATION_BREAKING_ERROR_MASK & BROKEN_XML, 0);
        assert_eq!(
            UPLOAD_STEAMWORKS_BLOCKING_MASK & (ID_COLLISION | ACTIVE_MOD_COLLISION),
            0
        );
    }
}
