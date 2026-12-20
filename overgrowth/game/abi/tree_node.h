#pragma once
// Only validate the SDK representation. Rust constructs and owns every node.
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
};
}
#pragma GCC diagnostic pop
