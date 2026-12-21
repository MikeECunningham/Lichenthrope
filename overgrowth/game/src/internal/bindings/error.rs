// The remaining native and asset interfaces used when reporting an error.
pub(super) use crate::utility::stacktrace::generate_stacktrace;
pub(super) use crate::logging::logdata::log_system_flush as log_system_flush;
pub(super) use crate::internal::error::display_error as display_error_2;
pub(super) use crate::compat::linux::os_dialogs_linux::os_display_error as os_display_error;
pub(super) use crate::internal::modloading::mod_loading_instance as mod_loading_instance;
pub(super) use crate::internal::modloading::mod_instance_is_active as mod_instance_is_active;
pub(super) use crate::internal::modloading::mod_instance_is_core as mod_instance_is_core;
pub(super) use crate::internal::error::display_message as display_message;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::internal::modloading::mod_loading_get_all_mods as mod_loading_get_all_mods;
pub(super) use crate::view::first_component as fixed_string_as_const_char;
unsafe extern "C" {
    #[link_name = "_exit"] pub(super) fn exit(a0: i32);
}
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::internal::printing::from_list as v_format_string;
pub(super) use crate::internal::printing::prompt_kind as display_error;
