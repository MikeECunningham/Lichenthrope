// SPDX-License-Identifier: Apache-2.0
// Rust views in text/buffer.rs and view/ use this SDK layout exclusively.
#include <cstdint>
#include <string>
#include <vector>
#include <utility>
#if !defined(__GLIBCXX__) || !_GLIBCXX_USE_CXX11_ABI
#error Lichenthrope needs the libstdc++ C++11 string ABI
#endif
static_assert(sizeof(std::string) == 32 && alignof(std::string) == 8, "std::string storage");
static_assert(sizeof(std::vector<int>) == 24 && alignof(std::vector<int>) == 8, "vector storage");
static_assert(sizeof(std::pair<std::string, std::string>) == 64, "text pair");
static_assert(sizeof(std::pair<int, std::string>) == 40, "aligned text");
static_assert(sizeof(std::pair<std::string, std::vector<int>>) == 56, "vector pair");
