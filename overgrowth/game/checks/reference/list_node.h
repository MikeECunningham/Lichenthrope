#pragma once
#include "vector_element.h"
#include <list>

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Winvalid-offsetof"
namespace lc {
template<class T, unsigned Use>
struct ListLayout : ElementLayout<T,Use> {
    using List = std::list<T>;
    using Node = std::_List_node<T>;
    static_assert(sizeof(List)==24 && sizeof(typename List::iterator)==8, "list header");
    static_assert(alignof(T)<=8 && __builtin_offsetof(Node,_M_storage)==16, "list element");
    static_assert(sizeof(Node)==16+((sizeof(T)+7)&~size_t(7)), "allocation size");
};
}
#pragma GCC diagnostic pop
