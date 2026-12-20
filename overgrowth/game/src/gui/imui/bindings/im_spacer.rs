pub(super) use crate::dispatch::values::element_type as im_spacer_get_element_type_name;
pub(super) use crate::dispatch::values::resize as im_element_set_size;
// Imports for GUI/IMUI/im_spacer. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::gui::imui::im_support::im_reference_count_tracker_add_ref_count_object as im_reference_count_tracker_add_ref_count_object;
pub(super) use crate::gui::imui::im_support::im_reference_count_tracker_remove_ref_count_object as im_reference_count_tracker_remove_ref_count_object;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::globals::global_i_mref_count_tracker;
pub(super) use crate::globals::global_undefinedsize;
