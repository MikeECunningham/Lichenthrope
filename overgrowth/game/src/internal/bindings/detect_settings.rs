// Imports for Internal/detect_settings. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::internal::hardware_specs::has_hardware_s3_tc_support as has_hardware_s3_tc_support;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::internal::hardware_specs::get_hardware_limitations_int as get_hardware_limitations_int;
pub(super) use crate::globals::global_config;
pub(super) use crate::globals::global_g_no_reflection_capture;
pub(super) use crate::globals::global_g_s3tc_dxt5_support;
pub(super) use crate::internal::config::variant::get_ref_c as config_get_ref;
pub(super) use crate::internal::config::variant::assign_bool as string_variant_assign;
pub(super) use crate::view::tree_ops::sdk_drop_map_v2 as drop_map;
pub(super) use crate::view::tree_ops::sdk_map_at as map_at;
