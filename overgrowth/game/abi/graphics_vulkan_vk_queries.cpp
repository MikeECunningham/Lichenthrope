// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_queries.
// Game logic lives in ../src/graphics/vulkan/vk_queries.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vk_queries.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See vk_queries.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include <volk.h>

#include "vk_queries.h"

#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/render_backend.h>
#include <Logging/logdata.h>

#include <set>
#include <string>
#include <unordered_map>
#include <vector>

namespace VkQueries {
namespace {

// The pools are split in kRegions, one per frame in turn (more than the frames in
// flight: a region is reset only when its last frame is long finished)
const uint32_t kRegions = 8;
const uint32_t kOcclusionPerRegion = 512;
const uint32_t kTimestampsPerRegion = 8192;  // (the frame timers time every object: Slaver Path's frame takes over 1024)

struct Pool {
    VkQueryPool pool = VK_NULL_HANDLE;
    uint32_t per_region = 0;
    uint32_t used[kRegions] = {};
};

struct Query {
    bool timestamp = false;
    std::vector<uint32_t> slots;  // this use's (an occlusion query across passes: one per pass)
    uint64_t frame = 0;           // the frame its slots are from
    uint64_t serial = 0;          // the submit that finishes them
    bool has_value = false;       // read already (or nothing to read)
    uint64_t value = 0;
};

static_assert(sizeof(Pool)==48, "Query pool storage");


  // the occlusion query begun and not ended

// (never destroyed: the engine's static destructors may call in at exit)
static_assert(sizeof(std::unordered_map<GLuint, Query>) == 56, "Hash table layout");

}  // namespace

}  // namespace VkQueries

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_POOL_POOL { using lc_type=VkQueries::Pool; static_assert(__builtin_offsetof(lc_type, pool)==0, "Check POOL_POOL offset"); } }
namespace { namespace check_POOL_PER_REGION { using lc_type=VkQueries::Pool; static_assert(__builtin_offsetof(lc_type, per_region)==8, "Check POOL_PER_REGION offset"); } }
namespace { namespace check_POOL_USED { using lc_type=VkQueries::Pool; static_assert(__builtin_offsetof(lc_type, used)==12, "Check POOL_USED offset"); } }
namespace { namespace check_QUERY_HAS_VALUE { using lc_type=VkQueries::Query; static_assert(__builtin_offsetof(lc_type, has_value)==48, "Check QUERY_HAS_VALUE offset"); } }
namespace { namespace check_QUERY_SLOTS { using lc_type=VkQueries::Query; static_assert(__builtin_offsetof(lc_type, slots)==8, "Check QUERY_SLOTS offset"); } }
namespace { namespace check_QUERY_TIMESTAMP { using lc_type=VkQueries::Query; static_assert(__builtin_offsetof(lc_type, timestamp)==0, "Check QUERY_TIMESTAMP offset"); } }
namespace { namespace check_QUERY_VALUE { using lc_type=VkQueries::Query; static_assert(__builtin_offsetof(lc_type, value)==56, "Check QUERY_VALUE offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned int, VkQueries::Query>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_QUERY_FRAME { using lc_type=VkQueries::Query; static_assert(__builtin_offsetof(lc_type, frame)==32, "Check QUERY_FRAME offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, VkQueries::Query>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_VK_QUERY_POOL_CREATE_INFO_S_TYPE { using lc_type=VkQueryPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_QUERY_POOL_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_QUERY_POOL_CREATE_INFO_QUERY_TYPE { using lc_type=VkQueryPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, queryType)==20, "Check VK_QUERY_POOL_CREATE_INFO_QUERY_TYPE offset"); } }
namespace { namespace check_VK_QUERY_POOL_CREATE_INFO_QUERY_COUNT { using lc_type=VkQueryPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, queryCount)==24, "Check VK_QUERY_POOL_CREATE_INFO_QUERY_COUNT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, limits)==296, "Check VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_TIMESTAMP_PERIOD { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, timestampPeriod)==424, "Check VK_PHYSICAL_DEVICE_LIMITS_TIMESTAMP_PERIOD offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_OCCLUSION_QUERY_PRECISE { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, occlusionQueryPrecise)==92, "Check VK_PHYSICAL_DEVICE_FEATURES_OCCLUSION_QUERY_PRECISE offset"); } }
namespace { namespace check_QUERY_SERIAL { using lc_type=VkQueries::Query; static_assert(__builtin_offsetof(lc_type, serial)==40, "Check QUERY_SERIAL offset"); } }

#include "hash_node.h"
static_assert(sizeof(VkQueries::Query)==64 && sizeof(lc::HashLayout<std::unordered_map<unsigned int, VkQueries::Query>>::Node)==80 && __builtin_offsetof(lc::HashLayout<std::unordered_map<unsigned int, VkQueries::Query>>::Value, second)==8, "Renderer cache node");
