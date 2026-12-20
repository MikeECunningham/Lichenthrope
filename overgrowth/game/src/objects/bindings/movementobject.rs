pub(super) use crate::diagnostics::debug_trap as builtin_debugtrap;
pub(super) use crate::dispatch::object::apply_local_palette as rigged_object_apply_palette;
pub(super) use crate::dispatch::object::apply_local_palette as movement_object_apply_palette;
pub(super) use crate::dispatch::object::disconnect_local as movement_object_disconnect;
pub(super) use crate::game::attackscript::{
    init as init_attack_script_getter, register as attach_attack_script_getter,
};
pub(super) use crate::graphics::bonetransform::copy as init_bone_transform;
pub(super) use crate::graphics::vertex_layout::destroy as drop_vertex_layout;
pub(super) use crate::math::quaternions::axis_from_words as init_quaternion_3;
pub(super) use crate::math::values::apply_rotation as as_mult;
pub(super) use crate::objects::movementobject::anonymous_namespace_attach_awareness;
pub(super) use crate::objects::movementobject::anonymous_namespace_attach_defense;
pub(super) use crate::objects::movementobject::anonymous_namespace_attach_ledge;
pub(super) use crate::objects::movementobject::anonymous_namespace_attach_player_decisions;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_display_matrix_update_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_do_chest_ik_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_do_foot_ik_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_do_head_ik_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_draw_arms_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_draw_body_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_draw_head_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_draw_tail_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_get_eye_dir_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_update_shadow_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_do_hip_ik_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_get_num_bone_children;
pub(super) use crate::objects::movementobject::item_object_error;
pub(super) use crate::online::player_state::destroy as drop_player_state;
pub(super) use crate::online::player_state::init as init_player_state;
pub(super) use crate::scripting::angelscript::arguments::address as as_arglist_add_address;
pub(super) use crate::scripting::angelscript::arguments::boolean as as_arglist_add_3;
pub(super) use crate::scripting::angelscript::arguments::destroy as drop_as_arglist;
pub(super) use crate::scripting::angelscript::arguments::destroy_arg as drop_as_arg;
pub(super) use crate::scripting::angelscript::arguments::float as as_arglist_add_2;
pub(super) use crate::scripting::angelscript::arguments::init as init_as_arglist;
pub(super) use crate::scripting::angelscript::arguments::init_arg as init_as_arg;
pub(super) use crate::scripting::angelscript::arguments::integer as as_arglist_add;
pub(super) use crate::scripting::angelscript::arguments::object as as_arglist_add_object;
pub(super) use crate::scripting::angelscript::registration::global_function as as_context_register_global_function;
pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
pub(super) use crate::scripting::angelscript::registration::object_property as as_context_register_object_property;
pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::sound::descriptors::copy as init_sound_play_info_2;
pub(super) use crate::sound::descriptors::destroy as drop_sound_play_info;
pub(super) use crate::sound::descriptors::destroy_group as drop_sound_group_play_info;
pub(super) use crate::sound::descriptors::queue as threaded_sound_play;
pub(super) use crate::utility::desktop::report_assertion as sdl_report_assertion;
pub(super) use crate::view::fields::attack_asset as attack_script_getter_attack_ref;
pub(super) use crate::view::fields::attack_script_getter_mirror;
pub(super) use crate::view::fields::object_set_enabled as object_set_enabled_2;
// Imports for Objects/movementobject. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::asset::asset::character::character_get_voice_path;
pub(super) use crate::asset::asset::character::character_get_voice_pitch;
pub(super) use crate::asset::asset::lipsyncfile::lip_sync_file_reader_attach_to;
pub(super) use crate::asset::asset::material::material_get_event_2 as material_get_event;
pub(super) use crate::editors::actors_editor::create_object_from_desc;
pub(super) use crate::editors::map_editor::is_being_moved;
pub(super) use crate::editors::map_editor::map_editor_delete_id;
pub(super) use crate::editors::map_editor::map_editor_is_type_enabled;
pub(super) use crate::game::characterscript::character_script_getter_attach_to_script;
pub(super) use crate::game::characterscript::character_script_getter_get_anim_flags;
pub(super) use crate::game::characterscript::character_script_getter_get_morph_meta_points;
pub(super) use crate::game::characterscript::character_script_getter_get_sound_mod;
pub(super) use crate::game::characterscript::character_script_getter_get_tag;
pub(super) use crate::game::characterscript::character_script_getter_items_changed;
pub(super) use crate::game::characterscript::character_script_getter_override_char_anim;
pub(super) use crate::game::entity_description::entity_description_add_data;
pub(super) use crate::game::entity_description::entity_description_add_int;
pub(super) use crate::game::entity_description::entity_description_add_int_vec;
pub(super) use crate::game::entity_description::entity_description_add_item_connection_vec;
pub(super) use crate::game::entity_description::entity_description_add_palette;
pub(super) use crate::game::entity_description::entity_description_add_string;
pub(super) use crate::game::entity_description::entity_description_field_read_int_vec;
pub(super) use crate::game::entity_description::entity_description_field_read_item_connection_data_vec;
pub(super) use crate::game::entity_description::entity_description_field_read_string;
pub(super) use crate::game::level::level_message;
pub(super) use crate::game::reactionscript::reaction_script_getter_attach_to_script;
pub(super) use crate::game::reactionscript::reaction_script_getter_items_changed;
pub(super) use crate::graphics::animationclient::animation_client_get_rotation_matrix;
pub(super) use crate::graphics::animationclient::animation_client_set_animation;
pub(super) use crate::graphics::animationclient::animation_client_set_rotation_matrix;
pub(super) use crate::graphics::camera::camera_get_facing;
pub(super) use crate::graphics::camera::camera_increment_progress;
pub(super) use crate::graphics::graphics::graphics_begin_occlusion_query;
pub(super) use crate::graphics::graphics::graphics_begin_vertex_layout_2 as graphics_begin_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_create_query;
pub(super) use crate::graphics::graphics::graphics_delete_query;
pub(super) use crate::graphics::graphics::graphics_draw_elements;
pub(super) use crate::graphics::graphics::graphics_end_occlusion_query;
pub(super) use crate::graphics::graphics::graphics_end_vertex_layout;
pub(super) use crate::graphics::graphics::graphics_query_available;
pub(super) use crate::graphics::graphics::graphics_query_result;
pub(super) use crate::graphics::graphics::graphics_reset_vertex_attrib_arrays;
pub(super) use crate::graphics::graphics::graphics_set_color_mask;
pub(super) use crate::graphics::graphics::graphics_set_gl_state;
pub(super) use crate::graphics::model::model_create_vbo;
pub(super) use crate::graphics::models::models_get_model;
pub(super) use crate::graphics::palette::read_palette_from_ram;
pub(super) use crate::graphics::particles::particle_system_make_particle;
pub(super) use crate::graphics::pxdebugdraw::debug_draw_add_text;
pub(super) use crate::graphics::pxdebugdraw::lifespan_from_int;
pub(super) use crate::graphics::shaders::shaders_set_program;
pub(super) use crate::graphics::shaders::shaders_set_uniform_mat4;
pub(super) use crate::graphics::text::attach_text_canvas_texture_to_as_context;
pub(super) use crate::internal::common::move_towards;
pub(super) use crate::internal::filesystem::file_exists_cached;
pub(super) use crate::internal::timer::timer_get_render_time;
pub(super) use crate::main::engine::engine_get_asset_manager;
pub(super) use crate::main::engine::engine_get_scene_graph;
pub(super) use crate::main::engine::engine_get_sound;
pub(super) use crate::main::engine::engine_get_split_screen;
pub(super) use crate::main::engine::engine_instance;
pub(super) use crate::main::scenegraph::scene_graph_get_material_event_3 as scene_graph_get_material_event;
pub(super) use crate::main::scenegraph::scene_graph_get_material_particle;
pub(super) use crate::main::scenegraph::scene_graph_get_object_from_id;
pub(super) use crate::main::scenegraph::scene_graph_link_update_object;
pub(super) use crate::main::scenegraph::scene_graph_unlink_update_object;
pub(super) use crate::math::mat4::mat4_set_scale;
pub(super) use crate::math::mat4::mat4_set_translation_part;
pub(super) use crate::math::quaternions::initialize_quaternion_quaternion as init_quaternion;
pub(super) use crate::objects::envobjectattach::deserialize;
pub(super) use crate::objects::envobjectattach::serialize;
pub(super) use crate::objects::hotspot::hotspot_handle_event;
pub(super) use crate::objects::itemobject::item_object_activate_physics;
pub(super) use crate::objects::itemobject::item_object_held_by_whom;
pub(super) use crate::objects::itemobject::item_object_invalidate_held_readers;
pub(super) use crate::objects::itemobject::item_object_invalidate_readers;
pub(super) use crate::objects::itemobject::item_object_set_holder_id;
pub(super) use crate::objects::itemobject::item_object_state;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_attach_to_item_object;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_get_attached;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_set_invalidate_callback;
pub(super) use crate::objects::itemobjectscriptreader::item_object_script_reader_valid;
pub(super) use crate::objects::movementobject::attack_history_add;
pub(super) use crate::objects::movementobject::attack_history_check;
pub(super) use crate::objects::movementobject::attack_history_clear;
pub(super) use crate::objects::movementobject::define_movement_object_type_public;
pub(super) use crate::objects::movementobject::get_state_id;
pub(super) use crate::objects::movementobject::movement_object_actual_pre_draw;
pub(super) use crate::objects::movementobject::movement_object_as_detach_item;
pub(super) use crate::objects::movementobject::movement_object_as_get_bool_var;
pub(super) use crate::objects::movementobject::movement_object_as_get_float_var;
pub(super) use crate::objects::movementobject::movement_object_as_get_int_var;
pub(super) use crate::objects::movementobject::movement_object_as_has_var;
pub(super) use crate::objects::movementobject::movement_object_as_set_array_int_var;
pub(super) use crate::objects::movementobject::movement_object_as_set_bool_var;
pub(super) use crate::objects::movementobject::movement_object_as_set_float_var;
pub(super) use crate::objects::movementobject::movement_object_as_set_int_var;
pub(super) use crate::objects::movementobject::movement_object_attach_item_to_slot;
pub(super) use crate::objects::movementobject::movement_object_attach_item_to_slot_attachment_ref;
pub(super) use crate::objects::movementobject::movement_object_client_before_draw;
pub(super) use crate::objects::movementobject::movement_object_create_rigged_object;
pub(super) use crate::objects::movementobject::movement_object_draw_nametag;
pub(super) use crate::objects::movementobject::movement_object_has_function;
pub(super) use crate::objects::movementobject::movement_object_initialize_multiplayer;
pub(super) use crate::objects::movementobject::movement_object_invalidated_item;
pub(super) use crate::objects::movementobject::movement_object_network_vitals_supported;
pub(super) use crate::objects::movementobject::movement_object_on_team;
pub(super) use crate::objects::movementobject::movement_object_regenerate_nametag;
pub(super) use crate::objects::movementobject::movement_object_register_mp_callbacks;
pub(super) use crate::objects::movementobject::movement_object_remove_physics_shapes;
pub(super) use crate::objects::movementobject::movement_object_request_health_restore;
pub(super) use crate::objects::movementobject::movement_object_rigged_object;
pub(super) use crate::objects::movementobject::movement_object_set_char_animation;
pub(super) use crate::objects::movementobject::movement_object_set_rotation_from_editor_transform;
pub(super) use crate::objects::movementobject::movement_object_teams;
pub(super) use crate::objects::movementobject::movement_object_update_after_pose;
pub(super) use crate::objects::movementobject::movement_object_update_before_pose;
pub(super) use crate::objects::riggedobject::asik_bone_length;
pub(super) use crate::objects::riggedobject::asik_bone_start;
pub(super) use crate::objects::riggedobject::define_rigged_object_type_public;
pub(super) use crate::objects::riggedobject::rigged_object_attach_item_to_slot;
pub(super) use crate::objects::riggedobject::rigged_object_clean_blood;
pub(super) use crate::objects::riggedobject::rigged_object_client_before_draw;
pub(super) use crate::objects::riggedobject::rigged_object_compute_pose;
pub(super) use crate::objects::riggedobject::rigged_object_detach_all_items;
pub(super) use crate::objects::riggedobject::rigged_object_detach_item;
pub(super) use crate::objects::riggedobject::rigged_object_draw_rigged_object;
pub(super) use crate::objects::riggedobject::rigged_object_fetch_rotation;
pub(super) use crate::objects::riggedobject::rigged_object_fix_discontinuity;
pub(super) use crate::objects::riggedobject::rigged_object_get_char_scale;
pub(super) use crate::objects::riggedobject::rigged_object_get_ik_weight;
pub(super) use crate::objects::riggedobject::rigged_object_get_status_key_value;
pub(super) use crate::objects::riggedobject::rigged_object_in_head_chain;
pub(super) use crate::objects::riggedobject::rigged_object_ragdoll;
pub(super) use crate::objects::riggedobject::rigged_object_set_anim_update_period;
pub(super) use crate::objects::riggedobject::rigged_object_set_as_context;
pub(super) use crate::objects::riggedobject::rigged_object_set_char_anim as rigged_object_set_char_anim_3;
pub(super) use crate::objects::riggedobject::rigged_object_set_char_scale;
pub(super) use crate::objects::riggedobject::rigged_object_set_character_script_getter;
pub(super) use crate::objects::riggedobject::rigged_object_set_mt_target_weight;
pub(super) use crate::objects::riggedobject::rigged_object_set_skeleton_owner;
pub(super) use crate::objects::riggedobject::rigged_object_skeleton;
pub(super) use crate::objects::riggedobject::rigged_object_un_ragdoll;
pub(super) use crate::objects::riggedobject::rigged_object_update_after_pose;
pub(super) use crate::objects::riggedobject::rigged_object_update_before_pose;
pub(super) use crate::objects::riggedobject::rigged_object_update_collision_objects;
pub(super) use crate::objects::riggedobject::rotate_bone_to_match_vec;
pub(super) use crate::objects::riggedobject::rotate_bones_to_match_vec;
pub(super) use crate::online::char_snapshot::buffer_clear;
pub(super) use crate::online::clock_sync::online_clock_ms;
pub(super) use crate::online::friendly_progression::friendly_progression_shop_open;
pub(super) use crate::online::lobby::online_allows_solo_cinematics;
pub(super) use crate::online::lobby::online_lobby_player_id_for_local_index;
pub(super) use crate::online::lobby_settings::online_mode_setting;
pub(super) use crate::online::online::online_get_object_id;
pub(super) use crate::online::online::online_get_original_id;
pub(super) use crate::online::online::online_is_active;
pub(super) use crate::online::online::online_is_client;
pub(super) use crate::online::online::online_is_hosting;
pub(super) use crate::online::online::online_is_local_avatar;
pub(super) use crate::online::online::online_message_ref_get_data;
pub(super) use crate::online::online::online_send_avatar_character;
pub(super) use crate::online::online::online_send_avatar_palette_change;
pub(super) use crate::online::online::online_send_item_drop;
pub(super) use crate::online::online::online_take_over as online_take_over_2;
pub(super) use crate::online::online::online_try_get_player_state;
pub(super) use crate::online::online::online_unstick_here;
pub(super) use crate::online::online_utility::online_utility_is_safe_character_path;
pub(super) use crate::online::pvp_settings::online_is_competitive;
pub(super) use crate::physics::bulletobject::bullet_object_activate;
pub(super) use crate::physics::bulletobject::bullet_object_set_position;
pub(super) use crate::physics::bulletobject::bullet_object_set_transform_2 as bullet_object_set_transform;
pub(super) use crate::physics::bulletobject::bullet_object_set_visibility;
pub(super) use crate::physics::bulletobject::bullet_object_update_transform;
pub(super) use crate::physics::bulletworld::bullet_world_create_sphere;
pub(super) use crate::physics::bulletworld::bullet_world_link_object;
pub(super) use crate::physics::bulletworld::bullet_world_remove_object;
pub(super) use crate::physics::bulletworld::bullet_world_unlink_object;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_sphere_collision;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_attach_to_context;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_get_swept_sphere_collision;
pub(super) use crate::scripting::angelscript::ascontext::as_context_call_mp_call_back_2 as as_context_call_mp_call_back;
pub(super) use crate::scripting::angelscript::ascontext::as_context_call_script_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace;
pub(super) use crate::scripting::angelscript::ascontext::as_context_export_docs;
pub(super) use crate::scripting::angelscript::ascontext::as_context_get_engine;
pub(super) use crate::scripting::angelscript::ascontext::as_context_get_var_ptr;
pub(super) use crate::scripting::angelscript::ascontext::as_context_has_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_has_function_2;
pub(super) use crate::scripting::angelscript::ascontext::as_context_load_global_vars;
pub(super) use crate::scripting::angelscript::ascontext::as_context_load_script;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_expected_function;
pub(super) use crate::scripting::angelscript::ascontext::as_context_reload;
pub(super) use crate::scripting::angelscript::ascontext::as_context_reset_globals;
pub(super) use crate::scripting::angelscript::ascontext::as_context_save_global_vars;
pub(super) use crate::scripting::angelscript::asfuncs::as_create_object;
pub(super) use crate::scripting::angelscript::asfuncs::attach_engine;
pub(super) use crate::scripting::angelscript::asfuncs::attach_interlevel_data;
pub(super) use crate::scripting::angelscript::asfuncs::attach_level;
pub(super) use crate::scripting::angelscript::asfuncs::attach_messages;
pub(super) use crate::scripting::angelscript::asfuncs::attach_movement_object_camera;
pub(super) use crate::scripting::angelscript::asfuncs::attach_nav_mesh;
pub(super) use crate::scripting::angelscript::asfuncs::attach_online;
pub(super) use crate::scripting::angelscript::asfuncs::attach_physics;
pub(super) use crate::scripting::angelscript::asfuncs::attach_scenegraph;
pub(super) use crate::scripting::angelscript::asfuncs::attach_screen_width;
pub(super) use crate::scripting::angelscript::asfuncs::attach_string_convert;
pub(super) use crate::scripting::angelscript::asfuncs::attach_token_iterator;
pub(super) use crate::scripting::angelscript::asfuncs::attach_ui_queries;
pub(super) use crate::scripting::angelscript::asfuncs::read_object_from_id;
pub(super) use crate::scripting::angelscript::asmodule::as_module_get_var_ptr_cache;
pub(super) use crate::scripting::scriptparams::script_params_as_get_float;
pub(super) use crate::scripting::scriptparams::script_params_get_string_val;
pub(super) use crate::scripting::scriptparams::script_params_has_param;
pub(super) use crate::scripting::scriptparams::script_params_register_script_instance;
pub(super) use crate::scripting::scriptparams::script_params_register_script_type;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_create_handle;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_is_handle_valid;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_play_group;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_set_occlusion_position;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_set_volume;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_stop;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_translate_position;

pub(super) use crate::asset::asset::soundgroup::sound_group_get_sound_path;
pub(super) use crate::game::characterscript::character_script_getter_get_anim_path;
pub(super) use crate::game::characterscript::character_script_getter_get_clothing_path;
pub(super) use crate::game::level::level_get_npc_script;
pub(super) use crate::game::level::level_get_pc_script;
pub(super) use crate::globals::global_active_context_stack;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::globals::global_g_debug_runtime_disable_movement_object_draw;
pub(super) use crate::globals::global_g_debug_runtime_disable_movement_object_draw_depth_map;
pub(super) use crate::globals::global_g_debug_runtime_disable_movement_object_pre_draw_camera;
pub(super) use crate::globals::global_g_debug_runtime_disable_movement_object_pre_draw_frame;
pub(super) use crate::globals::global_g_perform_occlusion_query;
pub(super) use crate::globals::global_game_timer;
pub(super) use crate::globals::global_script_dir_path;
pub(super) use crate::graphics::bonetransform::bone_transform_get_mat4;
pub(super) use crate::graphics::bonetransform::invert as invert_2;
pub(super) use crate::graphics::bonetransform::mix as mix_5;
pub(super) use crate::graphics::bonetransform::star as star_2;
pub(super) use crate::graphics::bonetransform::star_2 as star_6;
pub(super) use crate::graphics::bonetransform::star_3 as star_4;
pub(super) use crate::graphics::camera::camera_get_pos;
pub(super) use crate::graphics::camera::camera_get_proj_matrix;
pub(super) use crate::graphics::camera::camera_get_view_matrix;
pub(super) use crate::graphics::graphics::empty_layout as init_vertex_layout;
pub(super) use crate::graphics::graphics::vertex_count as vertex_layout_count;
pub(super) use crate::internal::filesystem::assemble_path_3 as assemble_path;
pub(super) use crate::internal::filesystem::get_write_path;
pub(super) use crate::internal::path::valid as path_is_valid;
pub(super) use crate::main::scenegraph::scene_graph_get_color_at_point;
pub(super) use crate::math::mat3::mat3_star;
pub(super) use crate::math::mat4::invert;
pub(super) use crate::math::mat4::mat4_get_translation_part;
pub(super) use crate::math::mat4::mat4_load_identity as init_mat4;
pub(super) use crate::math::mat4::mat4_star;
pub(super) use crate::math::quaternions::copy_1 as init_quaternion_2;
pub(super) use crate::math::quaternions::mat3_from_quaternion;
pub(super) use crate::math::quaternions::mat4_from_quaternion;
pub(super) use crate::math::quaternions::star as star_5;
pub(super) use crate::math::quaternions::star_2 as star_3;
pub(super) use crate::math::values::assign_matrix as mat4_assign;
pub(super) use crate::math::values::assign_rotation as quaternion_assign;
pub(super) use crate::math::values::distance;
pub(super) use crate::math::values::normalize;
pub(super) use crate::math::values::scale as star;
pub(super) use crate::math::values::sub2 as vec2_sub;
pub(super) use crate::math::values::xyz as vec4_xyz;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_get_center_of_mass_estimate_impl;
pub(super) use crate::objects::movementobject::movement_object_get_facing;
pub(super) use crate::objects::object::copy_name as object_get_name;
pub(super) use crate::objects::object::id as object_get_id;
pub(super) use crate::objects::object::rotation as object_get_rotation;
pub(super) use crate::objects::object::translation as object_get_translation;
pub(super) use crate::objects::object::{
    object_finalize_loaded_connections, object_get_desc, object_moved, object_notify_deleted,
    object_receive_object_message_va_list, object_set_from_desc, object_set_script_params,
};
pub(super) use crate::objects::riggedobject::as_get_model_center;
pub(super) use crate::objects::riggedobject::get_ik_transform;
pub(super) use crate::objects::riggedobject::get_transformed_bone_point;
pub(super) use crate::objects::riggedobject::get_unmodified_ik_transform;
pub(super) use crate::objects::riggedobject::rigged_object_fetch_center_offset;
pub(super) use crate::objects::riggedobject::rigged_object_get_avg_ik_chain_pos;
pub(super) use crate::objects::riggedobject::rigged_object_get_avg_position;
pub(super) use crate::objects::riggedobject::rigged_object_get_avg_rotation;
pub(super) use crate::objects::riggedobject::rigged_object_get_avg_velocity;
pub(super) use crate::objects::riggedobject::rigged_object_get_bone_linear_vel;
pub(super) use crate::objects::riggedobject::rigged_object_get_bone_position;
pub(super) use crate::objects::riggedobject::rigged_object_get_display_bone_position;
pub(super) use crate::objects::riggedobject::rigged_object_get_wielded_item_refs;
pub(super) use crate::objects::riggedobject::rigged_object_update_attached_items as rigged_object_network_update_attached_items;
pub(super) use crate::online::local_profiles::local_profiles_outfit;
pub(super) use crate::runtime::finite as std_isfinite;
pub(super) use crate::runtime::magnitude as std_abs;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::at as c_script_array_at;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    at as c_script_array_at_2, len as c_script_array_get_size, push as c_script_array_insert_last,
    resize as c_script_array_resize,
};
pub(super) use crate::scripting::angelscript::ascontext::as_context_get_callstack;
pub(super) use crate::sdk::init_vector_v10 as init_vector_6;
pub(super) use crate::sdk::std_add as std_add_2;
pub(super) use crate::sdk::std_add_v2 as std_add;
pub(super) use crate::sdk::std_add_v3 as std_add_3;
pub(super) use crate::sdk::vector_assign_v9 as vector_assign_3;
pub(super) use crate::sdk::vector_clear_v4 as vector_clear_3;
pub(super) use crate::sdk::vector_push_back as vector_push_back_9;
pub(super) use crate::sdk::vector_push_back_v3 as vector_push_back_5;
pub(super) use crate::services::active_cameras_get;
pub(super) use crate::services::debug_draw_instance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::models_instance;
pub(super) use crate::services::online_instance;
pub(super) use crate::services::shaders_instance;
pub(super) use crate::text::assign as basic_string_assign_2;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::copy as init_basic_string_3;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::different as std_different_4;
pub(super) use crate::text::empty as init_basic_string_2;
pub(super) use crate::text::equal as std_equal;
pub(super) use crate::text::equal_c as std_equal_2;
pub(super) use crate::text::find_c as basic_string_find;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::replace as basic_string_assign_3;
pub(super) use crate::view::first_component as mat4_as_const_float;
unsafe extern "C" {
    #[link_name = "lich_pick_look"]
    pub(super) fn anonymous_namespace_lich_pick_look(a0: Ptr, a1: u64, a2: f32) -> i32;
    #[link_name = "lich_ledge_probe"]
    pub(super) fn anonymous_namespace_lich_ledge_probe(a0: Ptr, a1: Ptr, a2: f32, a3: Ptr) -> bool;
    #[link_name = "lich_ledge_height"]
    pub(super) fn anonymous_namespace_lich_ledge_height(
        a0: Ptr,
        a1: Ptr,
        a2: Ptr,
        a3: f32,
        a4: Ptr,
    ) -> bool;
    #[link_name = "lich_ledge_depth"]
    pub(super) fn anonymous_namespace_lich_ledge_depth(
        a0: Ptr,
        a1: Ptr,
        a2: Ptr,
        a3: f32,
        a4: f32,
        a5: f32,
    ) -> i32;
    #[link_name = "lich_grip_lead"]
    pub(super) fn anonymous_namespace_lich_grip_lead(a0: Ptr, a1: Ptr, a2: Ptr);
    #[link_name = "lich_grip_sample"]
    pub(super) fn anonymous_namespace_lich_grip_sample(
        a0: Ptr,
        a1: Ptr,
        a2: f32,
        a3: f32,
        a4: f32,
        a5: f32,
        a6: Ptr,
        a7: Ptr,
    );
    #[link_name = "lich_grip_speed"]
    pub(super) fn anonymous_namespace_lich_grip_speed(a0: Ptr, a1: Ptr, a2: i32) -> f32;
    #[link_name = "lich_ledge_ik"]
    pub(super) fn anonymous_namespace_lich_ledge_ik(a0: Ptr, a1: Ptr);
    #[link_name = "lich_ledge_spring"]
    pub(super) fn anonymous_namespace_lich_ledge_spring(
        a0: Ptr,
        a1: Ptr,
        a2: f32,
        a3: f32,
        a4: bool,
        a5: bool,
        a6: f32,
        a7: i32,
    ) -> f32;
    #[link_name = "lich_ledge_steer"]
    pub(super) fn anonymous_namespace_lich_ledge_steer(
        a0: Ptr,
        a1: Ptr,
        a2: Ptr,
        a3: f32,
        a4: f32,
        a5: f32,
        a6: f32,
        a7: i32,
        a8: bool,
    );
    #[link_name = "_Z6lengthRK4vec3"]
    pub(super) fn length(a0: Ptr) -> f32;
    #[link_name = "_ZN18SoundGroupPlayInfoC1ERK10SoundGroupRK4vec3"]
    pub(super) fn init_sound_group_play_info(object: Ptr, a0: Ptr, a1: Ptr);
    #[link_name = "_ZN13SoundPlayInfoC1Ev"]
    pub(super) fn init_sound_play_info(object: Ptr);
    #[link_name = "lich_movement_rotation"]
    pub(super) fn lich_movement_rotation(a0: Ptr, a1: Ptr) -> bool;
    #[link_name = "lich_movement_facing"]
    pub(super) fn lich_movement_facing(a0: Ptr, a1: Ptr);

    #[link_name = "lich_movement_center_of_mass"]
    pub(super) fn lich_movement_center_of_mass(a0: Ptr, a1: Ptr);
    #[link_name = "lich_movement_hip_ik"]
    pub(super) fn lich_movement_hip_ik(a0: Ptr, a1: i32, a2: Ptr, a3: Ptr);
    #[link_name = "lich_movement_editor_facing"]
    pub(super) fn lich_movement_editor_facing(a0: Ptr, a1: Ptr);
    #[link_name = "lich_attack_history"]
    pub(super) fn lich_attack_history(
        a0: Ptr,
        a1: bool,
        a2: f32,
        a3: Ptr,
        a4: i32,
        a5: i32,
        a6: bool,
    ) -> f32;
    #[link_name = "lich_attack_recorded"]
    pub(super) fn lich_attack_recorded(a0: Ptr) -> bool;
    #[link_name = "lich_forget_fighter"]
    pub(super) fn lich_forget_fighter(a0: Ptr);
}
pub(super) use crate::asset::assetmanager::sync::actor_file::open as asset_manager_load_sync_6;
pub(super) use crate::asset::assetmanager::sync::attachment::copy as init_asset_ref;
pub(super) use crate::asset::assetmanager::sync::attachment::open as asset_manager_load_sync_7;
pub(super) use crate::asset::assetmanager::sync::character::open as asset_manager_load_sync_2;
pub(super) use crate::asset::assetmanager::sync::lip_sync_file::open as asset_manager_load_sync_4;
pub(super) use crate::asset::assetmanager::sync::material::open as asset_manager_load_sync_5;
pub(super) use crate::asset::assetmanager::sync::sound_group::open as asset_manager_load_sync;
pub(super) use crate::asset::assetmanager::sync::voice_file::open as asset_manager_load_sync_3;
pub(super) use crate::asset::assetref::assign as asset_ref_assign;
pub(super) use crate::asset::assetref::assign as asset_ref_assign_2;
pub(super) use crate::asset::assetref::get as asset_ref_star;
pub(super) use crate::asset::assetref::get as asset_ref_get;
pub(super) use crate::asset::assetref::get as asset_ref_get_2;
pub(super) use crate::asset::assetref::get as asset_ref_get_3;
pub(super) use crate::asset::assetref::get as asset_ref_get_4;
pub(super) use crate::asset::assetref::get as asset_ref_get_5;
pub(super) use crate::asset::assetref::get as asset_ref_get_6;
pub(super) use crate::asset::assetref::get as asset_ref_star_2;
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
pub(super) use crate::view::iter::assign as list_iterator_assign_2;
pub(super) use crate::view::iter::copy as init_list_const_iterator_2;
pub(super) use crate::view::iter::copy as init_normal_iterator_3;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::iter::different as std_different_2;
pub(super) use crate::view::iter::different as std_different_6;
pub(super) use crate::view::iter::list_begin;
pub(super) use crate::view::iter::list_begin as list_begin_2;
pub(super) use crate::view::iter::list_begin as list_begin_5;
pub(super) use crate::view::iter::list_end;
pub(super) use crate::view::iter::list_end as list_end_2;
pub(super) use crate::view::iter::list_end as list_end_4;
pub(super) use crate::view::iter::list_value as list_iterator_star;
pub(super) use crate::view::iter::list_value as list_iterator_star_2;
pub(super) use crate::view::iter::list_value as list_iterator_get_2;
pub(super) use crate::view::iter::list_value as list_const_iterator_star;
pub(super) use crate::view::iter::next as list_iterator_next;
pub(super) use crate::view::iter::next as list_iterator_next_2;
pub(super) use crate::view::iter::next as list_const_iterator_next;
pub(super) use crate::view::iter::post as list_iterator_next_4;
pub(super) use crate::view::owners::clear as vector_clear_5;
pub(super) use crate::view::owners::free as drop_vector_2;
pub(super) use crate::view::owners::free as drop_vector_8;
pub(super) use crate::view::owners::vector as init_vector_5;
pub(super) use crate::view::owners::vector as init_vector_9;
pub(super) use crate::view::owners::vector as init_vector_3;
pub(super) use crate::view::owners::vector as init_vector_4;
pub(super) use crate::view::owners::vector as init_vector_8;
pub(super) use crate::view::owners::vector as init_vector_10;
pub(super) use crate::view::tree::different as std_different_5;
pub(super) use crate::view::tree::end as map_end;

crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_reserve_2,
    reserve(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_push_back_3,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::geometry::MOVEMENT_OBJECT_OCCLUSION_STATE,
    vector_resize,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::MATRIX,
    vector_resize_2,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::connections::LIVE,
    drop_vector_4,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::connections::LIVE,
    vector_push_back_4,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::geometry::MOVEMENT_OBJECT_OCCLUSION_QUERY,
    vector_resize_5,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_push_back_6,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::live::CELLS,
    vector_resize_6,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_erase,
    erase(dst: Ptr, object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::containers::INDICES,
    vector_clear,
    clear(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::containers::INDICES,
    vector_push_back_7,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::live::COLORS,
    drop_vector_5,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::live::COLORS,
    init_vector_7,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::blend::channels::ENVIRONMENT,
    vector_assign,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::live::COLORS,
    vector_clear_2,
    clear(object: Ptr)
);
pub(crate) use crate::view::vector::swap as vector_swap;
crate::view::vector::bind!(
    crate::asset::assetref::ITEMS,
    drop_vector_6,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::connections::LIVE,
    vector_clear_4,
    clear(object: Ptr)
);
crate::view::vector::bind!(
    crate::blend::channels::ENVIRONMENT,
    vector_resize_7,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::connections::DATA,
    drop_vector_7,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::connections::DATA,
    vector_push_back_10,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::ENTITY,
    vector_resize_8,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::live::COLORS,
    vector_assign_2,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::connections::LIVE,
    vector_push_back_11,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::blend::channels::ENVIRONMENT,
    vector_erase_2,
    erase(dst: Ptr, object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::blend::channels::ENVIRONMENT,
    drop_vector_3,
    free(object: Ptr)
);

pub(super) use crate::graphics::camera::active::current_id as active_cameras_get_id;
pub(super) use crate::graphics::camera::active::get as active_cameras_get_camera;
pub(super) use crate::graphics::camera::active::set as active_cameras_set;
pub(super) use crate::internal::printing::fatal_si as fatal_error;
pub(super) use crate::internal::printing::format_is as format_string;
pub(super) use crate::internal::printing::format_s as format_string_3;
pub(super) use crate::internal::printing::format_ss as format_string_2;
pub(super) use crate::internal::printing::message_s as display_format_message;
pub(super) use crate::internal::printing::prompt as display_error;
pub(super) use crate::online::message::outgoing::send_attach_to_message_2 as online_send_6;
pub(super) use crate::online::message::outgoing::send_attach_to_message_4 as online_send_5;
pub(super) use crate::online::message::outgoing::send_attach_to_message_socket as online_send_4;
pub(super) use crate::online::message::outgoing::send_audio_play_sound_group_voice_message as online_send;
pub(super) use crate::online::message::outgoing::send_material_sound_event as online_send_2;
pub(super) use crate::online::message::outgoing::send_set_object_enabled_message as online_send_3;
pub(super) use crate::view::borrow::first as initializer_list_begin_2;
pub(super) use crate::view::deque::empty as queue_empty;
pub(super) use crate::view::deque::front as queue_front;
pub(super) use crate::view::deque_ops::objects_movementobject_stack_top as stack_top;
pub(super) use crate::view::deque_ops::testing_test_bridge_deque_pop_front as queue_pop;
pub(super) use crate::view::deque_ops::testing_test_bridge_deque_push_back_2 as queue_push;
pub(super) use crate::view::list::back as list_back;
pub(super) use crate::view::list::empty as list_empty;
pub(super) use crate::view::list::front as list_front;
pub(super) use crate::view::list::size as list_size_2;
pub(super) use crate::view::list_ops::objects_envobject_list_pop_front as list_pop_front;
pub(super) use crate::view::list_ops::objects_movementobject_list_erase_2 as list_erase_2;
pub(super) use crate::view::list_ops::objects_movementobject_list_resize as list_resize;
pub(super) use crate::view::scan::integer as std_find;
pub(super) use crate::view::tree::lookup::find_signed as map_find;
pub(super) use crate::view::tree_ops::objects_movementobject_map_assign as map_assign;
pub(super) use crate::view::tree_ops::objects_movementobject_set_insert as set_insert;
pub(super) use crate::view::tree_ops::objects_movementobject_set_insert_2 as set_insert_2;
pub(super) use crate::view::tree_ops::sdk_map_at as map_at;
pub(super) use crate::view::tree_ops::sdk_map_at_v4 as map_at_2;
pub(super) use crate::view::tree_ops::sdk_map_clear_v2 as map_clear;
pub(super) const initializer_list_end_2: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr =
    crate::view::borrow::list_end::<4>;
pub(super) use crate::calls::as_context_call_script_function as as_context_call_script_function_2;
pub(super) use crate::calls::as_context_call_script_function_2 as as_context_call_script_function_5;
pub(super) use crate::calls::as_context_call_script_function_2_with_args as as_context_call_script_function_4;
pub(super) use crate::calls::as_context_call_script_function_2_with_args_reply as as_context_call_script_function_6;
pub(super) use crate::calls::as_context_call_script_function_with_args as as_context_call_script_function_3;
pub(super) use crate::calls::asset_in as find_file_path;
pub(super) use crate::calls::debug_draw_add_line;
pub(super) use crate::calls::movement_object_execute;
pub(super) use crate::calls::shaders_return_program;
pub(super) use crate::calls::vertex_layout_add;
pub(super) use crate::graphics::vbocontainer::vbo_id as vbo_container_id;
pub(super) use crate::math::values::mix;
pub(super) use crate::online::online::online_is_survival_mode;
pub(super) use crate::view::borrow::first as unique_ptr_get;
pub(super) use crate::view::borrow::first as unique_ptr_get_2;
pub(super) use crate::view::borrow::first as unique_ptr_get_3;
pub(super) use crate::view::borrow::first as unique_ptr_get_4;
pub(super) use crate::view::borrow::first as unique_ptr_get_5;
pub(super) use crate::view::borrow::first as unique_ptr_get_6;
pub(super) use crate::view::borrow::present as unique_ptr_as_bool;
pub(super) use crate::view::borrow::present as unique_ptr_as_bool_2;
pub(super) use crate::view::fields::graphics_media_mode;
pub(super) use crate::view::fields::item_object_script_reader_get;
pub(super) use crate::view::fields::movement_object_get_actor_script;
pub(super) use crate::view::fields::movement_object_get_current_control_script;
pub(super) use crate::view::fields::movement_object_get_npc_object_script;
pub(super) use crate::view::fields::movement_object_get_pc_object_script;
pub(super) use crate::view::fields::object_get_script_params;
pub(super) use crate::view::fields::online_coop_cutscene;
pub(super) use crate::view::fields::online_lobby_build;
pub(super) use crate::view::fields::online_single_player_run;
pub(super) const mix_2: unsafe fn(Ptr, Ptr, Ptr, f32) = crate::math::values::mix_vector::<3>;
pub(super) use crate::calls::copied::anonymous_namespace_c_set_eye_look_dir_impl;
pub(super) use crate::calls::copied::anonymous_namespace_c_update_eye_look_impl;
pub(super) use crate::calls::defaults::animation_client_swap_animation_default1 as animation_client_swap_animation;
pub(super) use crate::calls::defaults::as_context_execute_default1 as as_context_execute;
pub(super) use crate::calls::defaults::blood_surface_update_default1 as blood_surface_update;
pub(super) use crate::calls::defaults::movement_object_attach_item_to_slot_attachment_ref_default1 as movement_object_attach_item_to_slot_attachment_ref_2;
pub(super) use crate::calls::defaults::movement_object_attach_item_to_slot_editor_default1 as movement_object_attach_item_to_slot_editor;
pub(super) use crate::calls::defaults::movement_object_set_network_proxy_default1 as movement_object_set_network_proxy;
pub(super) use crate::calls::defaults::object_disconnect_default1 as object_disconnect;
pub(super) use crate::calls::defaults::online_take_over_default1 as online_take_over;
pub(super) use crate::calls::defaults::scene_graph_get_material_hardness_default1 as scene_graph_get_material_hardness;
pub(super) use crate::dispatch::object::connect_to as object_connect_to_2;
pub(super) use crate::dispatch::object::disconnect_origin as object_disconnect_2;
pub(super) use crate::dispatch::object::get_bottom_up_complete_children as object_get_bottom_up_complete_children;
pub(super) use crate::dispatch::object::get_desc as object_get_desc_2;
pub(super) use crate::dispatch::object::get_type as object_get_type;
pub(super) use crate::dispatch::object::is_group_derived as object_is_group_derived;
pub(super) use crate::dispatch::object::pre_draw_frame as object_pre_draw_frame;
pub(super) use crate::dispatch::object::propagate_transforms_down as object_propagate_transforms_down;
pub(super) use crate::dispatch::object::selected as object_selected;
pub(super) use crate::dispatch::object::set_enabled as object_set_enabled;
pub(super) use crate::dispatch::object::set_parent as object_set_parent;
pub(super) use crate::dispatch::object::set_scale as object_set_scale;
pub(super) use crate::dispatch::object::set_translation as object_set_translation;
pub(super) use crate::dispatch::script::engine_register_interface as as_i_script_engine_register_interface;
pub(super) use crate::dispatch::script::object_copy_from as as_i_script_object_copy_from;
pub(super) use crate::dispatch::script::object_get_address_of_property as as_i_script_object_get_address_of_property;
pub(super) use crate::graphics::camera::camera_check_sphere_in_frustum;
pub(super) use crate::math::values::mix_pair as mix_4;
pub(super) use crate::math::values::mix_rotation as mix_3;
pub(super) use crate::math::values::mix_wide as mix_6;
pub(super) use crate::objects::message::next_pointer as next_std_string;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_draw_ear_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_c_draw_leg_impl;
pub(super) use crate::objects::movementobject::anonymous_namespace_get_wind;
pub(super) use crate::objects::movementobject::lich_attack_memory;
pub(super) use crate::objects::movementobject::movement_object_set_rotation_from_facing;
pub(super) use crate::objects::object::object_connect_to;
pub(super) use crate::objects::riggedobject::rigged_object_load;
pub(super) use crate::online::online::online_network_was_hit;
pub(super) use crate::online::online::share_sound as online_should_share_sound;
pub(super) use crate::physics::body::flags as bt_collision_object_get_collision_flags;
pub(super) use crate::physics::body::set_flags as bt_collision_object_set_collision_flags;
pub(super) use crate::physics::body::set_previous as bt_collision_object_set_interpolation_world_transform;
pub(super) use crate::physics::body::world as bt_collision_object_get_world_transform;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_as_get_cylinder_collision_double_sided;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_as_get_sliding_sphere_collision;
pub(super) use crate::scripting::angelscript::ascollisions::as_collisions_as_get_swept_cylinder_collision;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_update_listener;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) =
    crate::view::pair::dispose::<u32, crate::view::pair::TakeVector>;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) =
    crate::view::pair::create::<u32, crate::view::pair::Indices>;
pub(super) use crate::view::flat::bone as sherwood_v3_table_find;
pub(super) const sherwood_v3_table_end: unsafe fn(Ptr, Ptr) = crate::view::flat::end::<48>;
pub(super) use crate::view::iter::equal as ska_detailv3_equal;
pub(super) const templated_iterator_get: unsafe fn(Ptr) -> Ptr = crate::view::flat::get::<8>;
pub(super) use crate::dispatch::world::item_object_reset;
pub(super) use crate::dispatch::world::rigged_object_get_shader_names;
pub(super) use crate::dispatch::world::rigged_object_initialize;
pub(super) use crate::dispatch::world::rigged_object_pre_draw_camera;
pub(super) use crate::dispatch::world::rigged_object_pre_draw_frame;
pub(super) use crate::view::flat::mutation::bone as flat_hash_map_at;
#[inline]
pub(super) unsafe fn get_rotation_between_vectors(a: Ptr, b: Ptr, out: Ptr) {
    unsafe { crate::host_callbacks::rotation_between(a.cast(), b.cast(), out.cast()) }
}
pub(super) use crate::graphics::bonetransform::from_matrix as init_bone_transform_3;
pub(super) use crate::graphics::bonetransform::init as init_bone_transform_2;
pub(super) use crate::math::values::assign_pose as bone_transform_assign_2;
pub(super) use crate::math::values::assign_pose as bone_transform_assign_3;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_2;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_3;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_4;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_5;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_6;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_7;
pub(super) use crate::objects::movementobject::arrays::at as c_script_array_wrapper_at_8;
pub(super) use crate::objects::movementobject::arrays::push_back as c_script_array_wrapper_push_back;
pub(super) use crate::objects::movementobject::arrays::resize as c_script_array_wrapper_resize;
pub(super) use crate::objects::movementobject::arrays::resize as c_script_array_wrapper_resize_2;
pub(super) use crate::objects::movementobject::arrays::resize as c_script_array_wrapper_resize_3;
pub(super) use crate::objects::movementobject::arrays::size as c_script_array_wrapper_size;
pub(super) use crate::objects::movementobject::arrays::size as c_script_array_wrapper_size_2;
pub(super) use crate::objects::movementobject::arrays::size as c_script_array_wrapper_size_3;
pub(super) use crate::view::allocations::collisions::reset as unique_ptr_reset_3;
pub(super) use crate::view::allocations::context::reset as unique_ptr_reset_2;
pub(super) use crate::view::allocations::object::reset as unique_ptr_reset;
pub(super) use crate::view::fixed::as_data as init_as_data;
pub(super) use crate::view::records::copy as init_entity_description;
pub(super) use crate::view::records::release as drop_entity_description;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper_2;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper_3;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper_4;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper_5;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper_6;
pub(super) use crate::view::set_pointer as init_c_script_array_wrapper_7;

pub(super) use crate::scripting::angelscript::ascollisions::num_contacts as sphere_collision_num_contacts;

crate::globals::local!(global_k_cull_radius, f32, 2.0);
crate::globals::local!(global_cell_size, f32, 0.2);
pub(super) use crate::blend::channels::hip as init_lich_hip_input;
pub(super) use crate::calls::owned::attack_script_getter_load;
pub(super) use crate::calls::owned::material_event_default_gain as movement_object_handle_movement_object_material_event_2;
pub(super) use crate::calls::owned::movement_object_receive_message;
pub(super) use crate::calls::owned::movement_object_recreate_rigged_object;
pub(super) use crate::calls::owned::rigged_object_mp_cut_plane;
pub(super) use crate::calls::owned::voice_file_get_voice_path;
pub(super) use crate::view::factory::as_collisions as new_as_collisions;
pub(super) use crate::view::factory::as_context as new_as_context;
pub(super) use crate::view::factory::rigged_object as new_rigged_object;
pub(super) use crate::view::globals::owned_actor as global_owned_actor;
pub(super) use crate::view::initial::item_connection_data as init_item_connection_data;
pub(super) use crate::view::release::item_connection_data as drop_item_connection_data;
pub(super) use crate::view::release::trivial as drop_mat3;
pub(super) const attached_env_object_assign: unsafe fn(Ptr, Ptr) -> Ptr =
    crate::view::fixed::assign::<312>;
pub(super) use crate::game::attackscript::destroy as drop_attack_script_getter;
pub(super) use crate::view::records::connections::drop_item as drop_item_connection;
pub(super) use crate::view::records::connections::init_item as init_item_connection;

pub(super) use crate::graphics::state::init as init_gl_state;
pub(super) use crate::view::buffers::read_first as memread;

pub(super) use crate::precision::asinf as std_asin;
pub(super) use crate::precision::atan2f as std_atan2;
pub(super) use crate::precision::cosf as std_cos;
pub(super) use crate::precision::powf as std_pow_3;
pub(super) use crate::precision::sinf as std_sin;
