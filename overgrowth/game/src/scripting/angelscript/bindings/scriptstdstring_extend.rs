// Imports for Scripting/angelscript/scriptstdstring_extend. Keep the C ABI signatures in sync with the storage bindings.


pub(super) use crate::sdk::drop_basic_stringstream as drop_basic_stringstream;
pub(super) use crate::sdk::init_basic_stringstream as init_basic_stringstream;
pub(super) use crate::sdk::basic_stringstream_str as basic_stringstream_str;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::text::replace as basic_string_assign;
pub(super) use crate::text::append as basic_string_add_assign;
pub(super) use crate::sdk::std_append_v2 as std_append;
pub(super) use crate::dispatch::script::generic_get_address_of_arg as as_i_script_generic_get_address_of_arg;
pub(super) use crate::dispatch::script::generic_get_object as as_i_script_generic_get_object;
pub(super) use crate::dispatch::script::generic_set_return_address as as_i_script_generic_set_return_address;
pub(super) use crate::dispatch::script::generic_set_return_object as as_i_script_generic_set_return_object;
pub(super) use crate::text::stream_vec3 as append;
