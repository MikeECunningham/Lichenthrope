pub(super) use crate::gui::controls::ui_color_convert_float4_to_u32 as im_gui_color_convert_float4_to_u32;
pub(super) use crate::gui::controls::ui_add_line as im_draw_list_add_line;
pub(super) use crate::gui::controls::ui_add_triangle_filled as im_draw_list_add_triangle_filled;
pub(super) use crate::gui::controls::ui_add_circle_filled as im_draw_list_add_circle_filled;
pub(super) use crate::gui::controls::ui_add_convex_poly_filled as im_draw_list_add_convex_poly_filled;
pub(super) use crate::gui::controls::ui_add_circle as im_draw_list_add_circle;
pub(super) use crate::gui::controls::ui_get_font as im_gui_get_font;
pub(super) use crate::gui::controls::ui_get_background_draw_list as im_gui_get_background_draw_list;
pub(super) use crate::online::waypoint_hud::glyph_rect as glyph_rect;
pub(super) use crate::online::waypoint_hud::glyph_line as glyph_line;
pub(super) use crate::online::waypoint_hud::glyph_tray as glyph_tray;
pub(super) use crate::online::waypoint_hud::glyph_person as glyph_person;
pub(super) use crate::online::waypoint_hud::glyph_sword as glyph_sword;
pub(super) use crate::online::waypoint_hud::glyph_tri as glyph_tri_2;
pub(super) use crate::online::waypoint_hud::waypoint_hud_anonymous_namespace_ink as waypoint_hud_anonymous_namespace_ink;
pub(super) use crate::online::waypoint_hud::glyph_draw_icon as glyph_draw_icon;
pub(super) use crate::graphics::viewport::for_player as local_viewports_for_player;
pub(super) use crate::online::waypoint_hud::stroke as glyph_line_2;
pub(super) use crate::gui::imgui::draw::swap as std_swap;
pub(super) use crate::gui::imgui::draw::fill as im_draw_list_add_rect_filled;
pub(super) use crate::gui::imgui::draw::rounded as im_draw_list_add_rect_filled_2;
pub(super) use crate::gui::imgui::draw::measure as im_font_calc_text_size_a;
pub(super) use crate::gui::imgui::draw::text as im_draw_list_add_text;
pub(super) use crate::gui::imgui::draw::label as im_draw_list_add_text_2;
// Imports for Online/waypoint_hud. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::main::engine::engine_instance as engine_instance;
pub(super) use crate::scripting::angelscript::asfuncs::project_to_local_screen as project_to_local_screen;
pub(super) use crate::online::match_score::match_score_score_strip_height as match_score_score_strip_height;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_enum as as_context_register_enum;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_enum_value as as_context_register_enum_value;
pub(super) use crate::online::lobby::online_assigned_mode_team as online_assigned_mode_team;
pub(super) use crate::online::lobby::online_uses_lobby_teams as online_uses_lobby_teams;
pub(super) use crate::online::pvp_settings::online_is_competitive as online_is_competitive;
pub(super) use crate::online::pvp_settings::online_is_free_for_all as online_is_free_for_all;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_to_string as std_to_string;
pub(super) use crate::runtime::magnitude as std_abs;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::sdk::init_value as init_value_2;
pub(super) use crate::online::waypoint_hud::glyph_at as glyph_at;
pub(super) use crate::online::lobby::online_lobby_team_color as online_lobby_team_color;
pub(super) use crate::graphics::camera::camera_get_pos as camera_get_pos;
pub(super) use crate::services::online_instance;
pub(super) use crate::json::jsoncpp::api::{
    append as value_append,
    assign as value_assign,
    copy as init_value_6,
    destroy as drop_value,
};
unsafe extern "C" {






    #[link_name = "_Z6lengthRK4vec3"] pub(super) fn length(a0: Ptr) -> f32;
    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"] pub(super) fn init_value(object: Ptr, a0: u32);
    #[link_name = "_ZN4Json5ValueixEPKc"] pub(super) fn value_at(object: Ptr, a0: Ptr) -> Ptr;
    #[link_name = "_ZN4Json5ValueC1EPKc"] pub(super) fn init_value_3(object: Ptr, a0: Ptr);
    #[link_name = "_ZN4Json5ValueC1Ei"] pub(super) fn init_value_4(object: Ptr, a0: i32);
    #[link_name = "_ZN4Json5ValueC1Ed"] pub(super) fn init_value_5(object: Ptr, a0: f64);
}
pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::online::PINS, vector_push_back, push_move(object: Ptr, a0: Ptr));
pub(super) use crate::graphics::camera::active::count as active_cameras_num_cameras;
pub(super) use crate::graphics::camera::active::get as active_cameras_get_camera;
pub(super) use crate::view::scan::reverse_points as std_reverse;
pub(super) use crate::view::select_ops::online_waypoint_hud_std_any_of as std_any_of;
pub(super) use crate::view::borrow::first as initializer_list_begin;
pub(super) const initializer_list_end: unsafe extern "C" fn(crate::Ptr) -> crate::Ptr = crate::view::borrow::list_end::<4>;
pub(super) use crate::view::fields::engine_rendered_view_count as engine_rendered_view_count;
pub(super) use crate::online::waypoint_hud::waypoint_hud_anonymous_namespace_draw as waypoint_hud_anonymous_namespace_draw;
pub(super) use crate::calls::defaults::glyph_tri_default1 as glyph_tri;
pub(super) use crate::view::pair::rgba as init_im_vec4;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) const std_min: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::select::<f32, false>;
pub(super) const std_max: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::select::<f32, true>;
pub(super) const im_vec2_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<8>;
pub(super) const im_vec2_assign_2: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<8>;
pub(super) use crate::gui::imgui::calc_text_size as im_gui_calc_text_size;
pub(super) use crate::view::globals::waypoint_pins as global_pins;
