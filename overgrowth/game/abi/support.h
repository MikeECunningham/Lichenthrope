#pragma once
#include "layout.h"
#include <cstdint>
#include <memory>
#include <utility>
#include <new>
#if !defined(__clang__)
#define __builtin_debugtrap() __builtin_trap()
#endif
namespace lc {
template<class T> inline T& deref(void* address) { return *reinterpret_cast<T*>(address); }
template<class T> inline void destroy(void* address) { deref<T>(address).~T(); }
template<class T> inline void* pointer(T* p) { return (void*)p; }
template<class T> inline void* address(T&& t) { return pointer(std::addressof(t)); }
template<class T> inline void* function(T* p) { return pointer(p); }
template<class T,class F> T returned(F call) {
    alignas(T) unsigned char buffer[sizeof(T)];
    call(buffer);
    auto& value=deref<T>(buffer);
    T moved(std::move(value));
    value.~T();
    return moved;
}
}
#include <cstring>
namespace lc {
template<size_t N> struct alignas(16) Captures { unsigned char bytes[N]; };
template<size_t N> Captures<N> capture(const void* ptr) {
    Captures<N> value;
    std::memcpy(value.bytes, ptr, N);
    return value;
}
}
