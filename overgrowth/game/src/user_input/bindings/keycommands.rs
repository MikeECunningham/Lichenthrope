// Imports for UserInput/keycommands. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::user_input::keyboard::keyboard_is_scancode_down as keyboard_is_scancode_down;
pub(super) use crate::user_input::key_translator::string_to_sdl_scancode as string_to_sdl_scancode;
pub(super) use crate::user_input::keyboard::keyboard_get_modes as keyboard_get_modes;

pub(super) use crate::text::from_bytes as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
type Lookup = unsafe extern "C" fn(Ptr, u64) -> i32;
type KeyDown = unsafe extern "C" fn(Ptr, i32) -> bool;
unsafe extern "C" {
    #[link_name = "lich_chord_bind"] pub(super) fn bind(line: Ptr, lookup: Lookup) -> i32;
    #[link_name = "lich_chord_clear"] pub(super) fn clear(initialize: bool);
    #[link_name = "lich_chord_order"] pub(super) fn order();
    #[link_name = "lich_chord_press"] pub(super) fn press(code: i32, keys: Ptr, down: KeyDown);
    #[link_name = "lich_chord_check"] pub(super) fn check(label: i32, pressed: bool, modes: u32, mask: u32, keys: Ptr, down: KeyDown) -> bool;
    #[link_name = "lich_chord_display"] pub(super) fn display(label: i32) -> Ptr;
}
pub(super) use crate::internal::printing::fatal_s as fatal_error;
