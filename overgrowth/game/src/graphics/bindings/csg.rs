pub(super) use crate::graphics::csg::initialize_vec3d_vec3d_2 as init_vec3d;
pub(super) use crate::graphics::csg::vec3d_at_2 as vec3d_at;
pub(super) use crate::graphics::csg::vec3d_at as vec3d_at_2;
pub(super) use crate::graphics::csg::anonymous_namespace_length_squared as anonymous_namespace_length_squared;
pub(super) use crate::graphics::csg::initialize_vec3d_vec3d as init_vec3d_2;
pub(super) use crate::graphics::csg::anonymous_namespace_dot as anonymous_namespace_dot;
pub(super) use crate::graphics::csg::vec2d_at_2 as vec2d_at;
pub(super) use crate::graphics::csg::vec2d_at as vec2d_at_2;
pub(super) use crate::graphics::csg::anonymous_namespace_length_squared_2 as anonymous_namespace_length_squared_2;
pub(super) use crate::graphics::csg::anonymous_namespace_vec3d_equal as anonymous_namespace_vec3d_equal;
pub(super) use crate::graphics::csg::anonymous_namespace_orient2d_double as anonymous_namespace_orient2d_double;
pub(super) use crate::graphics::csg::anonymous_namespace_distance_squared as anonymous_namespace_distance_squared;
pub(super) use crate::graphics::csg::anonymous_namespace_triangulate_wrapper as anonymous_namespace_triangulate_wrapper;
pub(super) use crate::graphics::csg::anonymous_namespace_fill_tri_intersection_shape as anonymous_namespace_fill_tri_intersection_shape;
pub(super) use crate::graphics::csg::anonymous_namespace_get_tri_intersection as anonymous_namespace_get_tri_intersection;
pub(super) use crate::graphics::csg::anonymous_namespace_merge_tri_intersects as anonymous_namespace_merge_tri_intersects;
pub(super) use crate::graphics::csg::anonymous_namespace_get_new_tris as anonymous_namespace_get_new_tris;
pub(super) use crate::graphics::csg::swap_coordinates as std_swap_2;
pub(super) use crate::physics::bulletcollision::query::mesh::destroy as drop_mesh_collision_callback;
pub(super) use crate::physics::bulletcollision::query::mesh::init as init_mesh_collision_callback;
pub(super) const init_tri_neighbor_info: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<72>;
pub(super) const init_array_vector: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<48>;
pub(super) const init_array_vector_2: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<48>;
pub(super) const init_array_vector_3: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<48>;
// Imports for Graphics/csg. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_line_2 as debug_draw_add_line;
pub(super) use crate::graphics::csg::multiply_mat4_vec3_d as multiply_mat4_vec3_d;
pub(super) use crate::physics::bulletworld::bullet_world_create_dynamic_mesh_shape as bullet_world_create_dynamic_mesh_shape;
pub(super) use crate::graphics::models::models_add_model as models_add_model;
pub(super) use crate::graphics::models::models_get_model as models_get_model;
pub(super) use crate::graphics::model::model_calc_normals as model_calc_normals;
pub(super) use crate::graphics::model::model_calc_tangents as model_calc_tangents;
pub(super) use crate::graphics::csg::check_shape_valid as check_shape_valid;
pub(super) use crate::physics::bulletworld::bullet_world_get_pair_collisions as bullet_world_get_pair_collisions;

pub(super) use crate::sdk::std_swap_v3 as std_swap;
pub(super) use crate::sdk::init_vector_v12 as init_vector_2;
pub(super) use crate::sdk::vector_resize_v4 as vector_resize;
pub(super) use crate::sdk::init_vector_v10 as init_vector_4;
pub(super) use crate::sdk::vector_resize_v3 as vector_resize_2;
pub(super) use crate::sdk::vector_resize_v2 as vector_resize_4;
pub(super) use crate::sdk::vector_push_back_v11 as vector_push_back_3;
pub(super) use crate::sdk::vector_reserve_v2 as vector_reserve_2;
pub(super) use crate::sdk::vector_push_back_v3 as vector_push_back_4;
pub(super) use crate::sdk::vector_reserve as vector_reserve_3;
pub(super) use crate::sdk::vector_push_back_v8 as vector_push_back_5;
pub(super) use crate::sdk::vector_push_back as vector_push_back_6;
pub(super) use crate::sdk::std_swap_v4 as std_swap_3;
pub(super) use crate::sdk::vector_push_back_v10 as vector_push_back_10;
pub(super) use crate::sdk::vector_push_back_v6 as vector_push_back_14;
pub(super) use crate::sdk::vector_resize as vector_resize_6;
pub(super) use crate::sdk::vector_resize_v7 as vector_resize_7;
pub(super) use crate::sdk::vector_resize_v8 as vector_resize_8;
pub(super) use crate::sdk::vector_assign as vector_assign_2;
pub(super) use crate::graphics::csg::anonymous_namespace_star as anonymous_namespace_star;
pub(super) use crate::graphics::csg::anonymous_namespace_sub as anonymous_namespace_sub;
pub(super) use crate::graphics::csg::anonymous_namespace_cross as anonymous_namespace_cross;
pub(super) use crate::graphics::csg::anonymous_namespace_normalize as anonymous_namespace_normalize;
pub(super) use crate::graphics::csg::anonymous_namespace_add as anonymous_namespace_add;
pub(super) use crate::graphics::csg::anonymous_namespace_sub_2 as anonymous_namespace_sub_2;
pub(super) use crate::graphics::csg::anonymous_namespace_add_2 as anonymous_namespace_add_2;
pub(super) use crate::graphics::csg::anonymous_namespace_star_2 as anonymous_namespace_star_2;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::models_instance;
pub(super) use crate::view::tree::begin as set_begin;
pub(super) use crate::view::tree::end as set_end;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::iter::copy as init_normal_iterator_2;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::owners::clear as vector_clear_2;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::free as drop_vector_3;
pub(super) use crate::view::owners::vector as init_vector_8;
pub(super) use crate::view::owners::free as drop_vector_8;
pub(super) use crate::view::owners::vector as init_vector_10;
pub(super) use crate::view::owners::free as drop_vector_9;
pub(super) use crate::view::owners::vector as init_vector_11;
pub(super) use crate::view::owners::free as drop_vector_10;
pub(super) use crate::view::owners::vector as init_vector_12;
pub(super) use crate::view::owners::vector as init_vector_18;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::free as drop_vector_4;
pub(super) use crate::view::owners::vector as init_vector_5;
pub(super) use crate::view::owners::free as drop_vector_5;
pub(super) use crate::view::owners::vector as init_vector_6;
pub(super) use crate::view::owners::free as drop_vector_6;
pub(super) use crate::view::owners::vector as init_vector_7;
pub(super) use crate::view::owners::free as drop_vector_7;
pub(super) use crate::view::owners::vector as init_vector_9;
pub(super) use crate::view::owners::free as drop_vector_11;
pub(super) use crate::view::owners::free as drop_vector_12;
pub(super) use crate::view::owners::vector as init_vector_15;
pub(super) use crate::view::owners::free as drop_vector_13;
pub(super) use crate::view::owners::vector as init_vector_16;
pub(super) use crate::view::owners::free as drop_vector_14;
pub(super) use crate::view::owners::vector as init_vector_17;

crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_EDGE, vector_reserve, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_EDGE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back_2, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::VERT_SORTER, vector_resize_3, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_POINT, vector_push_back_7, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::LABELED_EDGE, vector_push_back_8, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::PAIR_WORDS, vector_reserve_4, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::PAIR_WORDS, vector_push_back_9, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_POINT, vector_resize_5, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::LABELED_EDGE, init_vector_13, init_copy(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_POINT_SIDE, init_vector_14, init_repeat(object: Ptr, a0: u64, a1: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_POINT_SIDE, vector_push_back_11, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::DOUBLE_POINT, vector_push_back_12, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::MERGE_DIST, vector_push_back_13, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_reserve_5, reserve(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::POSITION, vector_resize_9, resize(object: Ptr, a0: u64));
crate::view::vector::bind!(crate::view::records::geometry::TRI_INTERSECT_INFO, vector_push_back_15, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_assign, assign(object: Ptr, a0: Ptr) -> Ptr);
crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back_16, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::geometry::TRIANGLE_POINT_SIDE, vector_resize_10, resize_repeat(object: Ptr, a0: u64, a1: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_insert, insert_iter(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr));
crate::view::vector::bind!(crate::view::records::WORD, vector_insert_2, insert_iter(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr));
pub(super) use crate::view::deque_ops::sdk_drop_queue as drop_queue;
pub(super) use crate::view::deque_ops::sdk_init_queue as init_queue;
pub(super) use crate::view::deque_ops::sdk_queue_push as queue_push;
pub(super) use crate::view::deque::empty as queue_empty;
pub(super) use crate::view::deque::front as queue_front;
pub(super) use crate::view::deque_ops::sdk_queue_pop as queue_pop;
pub(super) use crate::view::order_ops::graphics_csg_std_sort as std_sort;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_2 as std_sort_2;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_3 as std_sort_3;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_4 as std_sort_4;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_5 as std_sort_5;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_6 as std_sort_6;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_7 as std_sort_7;
pub(super) use crate::view::order_ops::graphics_csg_std_sort_8 as std_sort_8;
pub(super) use crate::math::values::mix_position as mix;
pub(super) use crate::physics::body::set_shape as bt_collision_object_set_collision_shape;
pub(super) use crate::graphics::csg::anonymous_namespace_merge_double_verts as anonymous_namespace_merge_double_verts;
pub(super) use crate::graphics::csg::anonymous_namespace_get_tri_neighbors as anonymous_namespace_get_tri_neighbors;
pub(super) const init_pair: unsafe fn(Ptr) = crate::view::pair::empty::<u32, u32>;
pub(super) const init_pair_3: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<u32, u32>;
pub(super) const init_pair_2: unsafe fn(Ptr) = crate::view::pair::empty::<u64, u32>;
pub(super) const vec3d_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<24>;
pub(super) const vec3d_assign_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<24>;
pub(super) const vec2d_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<16>;
pub(super) use crate::view::release::tri_neighbor_info as drop_tri_neighbor_info;

pub(super) const init_array_vec3d: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<48>;

pub(super) const init_array_vec3d_2: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<96>;

pub(super) const init_array_vec3d_3: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<72>;

pub(super) const init_array_vec3d_3_2: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<144>;

pub(super) const init_triangle_point: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<104>;

pub(super) const triangle_point_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<104>;

pub(super) const init_tri_intersect: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<72>;

pub(super) const tri_intersect_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<72>;

pub(super) const init_tri_intersect_info: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<80>;

pub(super) const init_labeled_edge: unsafe extern "C" fn(Ptr) = crate::view::construct::cleared::<48>;

unsafe extern "C" {
    #[link_name = "_ZN17btCollisionObjectC1Ev"] pub(super) fn init_collision_body(object:Ptr);
}

pub(super) use crate::precision::atan2 as atan2;
