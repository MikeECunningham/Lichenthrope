pub(super) use crate::view::fixed::ivec2 as init_path_connection;
pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
// Imports for Game/paths. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_wire_sphere as debug_draw_add_wire_sphere;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;
pub(super) use crate::game::paths::ai_paths_get_nearest_point as ai_paths_get_nearest_point;
pub(super) use crate::game::paths::ai_paths_get_connected_point as ai_paths_get_connected_point;
pub(super) use crate::game::paths::ai_paths_get_other_connected_point as ai_paths_get_other_connected_point;

pub(super) use crate::sdk::drop_basic_ostringstream as drop_basic_ostringstream;
pub(super) use crate::sdk::init_basic_ostringstream as init_basic_ostringstream;
pub(super) use crate::sdk::std_append as std_append;
pub(super) use crate::sdk::basic_ostringstream_str as basic_ostringstream_str;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::game::paths::ai_paths_get_point_position as ai_paths_get_point_position;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::iter::assign as normal_iterator_assign;

crate::view::vector::bind!(crate::view::records::geometry::PATH_CONNECTION, vector_push_back, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::PATH_CONNECTION, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
pub(super) use crate::view::tree::lookup::find_signed as map_find;
pub(super) use crate::view::tree_ops::game_paths_map_at as map_at;
pub(super) use crate::view::tree_ops::game_paths_map_erase as map_erase;
pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::calls::debug_draw_add_line_2 as debug_draw_add_line;
pub(super) use crate::services::ai_paths_instance as ai_paths_instance;
