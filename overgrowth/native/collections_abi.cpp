// Shared allocator and library operations for the game bindings.
// Each type is named explicitly so a different layout fails at build time.
#include "../game/abi/support.h"
#include <algorithm>
#include <array>
#include <chrono>
#include <mutex>
#include <atomic>
#include <queue>
#include <random>
#include <cmath>
#include <limits>
#include <thread>
#include <deque>
#include <fstream>
#include <functional>
#include <iomanip>
#include <iostream>
#include <list>
#include <map>
#include <cstddef>
#include <set>
#include <sstream>
#include <unordered_map>
#include <unordered_set>
#include <vector>
#include <tinyxml.h>
#include <JSON/json.h>

// Node traversal in game/src/view/iter.rs uses one link before hash
// payloads and two before list payloads. The hash table ends at null.
namespace {
using Chain = std::unordered_map<int, int>;
using List = std::list<uint64_t>;
using HashLink = std::__detail::_Hash_node_base;
using ListLink = std::__detail::_List_node_base;
static_assert(sizeof(Chain) == 56 && sizeof(List) == 24, "container layout");
static_assert(sizeof(Chain::iterator) == 8 && sizeof(List::iterator) == 8);
static_assert(sizeof(HashLink) == 8 && offsetof(HashLink, _M_nxt) == 0);
static_assert(sizeof(ListLink) == 16 && offsetof(ListLink, _M_next) == 0 &&
              offsetof(ListLink, _M_prev) == 8);
static_assert(sizeof(std::_List_node<uint64_t>) == 24);
}

// Borrowed ordered traversal and lookup live in game/src/view/tree.rs.
// Structural changes continue to use the container's allocator.
namespace {
using Node = std::_Rb_tree_node_base;
using Tree = std::_Rb_tree_header;
using Index = std::map<int, int>;
static_assert(sizeof(Index) == 48 && sizeof(std::set<int>) == 48);
static_assert(sizeof(Tree) == 40 && offsetof(Tree, _M_node_count) == 32);
static_assert(sizeof(Node) == 32 && alignof(Node) == 8);
static_assert(offsetof(Node, _M_parent) == 8 && offsetof(Node, _M_left) == 16 &&
              offsetof(Node, _M_right) == 24);
static_assert(sizeof(Index::iterator) == 8 && sizeof(Index::const_iterator) == 8);
static_assert(sizeof(std::_Rb_tree_node<Index::value_type>) == 40);
}

static_assert(offsetof(std::ios_base, _M_flags) == 24);
static_assert(sizeof(std::ios_base::fmtflags) == 4 &&
              std::ios_base::basefield == 0x4a && std::ios_base::hex == 8 &&
              std::ios_base::dec == 2 && std::ios_base::floatfield == 0x104 &&
              std::ios_base::fixed == 4);
static_assert(sizeof(std::ifstream) == 520 && sizeof(std::ofstream) == 512);
static_assert(sizeof(std::ostringstream) == 376 && sizeof(std::istringstream) == 384 &&
              sizeof(std::stringstream) == 392);

// Storage managed by view/owners.rs.
#include "../game/abi/vector_layout.h"
static_assert(lc::plain_vector<std::vector<char>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<const char *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<double>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<float>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<int>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<std::pair<int, int>>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<unsigned char>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<unsigned int>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<int, int>) == 48, "container ABI");
static_assert(sizeof(std::map<int, std::set<int>>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, float>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, int>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, std::string>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, unsigned int>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned int, int>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned int, unsigned int>) == 48, "container ABI");
static_assert(sizeof(std::map<void *, std::set<void *>>) == 48, "container ABI");
static_assert(sizeof(std::set<int>) == 48, "container ABI");
static_assert(sizeof(std::set<std::string>) == 48, "container ABI");
static_assert(sizeof(std::set<unsigned int>) == 48, "container ABI");
static_assert(sizeof(std::vector<char>) == 24, "container ABI");
static_assert(sizeof(std::vector<const char *>) == 24, "container ABI");
static_assert(sizeof(std::vector<double>) == 24, "container ABI");
static_assert(sizeof(std::vector<float>) == 24, "container ABI");
static_assert(sizeof(std::vector<int>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<int, int>>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<std::string, std::string>>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::string>) == 24, "container ABI");
static_assert(sizeof(std::vector<unsigned char>) == 24, "container ABI");
static_assert(sizeof(std::vector<unsigned int>) == 24, "container ABI");

// Packed storage is handled by view/vector/bits.rs.
static_assert(sizeof(std::vector<bool>) == 40 && sizeof(std::vector<bool>::reference) == 16 && sizeof(std::vector<bool>::iterator) == 16 && sizeof(std::_Bit_type) == 8, "packed flag storage");

#include "../game/abi/tree_node.h"

#include "../game/abi/hash_node.h"

#include <stack>
namespace {
using QueueCursor = std::deque<int>::iterator;
static_assert(sizeof(std::deque<int>) == 80 && sizeof(QueueCursor) == 32, "deque layout");
static_assert(offsetof(QueueCursor, _M_cur) == 0 && offsetof(QueueCursor, _M_first) == 8 &&
              offsetof(QueueCursor, _M_last) == 16 && offsetof(QueueCursor, _M_node) == 24, "deque iterator");
static_assert(sizeof(std::stack<int>) == 80 && sizeof(std::queue<int>) == 80, "queue adapters");
static_assert(std::__deque_buf_size(24) == 21 && std::__deque_buf_size(528) == 1, "block size");
}
static_assert(sizeof(const char *)==8,"braced range stride");
static_assert(sizeof(float)==4,"braced range stride");
static_assert(sizeof(int)==4,"braced range stride");
static_assert(sizeof(std::initializer_list<const char *>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::initializer_list<float>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::initializer_list<int>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::initializer_list<unsigned int>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::unique_ptr<void, void (*)(void *)>)==2*sizeof(void*),"deleter layout");
static_assert(sizeof(unsigned int)==4,"braced range stride");

static_assert(sizeof(std::array<int, 9>) == 36, "Rust array end");

// Shared synchronization slots in view/sync.rs.
namespace {
template<class T>
constexpr bool atomic_slot = sizeof(std::atomic<T>) == sizeof(T) &&
    alignof(std::atomic<T>) == alignof(T) && __atomic_always_lock_free(sizeof(T), nullptr);
static_assert(atomic_slot<bool> && atomic_slot<uint8_t> && atomic_slot<int32_t> &&
              atomic_slot<uint64_t> && atomic_slot<float>);
static_assert(sizeof(std::mutex) == sizeof(pthread_mutex_t) &&
              alignof(std::mutex) == alignof(pthread_mutex_t));
static_assert(sizeof(std::recursive_mutex) == sizeof(pthread_mutex_t) &&
              alignof(std::recursive_mutex) == alignof(pthread_mutex_t));
static_assert(sizeof(std::lock_guard<std::mutex>) == sizeof(void*) &&
              sizeof(std::lock_guard<std::recursive_mutex>) == sizeof(void*));
static_assert(sizeof(std::unique_lock<std::mutex>) == 2 * sizeof(void*));
}

// Numeric limits and std::string::npos are now Rust constants. Keep the
// platform-specific stream value layout explicit.
using DiskPosition = std::fpos<__mbstate_t>;
static_assert(sizeof(DiskPosition)==16 && offsetof(DiskPosition,_M_off)==0 &&
              offsetof(DiskPosition,_M_state)==8, "stream position and decoder state");
static_assert(std::ios_base::in==8 && std::ios_base::out==16 && std::ios_base::binary==4 &&
              std::ios_base::trunc==32, "stream open flags");
static_assert(sizeof(std::_Setfill<char>)==1 && sizeof(std::_Setw)==4 &&
              sizeof(std::_Setprecision)==4, "formatting values");
static_assert(std::string::npos==UINT64_MAX, "string search sentinel");
using CoordinatePair = std::pair<int,int>;
static_assert(sizeof(CoordinatePair)==8 && offsetof(CoordinatePair,second)==4, "integer pair");
