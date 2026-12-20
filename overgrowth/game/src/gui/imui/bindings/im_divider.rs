pub(super) use crate::dispatch::values::element_type as im_divider_get_element_type_name;
pub(super) use crate::dispatch::values::resize as im_container_set_size;
pub(super) use crate::gui::imui::im_divider::append_default as im_divider_append;
pub(super) use crate::dispatch::values::advance as im_container_update;
pub(super) use crate::dispatch::values::read_size as im_element_get_size;
pub(super) use crate::dispatch::values::draw as im_container_render;
pub(super) use crate::dispatch::values::name as im_element_get_name;
// Imports for GUI/IMUI/im_divider. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::gui::imui::im_support::im_reference_count_tracker_add_ref_count_object as im_reference_count_tracker_add_ref_count_object;
pub(super) use crate::gui::imui::im_container::im_container_set_alignment as im_container_set_alignment;
pub(super) use crate::gui::imui::im_element::im_element_release as im_element_release;
pub(super) use crate::gui::imui::im_divider::im_divider_check_regions as im_divider_check_regions;
pub(super) use crate::gui::imui::im_element::im_element_add_ref as im_element_add_ref;
pub(super) use crate::gui::imui::im_container::im_container_set_element as im_container_set_element;
pub(super) use crate::gui::imui::im_support::im_reference_count_tracker_remove_ref_count_object as im_reference_count_tracker_remove_ref_count_object;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::equal_c as std_equal_2;
pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::sdk::std_append_v2 as std_append;
pub(super) use crate::sdk::std_append as std_append_2;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::gui::imui::im_container::size_policy_overflow_clip as size_policy_overflow_clip;
pub(super) use crate::math::values::add2 as vec2_add;
pub(super) use crate::globals::global_i_mref_count_tracker;
pub(super) use crate::globals::global_undefinedsize;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::gui::imui::im_container::initialize_size_policy_size_policy_2 as init_size_policy;
pub(super) use crate::gui::imui::im_element::{
    im_element_clense,
    im_element_destroyed_im_element,
    im_element_destroyed_imgui,
    im_element_do_relayout,
    im_element_do_screen_resize,
};
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::WIDE, init_vector, init_copy(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_resize, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
pub(super) use crate::gui::imui::im_element::im_element_update as im_element_update;
pub(super) use crate::gui::imui::im_element::im_element_render as im_element_render;
pub(super) use crate::gui::imui::im_element::im_element_set_pause_behaviors as im_element_set_pause_behaviors;
pub(super) use crate::dispatch::widget::im_container_set_owner_parent as im_container_set_owner_parent;
pub(super) use crate::dispatch::widget::im_element_on_relayout as im_element_on_relayout;
pub(super) use crate::dispatch::widget::im_element_get_size_y as im_element_get_size_y;
pub(super) use crate::dispatch::widget::im_element_get_size_x as im_element_get_size_x;
pub(super) use crate::dispatch::widget::im_element_set_size_y as im_element_set_size_y;
pub(super) use crate::dispatch::widget::im_container_set_size_x as im_container_set_size_x;
pub(super) use crate::dispatch::widget::im_element_set_size_x as im_element_set_size_x;
pub(super) use crate::dispatch::widget::im_container_set_size_y as im_container_set_size_y;
pub(super) use crate::dispatch::widget::im_container_do_relayout as im_container_do_relayout;
pub(super) use crate::dispatch::widget::im_container_do_screen_resize as im_container_do_screen_resize;
pub(super) use crate::dispatch::widget::im_element_set_owner_parent as im_element_set_owner_parent;
pub(super) use crate::dispatch::widget::im_element_get_z_ordering as im_element_get_z_ordering;
pub(super) use crate::dispatch::widget::im_element_set_z_ordering as im_element_set_z_ordering;
pub(super) use crate::dispatch::widget::im_container_find_element as im_container_find_element;
pub(super) use crate::dispatch::widget::im_container_set_pause_behaviors as im_container_set_pause_behaviors;
pub(super) use crate::gui::imui::style::drop_policy as drop_size_policy;
pub(super) use crate::view::factory::im_spacer as new_im_spacer;
pub(super) use crate::view::factory::im_spacer_2 as new_im_spacer_2;
pub(super) use crate::view::cast::spacer as cast_im_spacer;
pub(super) use crate::view::factory::container as new_im_container;
pub(super) use crate::gui::imui::im_container::expand as size_policy_expand;
