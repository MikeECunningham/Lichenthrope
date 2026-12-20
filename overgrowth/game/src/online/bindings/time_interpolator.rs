// Imports for Online/time_interpolator. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::online::time_interpolator::timestamps_set_size as timestamps_set_size;

unsafe extern "C" {
    #[link_name = "lich_timestamps_release"] pub(super) fn lich_timestamps_release(a0: Ptr);
    #[link_name = "lich_timestamps_reserve"] pub(super) fn lich_timestamps_reserve(a0: Ptr, a1: i32);
}
