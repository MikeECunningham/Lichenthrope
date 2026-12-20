#pragma once
#include <cstddef>
#include <memory>
#include <type_traits>
#include <vector>

// Rust may directly discard only these instantiations. A change to the
// allocator, element lifetime or representation must fail the build.
namespace lc {
template<class V> constexpr bool plain_vector() {
    using T = typename V::value_type;
    return sizeof(V) == 3 * sizeof(void*) &&
           alignof(V) == alignof(void*) &&
           std::is_same<V, std::vector<T, std::allocator<T>>>::value &&
           std::is_trivially_destructible<T>::value &&
           alignof(T) <= alignof(std::max_align_t);
}
}
