// C++ exceptions must be caught in the runtime which threw them. A Rust
// catch_unwind cannot do this for a native application plugin. All context,
// argument and result handling remains in the Rust caller.
extern "C" bool lich_as_protect(void (*invoke)(void*), void* state) noexcept {
    try {
        invoke(state);
        return true;
    } catch (...) {
        return false;
    }
}
