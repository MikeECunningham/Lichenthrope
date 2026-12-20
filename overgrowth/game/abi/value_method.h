// SPDX-License-Identifier: Apache-2.0
#pragma once
#include "method.h"

// The register class of a small aggregate depends on its fields. Check
// the exact member type as well as the layout of the transferred value.
template<typename T, unsigned Words> constexpr bool lich_direct_value() {
    return sizeof(T) == Words * 4 && alignof(T) == 4 &&
           std::is_trivially_copy_constructible<T>::value &&
           std::is_trivially_destructible<T>::value;
}
#define LICH_VALUE(name, owner, method, result, ...) \
    extern "C" constexpr auto lich_vmethod_values_##name = lich_method::pointer<owner>(&owner::method); \
    static_assert(std::is_same<decltype(lich_vmethod_values_##name), result (owner::* const)(__VA_ARGS__)>::value && \
        sizeof(lich_vmethod_values_##name) == 2 * sizeof(void*) && \
        alignof(decltype(lich_vmethod_values_##name)) == alignof(void*), "Check " #owner "::" #method)
