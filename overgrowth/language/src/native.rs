//! Native spans for the Rust AngelScript evaluator. The SDK-visible function
//! record and all of its instructions remain unchanged. The private allocation
//! tail has the function's lifetime. No JIT address is part of a script image,
//! saved world or timeline.
use crate::Ptr;

// ScriptFunctionData ends with the source section array. This is the
// size used by the 64-bit 2.32 ABI, including the embedded array buffers.
use crate::sdk::FUNCTION_DATA_BYTES as SDK_BYTES;
pub(super) const ALLOCATION_BYTES: u64 = (SDK_BYTES + size_of::<Tier>()) as u64;
const _: () = assert!(SDK_BYTES.is_multiple_of(align_of::<Tier>()));

#[cfg(not(target_arch = "x86_64"))]
#[derive(Default)]
struct Tier;

pub(super) unsafe fn init(data: Ptr) {
    // SAFETY: the language owns this freshly allocated function record.
    unsafe { data.add(SDK_BYTES).cast::<Tier>().write(Tier::default()) }
}

pub(super) unsafe fn dispose(data: Ptr) {
    // SAFETY: all active contexts retain their function. Release its
    // executable mapping once the final instance has gone away.
    unsafe { data.add(SDK_BYTES).cast::<Tier>().drop_in_place() }
}

#[cfg(target_arch = "x86_64")]
mod spans;
#[cfg(target_arch = "x86_64")]
mod x64;
#[cfg(target_arch = "x86_64")]
use spans::Tier;
#[cfg(target_arch = "x86_64")]
pub use spans::enter;
