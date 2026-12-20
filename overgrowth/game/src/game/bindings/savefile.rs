// Imports for Game/savefile. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::game::savefile::save_file_write_in_place as save_file_write_in_place;
pub(super) use crate::game::savefile::saved_level_array_contains_value as saved_level_array_contains_value;
pub(super) use crate::game::savefile::saved_level_append_array_value as saved_level_append_array_value;

pub(super) use crate::text::from_c as init_basic_string_2;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::equal_c as std_equal;
pub(super) use crate::text::equal as std_equal_2;
pub(super) use crate::sdk::vector_push_back_v2 as vector_push_back_6;
pub(super) use crate::sdk::vector_push_back_v4 as vector_push_back_7;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::text::empty as init_basic_string_4;
pub(super) use crate::sdk::init_vector_v16 as init_vector_7;
pub(super) use crate::view::tree::end as map_end_3;
pub(super) use crate::view::tree::different as std_different_3;
pub(super) use crate::view::owners::vector as init_vector_6;

crate::view::vector::bind!(crate::view::records::saved::LEVELS, vector_emplace_back, emplace(object: Ptr));
crate::view::vector::bind!(crate::view::records::TEXT, vector_emplace_back_2, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::saved::LEVELS, drop_vector_6, free(object: Ptr));
pub(crate) use crate::view::vector::swap as vector_swap;
crate::view::vector::bind!(crate::view::records::saved::LEVELS, vector_push_back_5, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::saved::LEVELS, vector_clear, clear(object: Ptr));
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::sdk_map_at_v2 as map_at_2;
pub(super) use crate::view::tree_ops::sdk_map_at_v13 as map_at_4;
pub(super) use crate::view::tree_ops::sdk_map_clear as map_clear;
pub(super) use crate::view::tree_ops::game_savefile_map_at_3 as map_at_3;
pub(super) use crate::view::tree_ops::game_savefile_map_clear_2 as map_clear_2;
pub(super) use crate::view::tree_ops::game_savefile_map_clear_3 as map_clear_3;
pub(super) use crate::view::initial::saved_level as init_saved_level;
pub(super) use crate::view::records::saved::release as drop_saved_level;
