// Imports for GUI/gui. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::text::assign as basic_string_assign;
pub(super) use crate::host_time::ticks as sdl_ts_get_ticks;
pub(super) use crate::view::tree_ops::gui_gui_map_at as map_at;
