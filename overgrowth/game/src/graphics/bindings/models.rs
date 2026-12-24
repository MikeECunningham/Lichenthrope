// Imports for Graphics/models. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::filesystem::create_parent_dirs_2 as create_parent_dirs;
pub(super) use crate::graphics::models::models_add_model as models_add_model;
pub(super) use crate::graphics::models::models_get_model as models_get_model;
pub(super) use crate::graphics::model::model_assign as model_assign;
pub(super) use crate::graphics::models::models_get_model_data as models_get_model_data;
pub(super) use crate::graphics::model::model_load_obj_morph as model_load_obj_morph;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_2;
pub(super) use crate::view::tree::end as map_end_3;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_3;

pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree::lookup::find_text_number as map_find_2;
pub(super) use crate::view::tree::lookup::find_signed as map_find_3;
pub(super) use crate::view::tree_ops::sdk_map_at_v3 as map_at;
pub(super) use crate::view::tree_ops::sdk_map_at_v14 as map_at_2;
pub(super) use crate::view::tree_ops::graphics_models_map_clear as map_clear;
pub(super) use crate::view::tree_ops::graphics_models_map_clear_2 as map_clear_2;
pub(super) use crate::view::tree_ops::graphics_models_map_erase as map_erase;
pub(super) use crate::view::tree_ops::graphics_models_map_erase_2 as map_erase_2;
pub(super) use crate::view::tree_ops::graphics_models_map_at_3 as map_at_3;
pub(super) use crate::view::list_ops::graphics_models_list_clear as list_clear;
pub(super) use crate::internal::printing::format_ss as format_string;
pub(super) use crate::calls::model_load_obj_with_flags_alternate as model_load_obj;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, u32>;
pub(super) const init_pair: unsafe fn(Ptr) = crate::view::pair::empty::<crate::view::pair::Literal, u32>;
