// Imports for Internal/locale. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::runtime::length as strlen;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::sdk::std_add_v6 as std_add_2;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::sdk::std_add_v2 as std_add_3;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    create as c_script_array_create,
    push as c_script_array_insert_last,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::reserve as c_script_array_reserve;
unsafe extern "C" {
    #[link_name = "asGetActiveContext"] pub(super) fn as_get_active_context() -> Ptr;
}
pub(super) use crate::view::tree::size as map_size;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end_3;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::different as std_different_3;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_2;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree::lookup::find_text as map_find_2;
pub(super) use crate::view::tree_ops::sdk_map_clear as map_clear_2;
pub(super) use crate::view::tree_ops::internal_locale_map_clear as map_clear;
pub(super) use crate::view::tree_ops::internal_locale_map_insert as map_insert;
pub(super) use crate::view::tree_ops::internal_locale_map_at as map_at;
pub(super) use crate::view::tree_ops::internal_locale_map_at_2 as map_at_2;
pub(super) use crate::dispatch::script::context_get_engine as as_i_script_context_get_engine;
pub(super) use crate::dispatch::script::engine_get_type_id_by_decl as as_i_script_engine_get_type_id_by_decl;
pub(super) use crate::dispatch::script::engine_get_type_info_by_id as as_i_script_engine_get_type_info_by_id;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, crate::view::pair::Text>;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<crate::view::pair::TakeText, crate::view::pair::TakeText>;

crate::globals::owned!(global_locales, 48, Some(crate::internal::modloading::translations::drop_locales), crate::view::owners::tree);

crate::globals::owned!(global_localized_levels, 48, Some(crate::internal::modloading::translations::drop_localized_levels), crate::view::owners::tree);
