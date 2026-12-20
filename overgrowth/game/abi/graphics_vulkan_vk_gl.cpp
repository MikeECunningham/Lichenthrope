// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_gl.
// Game logic lives in ../src/graphics/vulkan/vk_gl.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vk_gl.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See vk_gl.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include <volk.h>
#include <vk_mem_alloc.h>

#include "vk_gl.h"

#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_formats.h>
#include <Logging/logdata.h>
#include <Internal/config.h>
#include <Internal/error.h>

#include <algorithm>
#include <cstring>
#include <deque>
#include <memory>
#include <mutex>
#include <set>
#include <string>
#include <unordered_map>
#include <vector>

namespace vkgl {
namespace {

// The command buffer for a transfer or a layout change: a pass being drawn ends first
// (a transfer can't happen inside one), except for the pass's own attachments

// ---- staging memory: chunks recycled once the GPU is done with them

struct Chunk {
    VkBuffer buffer = VK_NULL_HANDLE;
    VmaAllocation alloc = VK_NULL_HANDLE;
    uint8_t* ptr = NULL;
    VkDeviceSize size = 0;
    VkDeviceSize used = 0;
    uint64_t serial = 0;  // the last submit that reads it
};

struct Staging {
    VkBuffer buffer;
    VkDeviceSize offset;
    uint8_t* ptr;
};

const VkDeviceSize kChunkSize = 16u << 20;
const VkDeviceSize kKeepFree = 64u << 20;       // free chunks kept for reuse
const VkDeviceSize kBusyBeforeWait = 256u << 20;  // uploads in flight before waiting for the GPU

static_assert(sizeof(Chunk)==48, "Current staging chunk");
static_assert(sizeof(VkDeviceSize)==8, "Check upload_busy_bytes storage");

// Room for size bytes, written by the CPU now and read by the commands recorded next

// ---- barriers

struct Access {
    VkPipelineStageFlags2 stage;
    VkAccessFlags2 access;
};

// A transfer into or out of a buffer, ordered with everything around it (GL's
// buffer updates are)

// ---- textures

struct Storage {
    VkImage image = VK_NULL_HANDLE;
    VmaAllocation alloc = VK_NULL_HANDLE;
    VkFormats::Info fmt;
    GLenum gl_format = 0;
    VkImageType type = VK_IMAGE_TYPE_2D;
    uint32_t width = 0, height = 0, depth = 1, layers = 1, levels = 1, samples = 1;
    VkImageAspectFlags aspect = VK_IMAGE_ASPECT_COLOR_BIT;
    VkImageLayout rest = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    std::vector<VkImageLayout> layouts;  // [layer * levels + level]
    size_t bytes = 0;

    uint32_t MipWidth(uint32_t level) const;
    uint32_t MipHeight(uint32_t level) const;
    uint32_t MipDepth(uint32_t level) const;
};

struct Texture {
    GLenum target = 0;
    std::shared_ptr<Storage> storage;
    // The storage range this texture (or view) covers
    uint32_t base_level = 0, num_levels = 0, base_layer = 0, num_layers = 0;
    GLenum view_format = 0;
    VkImageView view = VK_NULL_HANDLE;  // (made when first asked for)
    // A buffer texture
    GLuint buffer = 0;
    GLenum buffer_format = 0;
    VkBufferView buffer_view = VK_NULL_HANDLE;
    VkBuffer buffer_view_of = VK_NULL_HANDLE;
    std::unordered_map<uint64_t, VkImageView> attachment_views;  // (level << 32 | layer)

    void DestroyViews();
};

// (the tables are never destroyed: the engine's static destructors may still call in at
// exit, after the device is gone; `shut_down` turns those calls away)
static_assert(sizeof(std::unordered_map<GLuint, Texture>) == 56, "Hash table layout");
static_assert(sizeof(bool)==1, "Check vk_shut_down storage");

// The texture's storage, for an operation on it (false: none yet)

// Subresources [levels) x [layers) to layout, one barrier per run that shares a layout

// Storage for a texture: the image, cleared (GL drivers hand out zeroed memory;
// nothing is ever sampled undefined), in its resting layout
  // (NextTextureWritable: for the next MakeStorage)


// A region of one level (of layers [z, z + d) for layered textures, or z for 3D)
// from staging

static_assert(sizeof(VmaAllocationCreateInfo) == 48 && alignof(VmaAllocationCreateInfo) == 8);
static_assert(sizeof(VmaAllocationInfo) == 56 && alignof(VmaAllocationInfo) == 8);
static_assert(VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT == 0x800);
static_assert(sizeof(vkCmdCopyImageToBuffer) == 8);

// ---- buffers

struct Backing {
    VkBuffer buffer = VK_NULL_HANDLE;
    VmaAllocation alloc = VK_NULL_HANDLE;
    uint8_t* mapped = NULL;  // host-visible ones
    VkDeviceSize size = 0;

};

struct BufferObj {
    std::shared_ptr<Backing> backing;
    bool immutable = false;
    bool host = false;  // made host-visible (GL would map it)
    // A mapping in progress: straight into host-visible memory, or staged and copied
    // in at the unmap
    bool mapped = false;
    bool staged = false;
    Staging staging = {VK_NULL_HANDLE, 0, NULL};
    GLintptr map_offset = 0;
    GLsizeiptr map_length = 0;
};

static_assert(sizeof(std::unordered_map<GLuint, BufferObj>) == 56, "Hash table layout");

// size bytes into the buffer at offset, in GL's order with the commands around it

// ---- samplers

struct SamplerObj {
    GLint min_filter = GL_NEAREST_MIPMAP_LINEAR, mag_filter = GL_LINEAR;
    GLint wrap_s = GL_REPEAT, wrap_t = GL_REPEAT, wrap_r = GL_REPEAT;
    GLint compare_mode = GL_NONE, compare_func = GL_LEQUAL;
    float min_lod = -1000.0f, max_lod = 1000.0f, lod_bias = 0.0f, anisotropy = 1.0f;
    VkSampler handle = VK_NULL_HANDLE;

    void Drop();
};

static_assert(sizeof(std::unordered_map<GLuint, SamplerObj>) == 56, "Hash table layout");

// (Registers the shutdown with the backend the first time a resource is made)

}  // namespace

// ---- textures

// ---- buffers

// ---- samplers

// ---- fences

// ---- limits

// ---- for the passes and the checks

// ---- for the passes

namespace {

}  // namespace

// A view of one level and layer, kept with its texture

}  // namespace vkgl

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_VK_BUFFER_CREATE_INFO_S_TYPE { using lc_type=VkBufferCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_BUFFER_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_BUFFER_CREATE_INFO_SIZE { using lc_type=VkBufferCreateInfo; static_assert(__builtin_offsetof(lc_type, size)==24, "Check VK_BUFFER_CREATE_INFO_SIZE offset"); } }
namespace { namespace check_VK_BUFFER_CREATE_INFO_USAGE { using lc_type=VkBufferCreateInfo; static_assert(__builtin_offsetof(lc_type, usage)==32, "Check VK_BUFFER_CREATE_INFO_USAGE offset"); } }
namespace { namespace check_VMA_ALLOCATION_CREATE_INFO_USAGE { using lc_type=VmaAllocationCreateInfo; static_assert(__builtin_offsetof(lc_type, usage)==4, "Check VMA_ALLOCATION_CREATE_INFO_USAGE offset"); } }
namespace { namespace check_VMA_ALLOCATION_CREATE_INFO_FLAGS { using lc_type=VmaAllocationCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==0, "Check VMA_ALLOCATION_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_CHUNK_BUFFER { using lc_type=vkgl::Chunk; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check CHUNK_BUFFER offset"); } }
namespace { namespace check_CHUNK_ALLOC { using lc_type=vkgl::Chunk; static_assert(__builtin_offsetof(lc_type, alloc)==8, "Check CHUNK_ALLOC offset"); } }
namespace { namespace check_VMA_ALLOCATION_INFO_P_MAPPED_DATA { using lc_type=VmaAllocationInfo; static_assert(__builtin_offsetof(lc_type, pMappedData)==32, "Check VMA_ALLOCATION_INFO_P_MAPPED_DATA offset"); } }
namespace { namespace check_CHUNK_PTR { using lc_type=vkgl::Chunk; static_assert(__builtin_offsetof(lc_type, ptr)==16, "Check CHUNK_PTR offset"); } }
namespace { namespace check_CHUNK_SIZE { using lc_type=vkgl::Chunk; static_assert(__builtin_offsetof(lc_type, size)==24, "Check CHUNK_SIZE offset"); } }
namespace { namespace check_CHUNK_USED { using lc_type=vkgl::Chunk; static_assert(__builtin_offsetof(lc_type, used)==32, "Check CHUNK_USED offset"); } }
namespace { namespace check_CHUNK_SERIAL { using lc_type=vkgl::Chunk; static_assert(__builtin_offsetof(lc_type, serial)==40, "Check CHUNK_SERIAL offset"); } }
namespace { namespace check_STAGING_BUFFER { using lc_type=vkgl::Staging; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check STAGING_BUFFER offset"); } }
namespace { namespace check_STAGING_OFFSET { using lc_type=vkgl::Staging; static_assert(__builtin_offsetof(lc_type, offset)==8, "Check STAGING_OFFSET offset"); } }
namespace { namespace check_STAGING_PTR { using lc_type=vkgl::Staging; static_assert(__builtin_offsetof(lc_type, ptr)==16, "Check STAGING_PTR offset"); } }
namespace { namespace check_ACCESS_STAGE { using lc_type=vkgl::Access; static_assert(__builtin_offsetof(lc_type, stage)==0, "Check ACCESS_STAGE offset"); } }
namespace { namespace check_ACCESS_ACCESS { using lc_type=vkgl::Access; static_assert(__builtin_offsetof(lc_type, access)==8, "Check ACCESS_ACCESS offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_S_TYPE { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_MEMORY_BARRIER2_S_TYPE offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_SRC_STAGE_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcStageMask)==16, "Check VK_MEMORY_BARRIER2_SRC_STAGE_MASK offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_SRC_ACCESS_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcAccessMask)==24, "Check VK_MEMORY_BARRIER2_SRC_ACCESS_MASK offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_DST_STAGE_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstStageMask)==32, "Check VK_MEMORY_BARRIER2_DST_STAGE_MASK offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_DST_ACCESS_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstAccessMask)==40, "Check VK_MEMORY_BARRIER2_DST_ACCESS_MASK offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_S_TYPE { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEPENDENCY_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_MEMORY_BARRIER_COUNT { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, memoryBarrierCount)==20, "Check VK_DEPENDENCY_INFO_MEMORY_BARRIER_COUNT offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_P_MEMORY_BARRIERS { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, pMemoryBarriers)==24, "Check VK_DEPENDENCY_INFO_P_MEMORY_BARRIERS offset"); } }
namespace { namespace check_STORAGE_IMAGE { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, image)==0, "Check STORAGE_IMAGE offset"); } }
namespace { namespace check_STORAGE_ALLOC { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, alloc)==8, "Check STORAGE_ALLOC offset"); } }
namespace { namespace check_STORAGE_WIDTH { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, width)==44, "Check STORAGE_WIDTH offset"); } }
namespace { namespace check_STORAGE_HEIGHT { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, height)==48, "Check STORAGE_HEIGHT offset"); } }
namespace { namespace check_STORAGE_TYPE { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, type)==40, "Check STORAGE_TYPE offset"); } }
namespace { namespace check_STORAGE_DEPTH { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, depth)==52, "Check STORAGE_DEPTH offset"); } }
namespace { namespace check_TEXTURE_ATTACHMENT_VIEWS { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, attachment_views)==80, "Check TEXTURE_ATTACHMENT_VIEWS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned long, VkImageView_T *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_TEXTURE_VIEW { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, view)==48, "Check TEXTURE_VIEW offset"); } }
namespace { namespace check_TEXTURE_BUFFER_VIEW { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, buffer_view)==64, "Check TEXTURE_BUFFER_VIEW offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const unsigned int, vkgl::Texture>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_TEXTURE_STORAGE { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, storage)==8, "Check TEXTURE_STORAGE offset"); } }
namespace { namespace check_STORAGE_LAYOUTS { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, layouts)==80, "Check STORAGE_LAYOUTS offset"); } }
namespace { namespace check_STORAGE_LEVELS { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, levels)==60, "Check STORAGE_LEVELS offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_S_TYPE { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_IMAGE_MEMORY_BARRIER2_S_TYPE offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_SUBRESOURCE_RANGE { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, subresourceRange)==72, "Check VK_IMAGE_MEMORY_BARRIER2_SUBRESOURCE_RANGE offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_SRC_STAGE_MASK { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcStageMask)==16, "Check VK_IMAGE_MEMORY_BARRIER2_SRC_STAGE_MASK offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_SRC_ACCESS_MASK { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcAccessMask)==24, "Check VK_IMAGE_MEMORY_BARRIER2_SRC_ACCESS_MASK offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_DST_STAGE_MASK { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstStageMask)==32, "Check VK_IMAGE_MEMORY_BARRIER2_DST_STAGE_MASK offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_DST_ACCESS_MASK { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstAccessMask)==40, "Check VK_IMAGE_MEMORY_BARRIER2_DST_ACCESS_MASK offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_OLD_LAYOUT { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, oldLayout)==48, "Check VK_IMAGE_MEMORY_BARRIER2_OLD_LAYOUT offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_NEW_LAYOUT { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, newLayout)==52, "Check VK_IMAGE_MEMORY_BARRIER2_NEW_LAYOUT offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_SRC_QUEUE_FAMILY_INDEX { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcQueueFamilyIndex)==56, "Check VK_IMAGE_MEMORY_BARRIER2_SRC_QUEUE_FAMILY_INDEX offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_DST_QUEUE_FAMILY_INDEX { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstQueueFamilyIndex)==60, "Check VK_IMAGE_MEMORY_BARRIER2_DST_QUEUE_FAMILY_INDEX offset"); } }
namespace { namespace check_VK_IMAGE_MEMORY_BARRIER2_IMAGE { using lc_type=VkImageMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, image)==64, "Check VK_IMAGE_MEMORY_BARRIER2_IMAGE offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_ASPECT_MASK { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, aspectMask)==0, "Check VK_IMAGE_SUBRESOURCE_RANGE_ASPECT_MASK offset"); } }
namespace { namespace check_STORAGE_ASPECT { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, aspect)==68, "Check STORAGE_ASPECT offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_BASE_MIP_LEVEL { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, baseMipLevel)==4, "Check VK_IMAGE_SUBRESOURCE_RANGE_BASE_MIP_LEVEL offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_LEVEL_COUNT { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, levelCount)==8, "Check VK_IMAGE_SUBRESOURCE_RANGE_LEVEL_COUNT offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_BASE_ARRAY_LAYER { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, baseArrayLayer)==12, "Check VK_IMAGE_SUBRESOURCE_RANGE_BASE_ARRAY_LAYER offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_LAYER_COUNT { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, layerCount)==16, "Check VK_IMAGE_SUBRESOURCE_RANGE_LAYER_COUNT offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_IMAGE_MEMORY_BARRIER_COUNT { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, imageMemoryBarrierCount)==48, "Check VK_DEPENDENCY_INFO_IMAGE_MEMORY_BARRIER_COUNT offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_P_IMAGE_MEMORY_BARRIERS { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, pImageMemoryBarriers)==56, "Check VK_DEPENDENCY_INFO_P_IMAGE_MEMORY_BARRIERS offset"); } }
namespace { namespace check_STORAGE_LAYERS { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, layers)==56, "Check STORAGE_LAYERS offset"); } }
namespace { namespace check_TEXTURE_TARGET { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, target)==0, "Check TEXTURE_TARGET offset"); } }
namespace { namespace check_STORAGE_FMT { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, fmt)==16, "Check STORAGE_FMT offset"); } }
namespace { namespace check_STORAGE_GL_FORMAT { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, gl_format)==36, "Check STORAGE_GL_FORMAT offset"); } }
namespace { namespace check_INFO_FORMAT { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, format)==0, "Check INFO_FORMAT offset"); } }
namespace { namespace check_STORAGE_SAMPLES { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, samples)==64, "Check STORAGE_SAMPLES offset"); } }
namespace { namespace check_INFO_KIND { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, kind)==4, "Check INFO_KIND offset"); } }
namespace { namespace check_STORAGE_REST { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, rest)==72, "Check STORAGE_REST offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_S_TYPE { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_IMAGE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_EXTENT { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, extent)==28, "Check VK_IMAGE_CREATE_INFO_EXTENT offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_IMAGE_TYPE { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, imageType)==20, "Check VK_IMAGE_CREATE_INFO_IMAGE_TYPE offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_FORMAT { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, format)==24, "Check VK_IMAGE_CREATE_INFO_FORMAT offset"); } }
namespace { namespace check_VK_EXTENT3_D_WIDTH { using lc_type=VkExtent3D; static_assert(__builtin_offsetof(lc_type, width)==0, "Check VK_EXTENT3_D_WIDTH offset"); } }
namespace { namespace check_VK_EXTENT3_D_HEIGHT { using lc_type=VkExtent3D; static_assert(__builtin_offsetof(lc_type, height)==4, "Check VK_EXTENT3_D_HEIGHT offset"); } }
namespace { namespace check_VK_EXTENT3_D_DEPTH { using lc_type=VkExtent3D; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check VK_EXTENT3_D_DEPTH offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_MIP_LEVELS { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, mipLevels)==40, "Check VK_IMAGE_CREATE_INFO_MIP_LEVELS offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_ARRAY_LAYERS { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, arrayLayers)==44, "Check VK_IMAGE_CREATE_INFO_ARRAY_LAYERS offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_SAMPLES { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, samples)==48, "Check VK_IMAGE_CREATE_INFO_SAMPLES offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_TILING { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, tiling)==52, "Check VK_IMAGE_CREATE_INFO_TILING offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_INITIAL_LAYOUT { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, initialLayout)==80, "Check VK_IMAGE_CREATE_INFO_INITIAL_LAYOUT offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_FLAGS { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==16, "Check VK_IMAGE_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_VK_IMAGE_CREATE_INFO_USAGE { using lc_type=VkImageCreateInfo; static_assert(__builtin_offsetof(lc_type, usage)==56, "Check VK_IMAGE_CREATE_INFO_USAGE offset"); } }
namespace { namespace check_VK_FORMAT_PROPERTIES_OPTIMAL_TILING_FEATURES { using lc_type=VkFormatProperties; static_assert(__builtin_offsetof(lc_type, optimalTilingFeatures)==4, "Check VK_FORMAT_PROPERTIES_OPTIMAL_TILING_FEATURES offset"); } }
namespace { namespace check_STORAGE_BYTES { using lc_type=vkgl::Storage; static_assert(__builtin_offsetof(lc_type, bytes)==104, "Check STORAGE_BYTES offset"); } }
namespace { namespace check_VK_CLEAR_DEPTH_STENCIL_VALUE_DEPTH { using lc_type=VkClearDepthStencilValue; static_assert(__builtin_offsetof(lc_type, depth)==0, "Check VK_CLEAR_DEPTH_STENCIL_VALUE_DEPTH offset"); } }
namespace { namespace check_VK_CLEAR_DEPTH_STENCIL_VALUE_STENCIL { using lc_type=VkClearDepthStencilValue; static_assert(__builtin_offsetof(lc_type, stencil)==4, "Check VK_CLEAR_DEPTH_STENCIL_VALUE_STENCIL offset"); } }
namespace { namespace check_TEXTURE_BASE_LEVEL { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, base_level)==24, "Check TEXTURE_BASE_LEVEL offset"); } }
namespace { namespace check_TEXTURE_NUM_LEVELS { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, num_levels)==28, "Check TEXTURE_NUM_LEVELS offset"); } }
namespace { namespace check_TEXTURE_BASE_LAYER { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, base_layer)==32, "Check TEXTURE_BASE_LAYER offset"); } }
namespace { namespace check_TEXTURE_NUM_LAYERS { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, num_layers)==36, "Check TEXTURE_NUM_LAYERS offset"); } }
namespace { namespace check_VK_BUFFER_IMAGE_COPY_IMAGE_SUBRESOURCE { using lc_type=VkBufferImageCopy; static_assert(__builtin_offsetof(lc_type, imageSubresource)==16, "Check VK_BUFFER_IMAGE_COPY_IMAGE_SUBRESOURCE offset"); } }
namespace { namespace check_VK_BUFFER_IMAGE_COPY_IMAGE_OFFSET { using lc_type=VkBufferImageCopy; static_assert(__builtin_offsetof(lc_type, imageOffset)==32, "Check VK_BUFFER_IMAGE_COPY_IMAGE_OFFSET offset"); } }
namespace { namespace check_VK_BUFFER_IMAGE_COPY_IMAGE_EXTENT { using lc_type=VkBufferImageCopy; static_assert(__builtin_offsetof(lc_type, imageExtent)==44, "Check VK_BUFFER_IMAGE_COPY_IMAGE_EXTENT offset"); } }
namespace { namespace check_VK_BUFFER_IMAGE_COPY_BUFFER_OFFSET { using lc_type=VkBufferImageCopy; static_assert(__builtin_offsetof(lc_type, bufferOffset)==0, "Check VK_BUFFER_IMAGE_COPY_BUFFER_OFFSET offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_LAYERS_ASPECT_MASK { using lc_type=VkImageSubresourceLayers; static_assert(__builtin_offsetof(lc_type, aspectMask)==0, "Check VK_IMAGE_SUBRESOURCE_LAYERS_ASPECT_MASK offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_LAYERS_MIP_LEVEL { using lc_type=VkImageSubresourceLayers; static_assert(__builtin_offsetof(lc_type, mipLevel)==4, "Check VK_IMAGE_SUBRESOURCE_LAYERS_MIP_LEVEL offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_LAYERS_BASE_ARRAY_LAYER { using lc_type=VkImageSubresourceLayers; static_assert(__builtin_offsetof(lc_type, baseArrayLayer)==8, "Check VK_IMAGE_SUBRESOURCE_LAYERS_BASE_ARRAY_LAYER offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_LAYERS_LAYER_COUNT { using lc_type=VkImageSubresourceLayers; static_assert(__builtin_offsetof(lc_type, layerCount)==12, "Check VK_IMAGE_SUBRESOURCE_LAYERS_LAYER_COUNT offset"); } }
namespace { namespace check_VK_OFFSET3_D_X { using lc_type=VkOffset3D; static_assert(__builtin_offsetof(lc_type, x)==0, "Check VK_OFFSET3_D_X offset"); } }
namespace { namespace check_VK_OFFSET3_D_Y { using lc_type=VkOffset3D; static_assert(__builtin_offsetof(lc_type, y)==4, "Check VK_OFFSET3_D_Y offset"); } }
namespace { namespace check_VK_OFFSET3_D_Z { using lc_type=VkOffset3D; static_assert(__builtin_offsetof(lc_type, z)==8, "Check VK_OFFSET3_D_Z offset"); } }
namespace { namespace check_BACKING_BUFFER { using lc_type=vkgl::Backing; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check BACKING_BUFFER offset"); } }
namespace { namespace check_BACKING_ALLOC { using lc_type=vkgl::Backing; static_assert(__builtin_offsetof(lc_type, alloc)==8, "Check BACKING_ALLOC offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const unsigned int, vkgl::BufferObj>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_BACKING_MAPPED { using lc_type=vkgl::Backing; static_assert(__builtin_offsetof(lc_type, mapped)==16, "Check BACKING_MAPPED offset"); } }
namespace { namespace check_BACKING_SIZE { using lc_type=vkgl::Backing; static_assert(__builtin_offsetof(lc_type, size)==24, "Check BACKING_SIZE offset"); } }
namespace { namespace check_VK_BUFFER_COPY_SRC_OFFSET { using lc_type=VkBufferCopy; static_assert(__builtin_offsetof(lc_type, srcOffset)==0, "Check VK_BUFFER_COPY_SRC_OFFSET offset"); } }
namespace { namespace check_VK_BUFFER_COPY_DST_OFFSET { using lc_type=VkBufferCopy; static_assert(__builtin_offsetof(lc_type, dstOffset)==8, "Check VK_BUFFER_COPY_DST_OFFSET offset"); } }
namespace { namespace check_VK_BUFFER_COPY_SIZE { using lc_type=VkBufferCopy; static_assert(__builtin_offsetof(lc_type, size)==16, "Check VK_BUFFER_COPY_SIZE offset"); } }
namespace { namespace check_BUFFER_OBJ_BACKING { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, backing)==0, "Check BUFFER_OBJ_BACKING offset"); } }
namespace { namespace check_SAMPLER_OBJ_HANDLE { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, handle)==48, "Check SAMPLER_OBJ_HANDLE offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const unsigned int, vkgl::SamplerObj>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_VK_IMAGE_BLIT_SRC_SUBRESOURCE { using lc_type=VkImageBlit; static_assert(__builtin_offsetof(lc_type, srcSubresource)==0, "Check VK_IMAGE_BLIT_SRC_SUBRESOURCE offset"); } }
namespace { namespace check_VK_IMAGE_BLIT_SRC_OFFSETS { using lc_type=VkImageBlit; static_assert(__builtin_offsetof(lc_type, srcOffsets)==16, "Check VK_IMAGE_BLIT_SRC_OFFSETS offset"); } }
namespace { namespace check_VK_IMAGE_BLIT_DST_SUBRESOURCE { using lc_type=VkImageBlit; static_assert(__builtin_offsetof(lc_type, dstSubresource)==40, "Check VK_IMAGE_BLIT_DST_SUBRESOURCE offset"); } }
namespace { namespace check_VK_IMAGE_BLIT_DST_OFFSETS { using lc_type=VkImageBlit; static_assert(__builtin_offsetof(lc_type, dstOffsets)==56, "Check VK_IMAGE_BLIT_DST_OFFSETS offset"); } }
namespace { namespace check_TEXTURE_VIEW_FORMAT { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, view_format)==40, "Check TEXTURE_VIEW_FORMAT offset"); } }
namespace { namespace check_TEXTURE_BUFFER { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, buffer)==56, "Check TEXTURE_BUFFER offset"); } }
namespace { namespace check_TEXTURE_BUFFER_FORMAT { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, buffer_format)==60, "Check TEXTURE_BUFFER_FORMAT offset"); } }
namespace { namespace check_BUFFER_OBJ_HOST { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, host)==17, "Check BUFFER_OBJ_HOST offset"); } }
namespace { namespace check_BUFFER_OBJ_IMMUTABLE { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, immutable)==16, "Check BUFFER_OBJ_IMMUTABLE offset"); } }
namespace { namespace check_BUFFER_OBJ_MAPPED { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, mapped)==18, "Check BUFFER_OBJ_MAPPED offset"); } }
namespace { namespace check_BUFFER_OBJ_MAP_OFFSET { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, map_offset)==48, "Check BUFFER_OBJ_MAP_OFFSET offset"); } }
namespace { namespace check_BUFFER_OBJ_MAP_LENGTH { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, map_length)==56, "Check BUFFER_OBJ_MAP_LENGTH offset"); } }
namespace { namespace check_BUFFER_OBJ_STAGED { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, staged)==19, "Check BUFFER_OBJ_STAGED offset"); } }
namespace { namespace check_BUFFER_OBJ_STAGING { using lc_type=vkgl::BufferObj; static_assert(__builtin_offsetof(lc_type, staging)==24, "Check BUFFER_OBJ_STAGING offset"); } }
namespace { namespace check_SAMPLER_OBJ_MIN_FILTER { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, min_filter)==0, "Check SAMPLER_OBJ_MIN_FILTER offset"); } }
namespace { namespace check_SAMPLER_OBJ_MAG_FILTER { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, mag_filter)==4, "Check SAMPLER_OBJ_MAG_FILTER offset"); } }
namespace { namespace check_SAMPLER_OBJ_WRAP_S { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, wrap_s)==8, "Check SAMPLER_OBJ_WRAP_S offset"); } }
namespace { namespace check_SAMPLER_OBJ_WRAP_T { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, wrap_t)==12, "Check SAMPLER_OBJ_WRAP_T offset"); } }
namespace { namespace check_SAMPLER_OBJ_WRAP_R { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, wrap_r)==16, "Check SAMPLER_OBJ_WRAP_R offset"); } }
namespace { namespace check_SAMPLER_OBJ_COMPARE_MODE { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, compare_mode)==20, "Check SAMPLER_OBJ_COMPARE_MODE offset"); } }
namespace { namespace check_SAMPLER_OBJ_COMPARE_FUNC { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, compare_func)==24, "Check SAMPLER_OBJ_COMPARE_FUNC offset"); } }
namespace { namespace check_SAMPLER_OBJ_MIN_LOD { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, min_lod)==28, "Check SAMPLER_OBJ_MIN_LOD offset"); } }
namespace { namespace check_SAMPLER_OBJ_MAX_LOD { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, max_lod)==32, "Check SAMPLER_OBJ_MAX_LOD offset"); } }
namespace { namespace check_SAMPLER_OBJ_LOD_BIAS { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, lod_bias)==36, "Check SAMPLER_OBJ_LOD_BIAS offset"); } }
namespace { namespace check_SAMPLER_OBJ_ANISOTROPY { using lc_type=vkgl::SamplerObj; static_assert(__builtin_offsetof(lc_type, anisotropy)==40, "Check SAMPLER_OBJ_ANISOTROPY offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, limits)==296, "Check VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_UNIFORM_BUFFER_RANGE { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxUniformBufferRange)==24, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_UNIFORM_BUFFER_RANGE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, minUniformBufferOffsetAlignment)==320, "Check VK_PHYSICAL_DEVICE_LIMITS_MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_TEXEL_BUFFER_ELEMENTS { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxTexelBufferElements)==20, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_TEXEL_BUFFER_ELEMENTS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_IMAGE_DIMENSION2_D { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxImageDimension2D)==4, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_IMAGE_DIMENSION2_D offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_IMAGE_DIMENSION3_D { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxImageDimension3D)==8, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_IMAGE_DIMENSION3_D offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_IMAGE_ARRAY_LAYERS { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxImageArrayLayers)==16, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_IMAGE_ARRAY_LAYERS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_VERTEX_INPUT_ATTRIBUTES { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxVertexInputAttributes)==128, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_VERTEX_INPUT_ATTRIBUTES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_PER_STAGE_DESCRIPTOR_SAMPLED_IMAGES { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxPerStageDescriptorSampledImages)==80, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_PER_STAGE_DESCRIPTOR_SAMPLED_IMAGES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_VERTEX_OUTPUT_COMPONENTS { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxVertexOutputComponents)==144, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_VERTEX_OUTPUT_COMPONENTS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_FRAMEBUFFER_COLOR_SAMPLE_COUNTS { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, framebufferColorSampleCounts)==376, "Check VK_PHYSICAL_DEVICE_LIMITS_FRAMEBUFFER_COLOR_SAMPLE_COUNTS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_FRAMEBUFFER_DEPTH_SAMPLE_COUNTS { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, framebufferDepthSampleCounts)==380, "Check VK_PHYSICAL_DEVICE_LIMITS_FRAMEBUFFER_DEPTH_SAMPLE_COUNTS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_SAMPLER_ANISOTROPY { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxSamplerAnisotropy)==272, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_SAMPLER_ANISOTROPY offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<std::_Rb_tree_const_iterator<const vkgl::Storage *>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_STATS_IMAGES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, images)==0, "Check STATS_IMAGES offset"); } }
namespace { namespace check_STATS_IMAGE_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, image_bytes)==8, "Check STATS_IMAGE_BYTES offset"); } }
namespace { namespace check_STATS_BUFFERS { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, buffers)==16, "Check STATS_BUFFERS offset"); } }
namespace { namespace check_STATS_BUFFER_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, buffer_bytes)==24, "Check STATS_BUFFER_BYTES offset"); } }
namespace { namespace check_STATS_SAMPLERS { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, samplers)==32, "Check STATS_SAMPLERS offset"); } }
namespace { namespace check_STATS_STAGING_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, staging_bytes)==40, "Check STATS_STAGING_BYTES offset"); } }
namespace { namespace check_STATS_UPLOADS { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, uploads)==48, "Check STATS_UPLOADS offset"); } }
namespace { namespace check_STATS_UPLOAD_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, upload_bytes)==56, "Check STATS_UPLOAD_BYTES offset"); } }
namespace { namespace check_VK_IMAGE_VIEW_CREATE_INFO_S_TYPE { using lc_type=VkImageViewCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_IMAGE_VIEW_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_IMAGE_VIEW_CREATE_INFO_COMPONENTS { using lc_type=VkImageViewCreateInfo; static_assert(__builtin_offsetof(lc_type, components)==40, "Check VK_IMAGE_VIEW_CREATE_INFO_COMPONENTS offset"); } }
namespace { namespace check_VK_IMAGE_VIEW_CREATE_INFO_SUBRESOURCE_RANGE { using lc_type=VkImageViewCreateInfo; static_assert(__builtin_offsetof(lc_type, subresourceRange)==56, "Check VK_IMAGE_VIEW_CREATE_INFO_SUBRESOURCE_RANGE offset"); } }
namespace { namespace check_VK_IMAGE_VIEW_CREATE_INFO_IMAGE { using lc_type=VkImageViewCreateInfo; static_assert(__builtin_offsetof(lc_type, image)==24, "Check VK_IMAGE_VIEW_CREATE_INFO_IMAGE offset"); } }
namespace { namespace check_VK_IMAGE_VIEW_CREATE_INFO_VIEW_TYPE { using lc_type=VkImageViewCreateInfo; static_assert(__builtin_offsetof(lc_type, viewType)==32, "Check VK_IMAGE_VIEW_CREATE_INFO_VIEW_TYPE offset"); } }
namespace { namespace check_VK_IMAGE_VIEW_CREATE_INFO_FORMAT { using lc_type=VkImageViewCreateInfo; static_assert(__builtin_offsetof(lc_type, format)==36, "Check VK_IMAGE_VIEW_CREATE_INFO_FORMAT offset"); } }
namespace { namespace check_IMAGE_INFO_IMAGE { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, image)==0, "Check IMAGE_INFO_IMAGE offset"); } }
namespace { namespace check_IMAGE_INFO_VIEW { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, view)==8, "Check IMAGE_INFO_VIEW offset"); } }
namespace { namespace check_IMAGE_INFO_FORMAT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, format)==16, "Check IMAGE_INFO_FORMAT offset"); } }
namespace { namespace check_IMAGE_INFO_LAYOUT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, layout)==20, "Check IMAGE_INFO_LAYOUT offset"); } }
namespace { namespace check_IMAGE_INFO_WIDTH { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, width)==24, "Check IMAGE_INFO_WIDTH offset"); } }
namespace { namespace check_IMAGE_INFO_HEIGHT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, height)==28, "Check IMAGE_INFO_HEIGHT offset"); } }
namespace { namespace check_IMAGE_INFO_LEVELS { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, levels)==32, "Check IMAGE_INFO_LEVELS offset"); } }
namespace { namespace check_IMAGE_INFO_LAYERS { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, layers)==36, "Check IMAGE_INFO_LAYERS offset"); } }
namespace { namespace check_IMAGE_INFO_SAMPLES { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, samples)==40, "Check IMAGE_INFO_SAMPLES offset"); } }
namespace { namespace check_TEXTURE_BUFFER_VIEW_OF { using lc_type=vkgl::Texture; static_assert(__builtin_offsetof(lc_type, buffer_view_of)==72, "Check TEXTURE_BUFFER_VIEW_OF offset"); } }
namespace { namespace check_VK_BUFFER_VIEW_CREATE_INFO_S_TYPE { using lc_type=VkBufferViewCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_BUFFER_VIEW_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_BUFFER_VIEW_CREATE_INFO_BUFFER { using lc_type=VkBufferViewCreateInfo; static_assert(__builtin_offsetof(lc_type, buffer)==24, "Check VK_BUFFER_VIEW_CREATE_INFO_BUFFER offset"); } }
namespace { namespace check_VK_BUFFER_VIEW_CREATE_INFO_FORMAT { using lc_type=VkBufferViewCreateInfo; static_assert(__builtin_offsetof(lc_type, format)==32, "Check VK_BUFFER_VIEW_CREATE_INFO_FORMAT offset"); } }
namespace { namespace check_VK_BUFFER_VIEW_CREATE_INFO_OFFSET { using lc_type=VkBufferViewCreateInfo; static_assert(__builtin_offsetof(lc_type, offset)==40, "Check VK_BUFFER_VIEW_CREATE_INFO_OFFSET offset"); } }
namespace { namespace check_INFO_TEXEL_BYTES { using lc_type=VkFormats::Info; static_assert(__builtin_offsetof(lc_type, texel_bytes)==8, "Check INFO_TEXEL_BYTES offset"); } }
namespace { namespace check_VK_BUFFER_VIEW_CREATE_INFO_RANGE { using lc_type=VkBufferViewCreateInfo; static_assert(__builtin_offsetof(lc_type, range)==48, "Check VK_BUFFER_VIEW_CREATE_INFO_RANGE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_S_TYPE { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SAMPLER_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MAG_FILTER { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, magFilter)==20, "Check VK_SAMPLER_CREATE_INFO_MAG_FILTER offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MIN_FILTER { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, minFilter)==24, "Check VK_SAMPLER_CREATE_INFO_MIN_FILTER offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MIPMAP_MODE { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, mipmapMode)==28, "Check VK_SAMPLER_CREATE_INFO_MIPMAP_MODE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_U { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, addressModeU)==32, "Check VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_U offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_V { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, addressModeV)==36, "Check VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_V offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_W { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, addressModeW)==40, "Check VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_W offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_SAMPLER_LOD_BIAS { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxSamplerLodBias)==268, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_SAMPLER_LOD_BIAS offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MIP_LOD_BIAS { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, mipLodBias)==44, "Check VK_SAMPLER_CREATE_INFO_MIP_LOD_BIAS offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MIN_LOD { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, minLod)==64, "Check VK_SAMPLER_CREATE_INFO_MIN_LOD offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MAX_LOD { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, maxLod)==68, "Check VK_SAMPLER_CREATE_INFO_MAX_LOD offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SAMPLER_ANISOTROPY { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, samplerAnisotropy)==76, "Check VK_PHYSICAL_DEVICE_FEATURES_SAMPLER_ANISOTROPY offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ANISOTROPY_ENABLE { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, anisotropyEnable)==48, "Check VK_SAMPLER_CREATE_INFO_ANISOTROPY_ENABLE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MAX_ANISOTROPY { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, maxAnisotropy)==52, "Check VK_SAMPLER_CREATE_INFO_MAX_ANISOTROPY offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_COMPARE_ENABLE { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, compareEnable)==56, "Check VK_SAMPLER_CREATE_INFO_COMPARE_ENABLE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_COMPARE_OP { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, compareOp)==60, "Check VK_SAMPLER_CREATE_INFO_COMPARE_OP offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_BORDER_COLOR { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, borderColor)==72, "Check VK_SAMPLER_CREATE_INFO_BORDER_COLOR offset"); } }
namespace { namespace check_ATTACHMENT_VIEW { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, view)==0, "Check ATTACHMENT_VIEW offset"); } }
namespace { namespace check_ATTACHMENT_FORMAT { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, format)==8, "Check ATTACHMENT_FORMAT offset"); } }
namespace { namespace check_ATTACHMENT_WIDTH { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, width)==16, "Check ATTACHMENT_WIDTH offset"); } }
namespace { namespace check_ATTACHMENT_HEIGHT { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, height)==20, "Check ATTACHMENT_HEIGHT offset"); } }
namespace { namespace check_ATTACHMENT_SAMPLES { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, samples)==24, "Check ATTACHMENT_SAMPLES offset"); } }
namespace { namespace check_ATTACHMENT_DEPTH { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, depth)==28, "Check ATTACHMENT_DEPTH offset"); } }
namespace { namespace check_ATTACHMENT_LAYOUT { using lc_type=vkgl::Attachment; static_assert(__builtin_offsetof(lc_type, layout)==12, "Check ATTACHMENT_LAYOUT offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_S_TYPE { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_RENDERING_ATTACHMENT_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_CLEAR_VALUE { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, clearValue)==52, "Check VK_RENDERING_ATTACHMENT_INFO_CLEAR_VALUE offset"); } }
namespace { namespace check_VK_CLEAR_VALUE_COLOR { using lc_type=VkClearValue; static_assert(__builtin_offsetof(lc_type, color)==0, "Check VK_CLEAR_VALUE_COLOR offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_IMAGE_VIEW { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, imageView)==16, "Check VK_RENDERING_ATTACHMENT_INFO_IMAGE_VIEW offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_IMAGE_LAYOUT { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, imageLayout)==24, "Check VK_RENDERING_ATTACHMENT_INFO_IMAGE_LAYOUT offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_RESOLVE_MODE { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, resolveMode)==28, "Check VK_RENDERING_ATTACHMENT_INFO_RESOLVE_MODE offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_RESOLVE_IMAGE_VIEW { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, resolveImageView)==32, "Check VK_RENDERING_ATTACHMENT_INFO_RESOLVE_IMAGE_VIEW offset"); } }
namespace { namespace check_VK_RENDERING_ATTACHMENT_INFO_RESOLVE_IMAGE_LAYOUT { using lc_type=VkRenderingAttachmentInfo; static_assert(__builtin_offsetof(lc_type, resolveImageLayout)==40, "Check VK_RENDERING_ATTACHMENT_INFO_RESOLVE_IMAGE_LAYOUT offset"); } }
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
namespace { namespace check_VK_RENDERING_INFO_P_DEPTH_ATTACHMENT { using lc_type=VkRenderingInfo; static_assert(__builtin_offsetof(lc_type, pDepthAttachment)==56, "Check VK_RENDERING_INFO_P_DEPTH_ATTACHMENT offset"); } }
namespace { namespace check_VK_IMAGE_RESOLVE_SRC_SUBRESOURCE { using lc_type=VkImageResolve; static_assert(__builtin_offsetof(lc_type, srcSubresource)==0, "Check VK_IMAGE_RESOLVE_SRC_SUBRESOURCE offset"); } }
namespace { namespace check_VK_IMAGE_RESOLVE_SRC_OFFSET { using lc_type=VkImageResolve; static_assert(__builtin_offsetof(lc_type, srcOffset)==16, "Check VK_IMAGE_RESOLVE_SRC_OFFSET offset"); } }
namespace { namespace check_VK_IMAGE_RESOLVE_DST_SUBRESOURCE { using lc_type=VkImageResolve; static_assert(__builtin_offsetof(lc_type, dstSubresource)==28, "Check VK_IMAGE_RESOLVE_DST_SUBRESOURCE offset"); } }
namespace { namespace check_VK_IMAGE_RESOLVE_DST_OFFSET { using lc_type=VkImageResolve; static_assert(__builtin_offsetof(lc_type, dstOffset)==44, "Check VK_IMAGE_RESOLVE_DST_OFFSET offset"); } }
namespace { namespace check_VK_IMAGE_RESOLVE_EXTENT { using lc_type=VkImageResolve; static_assert(__builtin_offsetof(lc_type, extent)==56, "Check VK_IMAGE_RESOLVE_EXTENT offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<VkImageMemoryBarrier2>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vkgl::Chunk>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::set<const vkgl::Storage *>) == 48, "container ABI");
static_assert(sizeof(std::vector<VkImageMemoryBarrier2>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::set<const vkgl::Storage *>>::Node)==40 && sizeof(lc::TreeLayout<std::set<const vkgl::Storage *>>::Value)==8, "Rust Tree node");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<unsigned long, VkImageView_T *>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<unsigned long, VkImageView_T *>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<unsigned long, VkImageView_T *>>::Value,second)==8, "Rust Hash node");


static_assert(sizeof(VkExtent3D) == 12 && std::is_trivially_copyable<VkExtent3D>::value, "Rust value assignment");
static_assert(sizeof(VkImageSubresourceLayers) == 16 && std::is_trivially_copyable<VkImageSubresourceLayers>::value, "Rust value assignment");
static_assert(sizeof(VkImageSubresourceRange) == 20 && std::is_trivially_copyable<VkImageSubresourceRange>::value, "Rust value assignment");
static_assert(sizeof(VkOffset3D) == 12 && std::is_trivially_copyable<VkOffset3D>::value, "Rust value assignment");
static_assert(sizeof(VkRect2D) == 16 && std::is_trivially_copyable<VkRect2D>::value, "Rust value assignment");
static_assert(sizeof(vkgl::Chunk) == 48 && std::is_trivially_copyable<vkgl::Chunk>::value, "Rust value assignment");
static_assert(sizeof(vkgl::Staging) == 24 && std::is_trivially_copyable<vkgl::Staging>::value, "Rust value assignment");

static_assert(sizeof(vkgl::Chunk) == 48, "Rust construction layout");
static_assert(sizeof(vkgl::Stats) == 64, "Rust construction layout");

static_assert(sizeof(vkgl::Texture)==136 && sizeof(vkgl::BufferObj)==64 &&
    sizeof(vkgl::SamplerObj)==56 && sizeof(vkgl::Chunk)==48 &&
    sizeof(VkImageMemoryBarrier2)==96 && sizeof(VkImageLayout)==4);

static_assert(sizeof(vkgl::Storage)==112 && sizeof(vkgl::Backing)==32 && sizeof(VkFormats::Info)==20,"Vulkan texture storage");
