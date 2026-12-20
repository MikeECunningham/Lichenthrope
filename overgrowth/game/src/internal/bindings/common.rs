// Imports for Internal/common. Keep the C ABI signatures in sync with the storage bindings.

unsafe extern "C" {
    #[link_name = "lich_move_towards"] pub(super) fn lich_move_towards(a0: f32, a1: f32, a2: f32) -> f32;
}
pub(super) use crate::internal::printing::from_list as v_format_string;
