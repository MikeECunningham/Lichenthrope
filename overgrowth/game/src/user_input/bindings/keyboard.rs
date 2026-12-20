pub(super) use lichenthrope_platform::keys::from_symbol as sdl_get_scancode_from_key;
pub(super) use crate::utility::desktop::get_key_name as sdl_get_key_name;
// Imports for UserInput/keyboard. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::runtime::fill as memset;
pub(super) use crate::view::tree::begin as map_begin;
pub(super) use crate::view::tree::end as map_end_2;
pub(super) use crate::view::tree::next as rb_tree_iterator_next;
pub(super) use crate::view::tree::value as rb_tree_iterator_star;
pub(super) use crate::view::tree::different as std_different;
pub(super) use crate::view::owners::tree as init_map;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::take as init_vector_2;

crate::view::vector::bind!(crate::view::records::live::KEYBOARD, vector_resize, resize(object: Ptr, a0: u64));
pub(super) use crate::view::tree_ops::user_input_keyboard_map_at as map_at;
pub(super) use crate::view::tree_ops::user_input_keyboard_map_at_2 as map_at_2;
pub(super) use crate::user_input::keyboard::keyboard_add_key_queue as keyboard_add_key_queue;
pub(super) use crate::user_input::keyboard::keyboard_add_key_code_buffer_item as keyboard_add_key_code_buffer_item;
pub(super) const sdl_keysym_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<16>;
pub(super) const keyboard_press_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<16>;
