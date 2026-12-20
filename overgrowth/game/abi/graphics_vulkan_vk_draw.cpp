// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_draw.
// Game logic lives in ../src/graphics/vulkan/vk_draw.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: vk_draw.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See vk_draw.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include <volk.h>

#include "vk_draw.h"

#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_compile.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Graphics/Vulkan/vk_programs.h>
#include <Graphics/Vulkan/vk_queries.h>
#include <Graphics/Vulkan/vk_rt.h>
#include <Graphics/textures.h>
#include <Graphics/graphics.h>
#include <Internal/filesystem.h>
#include <Internal/modid.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>

#include <SDL.h>

#include <algorithm>
#include <atomic>
#include <mutex>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <set>
#include <sstream>
#include <string>
#include <thread>
#include <unordered_map>
#include <unordered_set>
#include <vector>

namespace VkDraw {
namespace {

// ---- what's being drawn into


struct Active {
    Target target;  // (the window resolved to its textures)
    vkgl::Attachment color[Target::kMaxColor];
    int num_color = 0;
    vkgl::Attachment depth;
    bool has_depth = false;
    bool depth_read_only = false;  // (shaders sample it: see Draw)
    uint32_t width = 0, height = 0, samples = 1;
};
static_assert(sizeof(Active)==424 && sizeof(vkgl::Attachment)==32 &&
    __builtin_offsetof(vkgl::Attachment,samples)==24 && __builtin_offsetof(Active,samples)==420,
    "Active target defaults");

// The window's textures, made again when the drawable's size changes

static_assert(sizeof(VkPipeline)==8, "Check bound_pipeline storage");

void ResetForShutdown();  // (below: the stand-ins and pipelines)

// ---- vertex input and uniform blocks

static_assert(sizeof(VertexAttrib)==24 && __builtin_offsetof(VertexInput,attribs)==0, "Vertex attributes");

struct Ubo {
    GLuint buffer = 0;
    size_t offset = 0, size = 0;
};
static_assert(sizeof(Ubo)==24, "Uniform bindings");

// ---- stand-ins: what GL reads where nothing is bound

struct Dummies {
    bool made = false;
    GLuint tex2d = 0, cube = 0, array = 0, tex3d = 0, cube_array = 0, depth2d = 0;
    GLuint sampler = 0, compare_sampler = 0;
    GLuint texel_buffer = 0, texel_float = 0, texel_uint = 0;
    GLuint vertex = 0, ubo = 0;
};
static_assert(sizeof(Dummies)==56, "Stand-in resources");

// ---- GL's enums as Vulkan's

// The list topology of a topology's class (the pipeline's; the draw sets its own)

// ---- pipelines

struct Key {
    uint64_t program;
    uint64_t vertex;
    uint32_t color_formats[Target::kMaxColor];
    uint32_t depth_format;
    uint32_t num_color;
    uint32_t samples;
    uint32_t topology;
    uint32_t polygon_mode;
    uint32_t blend;  // enable | src << 4 | dst << 12 | alpha src << 20 (factor indices)
    uint32_t blend_alpha_dst;
    uint32_t write_masks;  // 4 bits per attachment
    uint32_t alpha_to_coverage;
    // Hashing and equality include all 88 bytes. Preserve the final
    // zero word even with a compiler that uses member-wise copies.
    uint32_t tail;
};
static_assert(offsetof(Key,tail)==84 && sizeof(Key)==88, "pipeline cache key");

struct KeyHash {
    size_t operator()(const Key& k) const;
};
struct KeyEqual {
    bool operator()(const Key& a, const Key& b) const;
};
static_assert(sizeof(std::unordered_map<Key, VkPipeline, KeyHash, KeyEqual>) == 56, "Hash table layout");

// ---- pipelines made ahead (stage 5.8). Every pipeline made is recorded in the write
// directory (Data/VulkanShaders/pipelines.txt: its program by name and optional
// stages, its state, the vertex input; with MSAA on, the scene's sample count as "S",
// so a record serves 2x, 4x and 8x). Packages ship a list recorded in test runs
// (scenario vk_pipeline_seed) beside the exe. A level's load makes the recorded ones
// for its programs on worker threads (PrecreatePipelines), and the menus warm the rest
// up (WarmUpPrograms ...), so a first draw doesn't wait for one. The pipeline cache
// (pipelines.cache) keeps the driver's work between runs

static_assert(sizeof(VkPipelineCache)==8, "Check pipeline_cache storage");


const size_t kMaxRecords = 20000;

// A record back to its key (program and vertex hash still to fill), vertex input,
// program name and optional stages, for MSAA setting fsaa. False: not one for this
// setting (MSAA off and on draw with other programs), or not one this build reads

// The shipped list and this PC's (a record in either isn't written again)

// (thread-safe: pipelines are made ahead on worker threads; the caller logs and counts)

// ---- the menus' warm-up

struct WarmJob {
    Key key;
    const VkPrograms::Info* prog;
    VertexInput in;
};

}  // namespace

// ---- targets

// ---- vertex input and blocks

// ---- draws

// ---- the window

}  // namespace VkDraw

namespace {
using namespace VkDraw;
    struct Job {
        Key key;
        const VkPrograms::Info* prog;
        VertexInput in;
        VkPipeline result;
    };
}

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_TARGET_NUM_COLOR { using lc_type=VkDraw::Target; static_assert(__builtin_offsetof(lc_type, num_color)==96, "Check TARGET_NUM_COLOR offset"); } }
namespace { namespace check_TARGET_COLOR { using lc_type=VkDraw::Target; static_assert(__builtin_offsetof(lc_type, color)==0, "Check TARGET_COLOR offset"); } }
namespace { namespace check_TARGET_ATTACHMENT_TEXTURE { using lc_type=VkDraw::TargetAttachment; static_assert(__builtin_offsetof(lc_type, texture)==0, "Check TARGET_ATTACHMENT_TEXTURE offset"); } }
namespace { namespace check_TARGET_DEPTH { using lc_type=VkDraw::Target; static_assert(__builtin_offsetof(lc_type, depth)==100, "Check TARGET_DEPTH offset"); } }
namespace { namespace check_ACTIVE_NUM_COLOR { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, num_color)==368, "Check ACTIVE_NUM_COLOR offset"); } }
namespace { namespace check_ACTIVE_TARGET { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, target)==0, "Check ACTIVE_TARGET offset"); } }
namespace { namespace check_TARGET_ATTACHMENT_LEVEL { using lc_type=VkDraw::TargetAttachment; static_assert(__builtin_offsetof(lc_type, level)==4, "Check TARGET_ATTACHMENT_LEVEL offset"); } }
namespace { namespace check_TARGET_ATTACHMENT_LAYER { using lc_type=VkDraw::TargetAttachment; static_assert(__builtin_offsetof(lc_type, layer)==8, "Check TARGET_ATTACHMENT_LAYER offset"); } }
namespace { namespace check_ACTIVE_HAS_DEPTH { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, has_depth)==408, "Check ACTIVE_HAS_DEPTH offset"); } }
namespace { namespace check_ACTIVE_COLOR { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, color)==112, "Check ACTIVE_COLOR offset"); } }
namespace { namespace check_ATTACHMENT_WIDTH { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, width)==16, "Check ATTACHMENT_WIDTH offset"); } }
namespace { namespace check_ATTACHMENT_HEIGHT { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, height)==20, "Check ATTACHMENT_HEIGHT offset"); } }
namespace { namespace check_ATTACHMENT_SAMPLES { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, samples)==24, "Check ATTACHMENT_SAMPLES offset"); } }
namespace { namespace check_ACTIVE_DEPTH { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, depth)==376, "Check ACTIVE_DEPTH offset"); } }
namespace { namespace check_ACTIVE_DEPTH_READ_ONLY { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, depth_read_only)==409, "Check ACTIVE_DEPTH_READ_ONLY offset"); } }
namespace { namespace check_ACTIVE_WIDTH { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, width)==412, "Check ACTIVE_WIDTH offset"); } }
namespace { namespace check_ACTIVE_HEIGHT { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, height)==416, "Check ACTIVE_HEIGHT offset"); } }
namespace { namespace check_ACTIVE_SAMPLES { using lc_type=VkDraw::Active; static_assert(__builtin_offsetof(lc_type, samples)==420, "Check ACTIVE_SAMPLES offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_S_TYPE { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_RENDERING_ATTACHMENT_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_CLEAR_VALUE { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, clearValue)==52, "Check VK_RENDERING_ATTACHMENT_INFO_CLEAR_VALUE offset"); } }
namespace { namespace check_VK_CLEAR_VALUE_COLOR { using lc_type=VkClearValue; static_assert(__builtin_offsetof(lc_type, color)==0, "Check VK_CLEAR_VALUE_COLOR offset"); } }
namespace { namespace check_ATTACHMENT_VIEW { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, view)==0, "Check ATTACHMENT_VIEW offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_IMAGE_VIEW { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, imageView)==16, "Check VK_RENDERING_ATTACHMENT_INFO_IMAGE_VIEW offset"); } }
namespace { namespace check_ATTACHMENT_LAYOUT { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, layout)==12, "Check ATTACHMENT_LAYOUT offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_IMAGE_LAYOUT { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, imageLayout)==24, "Check VK_RENDERING_ATTACHMENT_INFO_IMAGE_LAYOUT offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_LOAD_OP { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, loadOp)==44, "Check VK_RENDERING_ATTACHMENT_INFO_LOAD_OP offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_STORE_OP { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, storeOp)==48, "Check VK_RENDERING_ATTACHMENT_INFO_STORE_OP offset"); } }
namespace { namespace check_VK_RENDERING_INFO_S_TYPE { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_RENDERING_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_RENDERING_INFO_RENDER_AREA { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, renderArea)==20, "Check VK_RENDERING_INFO_RENDER_AREA offset"); } }
namespace { namespace check_VK_RECT2_D_OFFSET { using lc_type=VkRect2D; static_assert(__builtin_offsetof(lc_type, offset)==0, "Check VK_RECT2_D_OFFSET offset"); } }
namespace { namespace check_VK_RECT2_D_EXTENT { using lc_type=VkRect2D; static_assert(__builtin_offsetof(lc_type, extent)==8, "Check VK_RECT2_D_EXTENT offset"); } }
namespace { namespace check_VK_OFFSET2_D_X { using lc_type=VkOffset2D; static_assert(__builtin_offsetof(lc_type, x)==0, "Check VK_OFFSET2_D_X offset"); } }
namespace { namespace check_VK_OFFSET2_D_Y { using lc_type=VkOffset2D; static_assert(__builtin_offsetof(lc_type, y)==4, "Check VK_OFFSET2_D_Y offset"); } }
namespace { namespace check_VK_EXTENT2_D_WIDTH { using lc_type=VkExtent2D; static_assert(__builtin_offsetof(lc_type, width)==0, "Check VK_EXTENT2_D_WIDTH offset"); } }
namespace { namespace check_VK_EXTENT2_D_HEIGHT { using lc_type=VkExtent2D; static_assert(__builtin_offsetof(lc_type, height)==4, "Check VK_EXTENT2_D_HEIGHT offset"); } }
namespace { namespace check_VK_RENDERING_INFO_LAYER_COUNT { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, layerCount)==36, "Check VK_RENDERING_INFO_LAYER_COUNT offset"); } }
namespace { namespace check_VK_RENDERING_INFO_COLOR_ATTACHMENT_COUNT { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, colorAttachmentCount)==44, "Check VK_RENDERING_INFO_COLOR_ATTACHMENT_COUNT offset"); } }
namespace { namespace check_VK_RENDERING_INFO_P_COLOR_ATTACHMENTS { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, pColorAttachments)==48, "Check VK_RENDERING_INFO_P_COLOR_ATTACHMENTS offset"); } }
namespace { namespace check_VK_RENDERING_INFO_P_DEPTH_ATTACHMENT { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, pDepthAttachment)==56, "Check VK_RENDERING_INFO_P_DEPTH_ATTACHMENT offset"); } }
namespace { namespace check_DUMMIES_MADE { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, made)==0, "Check DUMMIES_MADE offset"); } }
namespace { namespace check_DUMMIES_TEX2D { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, tex2d)==4, "Check DUMMIES_TEX2D offset"); } }
namespace { namespace check_DUMMIES_CUBE { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, cube)==8, "Check DUMMIES_CUBE offset"); } }
namespace { namespace check_DUMMIES_ARRAY { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, array)==12, "Check DUMMIES_ARRAY offset"); } }
namespace { namespace check_DUMMIES_TEX3D { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, tex3d)==16, "Check DUMMIES_TEX3D offset"); } }
namespace { namespace check_DUMMIES_CUBE_ARRAY { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, cube_array)==20, "Check DUMMIES_CUBE_ARRAY offset"); } }
namespace { namespace check_DUMMIES_DEPTH2D { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, depth2d)==24, "Check DUMMIES_DEPTH2D offset"); } }
namespace { namespace check_DUMMIES_SAMPLER { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, sampler)==28, "Check DUMMIES_SAMPLER offset"); } }
namespace { namespace check_DUMMIES_COMPARE_SAMPLER { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, compare_sampler)==32, "Check DUMMIES_COMPARE_SAMPLER offset"); } }
namespace { namespace check_DUMMIES_TEXEL_BUFFER { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, texel_buffer)==36, "Check DUMMIES_TEXEL_BUFFER offset"); } }
namespace { namespace check_DUMMIES_TEXEL_FLOAT { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, texel_float)==40, "Check DUMMIES_TEXEL_FLOAT offset"); } }
namespace { namespace check_DUMMIES_TEXEL_UINT { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, texel_uint)==44, "Check DUMMIES_TEXEL_UINT offset"); } }
namespace { namespace check_DUMMIES_VERTEX { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, vertex)==48, "Check DUMMIES_VERTEX offset"); } }
namespace { namespace check_DUMMIES_UBO { using lc_type=VkDraw::Dummies; static_assert(__builtin_offsetof(lc_type, ubo)==52, "Check DUMMIES_UBO offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_VENDOR_ID { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, vendorID)==8, "Check VK_PHYSICAL_DEVICE_PROPERTIES_VENDOR_ID offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_DEVICE_ID { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, deviceID)==12, "Check VK_PHYSICAL_DEVICE_PROPERTIES_DEVICE_ID offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_PIPELINE_CACHE_UUID { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, pipelineCacheUUID)==276, "Check VK_PHYSICAL_DEVICE_PROPERTIES_PIPELINE_CACHE_UUID offset"); } }
namespace { namespace check_VK_PIPELINE_CACHE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineCacheCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_CACHE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_CACHE_CREATE_INFO_INITIAL_DATA_SIZE { using lc_type=VkPipelineCacheCreateInfo; static_assert(__builtin_offsetof(lc_type, initialDataSize)==24, "Check VK_PIPELINE_CACHE_CREATE_INFO_INITIAL_DATA_SIZE offset"); } }
namespace { namespace check_VK_PIPELINE_CACHE_CREATE_INFO_P_INITIAL_DATA { using lc_type=VkPipelineCacheCreateInfo; static_assert(__builtin_offsetof(lc_type, pInitialData)==32, "Check VK_PIPELINE_CACHE_CREATE_INFO_P_INITIAL_DATA offset"); } }
namespace { namespace check_VERTEX_INPUT_ATTRIBS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, attribs)==0, "Check VERTEX_INPUT_ATTRIBS offset"); } }
namespace { namespace check_VERTEX_ATTRIB_LOCATION { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, location)==0, "Check VERTEX_ATTRIB_LOCATION offset"); } }
namespace { namespace check_VERTEX_ATTRIB_BINDING { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, binding)==4, "Check VERTEX_ATTRIB_BINDING offset"); } }
namespace { namespace check_VERTEX_ATTRIB_SIZE { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, size)==8, "Check VERTEX_ATTRIB_SIZE offset"); } }
namespace { namespace check_VERTEX_ATTRIB_TYPE { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, type)==12, "Check VERTEX_ATTRIB_TYPE offset"); } }
namespace { namespace check_VERTEX_ATTRIB_NORMALIZED { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, normalized)==16, "Check VERTEX_ATTRIB_NORMALIZED offset"); } }
namespace { namespace check_VERTEX_ATTRIB_OFFSET { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, offset)==20, "Check VERTEX_ATTRIB_OFFSET offset"); } }
namespace { namespace check_VERTEX_INPUT_DIVISORS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, divisors)==328, "Check VERTEX_INPUT_DIVISORS offset"); } }
namespace { namespace check_INFO_FLAGS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, flags)==168, "Check INFO_FLAGS offset"); } }
namespace { namespace check_INFO_NAME { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, name)==0, "Check INFO_NAME offset"); } }
namespace { namespace check_KEY_COLOR_FORMATS { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, color_formats)==16, "Check KEY_COLOR_FORMATS offset"); } }
namespace { namespace check_KEY_DEPTH_FORMAT { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, depth_format)==48, "Check KEY_DEPTH_FORMAT offset"); } }
namespace { namespace check_KEY_NUM_COLOR { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, num_color)==52, "Check KEY_NUM_COLOR offset"); } }
namespace { namespace check_KEY_SAMPLES { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, samples)==56, "Check KEY_SAMPLES offset"); } }
namespace { namespace check_KEY_TOPOLOGY { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, topology)==60, "Check KEY_TOPOLOGY offset"); } }
namespace { namespace check_KEY_POLYGON_MODE { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, polygon_mode)==64, "Check KEY_POLYGON_MODE offset"); } }
namespace { namespace check_KEY_BLEND { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, blend)==68, "Check KEY_BLEND offset"); } }
namespace { namespace check_KEY_BLEND_ALPHA_DST { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, blend_alpha_dst)==72, "Check KEY_BLEND_ALPHA_DST offset"); } }
namespace { namespace check_KEY_WRITE_MASKS { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, write_masks)==76, "Check KEY_WRITE_MASKS offset"); } }
namespace { namespace check_KEY_ALPHA_TO_COVERAGE { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, alpha_to_coverage)==80, "Check KEY_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const VkDraw::Key, VkPipeline_T *>; static_assert(__builtin_offsetof(lc_type, second)==88, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_INFO_INPUTS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, inputs)==104, "Check INFO_INPUTS offset"); } }
namespace { namespace check_INPUT_LOCATION { using lc_type=VkPrograms::Input; static_assert(__builtin_offsetof(lc_type, location)==32, "Check INPUT_LOCATION offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_LOCATION { using lc_type=VkVertexInputAttributeDescription; static_assert(__builtin_offsetof(lc_type, location)==0, "Check VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_LOCATION offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_BINDING { using lc_type=VkVertexInputAttributeDescription; static_assert(__builtin_offsetof(lc_type, binding)==4, "Check VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_BINDING offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_FORMAT { using lc_type=VkVertexInputAttributeDescription; static_assert(__builtin_offsetof(lc_type, format)==8, "Check VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_FORMAT offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_OFFSET { using lc_type=VkVertexInputAttributeDescription; static_assert(__builtin_offsetof(lc_type, offset)==12, "Check VK_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_OFFSET offset"); } }
namespace { namespace check_INPUT_FORMAT { using lc_type=VkPrograms::Input; static_assert(__builtin_offsetof(lc_type, format)==36, "Check INPUT_FORMAT offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_BINDING_DESCRIPTION_BINDING { using lc_type=VkVertexInputBindingDescription; static_assert(__builtin_offsetof(lc_type, binding)==0, "Check VK_VERTEX_INPUT_BINDING_DESCRIPTION_BINDING offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_BINDING_DESCRIPTION_STRIDE { using lc_type=VkVertexInputBindingDescription; static_assert(__builtin_offsetof(lc_type, stride)==4, "Check VK_VERTEX_INPUT_BINDING_DESCRIPTION_STRIDE offset"); } }
namespace { namespace check_VK_VERTEX_INPUT_BINDING_DESCRIPTION_INPUT_RATE { using lc_type=VkVertexInputBindingDescription; static_assert(__builtin_offsetof(lc_type, inputRate)==8, "Check VK_VERTEX_INPUT_BINDING_DESCRIPTION_INPUT_RATE offset"); } }
namespace { namespace check_VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineVertexInputStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_VERTEX_BINDING_DESCRIPTION_COUNT { using lc_type=VkPipelineVertexInputStateCreateInfo; static_assert(__builtin_offsetof(lc_type, vertexBindingDescriptionCount)==20, "Check VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_VERTEX_BINDING_DESCRIPTION_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_P_VERTEX_BINDING_DESCRIPTIONS { using lc_type=VkPipelineVertexInputStateCreateInfo; static_assert(__builtin_offsetof(lc_type, pVertexBindingDescriptions)==24, "Check VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_P_VERTEX_BINDING_DESCRIPTIONS offset"); } }
namespace { namespace check_VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_VERTEX_ATTRIBUTE_DESCRIPTION_COUNT { using lc_type=VkPipelineVertexInputStateCreateInfo; static_assert(__builtin_offsetof(lc_type, vertexAttributeDescriptionCount)==32, "Check VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_VERTEX_ATTRIBUTE_DESCRIPTION_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_P_VERTEX_ATTRIBUTE_DESCRIPTIONS { using lc_type=VkPipelineVertexInputStateCreateInfo; static_assert(__builtin_offsetof(lc_type, pVertexAttributeDescriptions)==40, "Check VK_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO_P_VERTEX_ATTRIBUTE_DESCRIPTIONS offset"); } }
namespace { namespace check_VK_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineInputAssemblyStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO_TOPOLOGY { using lc_type=VkPipelineInputAssemblyStateCreateInfo; static_assert(__builtin_offsetof(lc_type, topology)==20, "Check VK_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO_TOPOLOGY offset"); } }
namespace { namespace check_VK_PIPELINE_TESSELLATION_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineTessellationStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_TESSELLATION_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_TESSELLATION_STATE_CREATE_INFO_PATCH_CONTROL_POINTS { using lc_type=VkPipelineTessellationStateCreateInfo; static_assert(__builtin_offsetof(lc_type, patchControlPoints)==20, "Check VK_PIPELINE_TESSELLATION_STATE_CREATE_INFO_PATCH_CONTROL_POINTS offset"); } }
namespace { namespace check_VK_PIPELINE_VIEWPORT_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineViewportStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_VIEWPORT_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_VIEWPORT_STATE_CREATE_INFO_VIEWPORT_COUNT { using lc_type=VkPipelineViewportStateCreateInfo; static_assert(__builtin_offsetof(lc_type, viewportCount)==20, "Check VK_PIPELINE_VIEWPORT_STATE_CREATE_INFO_VIEWPORT_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_VIEWPORT_STATE_CREATE_INFO_SCISSOR_COUNT { using lc_type=VkPipelineViewportStateCreateInfo; static_assert(__builtin_offsetof(lc_type, scissorCount)==32, "Check VK_PIPELINE_VIEWPORT_STATE_CREATE_INFO_SCISSOR_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_RASTERIZATION_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineRasterizationStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_RASTERIZATION_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_RASTERIZATION_STATE_CREATE_INFO_POLYGON_MODE { using lc_type=VkPipelineRasterizationStateCreateInfo; static_assert(__builtin_offsetof(lc_type, polygonMode)==28, "Check VK_PIPELINE_RASTERIZATION_STATE_CREATE_INFO_POLYGON_MODE offset"); } }
namespace { namespace check_VK_PIPELINE_RASTERIZATION_STATE_CREATE_INFO_LINE_WIDTH { using lc_type=VkPipelineRasterizationStateCreateInfo; static_assert(__builtin_offsetof(lc_type, lineWidth)==56, "Check VK_PIPELINE_RASTERIZATION_STATE_CREATE_INFO_LINE_WIDTH offset"); } }
namespace { namespace check_VK_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineMultisampleStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO_RASTERIZATION_SAMPLES { using lc_type=VkPipelineMultisampleStateCreateInfo; static_assert(__builtin_offsetof(lc_type, rasterizationSamples)==20, "Check VK_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO_RASTERIZATION_SAMPLES offset"); } }
namespace { namespace check_VK_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO_ALPHA_TO_COVERAGE_ENABLE { using lc_type=VkPipelineMultisampleStateCreateInfo; static_assert(__builtin_offsetof(lc_type, alphaToCoverageEnable)==40, "Check VK_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO_ALPHA_TO_COVERAGE_ENABLE offset"); } }
namespace { namespace check_VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineDepthStencilStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO_FRONT { using lc_type=VkPipelineDepthStencilStateCreateInfo; static_assert(__builtin_offsetof(lc_type, front)==40, "Check VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO_FRONT offset"); } }
namespace { namespace check_VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO_BACK { using lc_type=VkPipelineDepthStencilStateCreateInfo; static_assert(__builtin_offsetof(lc_type, back)==68, "Check VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO_BACK offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_BLEND_ENABLE { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, blendEnable)==0, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_BLEND_ENABLE offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_SRC_COLOR_BLEND_FACTOR { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, srcColorBlendFactor)==4, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_SRC_COLOR_BLEND_FACTOR offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_DST_COLOR_BLEND_FACTOR { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, dstColorBlendFactor)==8, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_DST_COLOR_BLEND_FACTOR offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_COLOR_BLEND_OP { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, colorBlendOp)==12, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_COLOR_BLEND_OP offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_SRC_ALPHA_BLEND_FACTOR { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, srcAlphaBlendFactor)==16, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_SRC_ALPHA_BLEND_FACTOR offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_DST_ALPHA_BLEND_FACTOR { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, dstAlphaBlendFactor)==20, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_DST_ALPHA_BLEND_FACTOR offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_ALPHA_BLEND_OP { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, alphaBlendOp)==24, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_ALPHA_BLEND_OP offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_COLOR_WRITE_MASK { using lc_type=VkPipelineColorBlendAttachmentState; static_assert(__builtin_offsetof(lc_type, colorWriteMask)==28, "Check VK_PIPELINE_COLOR_BLEND_ATTACHMENT_STATE_COLOR_WRITE_MASK offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineColorBlendStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO_ATTACHMENT_COUNT { using lc_type=VkPipelineColorBlendStateCreateInfo; static_assert(__builtin_offsetof(lc_type, attachmentCount)==28, "Check VK_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO_ATTACHMENT_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO_P_ATTACHMENTS { using lc_type=VkPipelineColorBlendStateCreateInfo; static_assert(__builtin_offsetof(lc_type, pAttachments)==32, "Check VK_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO_P_ATTACHMENTS offset"); } }
namespace { namespace check_VK_PIPELINE_DYNAMIC_STATE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineDynamicStateCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_DYNAMIC_STATE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_DYNAMIC_STATE_CREATE_INFO_DYNAMIC_STATE_COUNT { using lc_type=VkPipelineDynamicStateCreateInfo; static_assert(__builtin_offsetof(lc_type, dynamicStateCount)==20, "Check VK_PIPELINE_DYNAMIC_STATE_CREATE_INFO_DYNAMIC_STATE_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_DYNAMIC_STATE_CREATE_INFO_P_DYNAMIC_STATES { using lc_type=VkPipelineDynamicStateCreateInfo; static_assert(__builtin_offsetof(lc_type, pDynamicStates)==24, "Check VK_PIPELINE_DYNAMIC_STATE_CREATE_INFO_P_DYNAMIC_STATES offset"); } }
namespace { namespace check_VK_PIPELINE_RENDERING_CREATE_INFO_S_TYPE { using lc_type=VkPipelineRenderingCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_RENDERING_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_RENDERING_CREATE_INFO_COLOR_ATTACHMENT_COUNT { using lc_type=VkPipelineRenderingCreateInfo; static_assert(__builtin_offsetof(lc_type, colorAttachmentCount)==20, "Check VK_PIPELINE_RENDERING_CREATE_INFO_COLOR_ATTACHMENT_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_RENDERING_CREATE_INFO_P_COLOR_ATTACHMENT_FORMATS { using lc_type=VkPipelineRenderingCreateInfo; static_assert(__builtin_offsetof(lc_type, pColorAttachmentFormats)==24, "Check VK_PIPELINE_RENDERING_CREATE_INFO_P_COLOR_ATTACHMENT_FORMATS offset"); } }
namespace { namespace check_VK_PIPELINE_RENDERING_CREATE_INFO_DEPTH_ATTACHMENT_FORMAT { using lc_type=VkPipelineRenderingCreateInfo; static_assert(__builtin_offsetof(lc_type, depthAttachmentFormat)==32, "Check VK_PIPELINE_RENDERING_CREATE_INFO_DEPTH_ATTACHMENT_FORMAT offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_S_TYPE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_NEXT { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_NEXT offset"); } }
namespace { namespace check_INFO_STAGES { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, stages)==32, "Check INFO_STAGES offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_STAGE_COUNT { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, stageCount)==20, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_STAGE_COUNT offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_STAGES { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pStages)==24, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_STAGES offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_VERTEX_INPUT_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pVertexInputState)==32, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_VERTEX_INPUT_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_INPUT_ASSEMBLY_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pInputAssemblyState)==40, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_INPUT_ASSEMBLY_STATE offset"); } }
namespace { namespace check_INFO_TESSELLATION { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, tessellation)==152, "Check INFO_TESSELLATION offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_TESSELLATION_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pTessellationState)==48, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_TESSELLATION_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_VIEWPORT_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pViewportState)==56, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_VIEWPORT_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_RASTERIZATION_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pRasterizationState)==64, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_RASTERIZATION_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_MULTISAMPLE_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pMultisampleState)==72, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_MULTISAMPLE_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_DEPTH_STENCIL_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pDepthStencilState)==80, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_DEPTH_STENCIL_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_COLOR_BLEND_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pColorBlendState)==88, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_COLOR_BLEND_STATE offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_P_DYNAMIC_STATE { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, pDynamicState)==96, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_P_DYNAMIC_STATE offset"); } }
namespace { namespace check_INFO_LAYOUT { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, layout)==144, "Check INFO_LAYOUT offset"); } }
namespace { namespace check_VK_GRAPHICS_PIPELINE_CREATE_INFO_LAYOUT { using lc_type=VkGraphicsPipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, layout)==104, "Check VK_GRAPHICS_PIPELINE_CREATE_INFO_LAYOUT offset"); } }
namespace { namespace check_WARM_JOB_KEY { using lc_type=VkDraw::WarmJob; static_assert(__builtin_offsetof(lc_type, key)==0, "Check WARM_JOB_KEY offset"); } }
namespace { namespace check_WARM_JOB_PROG { using lc_type=VkDraw::WarmJob; static_assert(__builtin_offsetof(lc_type, prog)==88, "Check WARM_JOB_PROG offset"); } }
namespace { namespace check_WARM_JOB_IN { using lc_type=VkDraw::WarmJob; static_assert(__builtin_offsetof(lc_type, in)==96, "Check WARM_JOB_IN offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<VkDraw::Key, VkPipeline_T *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<VkDraw::Key, VkPipeline_T *>; static_assert(__builtin_offsetof(lc_type, second)==88, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_VK_CLEAR_ATTACHMENT_CLEAR_VALUE { using lc_type=VkClearAttachment; static_assert(__builtin_offsetof(lc_type, clearValue)==8, "Check VK_CLEAR_ATTACHMENT_CLEAR_VALUE offset"); } }
namespace { namespace check_VK_CLEAR_ATTACHMENT_ASPECT_MASK { using lc_type=VkClearAttachment; static_assert(__builtin_offsetof(lc_type, aspectMask)==0, "Check VK_CLEAR_ATTACHMENT_ASPECT_MASK offset"); } }
namespace { namespace check_VK_CLEAR_ATTACHMENT_COLOR_ATTACHMENT { using lc_type=VkClearAttachment; static_assert(__builtin_offsetof(lc_type, colorAttachment)==4, "Check VK_CLEAR_ATTACHMENT_COLOR_ATTACHMENT offset"); } }
namespace { namespace check_VK_CLEAR_COLOR_VALUE_FLOAT32 { using lc_type=VkClearColorValue; static_assert(__builtin_offsetof(lc_type, float32)==0, "Check VK_CLEAR_COLOR_VALUE_FLOAT32 offset"); } }
namespace { namespace check_VK_CLEAR_VALUE_DEPTH_STENCIL { using lc_type=VkClearValue; static_assert(__builtin_offsetof(lc_type, depthStencil)==0, "Check VK_CLEAR_VALUE_DEPTH_STENCIL offset"); } }
namespace { namespace check_VK_CLEAR_DEPTH_STENCIL_VALUE_DEPTH { using lc_type=VkClearDepthStencilValue; static_assert(__builtin_offsetof(lc_type, depth)==0, "Check VK_CLEAR_DEPTH_STENCIL_VALUE_DEPTH offset"); } }
namespace { namespace check_VK_CLEAR_RECT_RECT { using lc_type=VkClearRect; static_assert(__builtin_offsetof(lc_type, rect)==0, "Check VK_CLEAR_RECT_RECT offset"); } }
namespace { namespace check_VK_CLEAR_RECT_BASE_ARRAY_LAYER { using lc_type=VkClearRect; static_assert(__builtin_offsetof(lc_type, baseArrayLayer)==16, "Check VK_CLEAR_RECT_BASE_ARRAY_LAYER offset"); } }
namespace { namespace check_VK_CLEAR_RECT_LAYER_COUNT { using lc_type=VkClearRect; static_assert(__builtin_offsetof(lc_type, layerCount)==20, "Check VK_CLEAR_RECT_LAYER_COUNT offset"); } }
namespace { namespace check_UBO_BUFFER { using lc_type=VkDraw::Ubo; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check UBO_BUFFER offset"); } }
namespace { namespace check_UBO_OFFSET { using lc_type=VkDraw::Ubo; static_assert(__builtin_offsetof(lc_type, offset)==8, "Check UBO_OFFSET offset"); } }
namespace { namespace check_UBO_SIZE { using lc_type=VkDraw::Ubo; static_assert(__builtin_offsetof(lc_type, size)==16, "Check UBO_SIZE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, limits)==296, "Check VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_UNIFORM_BUFFER_RANGE { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxUniformBufferRange)==24, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_UNIFORM_BUFFER_RANGE offset"); } }
namespace { namespace check_INFO_BINDINGS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, bindings)==56, "Check INFO_BINDINGS offset"); } }
namespace { namespace check_IMAGE_INFO_IMAGE { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, image)==0, "Check IMAGE_INFO_IMAGE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_S_TYPE { using lc_type=VkWriteDescriptorSetAccelerationStructureKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_S_TYPE offset"); } }
namespace { namespace check_INFO_TRACES { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, traces)==153, "Check INFO_TRACES offset"); } }
namespace { namespace check_BINDING_TYPE { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, type)==4, "Check BINDING_TYPE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_ACCELERATION_STRUCTURE_COUNT { using lc_type=VkWriteDescriptorSetAccelerationStructureKHR; static_assert(__builtin_offsetof(lc_type, accelerationStructureCount)==16, "Check VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_ACCELERATION_STRUCTURE_COUNT offset"); } }
namespace { namespace check_DRAW_SCENE_TLAS { using lc_type=VkRt::DrawScene; static_assert(__builtin_offsetof(lc_type, tlas)==0, "Check DRAW_SCENE_TLAS offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_P_ACCELERATION_STRUCTURES { using lc_type=VkWriteDescriptorSetAccelerationStructureKHR; static_assert(__builtin_offsetof(lc_type, pAccelerationStructures)==24, "Check VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_P_ACCELERATION_STRUCTURES offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_S_TYPE { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_WRITE_DESCRIPTOR_SET_S_TYPE offset"); } }
namespace { namespace check_BINDING_BINDING { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, binding)==0, "Check BINDING_BINDING offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DST_BINDING { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, dstBinding)==24, "Check VK_WRITE_DESCRIPTOR_SET_DST_BINDING offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_COUNT { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, descriptorCount)==32, "Check VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_COUNT offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_TYPE { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, descriptorType)==36, "Check VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_TYPE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_NEXT { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_WRITE_DESCRIPTOR_SET_P_NEXT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_BUFFER_INFO_BUFFER { using lc_type=VkDescriptorBufferInfo; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check VK_DESCRIPTOR_BUFFER_INFO_BUFFER offset"); } }
namespace { namespace check_DRAW_SCENE_MATERIALS { using lc_type=VkRt::DrawScene; static_assert(__builtin_offsetof(lc_type, materials)==8, "Check DRAW_SCENE_MATERIALS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_BUFFER_INFO_OFFSET { using lc_type=VkDescriptorBufferInfo; static_assert(__builtin_offsetof(lc_type, offset)==8, "Check VK_DESCRIPTOR_BUFFER_INFO_OFFSET offset"); } }
namespace { namespace check_VK_DESCRIPTOR_BUFFER_INFO_RANGE { using lc_type=VkDescriptorBufferInfo; static_assert(__builtin_offsetof(lc_type, range)==16, "Check VK_DESCRIPTOR_BUFFER_INFO_RANGE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_BUFFER_INFO { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pBufferInfo)==48, "Check VK_WRITE_DESCRIPTOR_SET_P_BUFFER_INFO offset"); } }
namespace { namespace check_BINDING_UNIT { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, unit)==8, "Check BINDING_UNIT offset"); } }
namespace { namespace check_BINDING_BLOCK_SIZE { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, block_size)==12, "Check BINDING_BLOCK_SIZE offset"); } }
namespace { namespace check_BINDING_INTEGER { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, integer)==22, "Check BINDING_INTEGER offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_TEXEL_BUFFER_VIEW { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pTexelBufferView)==56, "Check VK_WRITE_DESCRIPTOR_SET_P_TEXEL_BUFFER_VIEW offset"); } }
namespace { namespace check_BINDING_SHADOW { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, shadow)==21, "Check BINDING_SHADOW offset"); } }
namespace { namespace check_BINDING_VIEW { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, view)==16, "Check BINDING_VIEW offset"); } }
namespace { namespace check_BINDING_MULTISAMPLED { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, multisampled)==20, "Check BINDING_MULTISAMPLED offset"); } }
namespace { namespace check_IMAGE_INFO_LAYOUT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, layout)==20, "Check IMAGE_INFO_LAYOUT offset"); } }
namespace { namespace check_BINDING_USED { using lc_type=VkPrograms::Binding; static_assert(__builtin_offsetof(lc_type, used)==23, "Check BINDING_USED offset"); } }
namespace { namespace check_INFO_ID { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, id)==160, "Check INFO_ID offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::pair<unsigned long, unsigned int>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_VK_DESCRIPTOR_IMAGE_INFO_SAMPLER { using lc_type=VkDescriptorImageInfo; static_assert(__builtin_offsetof(lc_type, sampler)==0, "Check VK_DESCRIPTOR_IMAGE_INFO_SAMPLER offset"); } }
namespace { namespace check_VK_DESCRIPTOR_IMAGE_INFO_IMAGE_VIEW { using lc_type=VkDescriptorImageInfo; static_assert(__builtin_offsetof(lc_type, imageView)==8, "Check VK_DESCRIPTOR_IMAGE_INFO_IMAGE_VIEW offset"); } }
namespace { namespace check_IMAGE_INFO_VIEW { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, view)==8, "Check IMAGE_INFO_VIEW offset"); } }
namespace { namespace check_VK_DESCRIPTOR_IMAGE_INFO_IMAGE_LAYOUT { using lc_type=VkDescriptorImageInfo; static_assert(__builtin_offsetof(lc_type, imageLayout)==16, "Check VK_DESCRIPTOR_IMAGE_INFO_IMAGE_LAYOUT offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_IMAGE_INFO { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pImageInfo)==40, "Check VK_WRITE_DESCRIPTOR_SET_P_IMAGE_INFO offset"); } }
namespace { namespace check_STATE_DEPTH_TEST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, depth_test)==20, "Check STATE_DEPTH_TEST offset"); } }
namespace { namespace check_STATE_DEPTH_WRITE { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, depth_write)==21, "Check STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_KEY_PROGRAM { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, program)==0, "Check KEY_PROGRAM offset"); } }
namespace { namespace check_KEY_VERTEX { using lc_type=VkDraw::Key; static_assert(__builtin_offsetof(lc_type, vertex)==8, "Check KEY_VERTEX offset"); } }
namespace { namespace check_ATTACHMENT_FORMAT { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, format)==8, "Check ATTACHMENT_FORMAT offset"); } }
namespace { namespace check_STATE_WIREFRAME { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, wireframe)==32, "Check STATE_WIREFRAME offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_FILL_MODE_NON_SOLID { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, fillModeNonSolid)==52, "Check VK_PHYSICAL_DEVICE_FEATURES_FILL_MODE_NON_SOLID offset"); } }
namespace { namespace check_STATE_BLEND { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend)==0, "Check STATE_BLEND offset"); } }
namespace { namespace check_STATE_BLEND_SRC { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check STATE_BLEND_SRC offset"); } }
namespace { namespace check_STATE_BLEND_DST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check STATE_BLEND_DST offset"); } }
namespace { namespace check_STATE_BLEND_ALPHA_SRC { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_alpha_src)==12, "Check STATE_BLEND_ALPHA_SRC offset"); } }
namespace { namespace check_STATE_BLEND_ALPHA_DST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_alpha_dst)==16, "Check STATE_BLEND_ALPHA_DST offset"); } }
namespace { namespace check_INFO_COLOR_OUTPUTS { using lc_type=VkPrograms::Info; static_assert(__builtin_offsetof(lc_type, color_outputs)==128, "Check INFO_COLOR_OUTPUTS offset"); } }
namespace { namespace check_STATE_COLOR_MASK { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, color_mask)==31, "Check STATE_COLOR_MASK offset"); } }
namespace { namespace check_STATE_ALPHA_TO_COVERAGE { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, alpha_to_coverage)==30, "Check STATE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_VK_VIEWPORT_X { using lc_type=VkViewport; static_assert(__builtin_offsetof(lc_type, x)==0, "Check VK_VIEWPORT_X offset"); } }
namespace { namespace check_STATE_VIEWPORT { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, viewport)==60, "Check STATE_VIEWPORT offset"); } }
namespace { namespace check_VK_VIEWPORT_Y { using lc_type=VkViewport; static_assert(__builtin_offsetof(lc_type, y)==4, "Check VK_VIEWPORT_Y offset"); } }
namespace { namespace check_VK_VIEWPORT_WIDTH { using lc_type=VkViewport; static_assert(__builtin_offsetof(lc_type, width)==8, "Check VK_VIEWPORT_WIDTH offset"); } }
namespace { namespace check_VK_VIEWPORT_HEIGHT { using lc_type=VkViewport; static_assert(__builtin_offsetof(lc_type, height)==12, "Check VK_VIEWPORT_HEIGHT offset"); } }
namespace { namespace check_VK_VIEWPORT_MIN_DEPTH { using lc_type=VkViewport; static_assert(__builtin_offsetof(lc_type, minDepth)==16, "Check VK_VIEWPORT_MIN_DEPTH offset"); } }
namespace { namespace check_VK_VIEWPORT_MAX_DEPTH { using lc_type=VkViewport; static_assert(__builtin_offsetof(lc_type, maxDepth)==20, "Check VK_VIEWPORT_MAX_DEPTH offset"); } }
namespace { namespace check_STATE_SCISSOR_TEST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, scissor_test)==40, "Check STATE_SCISSOR_TEST offset"); } }
namespace { namespace check_STATE_SCISSOR { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, scissor)==44, "Check STATE_SCISSOR offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_WIDE_LINES { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, wideLines)==60, "Check VK_PHYSICAL_DEVICE_FEATURES_WIDE_LINES offset"); } }
namespace { namespace check_STATE_LINE_WIDTH { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, line_width)==36, "Check STATE_LINE_WIDTH offset"); } }
namespace { namespace check_STATE_CULL { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, cull)==28, "Check STATE_CULL offset"); } }
namespace { namespace check_STATE_DEPTH_FUNC { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, depth_func)==24, "Check STATE_DEPTH_FUNC offset"); } }
namespace { namespace check_STATE_POLYGON_OFFSET { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, polygon_offset)==29, "Check STATE_POLYGON_OFFSET offset"); } }
namespace { namespace check_VERTEX_INPUT_BUFFERS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, buffers)==24, "Check VERTEX_INPUT_BUFFERS offset"); } }
namespace { namespace check_VERTEX_INPUT_OFFSETS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, offsets)==88, "Check VERTEX_INPUT_OFFSETS offset"); } }
namespace { namespace check_VERTEX_INPUT_STRIDES { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, strides)==208, "Check VERTEX_INPUT_STRIDES offset"); } }
namespace { namespace check_VERTEX_INPUT_ELEMENT_BUFFER { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, element_buffer)==388, "Check VERTEX_INPUT_ELEMENT_BUFFER offset"); } }
namespace { namespace check_DRAW_SCENE_TEXTURES { using lc_type=VkRt::DrawScene; static_assert(__builtin_offsetof(lc_type, textures)==16, "Check DRAW_SCENE_TEXTURES offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, const VkPrograms::Info *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<std::__detail::_Node_iterator<VkDraw::Key, true, true>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_STATS_DRAWS { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, draws)==0, "Check STATS_DRAWS offset"); } }
namespace { namespace check_STATS_PIPELINES { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, pipelines)==8, "Check STATS_PIPELINES offset"); } }
namespace { namespace check_STATS_PASSES { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, passes)==16, "Check STATS_PASSES offset"); } }
namespace { namespace check_STATS_SKIPPED { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, skipped)==24, "Check STATS_SKIPPED offset"); } }
static_assert(
    sizeof(VkDraw::Target)==112 &&
    __builtin_offsetof(VkDraw::TargetAttachment,layer)==8 &&
    __builtin_offsetof(VkDraw::Target,color)==0 &&
    sizeof(decltype(VkDraw::Target::color))==96 &&
    __builtin_offsetof(VkDraw::Target,depth)==100 &&
    sizeof(decltype(VkDraw::Target::depth))==12, "Check target defaults");
static_assert(
    sizeof(VkDraw::VertexAttrib)==24 &&
    __builtin_offsetof(VkDraw::VertexAttrib,size)==8 &&
    sizeof(decltype(VkDraw::VertexAttrib::size))==4 &&
    __builtin_offsetof(VkDraw::VertexAttrib,type)==12 &&
    sizeof(decltype(VkDraw::VertexAttrib::type))==4, "Check vertex_attrib defaults");
static_assert(
    sizeof(vkgl::ImageInfo)==48 &&
    __builtin_offsetof(vkgl::ImageInfo,samples)==40 &&
    sizeof(decltype(vkgl::ImageInfo::samples))==4, "Check image_info defaults");
static_assert(sizeof(Job)==496 && __builtin_offsetof(Job,in)==96 && std::is_same<decltype(Job::in),VkDraw::VertexInput>::value, "Check Job destruction");
static_assert(sizeof(Job)==496, "Check job defaults");
static_assert(
    sizeof(VkDraw::VertexInput)==392 &&
    __builtin_offsetof(VkDraw::VertexInput,attribs)==0 &&
    std::is_trivially_destructible<decltype(VkDraw::VertexInput::attribs)::value_type>::value &&
    sizeof(decltype(VkDraw::VertexInput::attribs))==24 &&
    alignof(decltype(VkDraw::VertexInput::attribs)::value_type)<=alignof(long double), "Check VkDraw::VertexInput destruction");
static_assert(sizeof(VkDraw::VertexInput)==392, "Check vertex_input defaults");
static_assert(
    sizeof(VkDraw::WarmJob)==488 &&
    __builtin_offsetof(VkDraw::WarmJob,in)==96 &&
    std::is_same<decltype(VkDraw::WarmJob::in),VkDraw::VertexInput>::value, "Check VkDraw::WarmJob destruction");
static_assert(sizeof(VkDraw::WarmJob)==488, "Check warm_job defaults");

// bake.rs reads the same job prefix in the menu and level batches.
static_assert(sizeof(Job)==496 && sizeof(VkDraw::WarmJob)==488 &&
              offsetof(Job, key)==0 && offsetof(Job, prog)==88 &&
              offsetof(Job, in)==96 && offsetof(Job, result)==488,
              "pipeline job layout changed");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<VkBufferView_T *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkDescriptorBufferInfo>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkDescriptorImageInfo>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkDraw::VertexAttrib>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkVertexInputAttributeDescription>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkVertexInputBindingDescription>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkWriteDescriptorSet>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::set<std::pair<unsigned long, unsigned int>>) == 48, "container ABI");
static_assert(sizeof(std::unordered_map<std::string, const VkPrograms::Info *>) == 56, "container ABI");
static_assert(sizeof(std::unordered_set<VkDraw::Key, VkDraw::KeyHash, VkDraw::KeyEqual>) == 56, "container ABI");
static_assert(sizeof(std::vector<Job>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkBufferView_T *>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkDescriptorBufferInfo>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkDescriptorImageInfo>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkVertexInputAttributeDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkVertexInputBindingDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkWriteDescriptorSet>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<std::string, unsigned int>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Job)==496, "Rust element width");
static_assert(sizeof(VkBufferView_T *) == 8, "Element size for VkBufferView_T *");
static_assert(sizeof(VkDescriptorBufferInfo)==24, "Rust element width");
static_assert(sizeof(VkDescriptorImageInfo)==24, "Rust element width");
static_assert(sizeof(VkDraw::VertexAttrib)==24, "Rust element width");
static_assert(sizeof(VkDraw::WarmJob)==488, "Rust element width");
static_assert(sizeof(VkVertexInputAttributeDescription)==16, "Rust element width");
static_assert(sizeof(VkVertexInputBindingDescription)==12, "Rust element width");
static_assert(sizeof(VkWriteDescriptorSet)==64, "Rust element width");
static_assert(sizeof(std::string) == 32, "Element size for std::string");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::set<std::pair<unsigned long, unsigned int>>>::Node)==48 && sizeof(lc::TreeLayout<std::set<std::pair<unsigned long, unsigned int>>>::Value)==16, "Rust Tree node");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<std::string, const VkPrograms::Info *>>::Node)==56 && sizeof(lc::HashLayout<std::unordered_map<std::string, const VkPrograms::Info *>>::Value)==40 && __builtin_offsetof(lc::HashLayout<std::unordered_map<std::string, const VkPrograms::Info *>>::Value,second)==32, "Rust Hash entry");
static_assert(sizeof(lc::HashLayout<std::unordered_map<std::string, const VkPrograms::Info *>>::Node)==56 && sizeof(lc::HashLayout<std::unordered_map<std::string, const VkPrograms::Info *>>::Value)==40 && __builtin_offsetof(lc::HashLayout<std::unordered_map<std::string, const VkPrograms::Info *>>::Value,second)==32, "Rust Hash entry");
static_assert(sizeof(lc::HashLayout<std::unordered_map<VkDraw::Key, VkPipeline_T *, VkDraw::KeyHash, VkDraw::KeyEqual>,true>::Node)==112, "Renderer cache node");
static_assert(sizeof(lc::HashLayout<std::unordered_set<VkDraw::Key, VkDraw::KeyHash, VkDraw::KeyEqual>,true>::Node)==104, "Renderer cache node");

static_assert(std::is_trivially_default_constructible<VkClearAttachment>::value, "Rust static storage lifetime");
static_assert(std::is_trivially_default_constructible<VkRenderingAttachmentInfo>::value, "Rust static storage lifetime");

static_assert(sizeof(VkClearAttachment) == 24 && std::is_trivially_copyable<VkClearAttachment>::value, "Rust value assignment");
static_assert(sizeof(VkDraw::Dummies) == 56 && std::is_trivially_copyable<VkDraw::Dummies>::value, "Rust value assignment");
static_assert(sizeof(VkDraw::Target) == 112 && std::is_trivially_copyable<VkDraw::Target>::value, "Rust value assignment");
static_assert(sizeof(VkRect2D) == 16 && std::is_trivially_copyable<VkRect2D>::value, "Rust value assignment");
static_assert(sizeof(VkRenderingAttachmentInfo) == 72 && std::is_trivially_copyable<VkRenderingAttachmentInfo>::value, "Rust value assignment");

static_assert(sizeof(VkRt::DrawScene) == 24, "Rust construction layout");
static_assert(sizeof(VkDraw::Dummies) == 56, "Rust construction layout");
static_assert(sizeof(VkDraw::Stats) == 32, "Rust construction layout");
static_assert(sizeof(VkDraw::Active)==424 && std::is_trivially_copyable<VkDraw::Active>::value, "Fixed assignment");
