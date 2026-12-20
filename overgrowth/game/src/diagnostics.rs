//! Cases shared by the game client diagnostics and Rust unit tests.
type Case = (&'static str, fn());
pub(crate) type Suite = (&'static str, &'static [Case]);

macro_rules! suite {
    ($name:literal, $($case:ident),+ $(,)?) => {
        pub const CHECKS:$crate::diagnostics::Suite = ($name,&[$((stringify!($case),$case)),+]);
    };
}
pub(crate) use suite;

// Native break on programmer errors. A debugger can resume at the next
// instruction, just as for the original Clang builtin.
#[cold]
pub(crate) fn debug_trap() {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::asm!("int3", options(nomem, nostack))
    }
    #[cfg(not(target_arch = "x86_64"))]
    std::process::abort();
}
