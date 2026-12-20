// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_backend.
// Game logic lives in ../src/graphics/vulkan/vk_backend.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vk_backend.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: The Vulkan 1.3 renderer's core: see vk_backend.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include <volk.h>
#include <type_traits>
#define CHECK_VOLK_SLOT(name) static_assert(std::is_same<decltype(name), PFN_##name>::value && sizeof(name) == 8 && alignof(decltype(name)) == 8, "Volk slot " #name)
CHECK_VOLK_SLOT(vkAcquireNextImageKHR);
CHECK_VOLK_SLOT(vkAllocateCommandBuffers);
CHECK_VOLK_SLOT(vkAllocateDescriptorSets);
CHECK_VOLK_SLOT(vkBeginCommandBuffer);
CHECK_VOLK_SLOT(vkCmdBeginDebugUtilsLabelEXT);
CHECK_VOLK_SLOT(vkCmdBeginQuery);
CHECK_VOLK_SLOT(vkCmdBeginRendering);
CHECK_VOLK_SLOT(vkCmdBindDescriptorSets);
CHECK_VOLK_SLOT(vkCmdBindIndexBuffer);
CHECK_VOLK_SLOT(vkCmdBindPipeline);
CHECK_VOLK_SLOT(vkCmdBindVertexBuffers2);
CHECK_VOLK_SLOT(vkCmdBlitImage);
CHECK_VOLK_SLOT(vkCmdBuildAccelerationStructuresKHR);
CHECK_VOLK_SLOT(vkCmdClearAttachments);
CHECK_VOLK_SLOT(vkCmdClearColorImage);
CHECK_VOLK_SLOT(vkCmdClearDepthStencilImage);
CHECK_VOLK_SLOT(vkCmdCopyAccelerationStructureKHR);
CHECK_VOLK_SLOT(vkCmdCopyBuffer);
CHECK_VOLK_SLOT(vkCmdCopyBufferToImage);
CHECK_VOLK_SLOT(vkCmdDispatch);
CHECK_VOLK_SLOT(vkCmdDraw);
CHECK_VOLK_SLOT(vkCmdDrawIndexed);
CHECK_VOLK_SLOT(vkCmdEndDebugUtilsLabelEXT);
CHECK_VOLK_SLOT(vkCmdEndQuery);
CHECK_VOLK_SLOT(vkCmdEndRendering);
CHECK_VOLK_SLOT(vkCmdInsertDebugUtilsLabelEXT);
CHECK_VOLK_SLOT(vkCmdPipelineBarrier2);
CHECK_VOLK_SLOT(vkCmdPushConstants);
CHECK_VOLK_SLOT(vkCmdPushDescriptorSetKHR);
CHECK_VOLK_SLOT(vkCmdResetQueryPool);
CHECK_VOLK_SLOT(vkCmdResolveImage);
CHECK_VOLK_SLOT(vkCmdSetCullMode);
CHECK_VOLK_SLOT(vkCmdSetDepthBias);
CHECK_VOLK_SLOT(vkCmdSetDepthBiasEnable);
CHECK_VOLK_SLOT(vkCmdSetDepthCompareOp);
CHECK_VOLK_SLOT(vkCmdSetDepthTestEnable);
CHECK_VOLK_SLOT(vkCmdSetDepthWriteEnable);
CHECK_VOLK_SLOT(vkCmdSetFrontFace);
CHECK_VOLK_SLOT(vkCmdSetLineWidth);
CHECK_VOLK_SLOT(vkCmdSetPrimitiveRestartEnable);
CHECK_VOLK_SLOT(vkCmdSetPrimitiveTopology);
CHECK_VOLK_SLOT(vkCmdSetScissor);
CHECK_VOLK_SLOT(vkCmdSetViewport);
CHECK_VOLK_SLOT(vkCmdWriteAccelerationStructuresPropertiesKHR);
CHECK_VOLK_SLOT(vkCmdWriteTimestamp2);
CHECK_VOLK_SLOT(vkCreateAccelerationStructureKHR);
CHECK_VOLK_SLOT(vkCreateBufferView);
CHECK_VOLK_SLOT(vkCreateCommandPool);
CHECK_VOLK_SLOT(vkCreateComputePipelines);
CHECK_VOLK_SLOT(vkCreateDebugUtilsMessengerEXT);
CHECK_VOLK_SLOT(vkCreateDescriptorPool);
CHECK_VOLK_SLOT(vkCreateDescriptorSetLayout);
CHECK_VOLK_SLOT(vkCreateDevice);
CHECK_VOLK_SLOT(vkCreateGraphicsPipelines);
CHECK_VOLK_SLOT(vkCreateImageView);
CHECK_VOLK_SLOT(vkCreateInstance);
CHECK_VOLK_SLOT(vkCreatePipelineCache);
CHECK_VOLK_SLOT(vkCreatePipelineLayout);
CHECK_VOLK_SLOT(vkCreateQueryPool);
CHECK_VOLK_SLOT(vkCreateSampler);
CHECK_VOLK_SLOT(vkCreateSemaphore);
CHECK_VOLK_SLOT(vkCreateShaderModule);
CHECK_VOLK_SLOT(vkCreateSwapchainKHR);
CHECK_VOLK_SLOT(vkDestroyAccelerationStructureKHR);
CHECK_VOLK_SLOT(vkDestroyBufferView);
CHECK_VOLK_SLOT(vkDestroyCommandPool);
CHECK_VOLK_SLOT(vkDestroyDebugUtilsMessengerEXT);
CHECK_VOLK_SLOT(vkDestroyDescriptorPool);
CHECK_VOLK_SLOT(vkDestroyDescriptorSetLayout);
CHECK_VOLK_SLOT(vkDestroyDevice);
CHECK_VOLK_SLOT(vkDestroyImageView);
CHECK_VOLK_SLOT(vkDestroyInstance);
CHECK_VOLK_SLOT(vkDestroyPipeline);
CHECK_VOLK_SLOT(vkDestroyPipelineCache);
CHECK_VOLK_SLOT(vkDestroyPipelineLayout);
CHECK_VOLK_SLOT(vkDestroyQueryPool);
CHECK_VOLK_SLOT(vkDestroySampler);
CHECK_VOLK_SLOT(vkDestroySemaphore);
CHECK_VOLK_SLOT(vkDestroyShaderModule);
CHECK_VOLK_SLOT(vkDestroySurfaceKHR);
CHECK_VOLK_SLOT(vkDestroySwapchainKHR);
CHECK_VOLK_SLOT(vkDeviceWaitIdle);
CHECK_VOLK_SLOT(vkEndCommandBuffer);
CHECK_VOLK_SLOT(vkEnumerateDeviceExtensionProperties);
CHECK_VOLK_SLOT(vkEnumerateInstanceExtensionProperties);
CHECK_VOLK_SLOT(vkEnumerateInstanceLayerProperties);
CHECK_VOLK_SLOT(vkEnumerateInstanceVersion);
CHECK_VOLK_SLOT(vkEnumeratePhysicalDevices);
CHECK_VOLK_SLOT(vkGetAccelerationStructureBuildSizesKHR);
CHECK_VOLK_SLOT(vkGetAccelerationStructureDeviceAddressKHR);
CHECK_VOLK_SLOT(vkGetBufferDeviceAddress);
CHECK_VOLK_SLOT(vkGetDeviceQueue);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceFeatures);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceFeatures2);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceFormatProperties);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceProperties);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceProperties2);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceQueueFamilyProperties);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceSurfaceCapabilitiesKHR);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceSurfaceFormatsKHR);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceSurfacePresentModesKHR);
CHECK_VOLK_SLOT(vkGetPhysicalDeviceSurfaceSupportKHR);
CHECK_VOLK_SLOT(vkGetPipelineCacheData);
CHECK_VOLK_SLOT(vkGetQueryPoolResults);
CHECK_VOLK_SLOT(vkGetSemaphoreCounterValue);
CHECK_VOLK_SLOT(vkGetSwapchainImagesKHR);
CHECK_VOLK_SLOT(vkQueuePresentKHR);
CHECK_VOLK_SLOT(vkQueueSubmit2);
CHECK_VOLK_SLOT(vkResetCommandPool);
CHECK_VOLK_SLOT(vkUpdateDescriptorSets);
CHECK_VOLK_SLOT(vkWaitForPresentKHR);
CHECK_VOLK_SLOT(vkWaitSemaphores);
#undef CHECK_VOLK_SLOT
#include <vk_mem_alloc.h>

#include "vk_backend.h"
#include "vk_ngx.h"

#include <Logging/logdata.h>
#include <Internal/config.h>
#include <Internal/error.h>

#include <SDL.h>
#include <SDL_vulkan.h>

#include <algorithm>
#include <atomic>
#include <chrono>
#include <cstring>
#include <sstream>
#include <deque>
#include <functional>
#include <vector>

namespace VkBackend {
namespace {

const int kFramesInFlight = 2;

struct Frame {
    VkCommandPool pool = VK_NULL_HANDLE;
    std::vector<VkCommandBuffer> spare;     // made in the pool, free again after its reset
    size_t used = 0;                        // spare[0, used) recorded in this frame
    uint64_t last_serial = 0;               // the frame's last submit: the pool is reset once it's done
    VkSemaphore acquired = VK_NULL_HANDLE;  // its swapchain image may be written
};

struct Deferred {
    uint64_t serial;  // destroyed once the GPU has finished this submit
    std::function<void()> destroy;
};

struct State {
    SDL_Window* window = NULL;
    bool ready = false;
    VkInstance instance = VK_NULL_HANDLE;
    VkDebugUtilsMessengerEXT messenger = VK_NULL_HANDLE;
    bool labels = false;  // VK_EXT_debug_utils enabled: labels for capture tools
    std::function<void()> on_fatal;
    // Vsync pacing (VK_KHR_present_id + VK_KHR_present_wait): each present waits until the
    // frame before it is on screen, as GL's swap blocks. Without it the GPU was held back
    // only by the display handing images back in bursts: a run of fast frames, then a
    // long one, every 7-9 frames
    bool present_wait = false;
    // Overgrowth Online (RT): acceleration structures and ray queries enabled (the device
    // has them, with buffer device addresses)
    bool ray_query = false;
    bool rt_position_fetch = false;  // (Overgrowth Online RT: a hit's triangle read from its BLAS: reflections)
    bool memory_budget = false;  // VK_EXT_memory_budget is enabled on this device
    uint64_t present_id = 0;
    uint64_t swapchain_first_id = 1;  // (the first id presented on the current swapchain)
    FrameDiag diag, last_diag;
    VkSurfaceKHR surface = VK_NULL_HANDLE;
    VkPhysicalDevice physical = VK_NULL_HANDLE;
    VkPhysicalDeviceProperties properties = {};
    uint32_t queue_family = 0;
    uint32_t timestamp_bits = 0;  // the queue's timestampValidBits
    VkDevice device = VK_NULL_HANDLE;
    VkQueue queue = VK_NULL_HANDLE;
    VmaAllocator allocator = VK_NULL_HANDLE;

    VkSwapchainKHR swapchain = VK_NULL_HANDLE;
    VkExtent2D extent = {0, 0};
    std::vector<VkImage> images;
    std::vector<VkSemaphore> rendered;  // per swapchain image: its commands are done, the present may read it
    bool vsync = true;
    bool swapchain_stale = false;  // made again before the next present
    int drawable[2] = {0, 0};      // the window's size it was made for

    Frame frames[kFramesInFlight];
    int frame_index = 0;
    VkCommandBuffer cmd = VK_NULL_HANDLE;  // being recorded (from the frame's pool)
    bool recorded = false;                 // anything recorded into it (Commands() was asked)
    VkPhysicalDeviceFeatures features = {};  // enabled
    uint32_t max_push_descriptors = 0;
    VkResolveModeFlags depth_resolve_modes = VK_RESOLVE_MODE_SAMPLE_ZERO_BIT;
    // Every submit signals the next value of the timeline: the "serial" that the
    // commands being recorded will finish with is submitted + 1
    VkSemaphore timeline = VK_NULL_HANDLE;
    uint64_t submitted = 0;
    uint64_t completed = 0;  // (cached)
    std::deque<Deferred> deferred;
    std::vector<std::function<void()>> before_submit;
    std::vector<std::function<void()>> before_shutdown;
    std::vector<std::function<void()>> frame_begin;
    std::function<void()> before_transfer;  // (the passes: end the one being drawn)
    uint64_t presented = 0;
    std::string description;
};

static_assert(sizeof(State)==1704 && sizeof(Frame)==56 && sizeof(Deferred)==40,"Vulkan owner layout");

// The renderer gives up: the next start is OpenGL's (OnFatal), then the game ends
  // LoadVulkan: -1 not tried, 0 failed, 1 loaded
static_assert(sizeof(std::atomic<int>)==4, "Check validation_problems storage");

#define VK_CHECK(call)                                                                       \
    do {                                                                                     \
        VkResult vk_check_result = (call);                                                   \
        if (vk_check_result != VK_SUCCESS) {                                                 \
            LOGE << "Vulkan: " #call ": " << ResultString(vk_check_result) << " (" << (int)vk_check_result << ")" << std::endl; \
            return false;                                                                    \
        }                                                                                    \
    } while (0)

// Drivers pack their versions differently (NVIDIA 10.8.8.6 bits, Intel on Windows 18.14)

// A device with Vulkan 1.3, dynamic rendering, synchronization2, a swapchain and a
// queue that draws and presents; discrete GPUs first

// (Again, after a resize, a vsync change, fullscreen or alt-tab.) A minimised window
// has no swapchain until it has a size again

// A new command buffer from the frame's pool, recording

// Waits until the GPU is done with the last frame that used this slot, then opens
// a command buffer from its pool

// Ends the command buffer being recorded and submits it as the next serial, with the
// swapchain's semaphores when it presents

}  // namespace

struct DeviceLocalBudget {
    uint64_t available = 0;
    uint64_t budget = 0;
    uint64_t allocated = 0;
};

}  // namespace VkBackend

namespace { namespace check_STATE_ON_FATAL { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, on_fatal)==40, "Check STATE_ON_FATAL offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_DRIVER_VERSION { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, driverVersion)==4, "Check VK_PHYSICAL_DEVICE_PROPERTIES_DRIVER_VERSION offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_VENDOR_ID { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, vendorID)==8, "Check VK_PHYSICAL_DEVICE_PROPERTIES_VENDOR_ID offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT_P_MESSAGE_ID_NAME { using lc_type=VkDebugUtilsMessengerCallbackDataEXT; static_assert(__builtin_offsetof(lc_type, pMessageIdName)==24, "Check VK_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT_P_MESSAGE_ID_NAME offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT_P_MESSAGE { using lc_type=VkDebugUtilsMessengerCallbackDataEXT; static_assert(__builtin_offsetof(lc_type, pMessage)==40, "Check VK_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT_P_MESSAGE offset"); } }
namespace { namespace check_VK_EXTENSION_PROPERTIES_EXTENSION_NAME { using lc_type=VkExtensionProperties; static_assert(__builtin_offsetof(lc_type, extensionName)==0, "Check VK_EXTENSION_PROPERTIES_EXTENSION_NAME offset"); } }
namespace { namespace check_STATE_WINDOW { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, window)==0, "Check STATE_WINDOW offset"); } }
namespace { namespace check_VK_LAYER_PROPERTIES_LAYER_NAME { using lc_type=VkLayerProperties; static_assert(__builtin_offsetof(lc_type, layerName)==0, "Check VK_LAYER_PROPERTIES_LAYER_NAME offset"); } }
namespace { namespace check_STATE_LABELS { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, labels)==32, "Check STATE_LABELS offset"); } }
namespace { namespace check_VK_APPLICATION_INFO_S_TYPE { using lc_type=VkApplicationInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_APPLICATION_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_APPLICATION_INFO_P_APPLICATION_NAME { using lc_type=VkApplicationInfo; static_assert(__builtin_offsetof(lc_type, pApplicationName)==16, "Check VK_APPLICATION_INFO_P_APPLICATION_NAME offset"); } }
namespace { namespace check_VK_APPLICATION_INFO_APPLICATION_VERSION { using lc_type=VkApplicationInfo; static_assert(__builtin_offsetof(lc_type, applicationVersion)==24, "Check VK_APPLICATION_INFO_APPLICATION_VERSION offset"); } }
namespace { namespace check_VK_APPLICATION_INFO_P_ENGINE_NAME { using lc_type=VkApplicationInfo; static_assert(__builtin_offsetof(lc_type, pEngineName)==32, "Check VK_APPLICATION_INFO_P_ENGINE_NAME offset"); } }
namespace { namespace check_VK_APPLICATION_INFO_ENGINE_VERSION { using lc_type=VkApplicationInfo; static_assert(__builtin_offsetof(lc_type, engineVersion)==40, "Check VK_APPLICATION_INFO_ENGINE_VERSION offset"); } }
namespace { namespace check_VK_APPLICATION_INFO_API_VERSION { using lc_type=VkApplicationInfo; static_assert(__builtin_offsetof(lc_type, apiVersion)==44, "Check VK_APPLICATION_INFO_API_VERSION offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_S_TYPE { using lc_type=VkDebugUtilsMessengerCreateInfoEXT; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_S_TYPE offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_MESSAGE_SEVERITY { using lc_type=VkDebugUtilsMessengerCreateInfoEXT; static_assert(__builtin_offsetof(lc_type, messageSeverity)==20, "Check VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_MESSAGE_SEVERITY offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_MESSAGE_TYPE { using lc_type=VkDebugUtilsMessengerCreateInfoEXT; static_assert(__builtin_offsetof(lc_type, messageType)==24, "Check VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_MESSAGE_TYPE offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_PFN_USER_CALLBACK { using lc_type=VkDebugUtilsMessengerCreateInfoEXT; static_assert(__builtin_offsetof(lc_type, pfnUserCallback)==32, "Check VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_PFN_USER_CALLBACK offset"); } }
namespace { namespace check_VK_VALIDATION_FEATURES_EXT_S_TYPE { using lc_type=VkValidationFeaturesEXT; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_VALIDATION_FEATURES_EXT_S_TYPE offset"); } }
namespace { namespace check_VK_VALIDATION_FEATURES_EXT_ENABLED_VALIDATION_FEATURE_COUNT { using lc_type=VkValidationFeaturesEXT; static_assert(__builtin_offsetof(lc_type, enabledValidationFeatureCount)==16, "Check VK_VALIDATION_FEATURES_EXT_ENABLED_VALIDATION_FEATURE_COUNT offset"); } }
namespace { namespace check_VK_VALIDATION_FEATURES_EXT_P_ENABLED_VALIDATION_FEATURES { using lc_type=VkValidationFeaturesEXT; static_assert(__builtin_offsetof(lc_type, pEnabledValidationFeatures)==24, "Check VK_VALIDATION_FEATURES_EXT_P_ENABLED_VALIDATION_FEATURES offset"); } }
namespace { namespace check_VK_VALIDATION_FEATURES_EXT_DISABLED_VALIDATION_FEATURE_COUNT { using lc_type=VkValidationFeaturesEXT; static_assert(__builtin_offsetof(lc_type, disabledValidationFeatureCount)==32, "Check VK_VALIDATION_FEATURES_EXT_DISABLED_VALIDATION_FEATURE_COUNT offset"); } }
namespace { namespace check_VK_VALIDATION_FEATURES_EXT_P_DISABLED_VALIDATION_FEATURES { using lc_type=VkValidationFeaturesEXT; static_assert(__builtin_offsetof(lc_type, pDisabledValidationFeatures)==40, "Check VK_VALIDATION_FEATURES_EXT_P_DISABLED_VALIDATION_FEATURES offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_S_TYPE { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_INSTANCE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_P_APPLICATION_INFO { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, pApplicationInfo)==24, "Check VK_INSTANCE_CREATE_INFO_P_APPLICATION_INFO offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_ENABLED_EXTENSION_COUNT { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, enabledExtensionCount)==48, "Check VK_INSTANCE_CREATE_INFO_ENABLED_EXTENSION_COUNT offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_PP_ENABLED_EXTENSION_NAMES { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, ppEnabledExtensionNames)==56, "Check VK_INSTANCE_CREATE_INFO_PP_ENABLED_EXTENSION_NAMES offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_ENABLED_LAYER_COUNT { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, enabledLayerCount)==32, "Check VK_INSTANCE_CREATE_INFO_ENABLED_LAYER_COUNT offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_PP_ENABLED_LAYER_NAMES { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, ppEnabledLayerNames)==40, "Check VK_INSTANCE_CREATE_INFO_PP_ENABLED_LAYER_NAMES offset"); } }
namespace { namespace check_VK_INSTANCE_CREATE_INFO_P_NEXT { using lc_type=VkInstanceCreateInfo; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_INSTANCE_CREATE_INFO_P_NEXT offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_P_NEXT { using lc_type=VkDebugUtilsMessengerCreateInfoEXT; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT_P_NEXT offset"); } }
namespace { namespace check_STATE_INSTANCE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, instance)==16, "Check STATE_INSTANCE offset"); } }
namespace { namespace check_STATE_MESSENGER { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, messenger)==24, "Check STATE_MESSENGER offset"); } }
namespace { namespace check_STATE_SURFACE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, surface)==144, "Check STATE_SURFACE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_API_VERSION { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, apiVersion)==0, "Check VK_PHYSICAL_DEVICE_PROPERTIES_API_VERSION offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_S_TYPE { using lc_type=VkPhysicalDeviceVulkan13Features; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES2_S_TYPE { using lc_type=VkPhysicalDeviceFeatures2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_FEATURES2_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES2_FEATURES { using lc_type=VkPhysicalDeviceFeatures2; static_assert(__builtin_offsetof(lc_type, features)==16, "Check VK_PHYSICAL_DEVICE_FEATURES2_FEATURES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES2_P_NEXT { using lc_type=VkPhysicalDeviceFeatures2; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_FEATURES2_P_NEXT offset"); } }
namespace { namespace check_VK_QUEUE_FAMILY_PROPERTIES_QUEUE_FLAGS { using lc_type=VkQueueFamilyProperties; static_assert(__builtin_offsetof(lc_type, queueFlags)==0, "Check VK_QUEUE_FAMILY_PROPERTIES_QUEUE_FLAGS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_DYNAMIC_RENDERING { using lc_type=VkPhysicalDeviceVulkan13Features; static_assert(__builtin_offsetof(lc_type, dynamicRendering)==64, "Check VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_DYNAMIC_RENDERING offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_SYNCHRONIZATION2 { using lc_type=VkPhysicalDeviceVulkan13Features; static_assert(__builtin_offsetof(lc_type, synchronization2)==52, "Check VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_SYNCHRONIZATION2 offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_DEVICE_NAME { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, deviceName)==20, "Check VK_PHYSICAL_DEVICE_PROPERTIES_DEVICE_NAME offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_DEVICE_TYPE { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, deviceType)==16, "Check VK_PHYSICAL_DEVICE_PROPERTIES_DEVICE_TYPE offset"); } }
namespace { namespace check_STATE_PHYSICAL { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, physical)==152, "Check STATE_PHYSICAL offset"); } }
namespace { namespace check_STATE_PROPERTIES { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, properties)==160, "Check STATE_PROPERTIES offset"); } }
namespace { namespace check_STATE_QUEUE_FAMILY { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, queue_family)==984, "Check STATE_QUEUE_FAMILY offset"); } }
namespace { namespace check_VK_QUEUE_FAMILY_PROPERTIES_TIMESTAMP_VALID_BITS { using lc_type=VkQueueFamilyProperties; static_assert(__builtin_offsetof(lc_type, timestampValidBits)==8, "Check VK_QUEUE_FAMILY_PROPERTIES_TIMESTAMP_VALID_BITS offset"); } }
namespace { namespace check_STATE_TIMESTAMP_BITS { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, timestamp_bits)==988, "Check STATE_TIMESTAMP_BITS offset"); } }
namespace { namespace check_STATE_DESCRIPTION { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, description)==1672, "Check STATE_DESCRIPTION offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SAMPLER_ANISOTROPY { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, samplerAnisotropy)==76, "Check VK_PHYSICAL_DEVICE_FEATURES_SAMPLER_ANISOTROPY offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_TEXTURE_COMPRESSION_BC { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, textureCompressionBC)==88, "Check VK_PHYSICAL_DEVICE_FEATURES_TEXTURE_COMPRESSION_BC offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_IMAGE_CUBE_ARRAY { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, imageCubeArray)==8, "Check VK_PHYSICAL_DEVICE_FEATURES_IMAGE_CUBE_ARRAY offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_INDEPENDENT_BLEND { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, independentBlend)==12, "Check VK_PHYSICAL_DEVICE_FEATURES_INDEPENDENT_BLEND offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_FILL_MODE_NON_SOLID { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, fillModeNonSolid)==52, "Check VK_PHYSICAL_DEVICE_FEATURES_FILL_MODE_NON_SOLID offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_WIDE_LINES { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, wideLines)==60, "Check VK_PHYSICAL_DEVICE_FEATURES_WIDE_LINES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_LARGE_POINTS { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, largePoints)==64, "Check VK_PHYSICAL_DEVICE_FEATURES_LARGE_POINTS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_DEPTH_CLAMP { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, depthClamp)==44, "Check VK_PHYSICAL_DEVICE_FEATURES_DEPTH_CLAMP offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_DEPTH_BIAS_CLAMP { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, depthBiasClamp)==48, "Check VK_PHYSICAL_DEVICE_FEATURES_DEPTH_BIAS_CLAMP offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SAMPLE_RATE_SHADING { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, sampleRateShading)==24, "Check VK_PHYSICAL_DEVICE_FEATURES_SAMPLE_RATE_SHADING offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SHADER_CLIP_DISTANCE { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, shaderClipDistance)==148, "Check VK_PHYSICAL_DEVICE_FEATURES_SHADER_CLIP_DISTANCE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_OCCLUSION_QUERY_PRECISE { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, occlusionQueryPrecise)==92, "Check VK_PHYSICAL_DEVICE_FEATURES_OCCLUSION_QUERY_PRECISE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_MULTI_DRAW_INDIRECT { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, multiDrawIndirect)==36, "Check VK_PHYSICAL_DEVICE_FEATURES_MULTI_DRAW_INDIRECT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_DRAW_INDIRECT_FIRST_INSTANCE { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, drawIndirectFirstInstance)==40, "Check VK_PHYSICAL_DEVICE_FEATURES_DRAW_INDIRECT_FIRST_INSTANCE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_GEOMETRY_SHADER { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, geometryShader)==16, "Check VK_PHYSICAL_DEVICE_FEATURES_GEOMETRY_SHADER offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SHADER_INT16 { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, shaderInt16)==164, "Check VK_PHYSICAL_DEVICE_FEATURES_SHADER_INT16 offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SHADER_STORAGE_IMAGE_READ_WITHOUT_FORMAT { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, shaderStorageImageReadWithoutFormat)==124, "Check VK_PHYSICAL_DEVICE_FEATURES_SHADER_STORAGE_IMAGE_READ_WITHOUT_FORMAT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_FEATURES_SHADER_STORAGE_IMAGE_WRITE_WITHOUT_FORMAT { using lc_type=VkPhysicalDeviceFeatures; static_assert(__builtin_offsetof(lc_type, shaderStorageImageWriteWithoutFormat)==128, "Check VK_PHYSICAL_DEVICE_FEATURES_SHADER_STORAGE_IMAGE_WRITE_WITHOUT_FORMAT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_S_TYPE { using lc_type=VkPhysicalDeviceVulkan11Features; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_S_TYPE { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_P_NEXT { using lc_type=VkPhysicalDeviceVulkan11Features; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_P_NEXT { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_SUBGROUP_SIZE_CONTROL { using lc_type=VkPhysicalDeviceVulkan13Features; static_assert(__builtin_offsetof(lc_type, subgroupSizeControl)==44, "Check VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_SUBGROUP_SIZE_CONTROL offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_COMPUTE_FULL_SUBGROUPS { using lc_type=VkPhysicalDeviceVulkan13Features; static_assert(__builtin_offsetof(lc_type, computeFullSubgroups)==48, "Check VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_COMPUTE_FULL_SUBGROUPS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_TIMELINE_SEMAPHORE { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, timelineSemaphore)==164, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_TIMELINE_SEMAPHORE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_HOST_QUERY_RESET { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, hostQueryReset)==160, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_HOST_QUERY_RESET offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_BUFFER_DEVICE_ADDRESS { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, bufferDeviceAddress)==168, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_BUFFER_DEVICE_ADDRESS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_FLOAT16 { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, shaderFloat16)==44, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_FLOAT16 offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, shaderStorageBufferArrayNonUniformIndexing)==76, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_SAMPLED_IMAGE_ARRAY_NON_UNIFORM_INDEXING { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, shaderSampledImageArrayNonUniformIndexing)==72, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_SAMPLED_IMAGE_ARRAY_NON_UNIFORM_INDEXING offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_STORAGE_IMAGE_ARRAY_NON_UNIFORM_INDEXING { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, shaderStorageImageArrayNonUniformIndexing)==80, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_SHADER_STORAGE_IMAGE_ARRAY_NON_UNIFORM_INDEXING offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_SHADER_DRAW_PARAMETERS { using lc_type=VkPhysicalDeviceVulkan11Features; static_assert(__builtin_offsetof(lc_type, shaderDrawParameters)==60, "Check VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_SHADER_DRAW_PARAMETERS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_STORAGE_BUFFER16_BIT_ACCESS { using lc_type=VkPhysicalDeviceVulkan11Features; static_assert(__builtin_offsetof(lc_type, storageBuffer16BitAccess)==16, "Check VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_STORAGE_BUFFER16_BIT_ACCESS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_UNIFORM_AND_STORAGE_BUFFER16_BIT_ACCESS { using lc_type=VkPhysicalDeviceVulkan11Features; static_assert(__builtin_offsetof(lc_type, uniformAndStorageBuffer16BitAccess)==20, "Check VK_PHYSICAL_DEVICE_VULKAN11_FEATURES_UNIFORM_AND_STORAGE_BUFFER16_BIT_ACCESS offset"); } }
namespace { namespace check_STATE_FEATURES { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, features)==1228, "Check STATE_FEATURES offset"); } }
namespace { namespace check_STATE_MEMORY_BUDGET { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, memory_budget)==75, "Check STATE_MEMORY_BUDGET offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR_S_TYPE { using lc_type=VkPhysicalDevicePresentIdFeaturesKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR_S_TYPE { using lc_type=VkPhysicalDevicePresentWaitFeaturesKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR_P_NEXT { using lc_type=VkPhysicalDevicePresentIdFeaturesKHR; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR_PRESENT_ID { using lc_type=VkPhysicalDevicePresentIdFeaturesKHR; static_assert(__builtin_offsetof(lc_type, presentId)==16, "Check VK_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR_PRESENT_ID offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR_PRESENT_WAIT { using lc_type=VkPhysicalDevicePresentWaitFeaturesKHR; static_assert(__builtin_offsetof(lc_type, presentWait)==16, "Check VK_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR_PRESENT_WAIT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_P_NEXT { using lc_type=VkPhysicalDeviceVulkan13Features; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_VULKAN13_FEATURES_P_NEXT offset"); } }
namespace { namespace check_STATE_PRESENT_WAIT { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, present_wait)==72, "Check STATE_PRESENT_WAIT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR_S_TYPE { using lc_type=VkPhysicalDeviceAccelerationStructureFeaturesKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR_S_TYPE { using lc_type=VkPhysicalDeviceRayQueryFeaturesKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR_S_TYPE { using lc_type=VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_RUNTIME_DESCRIPTOR_ARRAY { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, runtimeDescriptorArray)==132, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_RUNTIME_DESCRIPTOR_ARRAY offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_DESCRIPTOR_BINDING_PARTIALLY_BOUND { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, descriptorBindingPartiallyBound)==124, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_DESCRIPTOR_BINDING_PARTIALLY_BOUND offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_DESCRIPTOR_BINDING_SAMPLED_IMAGE_UPDATE_AFTER_BIND { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, descriptorBindingSampledImageUpdateAfterBind)==100, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_DESCRIPTOR_BINDING_SAMPLED_IMAGE_UPDATE_AFTER_BIND offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING { using lc_type=VkPhysicalDeviceVulkan12Features; static_assert(__builtin_offsetof(lc_type, descriptorBindingUpdateUnusedWhilePending)==120, "Check VK_PHYSICAL_DEVICE_VULKAN12_FEATURES_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR_P_NEXT { using lc_type=VkPhysicalDeviceAccelerationStructureFeaturesKHR; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR_P_NEXT { using lc_type=VkPhysicalDeviceRayQueryFeaturesKHR; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR_RAY_TRACING_POSITION_FETCH { using lc_type=VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR; static_assert(__builtin_offsetof(lc_type, rayTracingPositionFetch)==16, "Check VK_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR_RAY_TRACING_POSITION_FETCH offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR_ACCELERATION_STRUCTURE { using lc_type=VkPhysicalDeviceAccelerationStructureFeaturesKHR; static_assert(__builtin_offsetof(lc_type, accelerationStructure)==16, "Check VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR_ACCELERATION_STRUCTURE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR_RAY_QUERY { using lc_type=VkPhysicalDeviceRayQueryFeaturesKHR; static_assert(__builtin_offsetof(lc_type, rayQuery)==16, "Check VK_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR_RAY_QUERY offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR_P_NEXT { using lc_type=VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR_P_NEXT offset"); } }
namespace { namespace check_STATE_RT_POSITION_FETCH { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, rt_position_fetch)==74, "Check STATE_RT_POSITION_FETCH offset"); } }
namespace { namespace check_STATE_RAY_QUERY { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, ray_query)==73, "Check STATE_RAY_QUERY offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES_S_TYPE { using lc_type=VkPhysicalDevicePushDescriptorProperties; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES_S_TYPE { using lc_type=VkPhysicalDeviceDepthStencilResolveProperties; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES_P_NEXT { using lc_type=VkPhysicalDevicePushDescriptorProperties; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES2_S_TYPE { using lc_type=VkPhysicalDeviceProperties2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_PROPERTIES2_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES2_PROPERTIES { using lc_type=VkPhysicalDeviceProperties2; static_assert(__builtin_offsetof(lc_type, properties)==16, "Check VK_PHYSICAL_DEVICE_PROPERTIES2_PROPERTIES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, limits)==296, "Check VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_SPARSE_PROPERTIES { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, sparseProperties)==800, "Check VK_PHYSICAL_DEVICE_PROPERTIES_SPARSE_PROPERTIES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES2_P_NEXT { using lc_type=VkPhysicalDeviceProperties2; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_PROPERTIES2_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES_MAX_PUSH_DESCRIPTORS { using lc_type=VkPhysicalDevicePushDescriptorProperties; static_assert(__builtin_offsetof(lc_type, maxPushDescriptors)==16, "Check VK_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES_MAX_PUSH_DESCRIPTORS offset"); } }
namespace { namespace check_STATE_MAX_PUSH_DESCRIPTORS { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, max_push_descriptors)==1448, "Check STATE_MAX_PUSH_DESCRIPTORS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES_SUPPORTED_DEPTH_RESOLVE_MODES { using lc_type=VkPhysicalDeviceDepthStencilResolveProperties; static_assert(__builtin_offsetof(lc_type, supportedDepthResolveModes)==16, "Check VK_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES_SUPPORTED_DEPTH_RESOLVE_MODES offset"); } }
namespace { namespace check_STATE_DEPTH_RESOLVE_MODES { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, depth_resolve_modes)==1452, "Check STATE_DEPTH_RESOLVE_MODES offset"); } }
namespace { namespace check_VK_DEVICE_QUEUE_CREATE_INFO_S_TYPE { using lc_type=VkDeviceQueueCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEVICE_QUEUE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DEVICE_QUEUE_CREATE_INFO_QUEUE_FAMILY_INDEX { using lc_type=VkDeviceQueueCreateInfo; static_assert(__builtin_offsetof(lc_type, queueFamilyIndex)==20, "Check VK_DEVICE_QUEUE_CREATE_INFO_QUEUE_FAMILY_INDEX offset"); } }
namespace { namespace check_VK_DEVICE_QUEUE_CREATE_INFO_QUEUE_COUNT { using lc_type=VkDeviceQueueCreateInfo; static_assert(__builtin_offsetof(lc_type, queueCount)==24, "Check VK_DEVICE_QUEUE_CREATE_INFO_QUEUE_COUNT offset"); } }
namespace { namespace check_VK_DEVICE_QUEUE_CREATE_INFO_P_QUEUE_PRIORITIES { using lc_type=VkDeviceQueueCreateInfo; static_assert(__builtin_offsetof(lc_type, pQueuePriorities)==32, "Check VK_DEVICE_QUEUE_CREATE_INFO_P_QUEUE_PRIORITIES offset"); } }
namespace { namespace check_VK_DEVICE_CREATE_INFO_S_TYPE { using lc_type=VkDeviceCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEVICE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DEVICE_CREATE_INFO_P_NEXT { using lc_type=VkDeviceCreateInfo; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_DEVICE_CREATE_INFO_P_NEXT offset"); } }
namespace { namespace check_VK_DEVICE_CREATE_INFO_QUEUE_CREATE_INFO_COUNT { using lc_type=VkDeviceCreateInfo; static_assert(__builtin_offsetof(lc_type, queueCreateInfoCount)==20, "Check VK_DEVICE_CREATE_INFO_QUEUE_CREATE_INFO_COUNT offset"); } }
namespace { namespace check_VK_DEVICE_CREATE_INFO_P_QUEUE_CREATE_INFOS { using lc_type=VkDeviceCreateInfo; static_assert(__builtin_offsetof(lc_type, pQueueCreateInfos)==24, "Check VK_DEVICE_CREATE_INFO_P_QUEUE_CREATE_INFOS offset"); } }
namespace { namespace check_VK_DEVICE_CREATE_INFO_ENABLED_EXTENSION_COUNT { using lc_type=VkDeviceCreateInfo; static_assert(__builtin_offsetof(lc_type, enabledExtensionCount)==48, "Check VK_DEVICE_CREATE_INFO_ENABLED_EXTENSION_COUNT offset"); } }
namespace { namespace check_VK_DEVICE_CREATE_INFO_PP_ENABLED_EXTENSION_NAMES { using lc_type=VkDeviceCreateInfo; static_assert(__builtin_offsetof(lc_type, ppEnabledExtensionNames)==56, "Check VK_DEVICE_CREATE_INFO_PP_ENABLED_EXTENSION_NAMES offset"); } }
namespace { namespace check_STATE_DEVICE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, device)==992, "Check STATE_DEVICE offset"); } }
namespace { namespace check_STATE_QUEUE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, queue)==1000, "Check STATE_QUEUE offset"); } }
namespace { namespace check_VMA_ALLOCATOR_CREATE_INFO_VULKAN_API_VERSION { using lc_type=VmaAllocatorCreateInfo; static_assert(__builtin_offsetof(lc_type, vulkanApiVersion)==72, "Check VMA_ALLOCATOR_CREATE_INFO_VULKAN_API_VERSION offset"); } }
namespace { namespace check_VMA_ALLOCATOR_CREATE_INFO_FLAGS { using lc_type=VmaAllocatorCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==0, "Check VMA_ALLOCATOR_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_VMA_ALLOCATOR_CREATE_INFO_INSTANCE { using lc_type=VmaAllocatorCreateInfo; static_assert(__builtin_offsetof(lc_type, instance)==64, "Check VMA_ALLOCATOR_CREATE_INFO_INSTANCE offset"); } }
namespace { namespace check_VMA_ALLOCATOR_CREATE_INFO_PHYSICAL_DEVICE { using lc_type=VmaAllocatorCreateInfo; static_assert(__builtin_offsetof(lc_type, physicalDevice)==8, "Check VMA_ALLOCATOR_CREATE_INFO_PHYSICAL_DEVICE offset"); } }
namespace { namespace check_VMA_ALLOCATOR_CREATE_INFO_DEVICE { using lc_type=VmaAllocatorCreateInfo; static_assert(__builtin_offsetof(lc_type, device)==16, "Check VMA_ALLOCATOR_CREATE_INFO_DEVICE offset"); } }
namespace { namespace check_VMA_ALLOCATOR_CREATE_INFO_P_VULKAN_FUNCTIONS { using lc_type=VmaAllocatorCreateInfo; static_assert(__builtin_offsetof(lc_type, pVulkanFunctions)==56, "Check VMA_ALLOCATOR_CREATE_INFO_P_VULKAN_FUNCTIONS offset"); } }
namespace { namespace check_STATE_ALLOCATOR { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, allocator)==1008, "Check STATE_ALLOCATOR offset"); } }
namespace { namespace check_STATE_RENDERED { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, rendered)==1056, "Check STATE_RENDERED offset"); } }
namespace { namespace check_STATE_IMAGES { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, images)==1032, "Check STATE_IMAGES offset"); } }
namespace { namespace check_STATE_SWAPCHAIN_STALE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, swapchain_stale)==1081, "Check STATE_SWAPCHAIN_STALE offset"); } }
namespace { namespace check_STATE_DRAWABLE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, drawable)==1084, "Check STATE_DRAWABLE offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_CURRENT_EXTENT { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, currentExtent)==8, "Check VK_SURFACE_CAPABILITIES_KHR_CURRENT_EXTENT offset"); } }
namespace { namespace check_VK_EXTENT2_D_WIDTH { using lc_type=VkExtent2D; static_assert(__builtin_offsetof(lc_type, width)==0, "Check VK_EXTENT2_D_WIDTH offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_MIN_IMAGE_EXTENT { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, minImageExtent)==16, "Check VK_SURFACE_CAPABILITIES_KHR_MIN_IMAGE_EXTENT offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_MAX_IMAGE_EXTENT { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, maxImageExtent)==24, "Check VK_SURFACE_CAPABILITIES_KHR_MAX_IMAGE_EXTENT offset"); } }
namespace { namespace check_VK_EXTENT2_D_HEIGHT { using lc_type=VkExtent2D; static_assert(__builtin_offsetof(lc_type, height)==4, "Check VK_EXTENT2_D_HEIGHT offset"); } }
namespace { namespace check_STATE_SWAPCHAIN { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, swapchain)==1016, "Check STATE_SWAPCHAIN offset"); } }
namespace { namespace check_STATE_EXTENT { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, extent)==1024, "Check STATE_EXTENT offset"); } }
namespace { namespace check_VK_SURFACE_FORMAT_KHR_FORMAT { using lc_type=VkSurfaceFormatKHR; static_assert(__builtin_offsetof(lc_type, format)==0, "Check VK_SURFACE_FORMAT_KHR_FORMAT offset"); } }
namespace { namespace check_VK_SURFACE_FORMAT_KHR_COLOR_SPACE { using lc_type=VkSurfaceFormatKHR; static_assert(__builtin_offsetof(lc_type, colorSpace)==4, "Check VK_SURFACE_FORMAT_KHR_COLOR_SPACE offset"); } }
namespace { namespace check_STATE_VSYNC { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, vsync)==1080, "Check STATE_VSYNC offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_MIN_IMAGE_COUNT { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, minImageCount)==0, "Check VK_SURFACE_CAPABILITIES_KHR_MIN_IMAGE_COUNT offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_MAX_IMAGE_COUNT { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, maxImageCount)==4, "Check VK_SURFACE_CAPABILITIES_KHR_MAX_IMAGE_COUNT offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_SUPPORTED_USAGE_FLAGS { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, supportedUsageFlags)==48, "Check VK_SURFACE_CAPABILITIES_KHR_SUPPORTED_USAGE_FLAGS offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_SUPPORTED_COMPOSITE_ALPHA { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, supportedCompositeAlpha)==44, "Check VK_SURFACE_CAPABILITIES_KHR_SUPPORTED_COMPOSITE_ALPHA offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_S_TYPE { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_EXTENT { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, imageExtent)==44, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_EXTENT offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_SURFACE { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, surface)==24, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_SURFACE offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_MIN_IMAGE_COUNT { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, minImageCount)==32, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_MIN_IMAGE_COUNT offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_FORMAT { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, imageFormat)==36, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_FORMAT offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_COLOR_SPACE { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, imageColorSpace)==40, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_COLOR_SPACE offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_ARRAY_LAYERS { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, imageArrayLayers)==52, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_ARRAY_LAYERS offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_USAGE { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, imageUsage)==56, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_USAGE offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_SHARING_MODE { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, imageSharingMode)==60, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_IMAGE_SHARING_MODE offset"); } }
namespace { namespace check_VK_SURFACE_CAPABILITIES_KHR_CURRENT_TRANSFORM { using lc_type=VkSurfaceCapabilitiesKHR; static_assert(__builtin_offsetof(lc_type, currentTransform)==40, "Check VK_SURFACE_CAPABILITIES_KHR_CURRENT_TRANSFORM offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_PRE_TRANSFORM { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, preTransform)==80, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_PRE_TRANSFORM offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_COMPOSITE_ALPHA { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, compositeAlpha)==84, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_COMPOSITE_ALPHA offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_PRESENT_MODE { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, presentMode)==88, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_PRESENT_MODE offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_CLIPPED { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, clipped)==92, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_CLIPPED offset"); } }
namespace { namespace check_VK_SWAPCHAIN_CREATE_INFO_KHR_OLD_SWAPCHAIN { using lc_type=VkSwapchainCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, oldSwapchain)==96, "Check VK_SWAPCHAIN_CREATE_INFO_KHR_OLD_SWAPCHAIN offset"); } }
namespace { namespace check_STATE_PRESENT_ID { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, present_id)==80, "Check STATE_PRESENT_ID offset"); } }
namespace { namespace check_STATE_SWAPCHAIN_FIRST_ID { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, swapchain_first_id)==88, "Check STATE_SWAPCHAIN_FIRST_ID offset"); } }
namespace { namespace check_VK_SEMAPHORE_CREATE_INFO_S_TYPE { using lc_type=VkSemaphoreCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SEMAPHORE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_STATE_FRAMES { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, frames)==1096, "Check STATE_FRAMES offset"); } }
namespace { namespace check_VK_COMMAND_POOL_CREATE_INFO_S_TYPE { using lc_type=VkCommandPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_COMMAND_POOL_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_COMMAND_POOL_CREATE_INFO_FLAGS { using lc_type=VkCommandPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==16, "Check VK_COMMAND_POOL_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_VK_COMMAND_POOL_CREATE_INFO_QUEUE_FAMILY_INDEX { using lc_type=VkCommandPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, queueFamilyIndex)==20, "Check VK_COMMAND_POOL_CREATE_INFO_QUEUE_FAMILY_INDEX offset"); } }
namespace { namespace check_FRAME_POOL { using lc_type=VkBackend::Frame; static_assert(__builtin_offsetof(lc_type, pool)==0, "Check FRAME_POOL offset"); } }
namespace { namespace check_FRAME_ACQUIRED { using lc_type=VkBackend::Frame; static_assert(__builtin_offsetof(lc_type, acquired)==48, "Check FRAME_ACQUIRED offset"); } }
namespace { namespace check_VK_SEMAPHORE_TYPE_CREATE_INFO_S_TYPE { using lc_type=VkSemaphoreTypeCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SEMAPHORE_TYPE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SEMAPHORE_TYPE_CREATE_INFO_SEMAPHORE_TYPE { using lc_type=VkSemaphoreTypeCreateInfo; static_assert(__builtin_offsetof(lc_type, semaphoreType)==16, "Check VK_SEMAPHORE_TYPE_CREATE_INFO_SEMAPHORE_TYPE offset"); } }
namespace { namespace check_VK_SEMAPHORE_TYPE_CREATE_INFO_INITIAL_VALUE { using lc_type=VkSemaphoreTypeCreateInfo; static_assert(__builtin_offsetof(lc_type, initialValue)==24, "Check VK_SEMAPHORE_TYPE_CREATE_INFO_INITIAL_VALUE offset"); } }
namespace { namespace check_VK_SEMAPHORE_CREATE_INFO_P_NEXT { using lc_type=VkSemaphoreCreateInfo; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_SEMAPHORE_CREATE_INFO_P_NEXT offset"); } }
namespace { namespace check_STATE_TIMELINE { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, timeline)==1456, "Check STATE_TIMELINE offset"); } }
namespace { namespace check_STATE_COMPLETED { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, completed)==1472, "Check STATE_COMPLETED offset"); } }
namespace { namespace check_STATE_DEFERRED { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, deferred)==1480, "Check STATE_DEFERRED offset"); } }
namespace { namespace check_DEFERRED_SERIAL { using lc_type=VkBackend::Deferred; static_assert(__builtin_offsetof(lc_type, serial)==0, "Check DEFERRED_SERIAL offset"); } }
namespace { namespace check_DEFERRED_DESTROY { using lc_type=VkBackend::Deferred; static_assert(__builtin_offsetof(lc_type, destroy)==8, "Check DEFERRED_DESTROY offset"); } }
namespace { namespace check_STATE_FRAME_INDEX { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, frame_index)==1208, "Check STATE_FRAME_INDEX offset"); } }
namespace { namespace check_FRAME_USED { using lc_type=VkBackend::Frame; static_assert(__builtin_offsetof(lc_type, used)==32, "Check FRAME_USED offset"); } }
namespace { namespace check_FRAME_SPARE { using lc_type=VkBackend::Frame; static_assert(__builtin_offsetof(lc_type, spare)==8, "Check FRAME_SPARE offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_ALLOCATE_INFO_S_TYPE { using lc_type=VkCommandBufferAllocateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_COMMAND_BUFFER_ALLOCATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_ALLOCATE_INFO_COMMAND_POOL { using lc_type=VkCommandBufferAllocateInfo; static_assert(__builtin_offsetof(lc_type, commandPool)==16, "Check VK_COMMAND_BUFFER_ALLOCATE_INFO_COMMAND_POOL offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_ALLOCATE_INFO_LEVEL { using lc_type=VkCommandBufferAllocateInfo; static_assert(__builtin_offsetof(lc_type, level)==24, "Check VK_COMMAND_BUFFER_ALLOCATE_INFO_LEVEL offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_ALLOCATE_INFO_COMMAND_BUFFER_COUNT { using lc_type=VkCommandBufferAllocateInfo; static_assert(__builtin_offsetof(lc_type, commandBufferCount)==28, "Check VK_COMMAND_BUFFER_ALLOCATE_INFO_COMMAND_BUFFER_COUNT offset"); } }
namespace { namespace check_STATE_CMD { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, cmd)==1216, "Check STATE_CMD offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_BEGIN_INFO_S_TYPE { using lc_type=VkCommandBufferBeginInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_COMMAND_BUFFER_BEGIN_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_BEGIN_INFO_FLAGS { using lc_type=VkCommandBufferBeginInfo; static_assert(__builtin_offsetof(lc_type, flags)==16, "Check VK_COMMAND_BUFFER_BEGIN_INFO_FLAGS offset"); } }
namespace { namespace check_FRAME_LAST_SERIAL { using lc_type=VkBackend::Frame; static_assert(__builtin_offsetof(lc_type, last_serial)==40, "Check FRAME_LAST_SERIAL offset"); } }
namespace { namespace check_VK_SEMAPHORE_WAIT_INFO_S_TYPE { using lc_type=VkSemaphoreWaitInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SEMAPHORE_WAIT_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SEMAPHORE_WAIT_INFO_SEMAPHORE_COUNT { using lc_type=VkSemaphoreWaitInfo; static_assert(__builtin_offsetof(lc_type, semaphoreCount)==20, "Check VK_SEMAPHORE_WAIT_INFO_SEMAPHORE_COUNT offset"); } }
namespace { namespace check_VK_SEMAPHORE_WAIT_INFO_P_SEMAPHORES { using lc_type=VkSemaphoreWaitInfo; static_assert(__builtin_offsetof(lc_type, pSemaphores)==24, "Check VK_SEMAPHORE_WAIT_INFO_P_SEMAPHORES offset"); } }
namespace { namespace check_VK_SEMAPHORE_WAIT_INFO_P_VALUES { using lc_type=VkSemaphoreWaitInfo; static_assert(__builtin_offsetof(lc_type, pValues)==32, "Check VK_SEMAPHORE_WAIT_INFO_P_VALUES offset"); } }
namespace { namespace check_STATE_DIAG { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, diag)==96, "Check STATE_DIAG offset"); } }
namespace { namespace check_FRAME_DIAG_SLOT_WAIT_MS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, slot_wait_ms)==16, "Check FRAME_DIAG_SLOT_WAIT_MS offset"); } }
namespace { namespace check_STATE_PRESENTED { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, presented)==1664, "Check STATE_PRESENTED offset"); } }
namespace { namespace check_STATE_FRAME_BEGIN { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, frame_begin)==1608, "Check STATE_FRAME_BEGIN offset"); } }
namespace { namespace check_STATE_BEFORE_TRANSFER { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, before_transfer)==1632, "Check STATE_BEFORE_TRANSFER offset"); } }
namespace { namespace check_STATE_BEFORE_SUBMIT { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, before_submit)==1560, "Check STATE_BEFORE_SUBMIT offset"); } }
namespace { namespace check_FRAME_DIAG_SUBMITS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, submits)==0, "Check FRAME_DIAG_SUBMITS offset"); } }
namespace { namespace check_STATE_SUBMITTED { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, submitted)==1464, "Check STATE_SUBMITTED offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_SUBMIT_INFO_S_TYPE { using lc_type=VkCommandBufferSubmitInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_COMMAND_BUFFER_SUBMIT_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_COMMAND_BUFFER_SUBMIT_INFO_COMMAND_BUFFER { using lc_type=VkCommandBufferSubmitInfo; static_assert(__builtin_offsetof(lc_type, commandBuffer)==16, "Check VK_COMMAND_BUFFER_SUBMIT_INFO_COMMAND_BUFFER offset"); } }
namespace { namespace check_VK_SEMAPHORE_SUBMIT_INFO_S_TYPE { using lc_type=VkSemaphoreSubmitInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SEMAPHORE_SUBMIT_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SEMAPHORE_SUBMIT_INFO_SEMAPHORE { using lc_type=VkSemaphoreSubmitInfo; static_assert(__builtin_offsetof(lc_type, semaphore)==16, "Check VK_SEMAPHORE_SUBMIT_INFO_SEMAPHORE offset"); } }
namespace { namespace check_VK_SEMAPHORE_SUBMIT_INFO_STAGE_MASK { using lc_type=VkSemaphoreSubmitInfo; static_assert(__builtin_offsetof(lc_type, stageMask)==32, "Check VK_SEMAPHORE_SUBMIT_INFO_STAGE_MASK offset"); } }
namespace { namespace check_VK_SEMAPHORE_SUBMIT_INFO_VALUE { using lc_type=VkSemaphoreSubmitInfo; static_assert(__builtin_offsetof(lc_type, value)==24, "Check VK_SEMAPHORE_SUBMIT_INFO_VALUE offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_S_TYPE { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SUBMIT_INFO2_S_TYPE offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_WAIT_SEMAPHORE_INFO_COUNT { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, waitSemaphoreInfoCount)==20, "Check VK_SUBMIT_INFO2_WAIT_SEMAPHORE_INFO_COUNT offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_P_WAIT_SEMAPHORE_INFOS { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, pWaitSemaphoreInfos)==24, "Check VK_SUBMIT_INFO2_P_WAIT_SEMAPHORE_INFOS offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_COMMAND_BUFFER_INFO_COUNT { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, commandBufferInfoCount)==32, "Check VK_SUBMIT_INFO2_COMMAND_BUFFER_INFO_COUNT offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_P_COMMAND_BUFFER_INFOS { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, pCommandBufferInfos)==40, "Check VK_SUBMIT_INFO2_P_COMMAND_BUFFER_INFOS offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_SIGNAL_SEMAPHORE_INFO_COUNT { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, signalSemaphoreInfoCount)==48, "Check VK_SUBMIT_INFO2_SIGNAL_SEMAPHORE_INFO_COUNT offset"); } }
namespace { namespace check_VK_SUBMIT_INFO2_P_SIGNAL_SEMAPHORE_INFOS { using lc_type=VkSubmitInfo2; static_assert(__builtin_offsetof(lc_type, pSignalSemaphoreInfos)==56, "Check VK_SUBMIT_INFO2_P_SIGNAL_SEMAPHORE_INFOS offset"); } }
namespace { namespace check_STATE_RECORDED { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, recorded)==1224, "Check STATE_RECORDED offset"); } }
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
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_LEVEL_COUNT { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, levelCount)==8, "Check VK_IMAGE_SUBRESOURCE_RANGE_LEVEL_COUNT offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_LAYER_COUNT { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, layerCount)==16, "Check VK_IMAGE_SUBRESOURCE_RANGE_LAYER_COUNT offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_S_TYPE { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEPENDENCY_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_IMAGE_MEMORY_BARRIER_COUNT { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, imageMemoryBarrierCount)==48, "Check VK_DEPENDENCY_INFO_IMAGE_MEMORY_BARRIER_COUNT offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_P_IMAGE_MEMORY_BARRIERS { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, pImageMemoryBarriers)==56, "Check VK_DEPENDENCY_INFO_P_IMAGE_MEMORY_BARRIERS offset"); } }
namespace { namespace check_STATE_READY { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, ready)==8, "Check STATE_READY offset"); } }
namespace { namespace check_STATE_BEFORE_SHUTDOWN { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, before_shutdown)==1584, "Check STATE_BEFORE_SHUTDOWN offset"); } }
namespace { namespace check_VK_CLEAR_COLOR_VALUE_FLOAT32 { using lc_type=VkClearColorValue; static_assert(__builtin_offsetof(lc_type, float32)==0, "Check VK_CLEAR_COLOR_VALUE_FLOAT32 offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_BASE_MIP_LEVEL { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, baseMipLevel)==4, "Check VK_IMAGE_SUBRESOURCE_RANGE_BASE_MIP_LEVEL offset"); } }
namespace { namespace check_VK_IMAGE_SUBRESOURCE_RANGE_BASE_ARRAY_LAYER { using lc_type=VkImageSubresourceRange; static_assert(__builtin_offsetof(lc_type, baseArrayLayer)==12, "Check VK_IMAGE_SUBRESOURCE_RANGE_BASE_ARRAY_LAYER offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_S_TYPE { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PRESENT_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_WAIT_SEMAPHORE_COUNT { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, waitSemaphoreCount)==16, "Check VK_PRESENT_INFO_KHR_WAIT_SEMAPHORE_COUNT offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_P_WAIT_SEMAPHORES { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, pWaitSemaphores)==24, "Check VK_PRESENT_INFO_KHR_P_WAIT_SEMAPHORES offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_SWAPCHAIN_COUNT { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, swapchainCount)==32, "Check VK_PRESENT_INFO_KHR_SWAPCHAIN_COUNT offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_P_SWAPCHAINS { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, pSwapchains)==40, "Check VK_PRESENT_INFO_KHR_P_SWAPCHAINS offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_P_IMAGE_INDICES { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, pImageIndices)==48, "Check VK_PRESENT_INFO_KHR_P_IMAGE_INDICES offset"); } }
namespace { namespace check_VK_PRESENT_ID_KHR_S_TYPE { using lc_type=VkPresentIdKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PRESENT_ID_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PRESENT_ID_KHR_SWAPCHAIN_COUNT { using lc_type=VkPresentIdKHR; static_assert(__builtin_offsetof(lc_type, swapchainCount)==16, "Check VK_PRESENT_ID_KHR_SWAPCHAIN_COUNT offset"); } }
namespace { namespace check_VK_PRESENT_ID_KHR_P_PRESENT_IDS { using lc_type=VkPresentIdKHR; static_assert(__builtin_offsetof(lc_type, pPresentIds)==24, "Check VK_PRESENT_ID_KHR_P_PRESENT_IDS offset"); } }
namespace { namespace check_VK_PRESENT_INFO_KHR_P_NEXT { using lc_type=VkPresentInfoKHR; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PRESENT_INFO_KHR_P_NEXT offset"); } }
namespace { namespace check_STATE_LAST_DIAG { using lc_type=VkBackend::State; static_assert(__builtin_offsetof(lc_type, last_diag)==120, "Check STATE_LAST_DIAG offset"); } }
namespace { namespace check_FRAME_DIAG_WAITS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, waits)==4, "Check FRAME_DIAG_WAITS offset"); } }
namespace { namespace check_FRAME_DIAG_WAIT_MS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, wait_ms)==8, "Check FRAME_DIAG_WAIT_MS offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_LABEL_EXT_S_TYPE { using lc_type=VkDebugUtilsLabelEXT; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEBUG_UTILS_LABEL_EXT_S_TYPE offset"); } }
namespace { namespace check_VK_DEBUG_UTILS_LABEL_EXT_P_LABEL_NAME { using lc_type=VkDebugUtilsLabelEXT; static_assert(__builtin_offsetof(lc_type, pLabelName)==16, "Check VK_DEBUG_UTILS_LABEL_EXT_P_LABEL_NAME offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_MEMORY_PROPERTIES_MEMORY_HEAP_COUNT { using lc_type=VkPhysicalDeviceMemoryProperties; static_assert(__builtin_offsetof(lc_type, memoryHeapCount)==260, "Check VK_PHYSICAL_DEVICE_MEMORY_PROPERTIES_MEMORY_HEAP_COUNT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_MEMORY_PROPERTIES_MEMORY_HEAPS { using lc_type=VkPhysicalDeviceMemoryProperties; static_assert(__builtin_offsetof(lc_type, memoryHeaps)==264, "Check VK_PHYSICAL_DEVICE_MEMORY_PROPERTIES_MEMORY_HEAPS offset"); } }
namespace { namespace check_VK_MEMORY_HEAP_FLAGS { using lc_type=VkMemoryHeap; static_assert(__builtin_offsetof(lc_type, flags)==8, "Check VK_MEMORY_HEAP_FLAGS offset"); } }
namespace { namespace check_VMA_BUDGET_BUDGET { using lc_type=VmaBudget; static_assert(__builtin_offsetof(lc_type, budget)==32, "Check VMA_BUDGET_BUDGET offset"); } }
namespace { namespace check_DEVICE_LOCAL_BUDGET_BUDGET { using lc_type=VkBackend::DeviceLocalBudget; static_assert(__builtin_offsetof(lc_type, budget)==8, "Check DEVICE_LOCAL_BUDGET_BUDGET offset"); } }
namespace { namespace check_VMA_BUDGET_USAGE { using lc_type=VmaBudget; static_assert(__builtin_offsetof(lc_type, usage)==24, "Check VMA_BUDGET_USAGE offset"); } }
namespace { namespace check_DEVICE_LOCAL_BUDGET_AVAILABLE { using lc_type=VkBackend::DeviceLocalBudget; static_assert(__builtin_offsetof(lc_type, available)==0, "Check DEVICE_LOCAL_BUDGET_AVAILABLE offset"); } }
namespace { namespace check_VMA_BUDGET_STATISTICS { using lc_type=VmaBudget; static_assert(__builtin_offsetof(lc_type, statistics)==0, "Check VMA_BUDGET_STATISTICS offset"); } }
namespace { namespace check_VMA_STATISTICS_BLOCK_BYTES { using lc_type=VmaStatistics; static_assert(__builtin_offsetof(lc_type, blockBytes)==8, "Check VMA_STATISTICS_BLOCK_BYTES offset"); } }
namespace { namespace check_DEVICE_LOCAL_BUDGET_ALLOCATED { using lc_type=VkBackend::DeviceLocalBudget; static_assert(__builtin_offsetof(lc_type, allocated)==16, "Check DEVICE_LOCAL_BUDGET_ALLOCATED offset"); } }
static_assert(
    sizeof(VkBackend::Frame)==56 &&
    __builtin_offsetof(VkBackend::Frame,spare)==8 &&
    std::is_trivially_destructible<decltype(VkBackend::Frame::spare)::value_type>::value &&
    sizeof(decltype(VkBackend::Frame::spare))==24 &&
    alignof(decltype(VkBackend::Frame::spare)::value_type)<=alignof(long double), "Check VkBackend::Frame destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<VkExtensionProperties>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkImage_T *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkLayerProperties>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkPhysicalDevice_T *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkPresentModeKHR>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkQueueFamilyProperties>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkSemaphore_T *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkSurfaceFormatKHR>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(VkCommandBuffer_T *) == 8, "Element size for VkCommandBuffer_T *");
static_assert(sizeof(VkExtensionProperties)==260, "Rust element width");
static_assert(sizeof(VkImage_T *) == 8, "Element size for VkImage_T *");
static_assert(sizeof(VkLayerProperties)==520, "Rust element width");
static_assert(sizeof(VkPhysicalDevice_T *) == 8, "Element size for VkPhysicalDevice_T *");
static_assert(sizeof(VkPresentModeKHR)==4, "Rust element width");
static_assert(sizeof(VkQueueFamilyProperties)==24, "Rust element width");
static_assert(sizeof(VkSemaphore_T *) == 8, "Element size for VkSemaphore_T *");
static_assert(sizeof(VkSurfaceFormatKHR)==8, "Rust element width");
static_assert(sizeof(const char *) == 8, "Element size for const char *");
static_assert(sizeof(std::function<void ()>)==32, "Rust element width");

static_assert(sizeof(VkBackend::Deferred)==40, "Rust element width");
static_assert(sizeof(VkFormat)==4,"braced range stride");
static_assert(sizeof(std::initializer_list<VkFormat>)==2*sizeof(void*),"braced range layout");

static_assert(std::is_trivially_default_constructible<VmaBudget>::value, "Rust static storage lifetime");

static_assert(sizeof(VkBackend::FrameDiag) == 24 && std::is_trivially_copyable<VkBackend::FrameDiag>::value, "Rust value assignment");
static_assert(sizeof(VkExtent2D) == 8 && std::is_trivially_copyable<VkExtent2D>::value, "Rust value assignment");
static_assert(sizeof(VkPhysicalDeviceAccelerationStructureFeaturesKHR) == 40 && std::is_trivially_copyable<VkPhysicalDeviceAccelerationStructureFeaturesKHR>::value, "Rust value assignment");
static_assert(sizeof(VkPhysicalDeviceRayQueryFeaturesKHR) == 24 && std::is_trivially_copyable<VkPhysicalDeviceRayQueryFeaturesKHR>::value, "Rust value assignment");
static_assert(sizeof(VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR) == 24 && std::is_trivially_copyable<VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR>::value, "Rust value assignment");
static_assert(sizeof(VkSurfaceFormatKHR) == 8 && std::is_trivially_copyable<VkSurfaceFormatKHR>::value, "Rust value assignment");

static_assert(sizeof(VkBackend::Frame) == 56, "Rust construction layout");
static_assert(sizeof(VkBackend::FrameDiag) == 24, "Rust construction layout");
static_assert(sizeof(VkBackend::DeviceLocalBudget) == 24, "Rust construction layout");
static_assert(sizeof(VkPhysicalDeviceProperties)==824 && std::is_trivially_copyable<VkPhysicalDeviceProperties>::value, "Fixed assignment");

static_assert(sizeof(VkPhysicalDeviceFeatures)==220 && std::is_trivially_copyable<VkPhysicalDeviceFeatures>::value, "flat assignment");
