//! SDK member signatures for resources. See the member constants in game/abi.
use crate::Ptr;

dispatch! {
    "resources";
    asset_get_name[2]() -> Ptr;
    active_mods_parser_load[0](a0: Ptr) -> u32;
    active_mods_parser_save[1](a0: Ptr) -> bool;
    animation_asset_absolute_time_from_normalized[16](a0: f32) -> f32;
    animation_asset_get_active_id[13](a0: Ptr, a1: Ptr) -> i32;
    animation_asset_get_frequency[10](a0: Ptr) -> f32;
    animation_asset_get_matrices[9](a0: f32, a1: Ptr, a2: Ptr);
    animation_asset_is_looping[15]() -> bool;
    animation_get_matrices[9](a0: f32, a1: Ptr, a2: Ptr);
    asset_info_return_paths[8](a0: Ptr);
    asset_load_warning_parser_clear[2]();
    asset_load_warning_parser_load[0](a0: Ptr) -> u32;
    asset_load_warning_parser_save[1](a0: Ptr) -> bool;
    asset_loaded_callback_interface_asset_failed_load_callback[1](a0: u32, a1: Ptr);
    asset_loaded_callback_interface_asset_loaded_callback[0](a0: u32, a1: Ptr);
    asset_loader_base_do_load_step[5](a0: i32) -> i32;
    asset_loader_base_do_unload_step[8](a0: i32) -> bool;
    asset_loader_base_get_asset_load_step_count[4]() -> i32;
    asset_loader_base_get_asset_load_steps[3]() -> Ptr;
    asset_loader_base_get_asset_unload_step_count[7]() -> u32;
    asset_loader_base_get_load_error_string[10]() -> Ptr;
    asset_loader_base_get_load_error_string_extended[11]() -> Ptr;
    asset_loader_base_get_type_name[9]() -> Ptr;
    asset_loader_base_initialize[2](a0: Ptr, a1: u32, a2: Ptr);
    asset_report_load[0]();
    asset_new_loader[5]() -> Ptr;
    level_asset_preload_parser_load[0](a0: Ptr) -> u32;
    level_xml_parser_clear[2]();
    level_xml_parser_load[0](a0: Ptr) -> u32;
    level_xml_parser_save[1](a0: Ptr) -> bool;
    manifest_xml_parser_load[0](a0: Ptr) -> bool;
    mod_loading_callback_mod_activation_change[0](a0: Ptr);
    music_xml_parser_load[0](a0: Ptr) -> u32;
    animation_asset_get_ground_speed[12](a0: Ptr) -> f32;
    manifest_xml_parser_clear[2]();
    parser_clear[2]();
}
