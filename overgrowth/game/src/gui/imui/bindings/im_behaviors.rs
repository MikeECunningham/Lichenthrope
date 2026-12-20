pub(super) use crate::dispatch::values::place as im_element_set_displacement;
pub(super) use crate::dispatch::values::read_color as im_element_get_color;
pub(super) use crate::dispatch::values::tint_effect as im_element_set_effect_color;
pub(super) use crate::dispatch::values::read_border_color as im_element_get_border_color;
pub(super) use crate::dispatch::values::tint_border as im_element_set_border_color;
pub(super) use crate::dispatch::widget::show_border as im_element_show_border;
pub(super) use crate::sound::descriptors::destroy_group as drop_sound_group_play_info;
// Imports for GUI/IMUI/im_behaviors. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::gui::imui::im_tween::get_tween_instance as get_tween_instance;
pub(super) use crate::gui::imui::im_text::im_text_set_text as im_text_set_text;
pub(super) use crate::gui::imui::im_image::im_image_set_image_file as im_image_set_image_file;
pub(super) use crate::gui::imui::im_image::im_image_scale_to_size_x as im_image_scale_to_size_x;
pub(super) use crate::gui::imui::im_behaviors::im_pulse_alpha_compute_transition as im_pulse_alpha_compute_transition;
pub(super) use crate::gui::imui::im_behaviors::im_pulse_border_alpha_compute_transition as im_pulse_border_alpha_compute_transition;
pub(super) use crate::gui::imui::im_behaviors::im_mouse_over_pulse_color_compute_transition as im_mouse_over_pulse_color_compute_transition;
pub(super) use crate::gui::imui::im_behaviors::im_mouse_over_pulse_border_compute_transition as im_mouse_over_pulse_border_compute_transition;
pub(super) use crate::gui::imui::im_behaviors::im_mouse_over_pulse_border_alpha_compute_transition as im_mouse_over_pulse_border_alpha_compute_transition;
pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::main::engine::engine_get_asset_manager as engine_get_asset_manager;
pub(super) use crate::main::engine::engine_get_sound as engine_get_sound;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_create_handle as threaded_sound_create_handle;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_play_group as threaded_sound_play_group;

pub(super) use crate::text::assign as basic_string_assign;
unsafe extern "C" {
    #[link_name = "_ZN18SoundGroupPlayInfoC1ERK10SoundGroupRK4vec3"] pub(super) fn init_sound_group_play_info(object: Ptr, a0: Ptr, a1: Ptr);
}
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::get as asset_ref_star;
pub(super) use crate::asset::assetmanager::sync::sound_group::open as asset_manager_load_sync;
pub(super) use crate::math::values::mix as mix;
pub(super) use crate::dispatch::script::function_add_ref as as_i_script_function_add_ref;
pub(super) use crate::dispatch::script::function_get_engine as as_i_script_function_get_engine;
pub(super) use crate::dispatch::script::engine_create_context as as_i_script_engine_create_context;
pub(super) use crate::dispatch::script::context_prepare as as_i_script_context_prepare;
pub(super) use crate::dispatch::script::context_execute as as_i_script_context_execute;
pub(super) use crate::dispatch::script::context_release as as_i_script_context_release;
pub(super) use crate::dispatch::widget::im_tween_compute as im_tween_compute;
pub(super) use crate::dispatch::widget::im_element_get_alpha as im_element_get_alpha;
pub(super) use crate::dispatch::widget::im_element_set_effect_alpha as im_element_set_effect_alpha;
pub(super) use crate::dispatch::widget::im_element_clear_effect_alpha as im_element_clear_effect_alpha;
pub(super) use crate::dispatch::widget::im_element_get_size_x as im_element_get_size_x;
pub(super) use crate::dispatch::widget::im_element_set_border_alpha as im_element_set_border_alpha;
pub(super) use crate::dispatch::widget::im_element_get_size_y as im_element_get_size_y;
pub(super) use crate::dispatch::widget::im_element_set_size_x as im_element_set_size_x;
pub(super) use crate::dispatch::widget::im_element_set_size_y as im_element_set_size_y;
pub(super) use crate::dispatch::widget::im_element_show_border as im_element_show_border_2;
pub(super) use crate::dispatch::widget::im_element_clear_color_effect as im_element_clear_color_effect;
pub(super) use crate::dispatch::widget::im_element_get_border_alpha as im_element_get_border_alpha;
pub(super) use crate::dispatch::widget::im_element_send_message as im_element_send_message;

pub(super) use crate::precision::sin as sin;
