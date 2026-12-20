pub(super) use lichenthrope_platform::keys::from_symbol as sdl_get_scancode_from_key;
// Imports for UserInput/keyTranslator. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::text::assign_n as basic_string_assign;
pub(super) use crate::text::empty as init_basic_string;
unsafe extern "C" {
    #[link_name = "lich_init_keys"] pub(super) fn lich_init_keys();
    #[link_name = "lich_input_label"] pub(super) fn lich_input_label(a0: i32, a1: i32, a2: Ptr, a3: u64, a4: Ptr, a5: unsafe extern "C" fn(Ptr, Ptr, u64));
    #[link_name = "lich_key_code"] pub(super) fn lich_key_code(a0: Ptr, a1: u64, a2: i32) -> i32;
    #[link_name = "lich_key_name"] pub(super) fn lich_key_name(a0: i32) -> Ptr;
    #[link_name = "lich_button_to_input"] pub(super) fn lich_button_to_input(a0: i32) -> i32;
    #[link_name = "lich_axis_to_input"] pub(super) fn lich_axis_to_input(a0: i32) -> i32;
    #[link_name = "lich_controller_from_name"] pub(super) fn lich_controller_from_name(a0: Ptr) -> i32;
}
