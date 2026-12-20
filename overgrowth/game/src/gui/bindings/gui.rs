// Imports for GUI/gui. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::text::assign as basic_string_assign;
unsafe extern "C" {
    #[link_name = "_Z15SDL_TS_GetTicksv"] pub(super) fn sdl_ts_get_ticks() -> u32;
}
pub(super) use crate::view::tree_ops::gui_gui_map_at as map_at;
