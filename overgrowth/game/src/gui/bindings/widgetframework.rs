// Imports for GUI/widgetframework. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::gui::widgetframework::native_loading_text_add_line as native_loading_text_add_line;

pub(super) use crate::sdk::mutex_lock as mutex_lock;
pub(super) use crate::sdk::mutex_unlock as mutex_unlock;
pub(super) use crate::runtime::fill as memset;
pub(super) use crate::globals::global_native_loading_text;
pub(super) use crate::internal::printing::count_s as snprintf;
