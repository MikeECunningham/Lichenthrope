// Imports for UserInput/keycommands. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::user_input::keyboard::keyboard_is_scancode_down as keyboard_is_scancode_down;
pub(super) use crate::user_input::key_translator::string_to_sdl_scancode as string_to_sdl_scancode;
pub(super) use crate::user_input::keyboard::keyboard_get_modes as keyboard_get_modes;

pub(super) use crate::text::from_bytes as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
type Lookup = unsafe extern "C" fn(Ptr, u64) -> i32;
type KeyDown = unsafe extern "C" fn(Ptr, i32) -> bool;
pub(super) use crate::commands::lich_chord_bind as bind;
pub(super) use crate::commands::lich_chord_clear as clear;
pub(super) use crate::commands::lich_chord_order as order;
pub(super) use crate::commands::lich_chord_press as press;
pub(super) use crate::commands::lich_chord_check as check;
pub(super) use crate::commands::lich_chord_display as display;
pub(super) use crate::internal::printing::fatal_s as fatal_error;
