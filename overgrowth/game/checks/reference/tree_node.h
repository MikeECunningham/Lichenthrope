#pragma once
// Storage callbacks only. The tree algorithm and iteration live in Rust.
#include <cstddef>
#include <map>
#include <new>
#include <set>
#include <tuple>
#include <type_traits>
#include <utility>
// Both compilers support offset checks for derived libstdc++ nodes.
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Winvalid-offsetof"
namespace lc {
struct TreeOps {
    using Create = void (*)(void*,void*,void*);
    size_t size, mapped;
    Create construct;
    void (*destroy)(void*);
};
static_assert(sizeof(TreeOps) == 32 && offsetof(TreeOps, destroy) == 24, "tree operations");
static_assert(std::_S_red == 0 && std::_S_black == 1 && sizeof(std::_Rb_tree_color)==4, "tree colors");
template<class Tree>
struct TreeLayout {
    using Value=typename Tree::value_type;
    using Node=std::_Rb_tree_node<Value>;
    static_assert(sizeof(Tree)==48 && sizeof(typename Tree::iterator)==8, "tree ABI");
    static_assert(sizeof(std::pair<typename Tree::iterator,bool>)==16, "insert result");
    static_assert(std::is_empty<typename Tree::key_compare>::value, "stateful comparator");
    static_assert(std::is_same<typename Tree::allocator_type,std::allocator<Value>>::value, "allocator");
    static_assert(alignof(Node)<=alignof(std::max_align_t) && __builtin_offsetof(Node,_M_storage)==32, "tree node");
    static void destroy(void* value) { static_cast<Value*>(value)->~Value(); }
    static constexpr TreeOps get(TreeOps::Create init=nullptr, size_t offset=0) {
        return {sizeof(Node),offset,init,std::is_trivially_destructible<Value>::value?nullptr:&destroy};
    }
    template<class K>
    static void entry(void* payload, void* key, void*) {
        ::new(payload) Value(std::piecewise_construct,
            std::forward_as_tuple(static_cast<K>(*static_cast<typename std::remove_reference<K>::type*>(key))),
            std::tuple<>());
    }
    static void copy_value(void* payload, void* from, void*) {
        ::new(payload) Value(*static_cast<const Value*>(from));
    }
    static constexpr TreeOps copy() { return get(&copy_value); }
    static constexpr TreeOps checked() {
        return get(nullptr,__builtin_offsetof(Value,second));
    }
    template<class K>
    static constexpr TreeOps access() {
        return get(&entry<K>,__builtin_offsetof(Value,second));
    }
};
}
#pragma GCC diagnostic pop
