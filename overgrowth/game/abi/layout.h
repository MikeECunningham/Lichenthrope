#pragma once
// The Rust borrowed views require libstdc++'s release-mode C++11 ABI.
#include <cstddef>
#include <string>
#include <vector>
#if !defined(__x86_64__) || !defined(__linux__) || !defined(__GLIBCXX__) || !_GLIBCXX_USE_CXX11_ABI || defined(_GLIBCXX_DEBUG)
#error "The game storage bindings require x86_64 Linux and libstdc++ with the C++11 ABI"
#endif
namespace lc {
using Floats = std::vector<float>;
static_assert(sizeof(void*) == 8 && sizeof(float) == 4 && sizeof(bool) == 1, "scalar ABI");
static_assert(sizeof(Floats) == 24 && offsetof(Floats, _M_impl._M_start) == 0 &&
              offsetof(Floats, _M_impl._M_finish) == 8, "vector ABI");
static_assert(sizeof(Floats::iterator) == 8 && offsetof(Floats::iterator, _M_current) == 0, "iterator ABI");
static_assert(sizeof(std::string) == 32 && offsetof(std::string, _M_dataplus._M_p) == 0 &&
              offsetof(std::string, _M_string_length) == 8, "string ABI");
}
