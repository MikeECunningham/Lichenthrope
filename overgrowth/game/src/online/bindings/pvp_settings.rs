// PvP option storage and live registry access.
use crate::Ptr;
pub(super) use crate::online::weapon_categories::weapon_categories_catalog as weapon_categories_catalog;
pub(super) use crate::internal::modloading::mod_loading_instance as mod_loading_instance;
pub(super) use crate::internal::modloading::mod_loading_get_mods as mod_loading_get_mods;
pub(super) use crate::internal::modloading::mod_instance_is_active as mod_instance_is_active;
pub(super) use crate::online::lobby_settings::online_mode_setting as online_mode_setting;
pub(super) use crate::online::online::online_is_active as online_is_active;
pub(super) use crate::services::online_instance;
pub(super) use crate::view::fields::online_lobby_mode as online_lobby_mode;
pub(super) use crate::view::fields::online_lobby_build as online_lobby_build;
pub(super) use crate::online::online::online_is_deathmatch as online_is_deathmatch;
pub(super) use crate::online::online::online_is_ctf as online_is_ctf;
crate::view::vector::bind!(crate::view::records::assets::SETTINGS, free_rows, free(object: Ptr));
pub(super) use crate::view::initial::lobby_setting as init_lobby_setting;
