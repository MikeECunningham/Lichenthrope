// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_formats.
// Game logic lives in ../src/graphics/vulkan/vk_formats.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vk_formats.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See vk_formats.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "vk_formats.h"

#include <Graphics/Vulkan/vk_backend.h>
#include <Logging/logdata.h>

#include <algorithm>
#include <cstring>
#include <mutex>
#include <set>
#include <string>
#include <utility>

namespace VkFormats {
namespace {

// ---- half floats (round to nearest even; infinities and NaN kept)

// ---- the engine's side: GL formats and types

// Components in memory order: R G B A = 0 1 2 3, -1 none
struct Client {
    int count = 0;
    int order[4] = {-1, -1, -1, -1};
    bool integer = false;
};

// Bytes per component; 8_8_8_8 types: per component of the packed word

// One component of the engine's pixel as a float (normalized types to [0, 1]) or,
// for integer formats, its value

// ---- the Vulkan side: a texel as four floats (or integers)

}  // namespace

}  // namespace VkFormats

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::pair<std::string, unsigned long>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_INFO_FORMAT { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, format)==0, "Check INFO_FORMAT offset"); } }
namespace { namespace check_INFO_KIND { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, kind)==4, "Check INFO_KIND offset"); } }
namespace { namespace check_INFO_TEXEL_BYTES { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, texel_bytes)==8, "Check INFO_TEXEL_BYTES offset"); } }
namespace { namespace check_INFO_CHANNELS { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, channels)==12, "Check INFO_CHANNELS offset"); } }
namespace { namespace check_INFO_PADDED { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, padded)==16, "Check INFO_PADDED offset"); } }
namespace { namespace check_INFO_HALF { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, half)==17, "Check INFO_HALF offset"); } }
namespace { namespace check_INFO_SRGB { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, srgb)==18, "Check INFO_SRGB offset"); } }
namespace { namespace check_VK_FORMAT_PROPERTIES_OPTIMAL_TILING_FEATURES { using lc_type=VkFormatProperties; static_assert(__builtin_offsetof(lc_type, optimalTilingFeatures)==4, "Check VK_FORMAT_PROPERTIES_OPTIMAL_TILING_FEATURES offset"); } }
namespace { namespace check_CLIENT_COUNT { using lc_type=VkFormats::Client; static_assert(__builtin_offsetof(lc_type, count)==0, "Check CLIENT_COUNT offset"); } }
namespace { namespace check_CLIENT_ORDER { using lc_type=VkFormats::Client; static_assert(__builtin_offsetof(lc_type, order)==4, "Check CLIENT_ORDER offset"); } }
namespace { namespace check_CLIENT_INTEGER { using lc_type=VkFormats::Client; static_assert(__builtin_offsetof(lc_type, integer)==20, "Check CLIENT_INTEGER offset"); } }
static_assert(
    sizeof(VkFormats::Client)==24 &&
    __builtin_offsetof(VkFormats::Client,order)==4 &&
    sizeof(decltype(VkFormats::Client::order))==16, "Check client defaults");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::set<std::pair<std::string, unsigned long>>) == 48, "container ABI");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::set<std::pair<std::string, unsigned long>>>::Node)==72 && sizeof(lc::TreeLayout<std::set<std::pair<std::string, unsigned long>>>::Value)==40, "Rust Tree node");

static_assert(sizeof(VkFormats::Info) == 20, "Rust construction layout");
