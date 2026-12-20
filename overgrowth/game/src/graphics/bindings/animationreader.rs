pub(super) use crate::dispatch::values::animation_events as animation_asset_get_events;
// Imports for Graphics/animationreader. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::animationreader::animation_reader_get_speed_normalized as animation_reader_get_speed_normalized;
pub(super) use crate::asset::asset::animation::retarget as retarget;
pub(super) use crate::asset::asset::animation::animation_normalized_from_local as animation_normalized_from_local;
pub(super) use crate::graphics::animationreader::animation_reader_set_time as animation_reader_set_time;

pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::different_c as std_different;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::empty as init_basic_string;
pub(super) use crate::asset::asset::animation::add_mix as add_mix;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::get as asset_ref_star;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::get as asset_ref_star_2;
pub(super) use crate::asset::assetref::clear as asset_ref_clear;
pub(super) use crate::asset::assetmanager::sync::animation_asset::init as init_asset_ref;
pub(super) use crate::view::owners::vector as init_vector;

crate::view::vector::bind!(crate::view::records::WORD, vector_at, at(object: Ptr, a0: u64) -> Ptr);
crate::view::vector::bind!(crate::blend::channels::EVENTS, drop_vector, free(object: Ptr));
crate::view::vector::bind!(crate::blend::channels::EVENTS, vector_assign, assign_move(object: Ptr, a0: Ptr) -> Ptr);
crate::view::vector::bind!(crate::blend::channels::EVENTS, vector_assign_2, assign(object: Ptr, a0: Ptr) -> Ptr);
pub(super) use crate::blend::output::weapon_at as map_at;
pub(super) use crate::view::deque_ops::graphics_animationclient_queue_push as queue_push;
pub(super) use crate::view::deque_ops::graphics_animationreader_queue_assign as queue_assign;
pub(super) use crate::view::deque_ops::graphics_animationclient_init_queue as init_queue;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::view::order_ops::graphics_animationreader_std_sort as std_sort;
pub(super) use crate::dispatch::resources::animation_asset_get_frequency as animation_asset_get_frequency;
pub(super) use crate::dispatch::resources::animation_asset_get_active_id as animation_asset_get_active_id;
pub(super) use crate::dispatch::resources::animation_asset_is_looping as animation_asset_is_looping;
pub(super) use crate::dispatch::resources::animation_asset_absolute_time_from_normalized as animation_asset_absolute_time_from_normalized;
pub(super) use crate::dispatch::resources::animation_asset_get_matrices as animation_asset_get_matrices;
pub(super) use crate::math::values::assign_pose as bone_transform_assign;
pub(super) use crate::view::initial::anim_output as init_anim_output;
pub(super) use crate::blend::output::destroy as drop_anim_output;
pub(super) use crate::blend::output::replace as anim_output_assign;
