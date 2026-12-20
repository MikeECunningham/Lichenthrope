pub(super) use crate::ai::recast_dump::reset_timers as rc_context_reset_timers;
pub(super) use crate::internal::printing::stdout_list as vprintf;
pub(super) use crate::internal::printing::putchar as putchar;
pub(super) use crate::internal::printing::stdout_line as printf;
// Imports for AI/sample_interfaces. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;


pub(super) use crate::runtime::copy as memcpy;
unsafe extern "C" {
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
    #[link_name = "fwrite"] pub(super) fn fwrite(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
}
