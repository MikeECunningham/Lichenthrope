pub(super) use crate::dispatch::values::element_type as im_container_get_element_type_name;
pub(super) use crate::dispatch::values::resize as im_container_set_size;
pub(super) use crate::dispatch::values::read_default_size as im_element_get_default_size;
pub(super) use crate::dispatch::values::reset_offset as im_element_set_displacement;
pub(super) use crate::dispatch::values::advance as im_element_update_2;
pub(super) use crate::dispatch::values::read_size as im_element_get_size;
pub(super) use crate::dispatch::values::draw as im_image_render;
pub(super) use crate::dispatch::values::draw as im_element_render_2;
pub(super) use crate::dispatch::values::resize as im_element_set_size_2;
pub(super) use crate::dispatch::values::tint as im_element_set_color;
pub(super) use crate::dispatch::widget::im_container_set_size_x as im_container_set_size_x;
pub(super) use crate::dispatch::widget::im_container_set_size_y as im_container_set_size_y;
pub(super) use crate::view::fields::ah_floating_element_get_element as ah_floating_element_get_element;
pub(super) use crate::view::fields::ah_floating_element_centering as ah_floating_element_centering;
// Imports for GUI/IMUI/im_container. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::gui::imui::im_element::im_element_release as im_element_release;
pub(super) use crate::gui::imui::im_element::im_element_add_ref as im_element_add_ref;
pub(super) use crate::gui::imui::im_support::im_reference_count_tracker_add_ref_count_object as im_reference_count_tracker_add_ref_count_object;
pub(super) use crate::gui::imui::im_container::im_container_position_by_alignment as im_container_position_by_alignment;
pub(super) use crate::gui::imui::im_container::im_container_check_region as im_container_check_region;
pub(super) use crate::gui::imui::im_container::ah_floating_element_set_element as ah_floating_element_set_element;
pub(super) use crate::gui::imui::im_support::im_display_error as im_display_error;
pub(super) use crate::gui::imui::im_image::im_image_set_image_file as im_image_set_image_file;
pub(super) use crate::gui::imui::im_support::im_reference_count_tracker_remove_ref_count_object as im_reference_count_tracker_remove_ref_count_object;
pub(super) use crate::gui::imui::im_container::im_container_clear as im_container_clear;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::sdk::std_add as std_add_2;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::equal_c as std_equal_2;
pub(super) use crate::math::values::add2 as vec2_add;
pub(super) use crate::globals::global_i_mref_count_tracker;
pub(super) use crate::globals::global_undefinedsize;
pub(super) use crate::gui::imui::im_element::{
    im_element_clense,
    im_element_destroyed_im_element,
    im_element_destroyed_imgui,
    im_element_do_relayout,
    im_element_do_screen_resize,
};
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::empty as map_empty;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::size as map_size;
pub(super) use crate::view::tree::init as init_rb_tree_iterator;
pub(super) use crate::view::tree::assign as rb_tree_iterator_assign;
pub(super) use crate::view::tree::post as rb_tree_iterator_next_2;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::take as init_vector_2;

crate::view::vector::bind!(crate::view::records::WIDE, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::gui_imui_im_container_drop_map as drop_map;
pub(super) use crate::view::tree_ops::gui_imui_im_container_map_clear as map_clear;
pub(super) use crate::view::tree_ops::gui_imui_im_container_map_at as map_at;
pub(super) use crate::view::tree_ops::gui_imui_im_container_map_erase as map_erase;
pub(super) use crate::view::tree_ops::gui_imui_im_container_init_map as init_map;
pub(super) use crate::gui::imui::im_element::im_element_set_size as im_element_set_size;
pub(super) use crate::gui::imui::im_element::im_element_update as im_element_update;
pub(super) use crate::gui::imui::im_element::im_element_render as im_element_render;
pub(super) use crate::gui::imui::im_element::im_element_set_pause_behaviors as im_element_set_pause_behaviors;
pub(super) const init_pair: unsafe fn(Ptr) = crate::view::pair::empty::<u8, u8>;
pub(super) use crate::dispatch::widget::im_element_set_owner_parent as im_element_set_owner_parent;
pub(super) use crate::dispatch::widget::im_element_on_relayout as im_element_on_relayout;
pub(super) use crate::dispatch::widget::im_element_get_size_x as im_element_get_size_x;
pub(super) use crate::dispatch::widget::im_element_get_size_y as im_element_get_size_y;
pub(super) use crate::dispatch::widget::im_element_do_relayout as im_element_do_relayout_2;
pub(super) use crate::dispatch::widget::im_element_on_error as im_element_on_error;
pub(super) use crate::dispatch::widget::im_element_do_screen_resize as im_element_do_screen_resize_2;
pub(super) use crate::dispatch::widget::im_element_set_name as im_element_set_name;
pub(super) use crate::dispatch::widget::im_element_get_z_ordering as im_element_get_z_ordering;
pub(super) use crate::dispatch::widget::im_element_set_z_ordering as im_element_set_z_ordering;
pub(super) use crate::dispatch::widget::im_element_set_pause_behaviors as im_element_set_pause_behaviors_2;
pub(super) use crate::gui::imui::style::copy_policy as init_size_policy;
pub(super) use crate::gui::imui::style::assign_policy as size_policy_assign;
pub(super) use crate::view::factory::im_image as new_im_image;
pub(super) use crate::view::delete::ah_floating_element as delete_ah_floating_element;

pub(super) const pair_assign: unsafe fn(Ptr, Ptr)->Ptr = crate::view::fixed::assign::<2>;
pub(super) use crate::view::factory::floating as new_ah_floating_element;
