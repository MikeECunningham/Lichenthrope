// SPDX-License-Identifier: Apache-2.0
#pragma once
// Itanium member-pointer constants for src/dispatch.rs. The compiler owns
// base adjustments, thunk selection and virtual offsets. Express the expected
// ABI of each method here so an SDK signature change fails the build.
#include <cstddef>
#include <type_traits>

namespace lich_method {
enum class Field { none, address, flag, word, wide, scalar, invalid };
template<class T> struct field {
    static constexpr Field value =
        std::is_reference<T>::value || std::is_pointer<T>::value ? Field::address :
        std::is_same<T, bool>::value ? Field::flag :
        std::is_same<T, float>::value ? Field::scalar :
        std::is_integral<T>::value || std::is_enum<T>::value ?
            sizeof(typename std::conditional<std::is_reference<T>::value, void*, T>::type) == 4 ? Field::word : sizeof(typename std::conditional<std::is_reference<T>::value, void*, T>::type) == 8 ? Field::wide : Field::invalid :
            Field::invalid;
};
template<> struct field<void> { static constexpr Field value = Field::none; };
template<Field...> struct Signature {};
template<class T> struct ABI;
template<class C, class R, class... A>
struct ABI<R(C::*)(A...)> {
    using type = Signature<field<R>::value, field<A>::value...>;
    template<class Owner> using Member = R(Owner::*)(A...);
};
template<class C, class R, class... A>
struct ABI<R(C::*)(A...) const> {
    using type = Signature<field<R>::value, field<A>::value...>;
    template<class Owner> using Member = R(Owner::*)(A...) const;
};

template<class Owner, class Method>
constexpr auto pointer(Method value) {
    return static_cast<typename ABI<Method>::template Member<Owner>>(value);
}
template<Field... Expected, class Method>
constexpr bool matches(Method) {
    return sizeof(Method) == 2 * sizeof(void*) && alignof(Method) == alignof(void*) &&
        std::is_same<typename ABI<Method>::type, Signature<Expected...>>::value;
}
} // namespace lich_method

#define LICH_SLOT(group, name, owner, member, ...) \
    extern "C" constexpr auto lich_vmethod_##group##_##name = lich_method::pointer<owner>(member); \
    static_assert(lich_method::matches<__VA_ARGS__>(lich_vmethod_##group##_##name), \
                  "Check the SDK signature for " #owner "::" #name)
