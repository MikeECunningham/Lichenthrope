// Imports for Graphics/halfedge. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::graphics::halfedge::collapse_parent_record as collapse_parent_record;
pub(super) use crate::graphics::halfedge::collapse_vert_positions as collapse_vert_positions;
pub(super) use crate::graphics::halfedge::collapse_tex_positions as collapse_tex_positions;
pub(super) use crate::graphics::halfedge::collapse_half_edge as collapse_half_edge;
pub(super) use crate::graphics::halfedge::get_num_tex_coords as get_num_tex_coords;
pub(super) use crate::graphics::simplify::wolfire_simplify_calculate_error as wolfire_simplify_calculate_error;

pub(super) use crate::sdk::std_swap_v3 as std_swap;
pub(super) use crate::sdk::init_vector_v17 as init_vector;
pub(super) use crate::sdk::vector_push_back as vector_push_back;
pub(super) use crate::view::tree::size as set_size;
pub(super) use crate::view::tree::begin as set_begin;
pub(super) use crate::view::tree::end as set_end;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign;
pub(super) use crate::view::iter::list_begin as list_begin;
pub(super) use crate::view::iter::list_end as list_end;
pub(super) use crate::view::iter::next as list_iterator_next;
pub(super) use crate::view::iter::list_value as list_iterator_star;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::iter::copy as init_list_const_iterator;
pub(super) use crate::view::owners::tree as init_set;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::tree_ops::sdk_drop_set_v2 as drop_set;
pub(super) use crate::view::tree_ops::sdk_set_insert_v2 as set_insert;
pub(super) use crate::view::tree_ops::graphics_halfedge_drop_set_2 as drop_set_2;
pub(super) use crate::view::tree_ops::graphics_halfedge_set_insert_2 as set_insert_2;
pub(super) use crate::view::tree_ops::graphics_halfedge_set_clear as set_clear;
pub(super) use crate::view::tree_ops::graphics_halfedge_init_set_2 as init_set_2;
pub(super) use crate::view::list::splice as list_splice;
pub(super) use crate::math::glm::add_assign as tmat4x4_add_assign;
pub(super) use crate::graphics::halfedge::cost::insert as multiset_insert;
pub(super) use crate::graphics::halfedge::cost::erase as multiset_erase;
