pub(super) use crate::utility::desktop::get_mouse_state as sdl_get_mouse_state;
pub(super) use crate::utility::desktop::get_window_flags as sdl_get_window_flags;
pub(super) use crate::utility::desktop::get_mouse_focus as sdl_get_mouse_focus;
pub(super) use crate::utility::desktop::get_window_size as sdl_get_window_size;
// Imports for UserInput/mouse. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::testing::test_bridge::test_bridge_pointer_state as test_bridge_pointer_state;
pub(super) use crate::user_input::mouse::mouse_add_key_code_buffer_item as mouse_add_key_code_buffer_item;

pub(super) use crate::services::graphics_instance;
pub(super) use crate::host_time::ticks as sdl_ts_get_ticks;
pub(super) use crate::view::owners::free as drop_vector;
pub(super) use crate::view::owners::vector as init_vector;
pub(super) use crate::view::owners::take as init_vector_2;

crate::view::vector::bind!(crate::view::records::live::MOUSE, vector_resize, resize(object: Ptr, a0: u64));
pub(super) const mouse_press_assign: unsafe fn(Ptr, Ptr) -> Ptr = crate::view::fixed::assign::<8>;
