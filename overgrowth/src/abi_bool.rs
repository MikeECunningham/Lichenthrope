//! Boolean results for C++ and VM callbacks.
#[inline]
pub fn canonical(value: bool) -> bool {
    // rustc 1.99 / LLVM 23 on x86-64 can lower combined floating-point
    // comparisons to an SSE mask and return 0xff. C++ reads the whole low
    // byte and assumes 0 or 1. Materialize that byte before returning it.
    // checks/vectors.cpp verifies the generated code through a C++ caller.
    std::hint::black_box(u8::from(value)) != 0
}
