// The C++ fixture owns the timer log. The client uses the game's logger.
#[allow(unused_imports)]
pub(crate) use crate::EngineText as Text;
pub(crate) type Handle = *mut std::ffi::c_void;
pub(crate) type Const = *const std::ffi::c_void;
unsafe extern "C" {
    pub(crate) fn lich_host_timer(elapsed: u64, label: *mut u8);
}
