#pragma once
// Single-value storage callbacks only. The Rust side owns the chain,
// bucket predecessor array, growth policy and node allocation.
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
struct HashOps {
    using Create = void (*)(void*,void*,void*);
    size_t size, mapped;
    Create create;
    void (*destroy)(void*);
};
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
    static void destroy(void* p) { static_cast<Value*>(p)->~Value(); }
    static constexpr HashOps get(HashOps::Create init=nullptr, size_t offset=0) {
        return {sizeof(Node),offset,init,std::is_trivially_destructible<Value>::value?nullptr:&destroy};
    }
    static constexpr HashOps checked() {return get(nullptr,__builtin_offsetof(Value,second));}
    template<class K>
    static void entry(void* payload, void* key, void*) {
        ::new(payload) Value(std::piecewise_construct,
            std::forward_as_tuple(static_cast<K>(*static_cast<typename std::remove_reference<K>::type*>(key))),
            std::tuple<>());
    }
    template<class K>
    static constexpr HashOps access() { return get(&entry<K>,__builtin_offsetof(Value,second)); }
    static void copy_value(void* payload, void* from, void*) {
        ::new(payload) Value(*static_cast<const Value*>(from));
    }
    static constexpr HashOps copy() {return get(&copy_value);}
    template<class Pair>
    static void move_pair(void* payload, void* from, void*) {
        ::new(payload) Value(std::move(*static_cast<Pair*>(from)));
    }
    template<class Mapped>
    static void emplace(void* payload, void* key, void* mapped) {
        ::new(payload) Value(*static_cast<Key*>(key),std::move(*static_cast<Mapped*>(mapped)));
    }
    template<class Args>
    static void unpack(void* payload, void* key, void* args) {
        ::new(payload) Value(std::piecewise_construct,
            std::move(*static_cast<std::tuple<Key>*>(key)), std::move(*static_cast<Args*>(args)));
    }
};
}
#pragma GCC diagnostic pop
