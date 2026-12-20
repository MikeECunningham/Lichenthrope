// Imports for Scripting/angelscript/ascrashdump. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::internal::filesystem::get_as_dump_path as get_as_dump_path;
pub(super) use crate::scripting::angelscript::ascontext::as_context_dump_callstack as as_context_dump_callstack;

pub(super) use crate::sdk::drop_basic_ofstream as drop_basic_ofstream;
pub(super) use crate::sdk::init_basic_ofstream as init_basic_ofstream;
pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::basic_ofstream_is_open as basic_ofstream_is_open;
pub(super) use crate::sdk::cast_basic_ios_v3 as cast_basic_ios;
pub(super) use crate::sdk::basic_ios_good as basic_ios_good;
unsafe extern "C" {
    #[link_name = "strncpy"] pub(super) fn strncpy(a0: Ptr, a1: Ptr, a2: u64) -> Ptr;
}
pub(super) use crate::calls::my_ofstream_open as my_ofstream_open;

crate::globals::local!(global_contexts, [u64; 160], [0; 160]);
