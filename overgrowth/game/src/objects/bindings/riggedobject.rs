pub(super) use crate::dispatch::object::update as rigged_object_update;
pub(super) use crate::graphics::bonetransform::copy as init_bone_transform_3;
pub(super) use crate::math::values::axis_angle as quat_2_aa;
pub(super) use crate::math::values::normalize2 as normalize;
pub(super) use crate::math::values::set_rotation_part as mat4_set_rotation_part;
pub(super) use crate::objects::riggedobject::anonymous_namespace_apply_new_edge_collapse_to_model;
pub(super) use crate::objects::riggedobject::rigged_layout;
pub(super) const init_array_vector: unsafe extern "C" fn(Ptr) =
    crate::view::construct::cleared::<120>;
pub(super) use crate::graphics::texture_passes::swap as std_swap;
pub(super) use crate::graphics::textureref::destroy_texture_ref_texture_ref as drop_texture_ref;
pub(super) use crate::graphics::textureref::initialize_texture_ref_texture_ref_3 as init_texture_ref;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
pub(super) use crate::math::quaternions::axis_from_words as init_quaternion_3;
pub(super) use crate::scripting::angelscript::arguments::destroy as drop_as_arglist;
pub(super) use crate::scripting::angelscript::arguments::init as init_as_arglist;
pub(super) use crate::scripting::angelscript::arguments::integer as as_arglist_add;
pub(super) use crate::scripting::angelscript::arguments::object as as_arglist_add_object;
pub(super) use crate::scripting::angelscript::registration::object_property as as_context_register_object_property;
pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::view::fields::animation_client_get_retarget_new;
pub(super) use crate::view::fields::skeleton_asset_checksum;
// Imports for Objects/riggedobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::animation::prepare_retarget_skeletons;
pub(super) use crate::asset::asset::character::character_get_fur_path;
pub(super) use crate::asset::asset::character::character_get_morphs;
pub(super) use crate::asset::asset::character::character_get_obj_path;
pub(super) use crate::asset::asset::character::character_get_permanent_morph_path;
pub(super) use crate::asset::asset::character::character_get_skeleton_path;
pub(super) use crate::asset::asset::character::character_get_tag;
pub(super) use crate::asset::asset::character::character_get_viseme_morphs;
pub(super) use crate::asset::asset::item::item_get_anim_blend;
pub(super) use crate::asset::asset::item::item_get_attach_anim_base_path;
pub(super) use crate::asset::asset::item::item_get_attach_anim_path;
pub(super) use crate::asset::asset::item::item_get_attachment_list;
pub(super) use crate::asset::asset::item::item_get_ik_attach;
pub(super) use crate::asset::asset::item::item_has_anim_blend;
pub(super) use crate::asset::asset::item::item_has_attachment;
pub(super) use crate::asset::asset::lipsyncfile::lip_sync_file_reader_get_morph_weights;
pub(super) use crate::asset::asset::lipsyncfile::lip_sync_file_reader_set_viseme_morphs;
pub(super) use crate::asset::asset::lipsyncfile::lip_sync_file_reader_update;
pub(super) use crate::asset::asset::lipsyncfile::lip_sync_file_reader_update_weights;
pub(super) use crate::asset::asset::lipsyncfile::lip_sync_file_reader_valid;
pub(super) use crate::asset::asset::skeletonasset::skeleton_asset_get_data;
pub(super) use crate::compat::fileio::my_fopen;
pub(super) use crate::editors::map_editor::is_being_moved;
pub(super) use crate::game::characterscript::character_script_getter_get_default_scale;
pub(super) use crate::game::characterscript::character_script_getter_get_model_scale;
pub(super) use crate::game::characterscript::character_script_getter_items_changed;
pub(super) use crate::graphics::animationclient::animation_client_clear_blend_animation;
pub(super) use crate::graphics::animationclient::animation_client_get_matrices;
pub(super) use crate::graphics::animationclient::animation_client_remove_all_layers;
pub(super) use crate::graphics::animationclient::animation_client_reset;
pub(super) use crate::graphics::animationclient::animation_client_set_as_context;
pub(super) use crate::graphics::animationclient::animation_client_set_blend_animation;
pub(super) use crate::graphics::animationclient::animation_client_set_bone_masses;
pub(super) use crate::graphics::animationclient::animation_client_set_retargeting;
pub(super) use crate::graphics::animationclient::animation_client_set_skeleton;
pub(super) use crate::graphics::animationclient::animation_client_update;
pub(super) use crate::graphics::bloodsurface::blood_surface_add_blood_line;
pub(super) use crate::graphics::bloodsurface::blood_surface_attach_to_model;
pub(super) use crate::graphics::bloodsurface::blood_surface_clean_blood;
pub(super) use crate::graphics::bloodsurface::blood_surface_create_blood_drip_nearest_point_direction;
pub(super) use crate::graphics::bloodsurface::blood_surface_create_blood_drip_nearest_point_transformed;
pub(super) use crate::graphics::bloodsurface::blood_surface_create_drip_in_tri;
pub(super) use crate::graphics::bloodsurface::blood_surface_dispose;
pub(super) use crate::graphics::bloodsurface::blood_surface_end_drawing_to_blood_texture;
pub(super) use crate::graphics::bloodsurface::blood_surface_extinguish;
pub(super) use crate::graphics::bloodsurface::blood_surface_get_shader_names;
pub(super) use crate::graphics::bloodsurface::blood_surface_ignite;
pub(super) use crate::graphics::bloodsurface::blood_surface_pre_draw_frame;
pub(super) use crate::graphics::bloodsurface::blood_surface_set_fire;
pub(super) use crate::graphics::bloodsurface::blood_surface_set_wet;
pub(super) use crate::graphics::bloodsurface::blood_surface_start_drawing_to_blood_texture;
pub(super) use crate::graphics::bloodsurface::blood_surface_update as blood_surface_update_2;
pub(super) use crate::graphics::bonetransform::bone_transform_assign;
pub(super) use crate::graphics::camera::camera_get_fov;
pub(super) use crate::graphics::camera::camera_get_mouse_ray;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout_2;
pub(super) use crate::graphics::graphics::graphics_clear;
pub(super) use crate::graphics::graphics::graphics_debug_trace_print;
pub(super) use crate::graphics::graphics::graphics_draw_elements;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays;
pub(super) use crate::graphics::graphics::graphics_set_alpha_to_coverage;
pub(super) use crate::graphics::graphics::graphics_set_blend;
pub(super) use crate::graphics::graphics::graphics_set_blend_func;
pub(super) use crate::graphics::graphics::graphics_set_clear_color;
pub(super) use crate::graphics::graphics::graphics_set_cull_face;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_shader_num_light_probes;
pub(super) use crate::graphics::lightprobecollection::light_probe_collection_shader_num_tetrahedra;
pub(super) use crate::graphics::model::model_copy_vert_collapse;
pub(super) use crate::graphics::model::model_create_vbo;
pub(super) use crate::graphics::model::model_optimize_triangle_order;
pub(super) use crate::graphics::model::model_optimize_vertex_order;
pub(super) use crate::graphics::model::model_remove_degenerate_triangles;
pub(super) use crate::graphics::model::model_remove_duplicated_verts;
pub(super) use crate::graphics::models::models_add_model;
pub(super) use crate::graphics::models::models_copy_model;
pub(super) use crate::graphics::models::models_delete_model;
pub(super) use crate::graphics::models::models_get_model;
pub(super) use crate::graphics::models::models_load_model_as_morph;
pub(super) use crate::graphics::particles::particle_system_make_particle;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_line_2 as debug_draw_add_line;
pub(super) use crate::graphics::shaders::shaders_get_tex_uniform;
pub(super) use crate::graphics::shaders::shaders_no_program;
pub(super) use crate::graphics::shaders::shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_float;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4_array;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec3;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec3_array;
pub(super) use crate::graphics::shaders::shaders_set_uniform_vec4;
pub(super) use crate::graphics::simplify::wolfire_simplify_simplify_morph_lod;
pub(super) use crate::graphics::skeleton::skeleton_alternate_hull;
pub(super) use crate::graphics::skeleton::skeleton_check_ray_collision_bone;
pub(super) use crate::graphics::skeleton::skeleton_link_to_bullet_world;
pub(super) use crate::graphics::skeleton::skeleton_read;
pub(super) use crate::graphics::skeleton::skeleton_reduce_rom;
pub(super) use crate::graphics::skeleton::skeleton_refresh_fixed_joints;
pub(super) use crate::graphics::skeleton::skeleton_set_bullet_world;
pub(super) use crate::graphics::skeleton::skeleton_set_gf_strength;
pub(super) use crate::graphics::skeleton::skeleton_set_gravity;
pub(super) use crate::graphics::skeleton::skeleton_unlink_from_bullet_world;
pub(super) use crate::graphics::skeleton::skeleton_update_collision_world_aabb;
pub(super) use crate::graphics::skeleton::skeleton_update_twist_bones;
pub(super) use crate::graphics::temporal::temporal_in_scene;
pub(super) use crate::graphics::textureref::texture_ref_valid;
pub(super) use crate::graphics::textures::textures_bind_blank_texture;
pub(super) use crate::graphics::textures::textures_bind_frame_ring_texels;
pub(super) use crate::graphics::textures::textures_bind_texture as textures_bind_texture_2;
pub(super) use crate::graphics::textures::textures_bind_texture_2 as textures_bind_texture;
pub(super) use crate::graphics::textures::textures_generate_mipmap;
pub(super) use crate::graphics::textures::textures_get_height as textures_get_height_2;
pub(super) use crate::graphics::textures::textures_get_height_2 as textures_get_height;
pub(super) use crate::graphics::textures::textures_get_width as textures_get_width_2;
pub(super) use crate::graphics::textures::textures_get_width_2 as textures_get_width;
pub(super) use crate::graphics::textures::textures_set_wrap_2 as textures_set_wrap;
pub(super) use crate::graphics::vbocontainer::initialize_vbo_container_vbo_container as init_vbo_container;
pub(super) use crate::graphics::vbocontainer::vbo_container_fill;
pub(super) use crate::graphics::vbocontainer::vbo_container_valid;
pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_fill;
pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_id;
pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_offset;
pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_valid;
pub(super) use crate::gui::imui::imui::imui_context_do_button_mouse_over;
pub(super) use crate::internal::checksum::checksum;
pub(super) use crate::internal::collisiondetection::line_facet_2 as line_facet;
pub(super) use crate::internal::filesystem::file_exists_3 as file_exists;
pub(super) use crate::internal::timer::timer_get_interp_weight;
pub(super) use crate::internal::timer::timer_get_interp_weight_x;
pub(super) use crate::internal::timer::timer_get_render_time;
pub(super) use crate::internal::timer::timer_get_wall_time;
pub(super) use crate::main::engine::engine_get_asset_manager;
pub(super) use crate::main::engine::engine_instance;
pub(super) use crate::main::scenegraph::scene_graph_bind_decals;
pub(super) use crate::main::scenegraph::scene_graph_bind_lights;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id;
pub(super) use crate::math::mat4::mat4_load_identity;
pub(super) use crate::math::mat4::mat4_set_translation_part;
pub(super) use crate::objects::itemobject::item_object_activate_physics;
pub(super) use crate::objects::itemobject::item_object_item_ref;
pub(super) use crate::objects::itemobject::item_object_set_physics_transform;
pub(super) use crate::objects::itemobject::item_object_set_state;
pub(super) use crate::objects::itemobject::item_object_sleep_physics;
pub(super) use crate::objects::itemobject::item_object_state;
pub(super) use crate::objects::itemobject::item_object_wake_up_physics;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_activate_physics;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_add_constraint;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_attach_to_item_object;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_get_attached;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_remove_constraint;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_set_interp_info;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_set_invalidate_callback;
pub(super) use crate::objects::riggedobject::attached_items_invalidated_item;
pub(super) use crate::objects::riggedobject::attached_items_remove;
pub(super) use crate::objects::riggedobject::attached_items_remove_all;
pub(super) use crate::objects::riggedobject::closest_points_between_two_line_segments;
pub(super) use crate::objects::riggedobject::draw_available_attachment_slot;
pub(super) use crate::objects::riggedobject::draw_available_attachment_slots;
pub(super) use crate::objects::riggedobject::get_ik_attach_bone;
pub(super) use crate::objects::riggedobject::morph_target_calc_verts_modified;
pub(super) use crate::objects::riggedobject::morph_target_dispose;
pub(super) use crate::objects::riggedobject::morph_target_load as morph_target_load_2;
pub(super) use crate::objects::riggedobject::morph_target_set_script_weight;
pub(super) use crate::objects::riggedobject::morph_target_update_for_interpolation;
pub(super) use crate::objects::riggedobject::rigged_object_apply_bone_matrices_to_model;
pub(super) use crate::objects::riggedobject::rigged_object_calc_root_bone_velocity;
pub(super) use crate::objects::riggedobject::rigged_object_check_item_anim_blends;
pub(super) use crate::objects::riggedobject::rigged_object_compute_pose;
pub(super) use crate::objects::riggedobject::rigged_object_create_fur_model;
pub(super) use crate::objects::riggedobject::rigged_object_cut_plane;
pub(super) use crate::objects::riggedobject::rigged_object_detach_item;
pub(super) use crate::objects::riggedobject::rigged_object_draw_model;
pub(super) use crate::objects::riggedobject::rigged_object_get_time_between_last_two_anim_updates;
pub(super) use crate::objects::riggedobject::rigged_object_get_time_since_last_anim_update;
pub(super) use crate::objects::riggedobject::rigged_object_get_transformed_tri;
pub(super) use crate::objects::riggedobject::rigged_object_invalidated_item;
pub(super) use crate::objects::riggedobject::rigged_object_load_simplification_cache;
pub(super) use crate::objects::riggedobject::rigged_object_save_simplification_cache;
pub(super) use crate::objects::riggedobject::rigged_object_set_weapon_offset;
pub(super) use crate::objects::riggedobject::rigged_object_stab;
pub(super) use crate::objects::riggedobject::rigged_object_update_after_pose;
pub(super) use crate::objects::riggedobject::rigged_object_update_before_pose;
pub(super) use crate::objects::riggedobject::update_attached_item_ragdoll;
pub(super) use crate::objects::riggedobject::update_stuck_item;
pub(super) use crate::online::online::online_is_active;
pub(super) use crate::online::online::online_is_client;
pub(super) use crate::online::online::online_is_hosting;
pub(super) use crate::online::online::online_send_item_unstick;
pub(super) use crate::online::pvp_rules::pv_p_rules_trait;
pub(super) use crate::online::pvp_settings::pv_p_rules_active;
pub(super) use crate::physics::bulletobject::bullet_object_activate;
pub(super) use crate::physics::bulletobject::bullet_object_add_linear_velocity;
pub(super) use crate::physics::bulletobject::bullet_object_apply_force_at_world_point;
pub(super) use crate::physics::bulletobject::bullet_object_apply_transform;
pub(super) use crate::physics::bulletobject::bullet_object_can_sleep;
pub(super) use crate::physics::bulletobject::bullet_object_fix_discontinuity;
pub(super) use crate::physics::bulletobject::bullet_object_is_active;
pub(super) use crate::physics::bulletobject::bullet_object_no_sleep;
pub(super) use crate::physics::bulletobject::bullet_object_set_damping;
pub(super) use crate::physics::bulletobject::bullet_object_set_transform_2 as bullet_object_set_transform;
pub(super) use crate::physics::bulletobject::bullet_object_sleep;
pub(super) use crate::physics::bulletobject::bullet_object_update_transform;
pub(super) use crate::physics::bulletworld::bullet_world_clear_bone_constraints;
pub(super) use crate::physics::bulletworld::bullet_world_create_bone_constraint;
pub(super) use crate::physics::bulletworld::bullet_world_create_spike_constraint;
pub(super) use crate::physics::bulletworld::bullet_world_create_temp_drag_constraint;
pub(super) use crate::physics::bulletworld::bullet_world_draw;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace;
pub(super) use crate::scripting::angelscript::ascontext::as_context_load_expected_functions;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_expected_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_type_exists;

pub(super) use crate::globals::global_animation_config;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::globals::global_g_character_decals_enabled;
pub(super) use crate::globals::global_g_debug_runtime_disable_morph_target_pre_draw_camera;
pub(super) use crate::globals::global_g_debug_runtime_disable_rigged_object_draw;
pub(super) use crate::globals::global_g_debug_runtime_disable_rigged_object_pre_draw_camera;
pub(super) use crate::globals::global_g_debug_runtime_disable_rigged_object_pre_draw_frame;
pub(super) use crate::globals::global_g_level_shadows;
pub(super) use crate::globals::global_g_no_reflection_capture;
pub(super) use crate::globals::global_g_simple_shadows;
pub(super) use crate::globals::global_game_timer;
pub(super) use crate::globals::global_global_shader_suffix;
pub(super) use crate::graphics::animationclient::animation_client_get_active_events;
pub(super) use crate::graphics::bonetransform::bone_transform_get_mat4;
pub(super) use crate::graphics::bonetransform::star as star_4;
pub(super) use crate::graphics::bonetransform::star_3 as star_5;
pub(super) use crate::graphics::camera::camera_get_pos;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::graphics::modelsurfacewalker::bary_coords;
pub(super) use crate::graphics::skeleton::skeleton_get_bone_masses;
pub(super) use crate::graphics::sky::sky_get_specular_cube_map_texture;
pub(super) use crate::graphics::temporal::temporal_motion_suffix;
pub(super) use crate::graphics::vbocontainer::destroy_vbo_container_vbo_container as drop_vbo_container;
pub(super) use crate::graphics::vboringcontainer::frame_ring_allocate;
pub(super) use crate::internal::filesystem::get_morph_path;
pub(super) use crate::internal::filesystem::get_write_path;
pub(super) use crate::internal::path::valid as path_is_valid;
pub(super) use crate::math::mat4::invert;
pub(super) use crate::math::mat4::mat4_get_rotation_part;
pub(super) use crate::math::mat4::mat4_get_translation_part;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4_2;
pub(super) use crate::math::mat4::mat4_star;
pub(super) use crate::math::mat4::mat4_star_4 as mat4_star_2;
pub(super) use crate::math::mat4::transpose;
pub(super) use crate::math::mat4::{
    initialize_mat4_mat4_2 as init_mat4, initialize_mat4_mat4_4 as init_mat4_3,
};
pub(super) use crate::math::quaternions::copy_1 as init_quaternion_2;
pub(super) use crate::math::quaternions::invert as invert_2;
pub(super) use crate::math::quaternions::quaternion_from_mat4;
pub(super) use crate::math::quaternions::star as star_2;
pub(super) use crate::math::quaternions::star_2 as star_3;
pub(super) use crate::math::values::assign_matrix as mat4_assign;
pub(super) use crate::math::values::assign_rotation as quaternion_assign;
pub(super) use crate::math::values::distance;
pub(super) use crate::math::values::divide as div;
pub(super) use crate::math::values::normalize as normalize_2;
pub(super) use crate::math::values::scale as star;
pub(super) use crate::math::values::sub2 as vec2_sub;
pub(super) use crate::objects::itemobject::item_object_get_linear_velocity;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::transform as object_get_transform;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::objects::riggedobject::as_get_bind_matrix;
pub(super) use crate::objects::riggedobject::load_attach_pose;
pub(super) use crate::objects::riggedobject::rigged_object_get_ik_chain_transform;
pub(super) use crate::objects::riggedobject::rigged_object_get_transformed_vertex;
pub(super) use crate::objects::riggedobject::rigged_object_get_wielded_item_refs;
pub(super) use crate::online::lobby::online_lobby_team_color;
pub(super) use crate::physics::bulletobject::bullet_object_get_interp_position_x;
pub(super) use crate::physics::bulletobject::bullet_object_get_interp_rotation_x;
pub(super) use crate::physics::bulletobject::bullet_object_get_interp_weight_position;
pub(super) use crate::physics::bulletobject::bullet_object_get_interp_weight_rotation;
pub(super) use crate::physics::bulletobject::bullet_object_get_linear_velocity;
pub(super) use crate::physics::bulletobject::bullet_object_get_position;
pub(super) use crate::physics::bulletobject::bullet_object_get_rotation;
pub(super) use crate::physics::bulletobject::bullet_object_get_transform;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::runtime::magnitude as std_fabs;
pub(super) use crate::runtime::release as free;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::at as c_script_array_at;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::reserve as c_script_array_reserve;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    create as c_script_array_create, push as c_script_array_insert_last,
};
pub(super) use crate::sdk::basic_stringstream_str;
pub(super) use crate::sdk::bit_reference_as_bool;
pub(super) use crate::sdk::bit_reference_assign;
pub(super) use crate::sdk::drop_basic_stringstream;
pub(super) use crate::sdk::drop_unique_ptr;
pub(super) use crate::sdk::drop_vector_v10 as drop_vector_13;
pub(super) use crate::sdk::init_basic_stringstream;
pub(super) use crate::sdk::init_unique_ptr;
pub(super) use crate::sdk::init_vector_v6 as init_vector_15;
pub(super) use crate::sdk::init_vector_v10 as init_vector_12;
pub(super) use crate::sdk::init_vector_v12 as init_vector_16;
pub(super) use crate::sdk::init_vector_v13 as init_vector_5;
pub(super) use crate::sdk::init_vector_v21 as init_vector_14;
pub(super) use crate::sdk::pair_assign;
pub(super) use crate::sdk::std_add;
pub(super) use crate::sdk::std_add_v2 as std_add_2;
pub(super) use crate::sdk::std_add_v3 as std_add_3;
pub(super) use crate::sdk::std_append_v2 as std_append;
pub(super) use crate::sdk::std_swap_v3 as std_swap_2;
pub(super) use crate::sdk::vector_assign as vector_assign_5;
pub(super) use crate::sdk::vector_at;
pub(super) use crate::sdk::vector_push_back as vector_push_back_14;
pub(super) use crate::sdk::vector_push_back_v3 as vector_push_back_8;
pub(super) use crate::sdk::vector_push_back_v5 as vector_push_back_16;
pub(super) use crate::sdk::vector_push_back_v6 as vector_push_back_5;
pub(super) use crate::sdk::vector_push_back_v7 as vector_push_back_11;
pub(super) use crate::sdk::vector_push_back_v8 as vector_push_back_17;
pub(super) use crate::sdk::vector_reserve as vector_reserve_3;
pub(super) use crate::sdk::vector_resize as vector_resize_9;
pub(super) use crate::sdk::vector_resize_v2 as vector_resize_3;
pub(super) use crate::sdk::vector_resize_v3 as vector_resize_15;
pub(super) use crate::sdk::vector_resize_v6 as vector_resize_16;
pub(super) use crate::sdk::vector_resize_v7 as vector_resize_17;
pub(super) use crate::sdk::vector_resize_v9 as vector_resize_13;
pub(super) use crate::sdk::write_integer as basic_ostream_append;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::models_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::services::textures_instance;
pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::text::assign_c as basic_string_assign_2;
pub(super) use crate::text::clear as basic_string_clear;
pub(super) use crate::text::copy as init_basic_string_2;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::different as std_different_5;
pub(super) use crate::text::empty as init_basic_string_3;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::equal_c as std_equal_2;
pub(super) use crate::text::find_c as basic_string_find;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::replace as basic_string_assign_3;
pub(super) use crate::text::substring as basic_string_substr;
pub(super) use crate::view::first_component as mat4_as_const_float;
pub(super) use crate::view::first_component as bt_vector3_as_float;
unsafe extern "C" {

    #[link_name = "_Z6lengthRK4vec3"]
    pub(super) fn length(a0: Ptr) -> f32;
    #[link_name = "_Z12IsMainThreadv"]
    pub(super) fn is_main_thread() -> bool;
    #[link_name = "memalign"]
    pub(super) fn memalign(a0: u64, a1: u64) -> Ptr;
    #[link_name = "lich_bt_powf"]
    pub(super) fn std_pow(a0: f32, a1: f32) -> f32;
    #[link_name = "asGetActiveContext"]
    pub(super) fn as_get_active_context() -> Ptr;
    #[link_name = "fwrite"]
    pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fclose"]
    pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "fread"]
    pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
}
pub(super) use crate::asset::assetmanager::sync::animation::open as asset_manager_load_sync_7;
pub(super) use crate::asset::assetmanager::sync::attachment::copy as init_asset_ref_6;
pub(super) use crate::asset::assetmanager::sync::attachment::open as asset_manager_load_sync_8;
pub(super) use crate::asset::assetmanager::sync::character::copy as init_asset_ref_2;
pub(super) use crate::asset::assetmanager::sync::character::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::fzx_asset::init as init_asset_ref_5;
pub(super) use crate::asset::assetmanager::sync::fzx_asset::open as asset_manager_load_sync_6;
pub(super) use crate::asset::assetmanager::sync::object_file::copy as init_asset_ref_4;
pub(super) use crate::asset::assetmanager::sync::object_file::open as asset_manager_load_sync_4;
pub(super) use crate::asset::assetmanager::sync::skeleton_asset::init as init_asset_ref_3;
pub(super) use crate::asset::assetmanager::sync::skeleton_asset::open as asset_manager_load_sync_3;
pub(super) use crate::asset::assetmanager::sync::texture_asset::init as init_asset_ref;
pub(super) use crate::asset::assetmanager::sync::texture_asset::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::texture_asset::with_options as asset_manager_load_sync_5;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_2;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_3;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_4;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_5;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_6;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_7;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_3;
pub(super) use crate::asset::assetref::get as asset_ref_get_4;
pub(super) use crate::asset::assetref::get as asset_ref_get_5;
pub(super) use crate::asset::assetref::get as asset_ref_get_6;
pub(super) use crate::asset::assetref::get as asset_ref_get_7;
pub(super) use crate::asset::assetref::release as drop_asset_ref;
pub(super) use crate::asset::assetref::release as drop_asset_ref_2;
pub(super) use crate::asset::assetref::release as drop_asset_ref_3;
pub(super) use crate::asset::assetref::release as drop_asset_ref_4;
pub(super) use crate::asset::assetref::release as drop_asset_ref_5;
pub(super) use crate::asset::assetref::release as drop_asset_ref_6;
pub(super) use crate::asset::assetref::release as drop_asset_ref_7;
pub(super) use crate::asset::assetref::valid as asset_ref_valid;
pub(super) use crate::asset::assetref::valid as asset_ref_valid_2;
pub(super) use crate::asset::assetref::valid as asset_ref_valid_3;
pub(super) use crate::asset::assetref::valid as asset_ref_valid_4;
pub(super) use crate::asset::assetref::valid as asset_ref_valid_5;
pub(super) use crate::view::iter::assign as normal_iterator_assign;
pub(super) use crate::view::iter::assign as list_iterator_assign;
pub(super) use crate::view::iter::copy as init_list_const_iterator;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::iter::different as std_different_4;
pub(super) use crate::view::iter::different as std_different_16;
pub(super) use crate::view::iter::different as std_different_17;
pub(super) use crate::view::iter::list_begin;
pub(super) use crate::view::iter::list_begin as list_begin_2;
pub(super) use crate::view::iter::list_begin as list_begin_3;
pub(super) use crate::view::iter::list_begin as list_begin_4;
pub(super) use crate::view::iter::list_end;
pub(super) use crate::view::iter::list_end as list_end_2;
pub(super) use crate::view::iter::list_end as list_end_3;
pub(super) use crate::view::iter::list_end as list_end_4;
pub(super) use crate::view::iter::list_value as list_const_iterator_star_2;
pub(super) use crate::view::iter::list_value as list_iterator_star;
pub(super) use crate::view::iter::list_value as list_iterator_star_2;
pub(super) use crate::view::iter::list_value as list_const_iterator_star;
pub(super) use crate::view::iter::list_value as list_iterator_get;
pub(super) use crate::view::iter::next as list_const_iterator_next_2;
pub(super) use crate::view::iter::next as list_iterator_next;
pub(super) use crate::view::iter::next as list_iterator_next_2;
pub(super) use crate::view::iter::next as list_const_iterator_next;
pub(super) use crate::view::owners::clear as vector_clear_2;
pub(super) use crate::view::owners::clear as vector_clear_3;
pub(super) use crate::view::owners::free as drop_vector_5;
pub(super) use crate::view::owners::free as drop_vector_12;
pub(super) use crate::view::owners::free as drop_vector_3;
pub(super) use crate::view::owners::free as drop_vector_7;
pub(super) use crate::view::owners::free as drop_vector_8;
pub(super) use crate::view::owners::free as drop_vector_14;
pub(super) use crate::view::owners::take as init_vector_21;
pub(super) use crate::view::owners::tree as init_map_2;
pub(super) use crate::view::owners::tree as init_map_6;
pub(super) use crate::view::owners::tree as init_map_8;
pub(super) use crate::view::owners::tree as init_map_4;
pub(super) use crate::view::owners::tree as init_map_5;
pub(super) use crate::view::owners::tree as init_map_7;
pub(super) use crate::view::owners::vector as init_vector_11;
pub(super) use crate::view::owners::vector as init_vector_13;
pub(super) use crate::view::owners::vector as init_vector_2;
pub(super) use crate::view::owners::vector as init_vector_3;
pub(super) use crate::view::owners::vector as init_vector_6;
pub(super) use crate::view::owners::vector as init_vector_7;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign_2;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign_3;
pub(super) use crate::view::tree::assign as rb_tree_const_iterator_assign_4;
pub(super) use crate::view::tree::begin as map_begin_2;
pub(super) use crate::view::tree::begin as set_begin;
pub(super) use crate::view::tree::begin as map_begin_5;
pub(super) use crate::view::tree::begin as map_begin_3;
pub(super) use crate::view::tree::begin as map_begin_4;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator_4;
pub(super) use crate::view::tree::copy as init_rb_tree_const_iterator_6;
pub(super) use crate::view::tree::different as std_different_7;
pub(super) use crate::view::tree::different as std_different_8;
pub(super) use crate::view::tree::different as std_different_12;
pub(super) use crate::view::tree::different as std_different_15;
pub(super) use crate::view::tree::different as std_different_6;
pub(super) use crate::view::tree::different as std_different_11;
pub(super) use crate::view::tree::different as std_different_13;
pub(super) use crate::view::tree::different as std_different_14;
pub(super) use crate::view::tree::empty as map_empty;
pub(super) use crate::view::tree::end as map_end_4;
pub(super) use crate::view::tree::end as map_end_5;
pub(super) use crate::view::tree::end as set_end_2;
pub(super) use crate::view::tree::end as map_end_10;
pub(super) use crate::view::tree::end as set_end;
pub(super) use crate::view::tree::end as map_end_7;
pub(super) use crate::view::tree::end as map_end_8;
pub(super) use crate::view::tree::end as map_end_9;
pub(super) use crate::view::tree::equal as std_equal_6;
pub(super) use crate::view::tree::equal as std_equal_5;
pub(super) use crate::view::tree::init as init_rb_tree_const_iterator;
pub(super) use crate::view::tree::init as init_rb_tree_const_iterator_2;
pub(super) use crate::view::tree::init as init_rb_tree_const_iterator_3;
pub(super) use crate::view::tree::init as init_rb_tree_const_iterator_5;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next_2;
pub(super) use crate::view::tree::next as rb_tree_iterator_next_2;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next_3;
pub(super) use crate::view::tree::next as rb_tree_const_iterator_next_4;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get_2;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_star;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_3;
pub(super) use crate::view::tree::value as rb_tree_iterator_get_2;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get_4;
pub(super) use crate::view::tree::value as rb_tree_const_iterator_get_5;

crate::view::vector::bind!(
    crate::view::records::POSITION,
    vector_resize,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::geometry::POSES,
    vector_resize_4,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    vector_assign,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
pub(crate) use crate::view::vector::swap as vector_swap;
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    vector_resize_5,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::POSITION,
    vector_reserve,
    reserve(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::POSITION,
    vector_push_back_2,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    vector_push_back_3,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    vector_push_back_4,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::POSITION,
    vector_resize_6,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::connections::ATTACHED,
    vector_resize_7,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::blend::output::BONES,
    vector_assign_2,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::blend::output::PATHS,
    vector_assign_3,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::live::COLORS,
    vector_push_back_6,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_resize_8,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::VECTOR4,
    vector_assign_4,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::animation::MORPHS,
    vector_push_back_7,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(crate::view::list::COLUMNS, drop_vector_6, free(object: Ptr));
crate::view::vector::bind!(
    crate::view::list::COLUMNS,
    init_vector_8,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::VECTOR4,
    vector_resize_10,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::geometry::BONE_INFO,
    vector_push_back_9,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::geometry::BONE_INFO,
    vector_resize_11,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::VECTOR4,
    vector_push_back_10,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::blend::output::BONES,
    vector_resize_12,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::asset::assetref::ITEMS,
    drop_vector_9,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::VECTOR4,
    vector_resize_14,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::POSITION,
    vector_push_back_15,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    init_vector_17,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::containers::INDEX_SET,
    drop_vector_15,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::containers::INDEX_SET,
    init_vector_18,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::containers::INDEX_MAP,
    drop_vector_16,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::containers::INDEX_MAP,
    init_vector_19,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_resize_18,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
pub(crate) use crate::view::vector::bits::value as vector_at_2;
crate::view::vector::bind!(
    crate::asset::assetref::ITEMS,
    init_vector_20,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    vector_clear,
    clear(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    drop_vector_2,
    free(object: Ptr)
);

pub(super) use crate::calls::as_context_call_script_function;
pub(super) use crate::calls::as_context_call_script_function_with_args as as_context_call_script_function_2;
pub(super) use crate::calls::debug_draw_add_line_2;
pub(super) use crate::calls::filename_lookup as find_file_path_2;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::calls::find_file_path_3_with_required as find_file_path_3;
pub(super) use crate::calls::graphics_set_blend_func as graphics_set_blend_func_2;
pub(super) use crate::calls::models_load_model_with_flags as models_load_model;
pub(super) use crate::calls::shaders_return_program;
pub(super) use crate::calls::shaders_set_uniform_int;
pub(super) use crate::calls::shaders_set_uniform_int_2;
pub(super) use crate::calls::textures_bind_texture_2 as textures_bind_texture_3;
pub(super) use crate::calls::vertex_layout_add;
pub(super) use crate::graphics::config::blood as graphics_config_blood;
pub(super) use crate::graphics::config::blood_color as graphics_config_blood_color;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
pub(super) use crate::internal::path::source as path_get_modsource;
pub(super) use crate::internal::printing::fatal_i as fatal_error_2;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
pub(super) use crate::internal::printing::format_s as format_string_2;
pub(super) use crate::internal::printing::format_ss as format_string;
pub(super) use crate::math::values::mix;
pub(super) use crate::online::message::outgoing::send_attach_to_message_4 as online_send;
pub(super) use crate::online::message::outgoing::send_cut_line as online_send_2;
pub(super) use crate::view::borrow::first as unique_ptr_get;
pub(super) use crate::view::borrow::first as shared_ptr_get;
pub(super) use crate::view::deque::empty as queue_empty;
pub(super) use crate::view::deque::empty as queue_empty_2;
pub(super) use crate::view::deque::front as queue_front;
pub(super) use crate::view::deque::front as queue_front_2;
pub(super) use crate::view::deque_ops::graphics_animationclient_drop_queue as drop_queue_2;
pub(super) use crate::view::deque_ops::graphics_animationclient_queue_pop as queue_pop_2;
pub(super) use crate::view::deque_ops::objects_riggedobject_drop_queue as drop_queue;
pub(super) use crate::view::deque_ops::objects_riggedobject_init_queue as init_queue;
pub(super) use crate::view::deque_ops::objects_riggedobject_queue_pop as queue_pop;
pub(super) use crate::view::deque_ops::objects_riggedobject_queue_push as queue_push;
pub(super) use crate::view::fields::item_object_script_reader_get;
pub(super) use crate::view::list::back as list_back;
pub(super) use crate::view::list::back as list_back_2;
pub(super) use crate::view::list::size as list_size;
pub(super) use crate::view::list::size as list_size_2;
pub(super) use crate::view::list_ops::objects_riggedobject_drop_list as drop_list;
pub(super) use crate::view::list_ops::objects_riggedobject_init_list as init_list;
pub(super) use crate::view::list_ops::objects_riggedobject_list_clear as list_clear;
pub(super) use crate::view::list_ops::objects_riggedobject_list_erase as list_erase;
pub(super) use crate::view::list_ops::objects_riggedobject_list_resize as list_resize;
pub(super) use crate::view::list_ops::objects_riggedobject_list_resize_2 as list_resize_2;
pub(super) use crate::view::order_ops::objects_riggedobject_std_sort as std_sort;
pub(super) use crate::view::tree::lookup::find_position as map_find_5;
pub(super) use crate::view::tree::lookup::find_signed as map_find_6;
pub(super) use crate::view::tree::lookup::find_text as map_find_3;
pub(super) use crate::view::tree::lookup::find_word as set_find;
pub(super) use crate::view::tree_ops::objects_riggedobject_drop_map_4 as drop_map_4;
pub(super) use crate::view::tree_ops::objects_riggedobject_drop_map_5 as drop_map_5;
pub(super) use crate::view::tree_ops::objects_riggedobject_drop_map_7 as drop_map_7;
pub(super) use crate::view::tree_ops::objects_riggedobject_map_at_3 as map_at_3;
pub(super) use crate::view::tree_ops::objects_riggedobject_map_at_4 as map_at_4;
pub(super) use crate::view::tree_ops::objects_riggedobject_map_at_5 as map_at_5;
pub(super) use crate::view::tree_ops::objects_riggedobject_map_at_6 as map_at_6;
pub(super) use crate::view::tree_ops::objects_riggedobject_map_at_7 as map_at_7;
pub(super) use crate::view::tree_ops::objects_riggedobject_set_insert as set_insert;
pub(super) use crate::view::tree_ops::objects_riggedobject_set_insert_4 as set_insert_4;
pub(super) use crate::view::tree_ops::sdk_drop_map as drop_map_8;
pub(super) use crate::view::tree_ops::sdk_drop_map_v3 as drop_map_2;
pub(super) use crate::view::tree_ops::sdk_drop_map_v5 as drop_map_6;
pub(super) use crate::view::tree_ops::sdk_map_at as map_at_11;
pub(super) use crate::view::tree_ops::sdk_map_at_v4 as map_at_9;
pub(super) use crate::view::tree_ops::sdk_map_at_v6 as map_at_2;
pub(super) use crate::view::tree_ops::sdk_map_at_v7 as map_at_10;
pub(super) use crate::view::tree_ops::sdk_map_at_v9 as map_at_8;
pub(super) use crate::view::tree_ops::sdk_map_clear_v2 as map_clear_2;
pub(super) use crate::view::tree_ops::sdk_map_clear_v3 as map_clear;
pub(super) use crate::view::tree_ops::sdk_set_erase as set_erase;
pub(super) use crate::view::tree_ops::sdk_set_insert_v2 as set_insert_3;
pub(super) use crate::view::tree_ops::sdk_set_insert_v4 as set_insert_2;
pub(super) const mix_2: unsafe fn(Ptr, Ptr, Ptr, f32) = crate::math::values::mix_vector::<2>;
pub(super) const mix_3: unsafe fn(Ptr, Ptr, Ptr, f32) = crate::math::values::mix_vector::<3>;
pub(super) use crate::calls::defaults::blood_surface_update_default1 as blood_surface_update;
pub(super) use crate::calls::defaults::morph_target_load_default1 as morph_target_load;
pub(super) use crate::calls::defaults::morph_target_load_default2 as morph_target_load_3;
pub(super) use crate::calls::defaults::vbo_ring_container_set_hint_default1 as vbo_ring_container_set_hint;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::selected as object_selected;
pub(super) use crate::dispatch::object::set_parent as object_set_parent;
pub(super) use crate::dispatch::object::set_rotation as object_set_rotation;
pub(super) use crate::dispatch::object::set_translation as object_set_translation;
pub(super) use crate::dispatch::script::context_get_engine as as_i_script_context_get_engine;
pub(super) use crate::dispatch::script::engine_get_type_id_by_decl as as_i_script_engine_get_type_id_by_decl;
pub(super) use crate::dispatch::script::engine_get_type_info_by_id as as_i_script_engine_get_type_info_by_id;
pub(super) use crate::graphics::bloodsurface::blood_surface_add_decal_to_triangles;
pub(super) use crate::objects::itemobject::item_object_set_linear_velocity;
pub(super) use crate::physics::body::kind as bt_collision_shape_get_shape_type;
pub(super) use crate::physics::body::set_previous as bt_collision_object_set_interpolation_world_transform;
pub(super) use crate::physics::body::uninitialized as init_bt_vector3;
pub(super) use crate::physics::body::vertex as bt_convex_hull_shape_get_vertex;
pub(super) use crate::physics::body::vertex_count as bt_convex_hull_shape_get_num_vertices;
pub(super) use crate::physics::body::world as bt_collision_object_get_world_transform;
pub(super) const init_pair: unsafe fn(Ptr) = crate::view::pair::empty::<u32, u32>;
pub(super) const init_pair_2: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<u32, u32>;
pub(super) use crate::view::flat::bone as sherwood_v3_table_find;
pub(super) const sherwood_v3_table_end: unsafe fn(Ptr, Ptr) = crate::view::flat::end::<48>;
pub(super) use crate::view::iter::equal as ska_detailv3_equal;
pub(super) const templated_iterator_get: unsafe fn(Ptr) -> Ptr = crate::view::flat::get::<8>;
pub(super) use crate::view::flat::bone as sherwood_v3_table_find_2;
pub(super) const sherwood_v3_table_end_2: unsafe fn(Ptr, Ptr) = crate::view::flat::end::<48>;
pub(super) use crate::view::iter::equal as ska_detailv3_equal_2;
pub(super) const templated_iterator_get_2: unsafe fn(Ptr) -> Ptr = crate::view::flat::get::<8>;
pub(super) use crate::dispatch::resources::animation_get_matrices;
pub(super) use crate::host_callbacks::ranged_random_float;
pub(super) use crate::view::flat::mutation::bone as flat_hash_map_at_2;
pub(super) use crate::view::flat::mutation::take_bone as flat_hash_map_at;
pub(super) use crate::view::iter::assign as templated_iterator_assign;
pub(super) use crate::view::iter::different as ska_detailv3_different;
pub(super) use crate::view::iter::init as init_templated_iterator;
pub(super) const std_max_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::select::<i32, true>;
pub(super) const bone_info_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<8>;
pub(super) use crate::graphics::bonetransform::init as init_bone_transform;
pub(super) use crate::math::values::assign_pose as bone_transform_assign_2;

crate::globals::local!(
    global_k_ra_sizes,
    [i32; 14],
    [3, 3, 3, 3, 2, 4, 4, 3, 4, 4, 4, 2, 2, 3]
);
pub(super) use crate::blend::channels::copy_bone as init_bone_transform_2;
pub(super) use crate::blend::channels::input as init_anim_input;
pub(super) use crate::blend::channels::iterators as init_array_normal_iterator;
pub(super) use crate::blend::channels::network as init_network_bone;
pub(super) use crate::blend::output::destroy as drop_anim_output;
pub(super) use crate::calls::owned::attached_items_add;
pub(super) use crate::calls::owned::draw_available_attachment;
pub(super) use crate::calls::owned::item_object_script_reader_set_physics_transform;
pub(super) use crate::calls::owned::rigged_object_mp_cut_plane;
pub(super) use crate::calls::owned::rigged_object_set_item_attachment;
pub(super) use crate::text::destroy as drop_labeled_color;
pub(super) use crate::view::delete::vbo_ring_container as delete_vbo_ring_container;
pub(super) use crate::view::factory::vbo_ring_container as new_vbo_ring_container;
pub(super) use crate::view::initial::anim_output as init_anim_output;
pub(super) use crate::view::initial::labeled_color as init_labeled_color;
pub(super) use crate::view::initial::morph_target as init_morph_target;
pub(super) use crate::view::initial::simplify_model_input as init_simplify_model_input;
pub(super) use crate::view::release::anim_input as drop_anim_input;
pub(super) use crate::view::release::simplify_model_input as drop_simplify_model_input;
pub(super) const network_bone_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<64>;
pub(super) const pair_assign_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<8>;

crate::globals::local!(global_blood_inited, bool, false);
pub(super) use crate::objects::riggedobject::update_attached_item;

pub(super) const init_array_morph_model: unsafe extern "C" fn(Ptr) =
    crate::view::construct::cleared::<960>;

pub(super) const drop_simplify_model: unsafe extern "C" fn(Ptr) =
    crate::view::records::model::release::<6>;

pub(super) const drop_morph_model: unsafe extern "C" fn(Ptr) =
    crate::view::records::model::release::<8>;
pub(super) use crate::view::records::animation::drop_morph_target;
pub(super) use crate::view::records::model::copy as init_simplify_model;
