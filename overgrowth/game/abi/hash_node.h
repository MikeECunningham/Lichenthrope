#pragma once
// Only validate the SDK representation. Rust constructs and owns every node.
#include <cstddef>
#include <new>
#include <string>
#include <tuple>
#include <type_traits>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Winvalid-offsetof"
namespace lc {
template<class Table, bool Pipeline=false>
struct HashLayout {
    using Value=typename Table::value_type;
    using Key=typename Table::key_type;
    using Hasher=typename Table::hasher;
    static constexpr bool cached=std::__cache_default<Key,Hasher>::value;
    using Node=std::__detail::_Hash_node<Value,cached>;
    static_assert(Pipeline ? sizeof(Key)==88 : std::is_same<Hasher,std::hash<Key>>::value, "key policy");
    static_assert(cached == (Pipeline || std::is_same<Key,std::string>::value), "cache policy");
    static_assert(std::is_same<typename Table::allocator_type,std::allocator<Value>>::value, "allocator");
    static_assert(sizeof(Table)==56 && sizeof(typename Table::iterator)==8, "hash table");
    static_assert(alignof(Node)<=8 && __builtin_offsetof(Node,_M_storage)==8, "node payload");
    static_assert(!cached || sizeof(Node)==16+sizeof(Value), "hash trailer");
};
}
#pragma GCC diagnostic pop
