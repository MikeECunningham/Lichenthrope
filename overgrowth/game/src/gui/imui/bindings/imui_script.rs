pub(super) use crate::scripting::angelscript::registration::object_type as as_context_register_object_type;
pub(super) use crate::scripting::angelscript::registration::object_method as as_context_register_object_method;
pub(super) use crate::scripting::angelscript::registration::global_property as as_context_register_global_property;
pub(super) use crate::scripting::angelscript::registration::object_property as as_context_register_object_property;
pub(super) use crate::scripting::angelscript::registration::funcdef as as_context_register_funcdef;
// Imports for GUI/IMUI/imui_script. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::gui::imui::im_divider::im_divider_get_container_count as im_divider_get_container_count;
pub(super) use crate::gui::imui::im_divider::im_divider_get_container_at as im_divider_get_container_at;
pub(super) use crate::gui::imui::im_element::im_element_release as im_element_release;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_enum as as_context_register_enum;
pub(super) use crate::scripting::angelscript::ascontext::as_context_register_enum_value as as_context_register_enum_value;
pub(super) use crate::scripting::angelscript::ascontext::as_context_docs_close_brace as as_context_docs_close_brace;

pub(super) use crate::text::copy as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::gui::imui::im_container::im_container_get_floating_contents as im_container_get_floating_contents;
pub(super) use crate::globals::global_asundefinedsize;
pub(super) use crate::globals::global_asundefinedsizei;
pub(super) use crate::globals::global_screen_metrics;
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::{
    create as c_script_array_create,
    push as c_script_array_insert_last,
};
pub(super) use crate::scripting::angelscript::add_on::scriptarray::scriptarray::handles::reserve as c_script_array_reserve;
unsafe extern "C" {
    #[link_name = "asGetActiveContext"] pub(super) fn as_get_active_context() -> Ptr;
}
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::dispatch::script::context_get_engine as as_i_script_context_get_engine;
pub(super) use crate::dispatch::script::engine_get_type_id_by_decl as as_i_script_engine_get_type_id_by_decl;
pub(super) use crate::dispatch::script::engine_get_type_info_by_id as as_i_script_engine_get_type_info_by_id;
pub(super) use crate::view::factory::imui_context as new_imui_context;
pub(super) use crate::view::factory::imgui as new_imgui;
pub(super) use crate::view::release::virtual_first as imui_image_imui_image;
pub(super) use crate::view::release::virtual_first as imui_text_imui_text;
pub(super) use crate::view::delete::imui_context as delete_imui_context;
pub(super) use crate::gui::imui::imui::renderable::empty_text as init_imui_text;
pub(super) use crate::gui::imui::imui::renderable::copy_text as init_imui_text_2;
pub(super) use crate::gui::imui::imui::renderable::empty_image as init_imui_image;
pub(super) use crate::gui::imui::imui::renderable::load_image as init_imui_image_2;
pub(super) use crate::gui::imui::imui::renderable::copy_image as init_imui_image_3;
pub(super) use crate::gui::imui::imui::renderable::assign_image as imui_image_assign;
pub(super) use crate::gui::imui::imui::renderable::assign_text as imui_text_assign;
