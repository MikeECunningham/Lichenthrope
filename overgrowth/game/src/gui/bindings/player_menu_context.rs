// Imports for GUI/player_menu_context. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::gui::player_menu_context::player_menu_ui_allows_mouse as player_menu_ui_allows_mouse;
pub(super) use crate::user_input::input::input_get_grab_mouse as input_get_grab_mouse;
pub(super) use crate::user_input::input::input_get_mouse as input_get_mouse;
pub(super) use crate::gui::player_menu_context::player_menu_ui_local_mouse_position as player_menu_ui_local_mouse_position;
pub(super) use crate::internal::config::config_has_key as config_has_key;
pub(super) use crate::gui::imui::im_support::screen_metrics_compute_factors as screen_metrics_compute_factors;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::user_input::mouse::read_window_pointer as read_window_pointer;
pub(super) use crate::globals::global_config;
pub(super) use crate::globals::global_screen_metrics;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::internal::config::variant::assign_int as string_variant_assign;
pub(super) use crate::view::tree_ops::gui_player_menu_context_map_at as map_at;
pub(super) use crate::view::tree_ops::gui_player_menu_context_map_at_2 as map_at_2;
pub(super) use crate::view::tree_ops::gui_player_menu_context_map_erase as map_erase;
pub(super) use crate::view::borrow::first as unique_ptr_get;
pub(super) use crate::view::fields::input_local_keyboard_player_index as input_local_keyboard_player_index;
pub(super) use crate::view::unique::adopt as init_unique_ptr;
pub(super) use crate::view::globals::menu_context as global_current;
pub(super) use crate::internal::config::snapshot::set_value as config_val_assign;

pub(super) const screen_metrics_assign: unsafe fn(Ptr,Ptr)->Ptr=crate::view::fixed::assign::<48>;
pub(super) use super::new_saved as new_saved;
