#pragma once
#include <memory>
#include <type_traits>
#include <utility>
#include <new>
#include <cstddef>
#include <vector>

// Describes one value, never the enclosing container. Instantiated where
// the game SDK declares the type, including translation-unit-local types.
// Null is the trivially copyable/destructible fast path for required slots.
// Optional operations (e.g. assignment for non-assignable types) are omitted
// when no caller in the translation unit has that requirement.
namespace lc {
struct ElementOps {
    using Unary = void (*)(void*);
    using Binary = void (*)(void*, void*);
    size_t stride, relocation;
    Unary init, destroy;
    Binary copy, take, assign, shift;
};
static_assert(sizeof(ElementOps) == 64 && offsetof(ElementOps, shift) == 56, "element ABI");

template<class T>
struct Element {
    static_assert(!std::is_same<T,bool>::value && sizeof(std::vector<T>) == 24,
                  "only vectors with three-pointer storage");
    static_assert(alignof(T) <= alignof(std::max_align_t), "requires aligned new");
    static constexpr bool trivial = std::is_trivially_copyable<T>::value;
    static constexpr bool byte_init = std::is_arithmetic<T>::value ||
        std::is_pointer<T>::value || std::is_enum<T>::value;
    static constexpr size_t relocation =
        std::is_nothrow_move_constructible<T>::value && std::is_nothrow_destructible<T>::value
        ? 0 : std::is_copy_constructible<T>::value ? 1 : 2;
    static void init(void* dst) { ::new(dst) T(); }
    static void destroy(void* p) { static_cast<T*>(p)->~T(); }
    static void copy(void* dst, void* src) { ::new(dst) T(*static_cast<const T*>(src)); }
    static void take(void* dst, void* src) { ::new(dst) T(std::move(*static_cast<T*>(src))); }
    static void assign(void* dst, void* src) { *static_cast<T*>(dst) = *static_cast<const T*>(src); }
    static void shift(void* dst, void* src) { *static_cast<T*>(dst) = std::move(*static_cast<T*>(src)); }
};
}

namespace lc {
enum ElementUse : unsigned {
    Size = 0,
    Init = 1, Destroy = 2, Copy = 4, Take = 8,
    Assign = 16, Shift = 32, Relocate = 64
};
struct NoOperation {
    static constexpr ElementOps::Unary init = nullptr, destroy = nullptr;
    static constexpr ElementOps::Binary copy = nullptr, take = nullptr, assign = nullptr, shift = nullptr;
};
template<class T, unsigned Use>
struct ElementLayout {
    using E = Element<T>;
    template<bool Used> using Slot = typename std::conditional<Used, E, NoOperation>::type;
    static constexpr bool needs_copy = (Use & Copy) || ((Use & Relocate) && E::relocation == 1);
    static constexpr bool needs_move = (Use & Take) || ((Use & Relocate) && E::relocation != 1);
    static constexpr ElementOps get() {
        return {
            sizeof(T), E::relocation,
            Slot<(Use & Init) && !E::byte_init>::init,
            Slot<(Use & Destroy) && !std::is_trivially_destructible<T>::value>::destroy,
            Slot<needs_copy && !E::trivial>::copy,
            Slot<needs_move && !E::trivial>::take,
            Slot<(Use & Assign) && !E::trivial>::assign,
            Slot<(Use & Shift) && !E::trivial>::shift,
        };
    }
};
}
