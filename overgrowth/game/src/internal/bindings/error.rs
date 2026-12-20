pub(super) use crate::internal::error::push_display_error as push_display_error;
// Imports for Internal/error. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;
pub(super) use crate::utility::stacktrace::generate_stacktrace;

pub(super) use crate::logging::logdata::log_system_flush as log_system_flush;
pub(super) use crate::internal::error::display_error as display_error_2;
pub(super) use crate::compat::linux::os_dialogs_linux::os_display_error as os_display_error;
pub(super) use crate::internal::modloading::mod_loading_instance as mod_loading_instance;
pub(super) use crate::internal::modloading::mod_instance_is_active as mod_instance_is_active;
pub(super) use crate::internal::modloading::mod_instance_is_core as mod_instance_is_core;
pub(super) use crate::internal::error::display_last_queued_error as display_last_queued_error;
pub(super) use crate::internal::error::wait_response_for_display_error as wait_response_for_display_error;
pub(super) use crate::internal::error::display_message as display_message;

pub(super) use crate::sdk::pointer_std_endl as pointer_std_endl;
pub(super) use crate::sdk::mutex_lock as mutex_lock;
pub(super) use crate::sdk::mutex_unlock as mutex_unlock;
pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::sdk::std_append_v2 as std_append;
pub(super) use crate::sdk::basic_ostream_append as basic_ostream_append;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::sdk::std_append as std_append_2;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::text::replace as basic_string_assign_2;
pub(super) use crate::internal::modloading::mod_loading_get_all_mods as mod_loading_get_all_mods;
pub(super) use crate::view::first_component as fixed_string_as_const_char;
pub(super) use crate::globals::global_display_error_mutex;
pub(super) use crate::globals::global_display_last_queued_error_mutex;
pub(super) use crate::globals::global_error_message_history;
pub(super) use crate::globals::global_error_queue;
pub(super) use crate::globals::global_error_queue_mutex;
pub(super) use crate::globals::global_error_return;
unsafe extern "C" {
    #[link_name = "_exit"] pub(super) fn exit(a0: i32);
    #[link_name = "_Z12IsMainThreadv"] pub(super) fn is_main_thread() -> bool;
}
pub(super) use crate::view::tree::end as map_end;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::iter::copy as init_normal_iterator;
pub(super) use crate::view::owners::free as drop_vector;

crate::view::vector::bind!(crate::view::records::live::NOTICES, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::live::NOTICES, vector_push_back, push(object: Ptr, a0: Ptr));
pub(super) use crate::view::tree::lookup::find_signed as map_find;
pub(super) use crate::view::tree_ops::sdk_map_at as map_at_2;
pub(super) use crate::view::tree_ops::internal_error_map_at as map_at;
pub(super) use crate::view::tree_ops::internal_error_map_erase as map_erase;
pub(super) use crate::internal::printing::from_list as v_format_string;
pub(super) use crate::internal::printing::prompt_kind as display_error;

crate::globals::local!(global_error_id_counter, i32, 1);
pub(super) use crate::view::release::error_display as drop_error_display;
pub(super) use crate::view::initial::error_display as init_error_display;
pub(super) use crate::view::records::assign_error as error_display_assign;
