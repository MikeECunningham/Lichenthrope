// Vulkan SDK layout checks for the Rust denoiser.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
#include <volk.h>
#include <vk_mem_alloc.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_nrd.h>
#include <cstddef>

static_assert(sizeof(VkNrd::Frame)==328 && offsetof(VkNrd::Frame,gi_sh0_in)==296, "VkNrd::Frame layout");

static_assert(sizeof(VmaAllocationCreateInfo) == 48 && offsetof(VmaAllocationCreateInfo, flags) == 0 && offsetof(VmaAllocationCreateInfo, usage) == 4);
static_assert(sizeof(VmaAllocationInfo) == 56 && offsetof(VmaAllocationInfo, size) == 24 && offsetof(VmaAllocationInfo, pMappedData) == 32);
static_assert(VMA_MEMORY_USAGE_AUTO == 7 && VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE == 8);
static_assert(VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT == 1024 && VMA_ALLOCATION_CREATE_MAPPED_BIT == 4);
