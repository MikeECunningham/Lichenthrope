// Imports for Asset/Asset/reactions. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::asset::asset::reactions::reaction_load as reaction_load;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::vector_clear_v4 as vector_clear;
pub(super) use crate::sdk::vector_emplace_back as vector_emplace_back;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::asset::asset::animation::return_animation_asset_ref as return_animation_asset_ref;
pub(super) use crate::assets::reaction_choice;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::view::tree_ops::sdk_set_insert as set_insert;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
