// ABI storage, native library calls and class dispatch for Graphics/graphics.
// Game logic lives in ../src/graphics/graphics.rs.
#include "support.h"
#include "tree_node.h"

//-----------------------------------------------------------------------------
//           Name: graphics.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
#include "graphics.h"

#include <map>
#include <set>
#include <chrono>
#include <deque>
#include <sstream>

#include <Internal/filesystem.h>
#include <Internal/integer.h>
#include <Internal/config.h>
#include <Internal/datemodified.h>
#include <Internal/hardware_specs.h>
#include <Internal/profiler.h>
#include <Internal/common.h>
#include <Internal/detect_settings.h>

#include <Graphics/vboringcontainer.h>
#include <Graphics/textures.h>
#include <Graphics/vbocontainer.h>
#include <Graphics/shaders.h>
#include <Graphics/camera.h>
#include <Graphics/frame_timers.h>
#include <Graphics/models.h>
#include <Graphics/flares.h>
#include <Graphics/render_backend.h>
#include <Graphics/temporal.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_draw.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Graphics/Vulkan/vk_queries.h>

#include <Utility/sdl_util.h>
#include <Utility/assert.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Images/image_export.hpp>
#include <Math/vec3math.h>
#include <Main/scenegraph.h>
#include <Logging/logdata.h>
#include <Objects/decalobject.h>
#include <Main/engine.h>

#include <SDL.h>

#include <memory.h>
#include <cstdio>

#ifdef _WIN32
// Request more powerful graphics card if on a laptop with both integrated and discrete graphics
extern "C" {
_declspec(dllexport) DWORD AmdPowerXpressRequestHighPerformance = 0x00000001;
}
extern "C" {
_declspec(dllexport) DWORD NvOptimusEnablement = 0x00000001;
}
#endif

extern SceneLight* primary_light;

#if PLATFORM_MACOSX
#include <OpenGL/OpenGL.h>
#endif

extern bool g_level_shadows;
extern bool g_simple_shadows;
extern bool g_detail_objects_reduced;
extern bool g_detail_objects_reduced_dirty;
extern bool g_albedo_only;
extern bool g_disable_fog;
extern bool g_no_reflection_capture;
extern bool g_no_decals;
extern bool g_no_decal_elements;
extern bool g_character_decals_enabled;  // Note: This is enabled via 'Custom Shaders' level param. No config value for it
extern bool g_no_detailmaps;
extern bool g_single_pass_shadow_cascade;
extern bool g_simple_water;
extern bool g_particle_field_simple;
extern bool g_draw_vr;
extern bool g_s3tc_dxt5_support;
extern bool g_s3tc_dxt5_textures;
extern bool g_opengl_callback_error_dialog;
extern bool g_perform_occlusion_query;
std::string VulkanStartGuard();  // Overgrowth Online (stage 5.8; below)
static void LogSlowFrame();      // (below)
extern bool g_gamma_correct_final_output;
extern bool g_attrib_envobj_instancing_support;
extern bool g_attrib_envobj_instancing_enabled;
extern bool g_ubo_batch_multiplier_force_1x;

// Variables for turning off features at runtime for testing performance. Not backed by config, so as not to pollute it
extern bool g_debug_runtime_disable_blood_surface_pre_draw;
extern bool g_debug_runtime_disable_debug_draw;
extern bool g_debug_runtime_disable_debug_ribbon_draw;
extern bool g_debug_runtime_disable_decal_object_draw;
extern bool g_debug_runtime_disable_decal_object_pre_draw_frame;
extern bool g_debug_runtime_disable_detail_object_surface_draw;
extern bool g_debug_runtime_disable_detail_object_surface_pre_draw;
extern bool g_debug_runtime_disable_dynamic_light_object_draw;
extern bool g_debug_runtime_disable_env_object_draw;
extern bool g_debug_runtime_disable_env_object_draw_depth_map;
extern bool g_debug_runtime_disable_env_object_draw_detail_object_instances;
extern bool g_debug_runtime_disable_env_object_draw_instances;
extern bool g_debug_runtime_disable_env_object_draw_instances_transparent;
extern bool g_debug_runtime_disable_env_object_pre_draw_camera;
extern bool g_debug_runtime_disable_flares_draw;
extern bool g_debug_runtime_disable_gpu_particle_field_draw;
extern bool g_debug_runtime_disable_group_pre_draw_camera;
extern bool g_debug_runtime_disable_group_pre_draw_frame;
extern bool g_debug_runtime_disable_hotspot_draw;
extern bool g_debug_runtime_disable_hotspot_pre_draw_frame;
extern bool g_debug_runtime_disable_item_object_draw;
extern bool g_debug_runtime_disable_item_object_draw_depth_map;
extern bool g_debug_runtime_disable_item_object_pre_draw_frame;
extern bool g_debug_runtime_disable_morph_target_pre_draw_camera;
extern bool g_debug_runtime_disable_movement_object_draw;
extern bool g_debug_runtime_disable_movement_object_draw_depth_map;
extern bool g_debug_runtime_disable_movement_object_pre_draw_camera;
extern bool g_debug_runtime_disable_movement_object_pre_draw_frame;
extern bool g_debug_runtime_disable_navmesh_connection_object_draw;
extern bool g_debug_runtime_disable_navmesh_hint_object_draw;
extern bool g_debug_runtime_disable_particle_draw;
extern bool g_debug_runtime_disable_particle_system_draw;
extern bool g_debug_runtime_disable_pathpoint_object_draw;
extern bool g_debug_runtime_disable_placeholder_object_draw;
extern bool g_debug_runtime_disable_reflection_capture_object_draw;
extern bool g_debug_runtime_disable_rigged_object_draw;
extern bool g_debug_runtime_disable_rigged_object_pre_draw_camera;
extern bool g_debug_runtime_disable_rigged_object_pre_draw_frame;
extern bool g_debug_runtime_disable_scene_graph_draw;
extern bool g_debug_runtime_disable_scene_graph_draw_depth_map;
extern bool g_debug_runtime_disable_scene_graph_prepare_lights_and_decals;
extern bool g_debug_runtime_disable_sky_draw;
extern bool g_debug_runtime_disable_terrain_object_draw_depth_map;
extern bool g_debug_runtime_disable_terrain_object_draw_terrain;
extern bool g_debug_runtime_disable_terrain_object_pre_draw_camera;

// Overgrowth Online (GL 4.6 stage 5.4): a render target's attachments by their
// textures' GL-style names, for the Vulkan draws

// Clear the framebuffer

// Overgrowth Online (GL 4.6 stages 2.5, 5.0): render targets (see graphics.h)

// The bytes glReadPixels writes per pixel (what the Vulkan stub zero-fills)

// Helping function to explicitally unbind a buffer (if it's bound)
// This will prevent the rebind-saving routine from messing up the state.

// Overgrowth Online (GL 4.6 stage 2.4): code that sets up the engine's VAO while a
// layout's is still bound (a missing EndVertexLayout) would change the layout's
  // the layout begun last (its last input, for the message)

// Start the scene drawing by clearing and setting the matrixmode

// End the scene drawing by drawing the backbuffer to the screen

// Set area of screen to draw to

static_assert(sizeof(Graphics)==1808 && alignof(Graphics)==8);
static_assert(__builtin_offsetof(Graphics,cascade_shadow_mat)==652);
static_assert(__builtin_offsetof(Graphics,simple_shadow_mat)==908);
static_assert(__builtin_offsetof(Graphics,post_shader_name)==1464);

const char* glErrorString(GLenum errCode);

// The window's size in pixels, on either renderer (Overgrowth Online stage 5.2)

void GLAPIENTRY amd_debug_callback(GLuint id, GLenum category, GLenum severity, GLsizei length, const GLchar* message, void* userParam);

const char* arb_debug_enum_string(GLenum val);

// Overgrowth Online: the GL's complaints, counted for the test bridge (gl_errors):
// errors, undefined and deprecated behaviour; each message once with its count

  // our test marker came back: the output works
static_assert(sizeof(lc::TreeLayout<std::map<std::string, int>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, int>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, int>>::Value,second)==32, "Rust Tree entry");

void GLAPIENTRY arb_debug_callback(GLenum source, GLenum type, GLuint id, GLenum severity, GLsizei length, const GLchar* message, const void* userParam);

extern float last_shadow_update_time;

// Set up the screen


// Overgrowth Online (GL 4.6 stage 5.4): GL's state for a Vulkan draw

// (diagnostics, both renderers: config debug_skip_program skips the draws of programs
// whose name has it; debug_log_programs logs each program's first draw)
// (diagnostics, both renderers: config debug_frame_log logs each frame much slower than
// the last 120's median; on Vulkan, where it waited)


// Overgrowth Online (GL 4.6 stage 5.8): there from a Vulkan start until its first frames

#ifdef __GNUC__

unsigned char BitScanForward(unsigned long* index, unsigned long mask);

#else  // __GNUC__

#ifndef _MSC_VER
#error Unknown compiler
#endif  // _MSC_VER

#define BitScanForward _BitScanForward

#endif  // __GNUC__

namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_RENDER_TARGET_NUM_COLOR { using lc_type=RenderTarget; static_assert(__builtin_offsetof(lc_type, num_color)==96, "Check RENDER_TARGET_NUM_COLOR offset"); } }
namespace { namespace check_RENDER_TARGET_COLOR { using lc_type=RenderTarget; static_assert(__builtin_offsetof(lc_type, color)==0, "Check RENDER_TARGET_COLOR offset"); } }
namespace { namespace check_ATTACHMENT_TEX { using lc_type=RenderTarget::Attachment; static_assert(__builtin_offsetof(lc_type, tex)==0, "Check ATTACHMENT_TEX offset"); } }
namespace { namespace check_TARGET_COLOR { using lc_type=VkDraw::Target; static_assert(__builtin_offsetof(lc_type, color)==0, "Check TARGET_COLOR offset"); } }
namespace { namespace check_TARGET_ATTACHMENT_TEXTURE { using lc_type=VkDraw::TargetAttachment; static_assert(__builtin_offsetof(lc_type, texture)==0, "Check TARGET_ATTACHMENT_TEXTURE offset"); } }
namespace { namespace check_ATTACHMENT_LEVEL { using lc_type=RenderTarget::Attachment; static_assert(__builtin_offsetof(lc_type, level)==4, "Check ATTACHMENT_LEVEL offset"); } }
namespace { namespace check_TARGET_ATTACHMENT_LEVEL { using lc_type=VkDraw::TargetAttachment; static_assert(__builtin_offsetof(lc_type, level)==4, "Check TARGET_ATTACHMENT_LEVEL offset"); } }
namespace { namespace check_ATTACHMENT_LAYER { using lc_type=RenderTarget::Attachment; static_assert(__builtin_offsetof(lc_type, layer)==8, "Check ATTACHMENT_LAYER offset"); } }
namespace { namespace check_TARGET_ATTACHMENT_LAYER { using lc_type=VkDraw::TargetAttachment; static_assert(__builtin_offsetof(lc_type, layer)==8, "Check TARGET_ATTACHMENT_LAYER offset"); } }
namespace { namespace check_TARGET_NUM_COLOR { using lc_type=VkDraw::Target; static_assert(__builtin_offsetof(lc_type, num_color)==96, "Check TARGET_NUM_COLOR offset"); } }
namespace { namespace check_RENDER_TARGET_DEPTH { using lc_type=RenderTarget; static_assert(__builtin_offsetof(lc_type, depth)==100, "Check RENDER_TARGET_DEPTH offset"); } }
namespace { namespace check_TARGET_DEPTH { using lc_type=VkDraw::Target; static_assert(__builtin_offsetof(lc_type, depth)==100, "Check TARGET_DEPTH offset"); } }
namespace { namespace check_GRAPHICS_CLEAR_COLOR { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, clear_color_)==1136, "Check GRAPHICS_CLEAR_COLOR offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, shadow_state_)==4, "Check GRAPHICS_SHADOW_STATE offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_SCISSOR_TEST { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, scissor_test_)==46, "Check GRAPHICS_SHADOW_STATE_SCISSOR_TEST offset"); } }
namespace { namespace check_GRAPHICS_GL_SCISSOR { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, gl_scissor_)==1120, "Check GRAPHICS_GL_SCISSOR offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, polygon_offset_enable_)==44, "Check GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_ALPHA_TO_COVERAGE { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, alpha_to_coverage_)==45, "Check GRAPHICS_SHADOW_STATE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_COLOR_MASK { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, color_mask_)==47, "Check GRAPHICS_SHADOW_STATE_COLOR_MASK offset"); } }
namespace { namespace check_GRAPHICS_INITIALIZED { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, initialized)==1518, "Check GRAPHICS_INITIALIZED offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_VIEWPORT_DIMS_ENTRIES { using lc_type=ViewportDims; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VIEWPORT_DIMS_ENTRIES offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIMS_STACK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dims_stack)==1008, "Check GRAPHICS_VIEWPORT_DIMS_STACK offset"); } }
namespace { namespace check_GRAPHICS_GL_VIEWPORT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, gl_viewport_)==1104, "Check GRAPHICS_GL_VIEWPORT offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_GL_STATE { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, gl_state_)==8, "Check GRAPHICS_SHADOW_STATE_GL_STATE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_BLEND_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check GL_STATE_BLEND_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check GL_STATE_BLEND_DST offset"); } }
namespace { namespace check_GL_STATE_BLEND_ALPHA_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_alpha_src)==16, "Check GL_STATE_BLEND_ALPHA_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_ALPHA_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_alpha_dst)==12, "Check GL_STATE_BLEND_ALPHA_DST offset"); } }
namespace { namespace check_RENDER_TARGET_KEY_NAMES { using lc_type=Graphics::RenderTargetKey; static_assert(__builtin_offsetof(lc_type, names)==0, "Check RENDER_TARGET_KEY_NAMES offset"); } }
namespace { namespace check_RENDER_TARGET_KEY_LEVELS { using lc_type=Graphics::RenderTargetKey; static_assert(__builtin_offsetof(lc_type, levels)==36, "Check RENDER_TARGET_KEY_LEVELS offset"); } }
namespace { namespace check_RENDER_TARGET_KEY_LAYERS { using lc_type=Graphics::RenderTargetKey; static_assert(__builtin_offsetof(lc_type, layers)==72, "Check RENDER_TARGET_KEY_LAYERS offset"); } }
namespace { namespace check_GRAPHICS_RENDER_TARGETS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_targets_)==1776, "Check GRAPHICS_RENDER_TARGETS offset"); } }
namespace { namespace check_CACHED_FRAMEBUFFER_KEY { using lc_type=Graphics::CachedFramebuffer; static_assert(__builtin_offsetof(lc_type, key)==0, "Check CACHED_FRAMEBUFFER_KEY offset"); } }
namespace { namespace check_CACHED_FRAMEBUFFER_FBO { using lc_type=Graphics::CachedFramebuffer; static_assert(__builtin_offsetof(lc_type, fbo)==108, "Check CACHED_FRAMEBUFFER_FBO offset"); } }
namespace { namespace check_CACHED_FRAMEBUFFER_DRAW_COUNT { using lc_type=Graphics::CachedFramebuffer; static_assert(__builtin_offsetof(lc_type, draw_count)==112, "Check CACHED_FRAMEBUFFER_DRAW_COUNT offset"); } }
namespace { namespace check_GRAPHICS_CURRENT_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, current_target_)==1600, "Check GRAPHICS_CURRENT_TARGET offset"); } }
namespace { namespace check_GRAPHICS_CURRENT_FBO { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, current_fbo_)==1712, "Check GRAPHICS_CURRENT_FBO offset"); } }
namespace { namespace check_GRAPHICS_CURRENT_DRAW_COUNT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, current_draw_count_)==1716, "Check GRAPHICS_CURRENT_DRAW_COUNT offset"); } }
namespace { namespace check_RENDER_TARGET_STATE_TARGET { using lc_type=Graphics::RenderTargetState; static_assert(__builtin_offsetof(lc_type, target)==0, "Check RENDER_TARGET_STATE_TARGET offset"); } }
namespace { namespace check_RENDER_TARGET_STATE_DRAW_COUNT { using lc_type=Graphics::RenderTargetState; static_assert(__builtin_offsetof(lc_type, draw_count)==112, "Check RENDER_TARGET_STATE_DRAW_COUNT offset"); } }
namespace { namespace check_GRAPHICS_RENDER_TARGET_STACK { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_target_stack)==1520, "Check GRAPHICS_RENDER_TARGET_STACK offset"); } }
namespace { namespace check_PIXEL_RECT_X { using lc_type=PixelRect; static_assert(__builtin_offsetof(lc_type, x)==0, "Check PIXEL_RECT_X offset"); } }
namespace { namespace check_PIXEL_RECT_Y { using lc_type=PixelRect; static_assert(__builtin_offsetof(lc_type, y)==4, "Check PIXEL_RECT_Y offset"); } }
namespace { namespace check_PIXEL_RECT_W { using lc_type=PixelRect; static_assert(__builtin_offsetof(lc_type, w)==8, "Check PIXEL_RECT_W offset"); } }
namespace { namespace check_PIXEL_RECT_H { using lc_type=PixelRect; static_assert(__builtin_offsetof(lc_type, h)==12, "Check PIXEL_RECT_H offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_GL_ID { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, gl_id)==4, "Check UNIFORM_RING_BUFFER_GL_ID offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_OFFSET { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, offset)==8, "Check UNIFORM_RING_BUFFER_OFFSET offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_NEXT_OFFSET { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, next_offset)==12, "Check UNIFORM_RING_BUFFER_NEXT_OFFSET offset"); } }
namespace { namespace check_ALLOCATION_PTR { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, ptr)==8, "Check ALLOCATION_PTR offset"); } }
namespace { namespace check_ALLOCATION_BUFFER { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check ALLOCATION_BUFFER offset"); } }
namespace { namespace check_ALLOCATION_OFFSET { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, offset)==4, "Check ALLOCATION_OFFSET offset"); } }
namespace { namespace check_GRAPHICS_MAX_UNIFORM_BLOCK_SIZE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, max_uniform_block_size_)==1740, "Check GRAPHICS_MAX_UNIFORM_BLOCK_SIZE offset"); } }
namespace { namespace check_GRAPHICS_MAX_TEXTURE_BUFFER_SIZE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, max_texture_buffer_size_)==1744, "Check GRAPHICS_MAX_TEXTURE_BUFFER_SIZE offset"); } }
namespace { namespace check_GRAPHICS_WIREFRAME { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, wireframe_)==1736, "Check GRAPHICS_WIREFRAME offset"); } }
namespace { namespace check_GRAPHICS_POINT_SIZE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, point_size_)==1732, "Check GRAPHICS_POINT_SIZE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
namespace { namespace check_GRAPHICS_VBO_ARRAY_BOUND { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vbo_array_bound)==1152, "Check GRAPHICS_VBO_ARRAY_BOUND offset"); } }
namespace { namespace check_GRAPHICS_VBO_ELEMENT_BOUND { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vbo_element_bound)==1156, "Check GRAPHICS_VBO_ELEMENT_BOUND offset"); } }
namespace { namespace check_GRAPHICS_VERTEX_LAYOUT_BOUND { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vertex_layout_bound_)==1800, "Check GRAPHICS_VERTEX_LAYOUT_BOUND offset"); } }
namespace { namespace check_GRAPHICS_SCENE_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, scene_dims)==1440, "Check GRAPHICS_SCENE_DIMS offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_GRAPHICS_SCREENSHOT_MODE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screenshot_mode)==292, "Check GRAPHICS_SCREENSHOT_MODE offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT_PATH { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot_path)==256, "Check GRAPHICS_QUEUED_SCREENSHOT_PATH offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot)==248, "Check GRAPHICS_QUEUED_SCREENSHOT offset"); } }
namespace { namespace check_GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, pre_screenshot_media_mode_state)==288, "Check GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE offset"); } }
namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_GRAPHICS_SETTINGS_CHANGED { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, settings_changed)==1519, "Check GRAPHICS_SETTINGS_CHANGED offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, depth_func_unset_)==4, "Check GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, depth_func_type_)==0, "Check GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE offset"); } }
namespace { namespace check_GRAPHICS_GL_LIB_LOADED { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, gl_lib_loaded_)==0, "Check GRAPHICS_GL_LIB_LOADED offset"); } }
namespace { namespace check_GRAPHICS_GL_CONTEXT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, gl_context)==56, "Check GRAPHICS_GL_CONTEXT offset"); } }
namespace { namespace check_GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, active_vertex_attrib_arrays)==64, "Check GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS offset"); } }
namespace { namespace check_GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, wanted_vertex_attrib_arrays)==80, "Check GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS offset"); } }
namespace { namespace check_GRAPHICS_MAX_VERTEX_ATTRIB_ARRAYS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, max_vertex_attrib_arrays)==84, "Check GRAPHICS_MAX_VERTEX_ATTRIB_ARRAYS offset"); } }
namespace { namespace check_GRAPHICS_SHADER { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, shader)==88, "Check GRAPHICS_SHADER offset"); } }
namespace { namespace check_GRAPHICS_DEPTH_PREPASS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, depth_prepass)==192, "Check GRAPHICS_DEPTH_PREPASS offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_SIZE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, shadow_size)==296, "Check GRAPHICS_SHADOW_SIZE offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_RES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_res)==312, "Check GRAPHICS_CASCADE_SHADOW_RES offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_RES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, shadow_res)==1000, "Check GRAPHICS_SHADOW_RES offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_framebuffer_exists)==1160, "Check GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS offset"); } }
namespace { namespace check_GRAPHICS_FRAMEBUFFER_EXISTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, framebuffer_exists)==1288, "Check GRAPHICS_FRAMEBUFFER_EXISTS offset"); } }
namespace { namespace check_GRAPHICS_OLD_FSAA_SAMPLES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, old_FSAA_samples)==1504, "Check GRAPHICS_OLD_FSAA_SAMPLES offset"); } }
namespace { namespace check_GRAPHICS_OLD_POST_EFFECTS_ENABLE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, old_post_effects_enable)==1516, "Check GRAPHICS_OLD_POST_EFFECTS_ENABLE offset"); } }
namespace { namespace check_GRAPHICS_FIRST_LOAD { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, first_load)==1517, "Check GRAPHICS_FIRST_LOAD offset"); } }
namespace { namespace check_GRAPHICS_OLD_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, old_render_dims)==1508, "Check GRAPHICS_OLD_RENDER_DIMS offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, dynamic_character_cubemap_)==0, "Check GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP offset"); } }
namespace { namespace check_GRAPHICS_MEDIA_MODE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, media_mode_)==52, "Check GRAPHICS_MEDIA_MODE offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_CLIENT_STATES { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, client_states_)==28, "Check GRAPHICS_SHADOW_STATE_CLIENT_STATES offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_STATE_CLIENT_ACTIVE_TEXTURES { using lc_type=GraphicsShadowState; static_assert(__builtin_offsetof(lc_type, client_active_textures_)==40, "Check GRAPHICS_SHADOW_STATE_CLIENT_ACTIVE_TEXTURES offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_COLOR_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_color_ref)==308, "Check GRAPHICS_CASCADE_SHADOW_COLOR_REF offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_color_tex)==1404, "Check GRAPHICS_SCREEN_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_VEL_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_vel_tex)==1408, "Check GRAPHICS_SCREEN_VEL_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_MV_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_mv_tex)==1416, "Check GRAPHICS_SCREEN_MV_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_RR_ALBEDO_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_rr_albedo_tex)==1424, "Check GRAPHICS_SCREEN_RR_ALBEDO_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_RR_SPECULAR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_rr_specular_tex)==1428, "Check GRAPHICS_SCREEN_RR_SPECULAR_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_RR_NORMAL_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_rr_normal_tex)==1432, "Check GRAPHICS_SCREEN_RR_NORMAL_TEX offset"); } }
namespace { namespace check_GRAPHICS_RR_GUIDES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, rr_guides)==1436, "Check GRAPHICS_RR_GUIDES offset"); } }
namespace { namespace check_GRAPHICS_POST_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_color_tex)==1456, "Check GRAPHICS_POST_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_POST_EFFECTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_effects)==196, "Check GRAPHICS_POST_EFFECTS offset"); } }
namespace { namespace check_POST_EFFECTS_TEMP_SCREEN_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, temp_screen_tex)==0, "Check POST_EFFECTS_TEMP_SCREEN_TEX offset"); } }
namespace { namespace check_POST_EFFECTS_TONE_MAPPED_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, tone_mapped_tex)==4, "Check POST_EFFECTS_TONE_MAPPED_TEX offset"); } }
namespace { namespace check_POST_EFFECTS_MOTION_BLUR_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, motion_blur_tex)==8, "Check POST_EFFECTS_MOTION_BLUR_TEX offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_target)==1164, "Check GRAPHICS_MULTISAMPLE_TARGET offset"); } }
namespace { namespace check_GRAPHICS_SCENE_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, scene_target)==1292, "Check GRAPHICS_SCENE_TARGET offset"); } }
namespace { namespace check_GRAPHICS_CURRENT_FULLSCREEN_TYPE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, currentFullscreenType)==96, "Check GRAPHICS_CURRENT_FULLSCREEN_TYPE offset"); } }
namespace { namespace check_SDL_DISPLAY_MODE_W { using lc_type=SDL_DisplayMode; static_assert(__builtin_offsetof(lc_type, w)==4, "Check SDL_DISPLAY_MODE_W offset"); } }
namespace { namespace check_SDL_DISPLAY_MODE_H { using lc_type=SDL_DisplayMode; static_assert(__builtin_offsetof(lc_type, h)==8, "Check SDL_DISPLAY_MODE_H offset"); } }
namespace { namespace check_SDL_DISPLAY_MODE_FORMAT { using lc_type=SDL_DisplayMode; static_assert(__builtin_offsetof(lc_type, format)==0, "Check SDL_DISPLAY_MODE_FORMAT offset"); } }
namespace { namespace check_GRAPHICS_FEATURES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, features_)==1, "Check GRAPHICS_FEATURES offset"); } }
namespace { namespace check_GRAPHICS_VENDOR { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vendor)==208, "Check GRAPHICS_VENDOR offset"); } }
namespace { namespace check_GRAPHICS_DRAWING_SHADOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, drawing_shadow)==1004, "Check GRAPHICS_DRAWING_SHADOW offset"); } }
namespace { namespace check_GRAPHICS_LINE_WIDTH { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, line_width)==1728, "Check GRAPHICS_LINE_WIDTH offset"); } }
namespace { namespace check_GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, use_sample_alpha_to_coverage)==1496, "Check GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_GRAPHICS_OLD_TEMPORAL_AA { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, old_temporal_aa)==1420, "Check GRAPHICS_OLD_TEMPORAL_AA offset"); } }
namespace { namespace check_GRAPHICS_OLD_SCENE_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, old_scene_dims)==1448, "Check GRAPHICS_OLD_SCENE_DIMS offset"); } }
namespace { namespace check_GRAPHICS_OLD_RR_GUIDES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, old_rr_guides)==1437, "Check GRAPHICS_OLD_RR_GUIDES offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_color_tex)==1276, "Check GRAPHICS_MULTISAMPLE_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_VEL_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_vel_tex)==1280, "Check GRAPHICS_MULTISAMPLE_VEL_TEX offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_depth_tex)==1284, "Check GRAPHICS_MULTISAMPLE_DEPTH_TEX offset"); } }
namespace { namespace check_GRAPHICS_NOISE_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, noise_ref)==216, "Check GRAPHICS_NOISE_REF offset"); } }
namespace { namespace check_GRAPHICS_PURE_NOISE_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, pure_noise_ref)==232, "Check GRAPHICS_PURE_NOISE_REF offset"); } }
namespace { namespace check_GRAPHICS_MAX_TEXTURE_UNITS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, max_texture_units)==1500, "Check GRAPHICS_MAX_TEXTURE_UNITS offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, seamless_cubemaps_)==1, "Check GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS offset"); } }
namespace { namespace check_GRAPHICS_VAO { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vao_)==68, "Check GRAPHICS_VAO offset"); } }
namespace { namespace check_GRAPHICS_VAO_CONTEXT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, vao_context_)==72, "Check GRAPHICS_VAO_CONTEXT offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, motion_blur_amount_)==4, "Check GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT offset"); } }
namespace { namespace check_GRAPHICS_RENDER_OUTPUT_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_output_dims)==1764, "Check GRAPHICS_RENDER_OUTPUT_DIMS offset"); } }
namespace { namespace check_STATE_BLEND { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend)==0, "Check STATE_BLEND offset"); } }
namespace { namespace check_STATE_BLEND_SRC { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check STATE_BLEND_SRC offset"); } }
namespace { namespace check_STATE_BLEND_DST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check STATE_BLEND_DST offset"); } }
namespace { namespace check_STATE_BLEND_ALPHA_SRC { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_alpha_src)==12, "Check STATE_BLEND_ALPHA_SRC offset"); } }
namespace { namespace check_STATE_BLEND_ALPHA_DST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, blend_alpha_dst)==16, "Check STATE_BLEND_ALPHA_DST offset"); } }
namespace { namespace check_STATE_DEPTH_TEST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, depth_test)==20, "Check STATE_DEPTH_TEST offset"); } }
namespace { namespace check_STATE_DEPTH_WRITE { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, depth_write)==21, "Check STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_STATE_DEPTH_FUNC { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, depth_func)==24, "Check STATE_DEPTH_FUNC offset"); } }
namespace { namespace check_STATE_CULL { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, cull)==28, "Check STATE_CULL offset"); } }
namespace { namespace check_STATE_POLYGON_OFFSET { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, polygon_offset)==29, "Check STATE_POLYGON_OFFSET offset"); } }
namespace { namespace check_STATE_ALPHA_TO_COVERAGE { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, alpha_to_coverage)==30, "Check STATE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_STATE_COLOR_MASK { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, color_mask)==31, "Check STATE_COLOR_MASK offset"); } }
namespace { namespace check_STATE_WIREFRAME { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, wireframe)==32, "Check STATE_WIREFRAME offset"); } }
namespace { namespace check_STATE_LINE_WIDTH { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, line_width)==36, "Check STATE_LINE_WIDTH offset"); } }
namespace { namespace check_STATE_SCISSOR_TEST { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, scissor_test)==40, "Check STATE_SCISSOR_TEST offset"); } }
namespace { namespace check_STATE_SCISSOR { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, scissor)==44, "Check STATE_SCISSOR offset"); } }
namespace { namespace check_STATE_VIEWPORT { using lc_type=VkDraw::State; static_assert(__builtin_offsetof(lc_type, viewport)==60, "Check STATE_VIEWPORT offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_SHADERS_PROGRAMS { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, programs)==24, "Check SHADERS_PROGRAMS offset"); } }
namespace { namespace check_PROGRAM_GL_PROGRAM { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, gl_program)==0, "Check PROGRAM_GL_PROGRAM offset"); } }
namespace { namespace check_STATS_PIPELINES { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, pipelines)==8, "Check STATS_PIPELINES offset"); } }
namespace { namespace check_FRAME_DIAG_SLOT_WAIT_MS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, slot_wait_ms)==16, "Check FRAME_DIAG_SLOT_WAIT_MS offset"); } }
namespace { namespace check_FRAME_DIAG_SUBMITS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, submits)==0, "Check FRAME_DIAG_SUBMITS offset"); } }
namespace { namespace check_FRAME_DIAG_WAITS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, waits)==4, "Check FRAME_DIAG_WAITS offset"); } }
namespace { namespace check_FRAME_DIAG_WAIT_MS { using lc_type=VkBackend::FrameDiag; static_assert(__builtin_offsetof(lc_type, wait_ms)==8, "Check FRAME_DIAG_WAIT_MS offset"); } }
namespace { namespace check_PROGRAM_NAME { using lc_type=Program; static_assert(__builtin_offsetof(lc_type, name)==8, "Check PROGRAM_NAME offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_ATTRIB_NAME { using lc_type=VertexLayout::Attrib; static_assert(__builtin_offsetof(lc_type, name)==0, "Check ATTRIB_NAME offset"); } }
namespace { namespace check_ATTRIB_BINDING { using lc_type=VertexLayout::Attrib; static_assert(__builtin_offsetof(lc_type, binding)==32, "Check ATTRIB_BINDING offset"); } }
namespace { namespace check_ATTRIB_SIZE { using lc_type=VertexLayout::Attrib; static_assert(__builtin_offsetof(lc_type, size)==36, "Check ATTRIB_SIZE offset"); } }
namespace { namespace check_ATTRIB_TYPE { using lc_type=VertexLayout::Attrib; static_assert(__builtin_offsetof(lc_type, type)==40, "Check ATTRIB_TYPE offset"); } }
namespace { namespace check_ATTRIB_NORMALIZED { using lc_type=VertexLayout::Attrib; static_assert(__builtin_offsetof(lc_type, normalized)==44, "Check ATTRIB_NORMALIZED offset"); } }
namespace { namespace check_ATTRIB_OFFSET { using lc_type=VertexLayout::Attrib; static_assert(__builtin_offsetof(lc_type, offset)==48, "Check ATTRIB_OFFSET offset"); } }
namespace { namespace check_VERTEX_LAYOUT_ATTRIBS { using lc_type=VertexLayout; static_assert(__builtin_offsetof(lc_type, attribs)==0, "Check VERTEX_LAYOUT_ATTRIBS offset"); } }
namespace { namespace check_VERTEX_LAYOUT_DIVISORS { using lc_type=VertexLayout; static_assert(__builtin_offsetof(lc_type, divisors)==24, "Check VERTEX_LAYOUT_DIVISORS offset"); } }
namespace { namespace check_VERTEX_LAYOUT_PROGRAM_VAO { using lc_type=VertexLayout; static_assert(__builtin_offsetof(lc_type, program_vao)==72, "Check VERTEX_LAYOUT_PROGRAM_VAO offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_VERTEX_LAYOUT_VAOS { using lc_type=VertexLayout; static_assert(__builtin_offsetof(lc_type, vaos)==48, "Check VERTEX_LAYOUT_VAOS offset"); } }
namespace { namespace check_VAO_LOCATIONS { using lc_type=VertexLayout::Vao; static_assert(__builtin_offsetof(lc_type, locations)==8, "Check VAO_LOCATIONS offset"); } }
namespace { namespace check_VAO_VAO { using lc_type=VertexLayout::Vao; static_assert(__builtin_offsetof(lc_type, vao)==0, "Check VAO_VAO offset"); } }
namespace { namespace check_VAO_ENABLED { using lc_type=VertexLayout::Vao; static_assert(__builtin_offsetof(lc_type, enabled)==32, "Check VAO_ENABLED offset"); } }
namespace { namespace check_GRAPHICS_LAYOUT_VAO_BOUND { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, layout_vao_bound_)==1804, "Check GRAPHICS_LAYOUT_VAO_BOUND offset"); } }
namespace { namespace check_VERTEX_ATTRIB_LOCATION { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, location)==0, "Check VERTEX_ATTRIB_LOCATION offset"); } }
namespace { namespace check_VERTEX_ATTRIB_BINDING { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, binding)==4, "Check VERTEX_ATTRIB_BINDING offset"); } }
namespace { namespace check_VERTEX_ATTRIB_SIZE { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, size)==8, "Check VERTEX_ATTRIB_SIZE offset"); } }
namespace { namespace check_VERTEX_ATTRIB_TYPE { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, type)==12, "Check VERTEX_ATTRIB_TYPE offset"); } }
namespace { namespace check_VERTEX_ATTRIB_NORMALIZED { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, normalized)==16, "Check VERTEX_ATTRIB_NORMALIZED offset"); } }
namespace { namespace check_VERTEX_ATTRIB_OFFSET { using lc_type=VkDraw::VertexAttrib; static_assert(__builtin_offsetof(lc_type, offset)==20, "Check VERTEX_ATTRIB_OFFSET offset"); } }
namespace { namespace check_VERTEX_INPUT_ATTRIBS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, attribs)==0, "Check VERTEX_INPUT_ATTRIBS offset"); } }
namespace { namespace check_VERTEX_INPUT_BUFFERS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, buffers)==24, "Check VERTEX_INPUT_BUFFERS offset"); } }
namespace { namespace check_VERTEX_INPUT_OFFSETS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, offsets)==88, "Check VERTEX_INPUT_OFFSETS offset"); } }
namespace { namespace check_VERTEX_INPUT_STRIDES { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, strides)==208, "Check VERTEX_INPUT_STRIDES offset"); } }
namespace { namespace check_VERTEX_INPUT_DIVISORS { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, divisors)==328, "Check VERTEX_INPUT_DIVISORS offset"); } }
namespace { namespace check_VERTEX_INPUT_ELEMENT_BUFFER { using lc_type=VkDraw::VertexInput; static_assert(__builtin_offsetof(lc_type, element_buffer)==388, "Check VERTEX_INPUT_ELEMENT_BUFFER offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_target)==428, "Check GRAPHICS_STATIC_SHADOW_TARGET offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_target)==316, "Check GRAPHICS_CASCADE_SHADOW_TARGET offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_COLOR_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_color_target)==540, "Check GRAPHICS_CASCADE_SHADOW_COLOR_TARGET offset"); } }
static_assert(
    sizeof(VkDraw::Target)==112 &&
    __builtin_offsetof(VkDraw::TargetAttachment,layer)==8 &&
    __builtin_offsetof(VkDraw::Target,color)==0 &&
    sizeof(decltype(VkDraw::Target::color))==96 &&
    __builtin_offsetof(VkDraw::Target,depth)==100 &&
    sizeof(decltype(VkDraw::Target::depth))==12, "Check target defaults");
static_assert(sizeof(glad_glClear) == 8, "Global layout of glad_glClear");
static_assert(sizeof(glad_glEnable) == 8, "Global layout of glad_glEnable");
static_assert(sizeof(glad_glDisable) == 8, "Global layout of glad_glDisable");
static_assert(sizeof(glad_glColorMask) == 8, "Global layout of glad_glColorMask");
static_assert(sizeof(g_draw_vr) == 1, "Global layout of g_draw_vr");
static_assert(sizeof(g_simple_water) == 1, "Global layout of g_simple_water");
static_assert(sizeof(g_particle_field_simple) == 1, "Global layout of g_particle_field_simple");
static_assert(sizeof(g_attrib_envobj_instancing_enabled) == 1, "Global layout of g_attrib_envobj_instancing_enabled");
static_assert(sizeof(glad_glScissor) == 8, "Global layout of glad_glScissor");
static_assert(sizeof(glad_glViewport) == 8, "Global layout of glad_glViewport");
static_assert(sizeof(glad_glDepthMask) == 8, "Global layout of glad_glDepthMask");
static_assert(sizeof(glad_glNamedFramebufferDrawBuffers) == 8, "Global layout of glad_glNamedFramebufferDrawBuffers");
static_assert(sizeof(glad_glNamedFramebufferDrawBuffer) == 8, "Global layout of glad_glNamedFramebufferDrawBuffer");
static_assert(sizeof(glad_glCreateFramebuffers) == 8, "Global layout of glad_glCreateFramebuffers");
static_assert(sizeof(glad_glNamedFramebufferTexture) == 8, "Global layout of glad_glNamedFramebufferTexture");
static_assert(sizeof(glad_glNamedFramebufferTextureLayer) == 8, "Global layout of glad_glNamedFramebufferTextureLayer");
static_assert(sizeof(glad_glNamedFramebufferReadBuffer) == 8, "Global layout of glad_glNamedFramebufferReadBuffer");
static_assert(sizeof(glad_glCheckNamedFramebufferStatus) == 8, "Global layout of glad_glCheckNamedFramebufferStatus");
static_assert(sizeof(glad_glBindFramebuffer) == 8, "Global layout of glad_glBindFramebuffer");
static_assert(sizeof(glad_glClearColor) == 8, "Global layout of glad_glClearColor");
static_assert(sizeof(glad_glBlitNamedFramebuffer) == 8, "Global layout of glad_glBlitNamedFramebuffer");
static_assert(sizeof(glad_glReadPixels) == 8, "Global layout of glad_glReadPixels");
static_assert(sizeof(glad_glBindBufferRange) == 8, "Global layout of glad_glBindBufferRange");
static_assert(sizeof(glad_glGetIntegerv) == 8, "Global layout of glad_glGetIntegerv");
static_assert(sizeof(glad_glCreateQueries) == 8, "Global layout of glad_glCreateQueries");
static_assert(sizeof(glad_glDeleteQueries) == 8, "Global layout of glad_glDeleteQueries");
static_assert(sizeof(glad_glBeginQuery) == 8, "Global layout of glad_glBeginQuery");
static_assert(sizeof(glad_glEndQuery) == 8, "Global layout of glad_glEndQuery");
static_assert(sizeof(glad_glQueryCounter) == 8, "Global layout of glad_glQueryCounter");
static_assert(sizeof(glad_glGetQueryObjectuiv) == 8, "Global layout of glad_glGetQueryObjectuiv");
static_assert(sizeof(glad_glGetQueryObjectui64v) == 8, "Global layout of glad_glGetQueryObjectui64v");
static_assert(sizeof(GLAD_GL_VERSION_4_3) == 4, "Global layout of GLAD_GL_VERSION_4_3");
static_assert(sizeof(glad_glPushDebugGroup) == 8, "Global layout of glad_glPushDebugGroup");
static_assert(sizeof(glad_glPopDebugGroup) == 8, "Global layout of glad_glPopDebugGroup");
static_assert(sizeof(glad_glPolygonMode) == 8, "Global layout of glad_glPolygonMode");
static_assert(sizeof(glad_glPointSize) == 8, "Global layout of glad_glPointSize");
static_assert(sizeof(glad_glScissorIndexed) == 8, "Global layout of glad_glScissorIndexed");
static_assert(sizeof(glad_glViewportIndexedf) == 8, "Global layout of glad_glViewportIndexedf");
static_assert(sizeof(glad_glFlush) == 8, "Global layout of glad_glFlush");
static_assert(sizeof(glad_glDeleteFramebuffers) == 8, "Global layout of glad_glDeleteFramebuffers");
static_assert(sizeof(glad_glBindBuffer) == 8, "Global layout of glad_glBindBuffer");
static_assert(sizeof(glad_glBlendFuncSeparate) == 8, "Global layout of glad_glBlendFuncSeparate");
static_assert(sizeof(glad_glDepthFunc) == 8, "Global layout of glad_glDepthFunc");
static_assert(sizeof(glad_glGetError) == 8, "Global layout of glad_glGetError");
static_assert(sizeof(glad_glCheckFramebufferStatus) == 8, "Global layout of glad_glCheckFramebufferStatus");
static_assert(sizeof(GLAD_GL_VERSION_4_6) == 4, "Global layout of GLAD_GL_VERSION_4_6");
static_assert(sizeof(GLAD_GL_EXT_texture_filter_anisotropic) == 4, "Global layout of GLAD_GL_EXT_texture_filter_anisotropic");
static_assert(sizeof(glad_glGetFloatv) == 8, "Global layout of glad_glGetFloatv");
static_assert(sizeof(g_opengl_callback_error_dialog) == 1, "Global layout of g_opengl_callback_error_dialog");
static_assert(sizeof(g_render_backend) == 4, "Global layout of g_render_backend");
static_assert(sizeof(glad_glGetString) == 8, "Global layout of glad_glGetString");
static_assert(sizeof(g_s3tc_dxt5_support) == 1, "Global layout of g_s3tc_dxt5_support");
static_assert(sizeof(g_s3tc_dxt5_textures) == 1, "Global layout of g_s3tc_dxt5_textures");
static_assert(sizeof(glad_glDebugMessageCallback) == 8, "Global layout of glad_glDebugMessageCallback");
static_assert(sizeof(glad_glDebugMessageInsert) == 8, "Global layout of glad_glDebugMessageInsert");
static_assert(sizeof(GLAD_GL_ARB_debug_output) == 4, "Global layout of GLAD_GL_ARB_debug_output");
static_assert(sizeof(glad_glDebugMessageCallbackARB) == 8, "Global layout of glad_glDebugMessageCallbackARB");
static_assert(sizeof(GLAD_GL_AMD_debug_output) == 4, "Global layout of GLAD_GL_AMD_debug_output");
static_assert(sizeof(glad_glDebugMessageEnableAMD) == 8, "Global layout of glad_glDebugMessageEnableAMD");
static_assert(sizeof(glad_glDebugMessageCallbackAMD) == 8, "Global layout of glad_glDebugMessageCallbackAMD");
static_assert(sizeof(g_attrib_envobj_instancing_support) == 1, "Global layout of g_attrib_envobj_instancing_support");
static_assert(sizeof(GLAD_GL_VERSION_3_0) == 4, "Global layout of GLAD_GL_VERSION_3_0");
static_assert(sizeof(GLAD_GL_EXT_framebuffer_object) == 4, "Global layout of GLAD_GL_EXT_framebuffer_object");
static_assert(sizeof(GLAD_GL_ARB_framebuffer_object) == 4, "Global layout of GLAD_GL_ARB_framebuffer_object");
static_assert(sizeof(GLAD_GL_EXT_framebuffer_multisample) == 4, "Global layout of GLAD_GL_EXT_framebuffer_multisample");
static_assert(sizeof(GLAD_GL_ARB_instanced_arrays) == 4, "Global layout of GLAD_GL_ARB_instanced_arrays");
static_assert(sizeof(glad_glClipControl) == 8, "Global layout of glad_glClipControl");
static_assert(sizeof(glad_glClearDepth) == 8, "Global layout of glad_glClearDepth");
static_assert(sizeof(GLAD_GL_ARB_texture_float) == 4, "Global layout of GLAD_GL_ARB_texture_float");
static_assert(sizeof(glad_glBlendFunc) == 8, "Global layout of glad_glBlendFunc");
static_assert(sizeof(GLAD_GL_VERSION_4_0) == 4, "Global layout of GLAD_GL_VERSION_4_0");
static_assert(sizeof(GLAD_GL_ARB_tessellation_shader) == 4, "Global layout of GLAD_GL_ARB_tessellation_shader");
static_assert(sizeof(glad_glPatchParameteri) == 8, "Global layout of glad_glPatchParameteri");
static_assert(sizeof(last_shadow_update_time) == 4, "Global layout of last_shadow_update_time");
static_assert(sizeof(glad_glGenVertexArrays) == 8, "Global layout of glad_glGenVertexArrays");
static_assert(sizeof(glad_glBindVertexArray) == 8, "Global layout of glad_glBindVertexArray");
static_assert(sizeof(GLAD_GL_ARB_texture_cube_map_array) == 4, "Global layout of GLAD_GL_ARB_texture_cube_map_array");
static_assert(sizeof(GLAD_GL_EXT_texture_compression_s3tc) == 4, "Global layout of GLAD_GL_EXT_texture_compression_s3tc");
static_assert(sizeof(GLAD_GL_EXT_texture_sRGB) == 4, "Global layout of GLAD_GL_EXT_texture_sRGB");
static_assert(sizeof(g_gamma_correct_final_output) == 1, "Global layout of g_gamma_correct_final_output");
static_assert(sizeof(glad_glLineWidth) == 8, "Global layout of glad_glLineWidth");
static_assert(sizeof(GLAD_GL_NVX_gpu_memory_info) == 4, "Global layout of GLAD_GL_NVX_gpu_memory_info");
static_assert(sizeof(GLAD_GL_ATI_meminfo) == 4, "Global layout of GLAD_GL_ATI_meminfo");
static_assert(sizeof(GLAD_GL_VERSION_3_2) == 4, "Global layout of GLAD_GL_VERSION_3_2");
static_assert(sizeof(GLAD_GL_ARB_seamless_cube_map) == 4, "Global layout of GLAD_GL_ARB_seamless_cube_map");
static_assert(sizeof(GLAD_GL_ARB_seamless_cubemap_per_texture) == 4, "Global layout of GLAD_GL_ARB_seamless_cubemap_per_texture");
static_assert(
    sizeof(VkDraw::State)==76 &&
    __builtin_offsetof(VkDraw::State,blend_src)==4 &&
    sizeof(decltype(VkDraw::State::blend_src))==4 &&
    __builtin_offsetof(VkDraw::State,blend_alpha_src)==12 &&
    sizeof(decltype(VkDraw::State::blend_alpha_src))==4 &&
    __builtin_offsetof(VkDraw::State,depth_write)==21 &&
    sizeof(decltype(VkDraw::State::depth_write))==1 &&
    __builtin_offsetof(VkDraw::State,depth_func)==24 &&
    sizeof(decltype(VkDraw::State::depth_func))==4 &&
    __builtin_offsetof(VkDraw::State,color_mask)==31 &&
    sizeof(decltype(VkDraw::State::color_mask))==1 &&
    __builtin_offsetof(VkDraw::State,line_width)==36 &&
    sizeof(decltype(VkDraw::State::line_width))==4, "Check draw_state defaults");
static_assert(sizeof(glad_glDrawArrays) == 8, "Global layout of glad_glDrawArrays");
static_assert(sizeof(glad_glDrawElements) == 8, "Global layout of glad_glDrawElements");
static_assert(sizeof(glad_glDrawElementsInstanced) == 8, "Global layout of glad_glDrawElementsInstanced");
static_assert(sizeof(glad_glDrawRangeElements) == 8, "Global layout of glad_glDrawRangeElements");
static_assert(sizeof(glad_glCreateVertexArrays) == 8, "Global layout of glad_glCreateVertexArrays");
static_assert(sizeof(glad_glVertexArrayAttribFormat) == 8, "Global layout of glad_glVertexArrayAttribFormat");
static_assert(sizeof(glad_glVertexArrayAttribBinding) == 8, "Global layout of glad_glVertexArrayAttribBinding");
static_assert(sizeof(glad_glVertexArrayBindingDivisor) == 8, "Global layout of glad_glVertexArrayBindingDivisor");
static_assert(sizeof(glad_glVertexArrayVertexBuffer) == 8, "Global layout of glad_glVertexArrayVertexBuffer");
static_assert(
    sizeof(VkDraw::VertexInput)==392 &&
    __builtin_offsetof(VkDraw::VertexInput,attribs)==0 &&
    std::is_trivially_destructible<decltype(VkDraw::VertexInput::attribs)::value_type>::value &&
    sizeof(decltype(VkDraw::VertexInput::attribs))==24 &&
    alignof(decltype(VkDraw::VertexInput::attribs)::value_type)<=alignof(long double), "Check VkDraw::VertexInput destruction");
static_assert(sizeof(VkDraw::VertexInput)==392, "Check vertex_input defaults");
static_assert(
    sizeof(VkDraw::VertexAttrib)==24 &&
    __builtin_offsetof(VkDraw::VertexAttrib,size)==8 &&
    sizeof(decltype(VkDraw::VertexAttrib::size))==4 &&
    __builtin_offsetof(VkDraw::VertexAttrib,type)==12 &&
    sizeof(decltype(VkDraw::VertexAttrib::type))==4, "Check vertex_attrib defaults");
static_assert(sizeof(glad_glEnableVertexArrayAttrib) == 8, "Global layout of glad_glEnableVertexArrayAttrib");
static_assert(sizeof(glad_glDisableVertexArrayAttrib) == 8, "Global layout of glad_glDisableVertexArrayAttrib");
static_assert(sizeof(glad_glVertexArrayElementBuffer) == 8, "Global layout of glad_glVertexArrayElementBuffer");
static_assert(sizeof(glad_glEnableVertexAttribArray) == 8, "Global layout of glad_glEnableVertexAttribArray");
static_assert(sizeof(glad_glDisableVertexAttribArray) == 8, "Global layout of glad_glDisableVertexAttribArray");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(double) == 8, "Element size for double");

static_assert(sizeof(std::deque<double>::iterator)==32 && std::__deque_buf_size(sizeof(double))==64, "frame history blocks");

static_assert(sizeof(GraphicsConfig)==80 && alignof(GraphicsConfig)==4, "render settings");
static_assert(__builtin_offsetof(GraphicsConfig, dynamic_character_cubemap_)==0, "GraphicsConfig dynamic_character_cubemap_");
static_assert(__builtin_offsetof(GraphicsConfig, seamless_cubemaps_)==1, "GraphicsConfig seamless_cubemaps_");
static_assert(__builtin_offsetof(GraphicsConfig, motion_blur_amount_)==4, "GraphicsConfig motion_blur_amount_");
static_assert(__builtin_offsetof(GraphicsConfig, simple_fog_)==8, "GraphicsConfig simple_fog_");
static_assert(__builtin_offsetof(GraphicsConfig, depth_of_field_)==9, "GraphicsConfig depth_of_field_");
static_assert(__builtin_offsetof(GraphicsConfig, depth_of_field_reduced_)==10, "GraphicsConfig depth_of_field_reduced_");
static_assert(__builtin_offsetof(GraphicsConfig, detail_objects_)==11, "GraphicsConfig detail_objects_");
static_assert(__builtin_offsetof(GraphicsConfig, detail_object_decals_)==12, "GraphicsConfig detail_object_decals_");
static_assert(__builtin_offsetof(GraphicsConfig, detail_object_lowres_)==13, "GraphicsConfig detail_object_lowres_");
static_assert(__builtin_offsetof(GraphicsConfig, detail_object_shadows_)==14, "GraphicsConfig detail_object_shadows_");
static_assert(__builtin_offsetof(GraphicsConfig, anisotropy_)==16, "GraphicsConfig anisotropy_");
static_assert(__builtin_offsetof(GraphicsConfig, FSAA_samples_)==20, "GraphicsConfig FSAA_samples_");
static_assert(__builtin_offsetof(GraphicsConfig, temporal_aa_)==24, "GraphicsConfig temporal_aa_");
static_assert(__builtin_offsetof(GraphicsConfig, full_screen_)==28, "GraphicsConfig full_screen_");
static_assert(__builtin_offsetof(GraphicsConfig, target_monitor_)==32, "GraphicsConfig target_monitor_");
static_assert(__builtin_offsetof(GraphicsConfig, screen_width_)==36, "GraphicsConfig screen_width_");
static_assert(__builtin_offsetof(GraphicsConfig, screen_height_)==40, "GraphicsConfig screen_height_");
static_assert(__builtin_offsetof(GraphicsConfig, split_screen_)==44, "GraphicsConfig split_screen_");
static_assert(__builtin_offsetof(GraphicsConfig, texture_reduce_)==48, "GraphicsConfig texture_reduce_");
static_assert(__builtin_offsetof(GraphicsConfig, texture_reduction_factor_)==52, "GraphicsConfig texture_reduction_factor_");
static_assert(__builtin_offsetof(GraphicsConfig, vSync_)==56, "GraphicsConfig vSync_");
static_assert(__builtin_offsetof(GraphicsConfig, limit_fps_in_game_)==57, "GraphicsConfig limit_fps_in_game_");
static_assert(__builtin_offsetof(GraphicsConfig, max_frame_rate_)==60, "GraphicsConfig max_frame_rate_");
static_assert(__builtin_offsetof(GraphicsConfig, blood_)==64, "GraphicsConfig blood_");
static_assert(__builtin_offsetof(GraphicsConfig, blood_color_)==68, "GraphicsConfig blood_color_");
static_assert(__builtin_offsetof(Graphics, shadow_state_.gl_state_)==12,"GRAPHICS_CURRENT_GL_STATE");
static_assert(__builtin_offsetof(GraphicsFeatures, frame_buffer_fsaa_enabled_)==1,"GRAPHICS_FEATURES_FRAME_BUFFER_FSAA_ENABLED");
static_assert(__builtin_offsetof(GraphicsFeatures, HDR_enable_)==0,"GRAPHICS_FEATURES_HDR_ENABLE");
static_assert(__builtin_offsetof(Graphics, shadow_state_.scissor_test_)==50,"GRAPHICS_SCISSOR_TEST_ENABLED");
static_assert(sizeof(ivec2) == 8 && alignof(ivec2) <= 16 &&
              std::is_trivially_copy_constructible<ivec2>::value && std::is_trivially_destructible<ivec2>::value);

static_assert(sizeof(Graphics::CachedFramebuffer) == 116 && std::is_trivially_copyable<Graphics::CachedFramebuffer>::value, "Rust value assignment");
static_assert(sizeof(Graphics::RenderTargetKey) == 108 && std::is_trivially_copyable<Graphics::RenderTargetKey>::value, "Rust value assignment");

// See graphics/vertex_layout.rs for element lifetimes.
static_assert(sizeof(VertexLayout) == 96 && sizeof(VertexLayout::Attrib) == 56 &&
              sizeof(VertexLayout::Vao) == 40 &&
              std::is_nothrow_move_constructible<VertexLayout::Attrib>::value &&
              std::is_nothrow_move_constructible<VertexLayout::Vao>::value,
              "shared vertex layout");
static_assert(sizeof(RenderTarget)==112 && sizeof(RenderTarget::Attachment)==12);
static_assert(RenderTarget::kMaxColor==8 && sizeof(PixelRect)==16);
static_assert(GL_RGBA==0x1908);

static_assert(__builtin_offsetof(Graphics, media_mode_) == 52 && sizeof(((Graphics*)nullptr)->media_mode_) == 1, "Check GRAPHICS_MEDIA_MODE view");

static_assert(sizeof(unsigned char) == 1 && std::is_trivially_destructible<unsigned char>::value, "Rust allocation layout");

static_assert(sizeof(Graphics::RenderTargetState)==116 && offsetof(Graphics::RenderTargetState,draw_count)==112 && sizeof(ViewportDims)==16);
