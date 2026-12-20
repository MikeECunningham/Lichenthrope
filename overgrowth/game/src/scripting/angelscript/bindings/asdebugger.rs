pub(super) use crate::gui::controls::ui_tree_node_ex as im_gui_tree_node_ex;
pub(super) use crate::gui::controls::ui_tree_pop as im_gui_tree_pop;
pub(super) use crate::gui::controls::ui_end_frame as im_gui_end_frame;
pub(super) use crate::gui::controls::ui_render as im_gui_render;
pub(super) use crate::gui::controls::ui_set_next_window_size as im_gui_set_next_window_size;
pub(super) use crate::gui::controls::ui_build as im_gui_text_filter_build;
pub(super) use crate::gui::controls::ui_push_id_int as im_gui_push_id;
pub(super) use crate::gui::controls::ui_pop_id as im_gui_pop_id;
pub(super) use crate::gui::controls::ui_end as im_gui_end;
pub(super) use crate::gui::controls::ui_checkbox as im_gui_checkbox;
pub(super) use crate::gui::controls::ui_push_style_color as im_gui_push_style_color;
pub(super) use crate::gui::controls::ui_push_style_var as im_gui_push_style_var;
pub(super) use crate::gui::controls::ui_next_column as im_gui_next_column;
pub(super) use crate::gui::controls::ui_set_column_offset as im_gui_set_column_offset;
pub(super) use crate::gui::controls::ui_get_window_width as im_gui_get_window_width;
pub(super) use crate::gui::controls::ui_button_ex as im_gui_button_ex;
pub(super) use crate::gui::controls::ui_pop_style_var as im_gui_pop_style_var;
pub(super) use crate::gui::controls::ui_end_child as im_gui_end_child;
pub(super) use crate::utility::desktop::delay as sdl_delay;
pub(super) use crate::utility::desktop::poll_event as sdl_poll_event;
pub(super) use crate::gui::imgui::draw::filtering as im_gui_text_filter_is_active;
pub(super) use crate::gui::imgui::draw::pass as im_gui_text_filter_pass_filter;
pub(super) use crate::scripting::angelscript::asmodule::as_module_get_corrected_line as as_module_get_corrected_line;
pub(super) use crate::view::fields::as_debugger_get_current_line as as_debugger_get_current_line;
// Imports for Scripting/angelscript/asdebugger. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_toggle_breakpoint as as_debugger_toggle_breakpoint;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_add_breakpoint as as_debugger_add_breakpoint;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_remove_breakpoint as as_debugger_remove_breakpoint;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_print_var as as_debugger_print_var;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_print_c_type as as_debugger_print_c_type;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_print as as_debugger_print;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_debug_loop as as_debugger_debug_loop;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_get_breakpoints as as_debugger_get_breakpoints;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_continue as as_debugger_continue;
pub(super) use crate::graphics::cursor::game_cursor_set_visible as game_cursor_set_visible;
pub(super) use crate::user_input::input::input_set_grab_mouse as input_set_grab_mouse;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_poll_events as as_debugger_poll_events;
pub(super) use crate::user_input::input::input_get_grab_mouse as input_get_grab_mouse;
pub(super) use crate::gui::dimgui::backend::begin as im_gui_impl_sdl_gl3_new_frame;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_update_gui as as_debugger_update_gui;
pub(super) use crate::graphics::graphics::graphics_push_viewport as graphics_push_viewport;
pub(super) use crate::graphics::graphics::graphics_push_render_target as graphics_push_render_target;
pub(super) use crate::graphics::graphics::graphics_set_viewport as graphics_set_viewport;
pub(super) use crate::graphics::graphics::graphics_bind_window as graphics_bind_window;
pub(super) use crate::graphics::graphics::graphics_clear as graphics_clear;
pub(super) use crate::graphics::cursor::game_cursor_draw as game_cursor_draw;
pub(super) use crate::graphics::graphics::graphics_swap_to_screen as graphics_swap_to_screen;
pub(super) use crate::graphics::graphics::graphics_pop_render_target as graphics_pop_render_target;
pub(super) use crate::graphics::graphics::graphics_pop_viewport as graphics_pop_viewport;
pub(super) use crate::gui::dimgui::dimgui::process_event_im_gui as process_event_im_gui;
pub(super) use crate::user_input::input::input_handle_event as input_handle_event;
pub(super) use crate::user_input::input::input_request_quit as input_request_quit;
pub(super) use crate::gui::dimgui::dimgui::want_mouse_im_gui as want_mouse_im_gui;
pub(super) use crate::gui::dimgui::dimgui::want_keyboard_im_gui as want_keyboard_im_gui;
pub(super) use crate::scripting::scriptfile::script_file_util_get_script_file as script_file_util_get_script_file;
pub(super) use crate::scripting::angelscript::asdebugger::as_debugger_variables_menu as as_debugger_variables_menu;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::init_vector_v12 as init_vector;
pub(super) use crate::sdk::vector_erase as vector_erase_3;
pub(super) use crate::sdk::vector_push_back as vector_push_back_4;
pub(super) use crate::text::last_of as basic_string_find_last_of;
pub(super) use crate::text::suffix as basic_string_substr;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::runtime::length as strlen;
pub(super) use crate::text::byte_at as basic_string_find;
pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::globals::global_active_contexts;
pub(super) use crate::globals::global_global_breakpoints;
pub(super) use crate::globals::global_show_performance;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::services::input_instance;
pub(super) use crate::internal::path::{
    full as path_get_full_path,
    original as path_get_original_path,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    at as c_script_array_at,
    len as c_script_array_get_size,
};
unsafe extern "C" {
    #[link_name = "strcmp"] pub(super) fn strcmp(a0: Ptr, a1: Ptr) -> i32;


    #[link_name = "_Z15SDL_TS_GetTicksv"] pub(super) fn sdl_ts_get_ticks() -> u32;









}
pub(super) use crate::view::tree::end as set_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different_2;
pub(super) use crate::view::tree::equal as std_equal;
pub(super) use crate::view::tree::value as rb_tree_iterator_get;
pub(super) use crate::view::iter::copy as init_normal_iterator_3;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::iter::copy as init_normal_iterator_2;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::tree as init_set;
pub(super) use crate::view::owners::clear as vector_clear;

crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::containers::TEXT_ID, vector_push_back_2, push_move(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::containers::TEXT_ID, vector_erase_2, erase(dst: Ptr, object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::live::VARIABLES, vector_push_back_3, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree::lookup::find_word as set_find;
pub(super) use crate::view::tree::lookup::find_text as map_find;
pub(super) use crate::view::tree_ops::sdk_set_insert_v9 as set_insert;
pub(super) use crate::view::tree_ops::scripting_angelscript_asdebugger_drop_set as drop_set;
pub(super) use crate::view::tree_ops::scripting_angelscript_asdebugger_map_insert as map_insert;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_drop_stack as drop_stack;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_init_stack as init_stack;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_drop_stack_2 as drop_stack_2;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_init_stack_2 as init_stack_2;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_stack_assign as stack_assign;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_stack_assign_2 as stack_assign_2;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_stack_assign_3 as stack_assign_3;
pub(super) use crate::view::deque_ops::scripting_angelscript_asdebugger_stack_assign_4 as stack_assign_4;
pub(super) use crate::internal::printing::plain_i as sprintf;
pub(super) use crate::internal::path::assign as path_assign;
pub(super) use crate::internal::path::requested_string as path_get_original_path_str;
pub(super) use crate::dispatch::script::object_get_property_count as as_i_script_object_get_property_count;
pub(super) use crate::dispatch::script::object_get_property_type_id as as_i_script_object_get_property_type_id;
pub(super) use crate::dispatch::script::object_get_property_name as as_i_script_object_get_property_name;
pub(super) use crate::dispatch::script::object_get_address_of_property as as_i_script_object_get_address_of_property;
pub(super) use crate::dispatch::script::context_get_engine as as_i_script_context_get_engine;
pub(super) use crate::dispatch::script::engine_get_type_info_by_id as as_i_script_engine_get_type_info_by_id;
pub(super) use crate::dispatch::script::type_info_get_name as as_i_type_info_get_name;
pub(super) use crate::dispatch::script::type_info_get_sub_type_id as as_i_type_info_get_sub_type_id;
pub(super) use crate::dispatch::script::type_info_get_property_count as as_i_type_info_get_property_count;
pub(super) use crate::dispatch::script::type_info_get_property_default as as_i_type_info_get_property;
pub(super) use crate::dispatch::script::context_get_callstack_size as as_i_script_context_get_callstack_size;
pub(super) use crate::dispatch::script::context_get_var_count as as_i_script_context_get_var_count;
pub(super) use crate::dispatch::script::context_get_var_name as as_i_script_context_get_var_name;
pub(super) use crate::dispatch::script::context_get_var_type_id as as_i_script_context_get_var_type_id;
pub(super) use crate::dispatch::script::context_get_address_of_var as as_i_script_context_get_address_of_var;
pub(super) use crate::dispatch::script::context_get_function_default as as_i_script_context_get_function;
pub(super) use crate::dispatch::script::function_get_module as as_i_script_function_get_module;
pub(super) use crate::dispatch::script::module_get_global_var_count as as_i_script_module_get_global_var_count;
pub(super) use crate::dispatch::script::module_get_global_var_default as as_i_script_module_get_global_var;
pub(super) use crate::dispatch::script::module_get_address_of_global_var as as_i_script_module_get_address_of_global_var;
pub(super) use crate::dispatch::script::engine_get_global_property_count as as_i_script_engine_get_global_property_count;
pub(super) use crate::dispatch::script::engine_get_global_property_by_index_default as as_i_script_engine_get_global_property_by_index;
pub(super) use crate::dispatch::script::context_suspend as as_i_script_context_suspend;
pub(super) use crate::dispatch::script::context_clear_line_callback as as_i_script_context_clear_line_callback;
pub(super) use crate::dispatch::script::context_set_line_callback as as_i_script_context_set_line_callback;
pub(super) use crate::dispatch::script::context_execute as as_i_script_context_execute;
pub(super) use crate::dispatch::script::context_get_line_number as as_i_script_context_get_line_number;
pub(super) use crate::dispatch::script::context_get_function as as_i_script_context_get_function_2;
pub(super) use crate::dispatch::script::function_get_declaration_default as as_i_script_function_get_declaration;
pub(super) const drop_pair: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, u32>;
pub(super) const init_pair: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<crate::view::pair::Indirect, u32>;
pub(super) const init_pair_2: unsafe fn(Ptr, Ptr, Ptr) = crate::view::pair::create::<crate::view::pair::Text, crate::view::pair::TakeVector>;
pub(super) const drop_pair_2: unsafe extern "C" fn(Ptr) = crate::view::pair::dispose::<crate::view::pair::Text, crate::view::pair::TakeVector>;
pub(super) use crate::view::pair::xy as init_im_vec2;
pub(super) use crate::view::pair::rgba as init_im_vec4;
pub(super) use crate::gui::imgui::same_line as im_gui_same_line;
pub(super) use crate::gui::imgui::button as im_gui_button;
pub(super) use crate::gui::imgui::columns as im_gui_columns;
pub(super) use crate::gui::imgui::begin_child as im_gui_begin_child;
pub(super) use crate::gui::imgui::input_text as im_gui_input_text;
pub(super) use crate::gui::imgui::begin as im_gui_begin;
pub(super) use crate::gui::imgui::pop_style_color as im_gui_pop_style_color;
pub(super) use crate::gui::imgui::set_scroll_here_y as im_gui_set_scroll_here_y;

crate::globals::owned!(global_local_filter, 280, Some(crate::gui::imgui::draw::release_filter), crate::view::construct::cleared::<280>);

crate::globals::owned!(global_global_filter, 280, Some(crate::gui::imgui::draw::release_filter), crate::view::construct::cleared::<280>);
