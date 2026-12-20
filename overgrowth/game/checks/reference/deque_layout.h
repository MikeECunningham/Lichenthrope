#pragma once
#include "vector_element.h"
#include <deque>
#include <queue>
#include <stack>

namespace lc {
template<class T, unsigned Use>
struct DequeLayout : ElementLayout<T,Use> {
    using Deque=std::deque<T>;
    using Iter=typename Deque::iterator;
    static_assert(sizeof(Deque)==80 && sizeof(Iter)==32, "deque storage");
    static_assert(offsetof(Iter,_M_cur)==0 && offsetof(Iter,_M_first)==8 &&
                  offsetof(Iter,_M_last)==16 && offsetof(Iter,_M_node)==24, "deque iterator");
    static_assert(sizeof(std::queue<T>)==80 && sizeof(std::stack<T>)==80, "queue adapters");
    static_assert(std::__deque_buf_size(sizeof(T))==(sizeof(T)<512?512/sizeof(T):1),
                  "unexpected block size");
};
}
