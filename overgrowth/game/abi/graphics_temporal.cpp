// ABI storage, native library calls and class dispatch for Graphics/temporal.
// Game logic lives in ../src/graphics/temporal.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: temporal.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See temporal.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "temporal.h"

#include <Graphics/camera.h>
#include <Graphics/glstate.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/vbocontainer.h>
#include <Graphics/render_backend.h>
#include <Graphics/raytrace.h>
#include <Graphics/Vulkan/vk_ffx.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Graphics/Vulkan/vk_ngx.h>
#include <Internal/profiler.h>
#include <Internal/config.h>
#include <Logging/logdata.h>

#include <cstddef>

#include <algorithm>
#include <chrono>
#include <cmath>

namespace Temporal {
namespace {

// Check the texture offsets and the history passed to the temporal resolver.
enum Resolver { kResolverNone, kResolverTAA, kResolverDLSS, kResolverFSR };
static_assert(kOff == 0 && kTAA == 1 && kDLAA == 2 && kDLSSUltraPerformance == 6 && kFSRNative == 7 &&
              kFSRUltraPerformance == 11);

struct TemporalHistory {
    uint64_t frame = 0;
    int width = 0, height = 0, out_width = 0, out_height = 0;
    int phases = 8, current = 0, resolver = kResolverNone;
    bool in_scene = false, pending = false, have_prev = false, history_valid = false, opaque_drawn = false;
    vec2 jitter;
    mat4 view_proj, prev_view_proj, view, proj;
    vec3 prev_cam_pos, prev_cam_dir;
    float camera_near = 0.1f, fov_vertical = 1.0f, frame_ms = 16.7f;
};

struct State : TemporalHistory {
    TextureRef history[2], motion, output, opaque, reactive;
    std::chrono::steady_clock::time_point last_scene;
};
static_assert(sizeof(State)==376,"Temporal history size");

struct TemporalSetup {
    float clip_jitter[2], lod_bias;
    bool resize, release_output;
};
struct TemporalResolve {
    mat4 reprojection;
    int write, read, requested, quality;
    float taa_history;
    bool reset;
};
struct TemporalPost {
    int source_width, source_height, resolver;
    float sharpness;
    bool resize;
};
static_assert(sizeof(TemporalHistory) == 344 && offsetof(TemporalHistory, view_proj) == 52 &&
              offsetof(TemporalHistory, frame_ms) == 340);
static_assert(sizeof(TemporalSetup) == 16 && sizeof(TemporalResolve) == 88 && sizeof(TemporalPost) == 20);
extern "C" {
int lich_temporal_resolver(int);
float lich_temporal_scale(int, float);
void lich_temporal_reset(TemporalHistory&);
bool lich_temporal_prepare(TemporalHistory&, bool, bool, const int*, float, TemporalSetup&);
void lich_temporal_begin(TemporalHistory&, const mat4&, const mat4&, float, float);
bool lich_temporal_end(TemporalHistory&);
bool lich_temporal_take(TemporalHistory&, int, bool, TemporalResolve&);
void lich_temporal_vectors(const TemporalHistory&, float, float, float&, float&, float&, float&);
void lich_temporal_ray_view(const TemporalHistory&, float*, float*);
void lich_temporal_post(const TemporalHistory&, bool, bool, float, int, int, TemporalPost&);
void lich_temporal_commit(TemporalHistory&, const TemporalPost&);
}

}  // namespace

}  // namespace Temporal

namespace { namespace check_TEMPORAL_HISTORY_WIDTH { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, width)==8, "Check TEMPORAL_HISTORY_WIDTH offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_HEIGHT { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, height)==12, "Check TEMPORAL_HISTORY_HEIGHT offset"); } }
namespace { namespace check_TEMPORAL_SETUP_RESIZE { using lc_type=Temporal::TemporalSetup; static_assert(__builtin_offsetof(lc_type, resize)==12, "Check TEMPORAL_SETUP_RESIZE offset"); } }
namespace { namespace check_STATE_HISTORY { using lc_type=Temporal::State; static_assert(__builtin_offsetof(lc_type, history)==344, "Check STATE_HISTORY offset"); } }
namespace { namespace check_STATE_MOTION { using lc_type=Temporal::State; static_assert(__builtin_offsetof(lc_type, motion)==352, "Check STATE_MOTION offset"); } }
namespace { namespace check_STATE_OPAQUE { using lc_type=Temporal::State; static_assert(__builtin_offsetof(lc_type, opaque)==360, "Check STATE_OPAQUE offset"); } }
namespace { namespace check_STATE_REACTIVE { using lc_type=Temporal::State; static_assert(__builtin_offsetof(lc_type, reactive)==364, "Check STATE_REACTIVE offset"); } }
namespace { namespace check_STATE_OUTPUT { using lc_type=Temporal::State; static_assert(__builtin_offsetof(lc_type, output)==356, "Check STATE_OUTPUT offset"); } }
namespace { namespace check_TEMPORAL_SETUP_RELEASE_OUTPUT { using lc_type=Temporal::TemporalSetup; static_assert(__builtin_offsetof(lc_type, release_output)==13, "Check TEMPORAL_SETUP_RELEASE_OUTPUT offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_IN_SCENE { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, in_scene)==36, "Check TEMPORAL_HISTORY_IN_SCENE offset"); } }
namespace { namespace check_GRAPHICS_RR_GUIDES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, rr_guides)==1436, "Check GRAPHICS_RR_GUIDES offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_MV_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_mv_tex)==1416, "Check GRAPHICS_SCREEN_MV_TEX offset"); } }
namespace { namespace check_TEMPORAL_SETUP_CLIP_JITTER { using lc_type=Temporal::TemporalSetup; static_assert(__builtin_offsetof(lc_type, clip_jitter)==0, "Check TEMPORAL_SETUP_CLIP_JITTER offset"); } }
namespace { namespace check_TEMPORAL_SETUP_LOD_BIAS { using lc_type=Temporal::TemporalSetup; static_assert(__builtin_offsetof(lc_type, lod_bias)==8, "Check TEMPORAL_SETUP_LOD_BIAS offset"); } }
namespace { namespace check_STATE_LAST_SCENE { using lc_type=Temporal::State; static_assert(__builtin_offsetof(lc_type, last_scene)==368, "Check STATE_LAST_SCENE offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_color_tex)==1404, "Check GRAPHICS_SCREEN_COLOR_TEX offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_OPAQUE_DRAWN { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, opaque_drawn)==40, "Check TEMPORAL_HISTORY_OPAQUE_DRAWN offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_PENDING { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, pending)==37, "Check TEMPORAL_HISTORY_PENDING offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_REPROJECTION { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, reprojection)==0, "Check TEMPORAL_RESOLVE_REPROJECTION offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_WRITE { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, write)==64, "Check TEMPORAL_RESOLVE_WRITE offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_READ { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, read)==68, "Check TEMPORAL_RESOLVE_READ offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_REQUESTED { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, requested)==72, "Check TEMPORAL_RESOLVE_REQUESTED offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_OUT_WIDTH { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, out_width)==16, "Check TEMPORAL_HISTORY_OUT_WIDTH offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_OUT_HEIGHT { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, out_height)==20, "Check TEMPORAL_HISTORY_OUT_HEIGHT offset"); } }
namespace { namespace check_DLSS_FRAME_COLOR { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, color)==0, "Check DLSS_FRAME_COLOR offset"); } }
namespace { namespace check_DLSS_FRAME_DEPTH { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, depth)==4, "Check DLSS_FRAME_DEPTH offset"); } }
namespace { namespace check_DLSS_FRAME_MOTION { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, motion)==8, "Check DLSS_FRAME_MOTION offset"); } }
namespace { namespace check_DLSS_FRAME_OUTPUT { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, output)==12, "Check DLSS_FRAME_OUTPUT offset"); } }
namespace { namespace check_DLSS_FRAME_RENDER_WIDTH { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, render_width)==16, "Check DLSS_FRAME_RENDER_WIDTH offset"); } }
namespace { namespace check_DLSS_FRAME_RENDER_HEIGHT { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, render_height)==20, "Check DLSS_FRAME_RENDER_HEIGHT offset"); } }
namespace { namespace check_DLSS_FRAME_OUTPUT_WIDTH { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, output_width)==24, "Check DLSS_FRAME_OUTPUT_WIDTH offset"); } }
namespace { namespace check_DLSS_FRAME_OUTPUT_HEIGHT { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, output_height)==28, "Check DLSS_FRAME_OUTPUT_HEIGHT offset"); } }
namespace { namespace check_DLSS_FRAME_JITTER_X { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, jitter_x)==32, "Check DLSS_FRAME_JITTER_X offset"); } }
namespace { namespace check_DLSS_FRAME_JITTER_Y { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, jitter_y)==36, "Check DLSS_FRAME_JITTER_Y offset"); } }
namespace { namespace check_DLSS_FRAME_MOTION_SCALE_X { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, motion_scale_x)==40, "Check DLSS_FRAME_MOTION_SCALE_X offset"); } }
namespace { namespace check_DLSS_FRAME_MOTION_SCALE_Y { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, motion_scale_y)==44, "Check DLSS_FRAME_MOTION_SCALE_Y offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_RESET { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, reset)==84, "Check TEMPORAL_RESOLVE_RESET offset"); } }
namespace { namespace check_DLSS_FRAME_RESET { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, reset)==48, "Check DLSS_FRAME_RESET offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_QUALITY { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, quality)==76, "Check TEMPORAL_RESOLVE_QUALITY offset"); } }
namespace { namespace check_DLSS_FRAME_QUALITY { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, quality)==52, "Check DLSS_FRAME_QUALITY offset"); } }
namespace { namespace check_DLSS_FRAME_PRESET { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, preset)==56, "Check DLSS_FRAME_PRESET offset"); } }
namespace { namespace check_DLSS_FRAME_RAY_RECONSTRUCTION { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, ray_reconstruction)==60, "Check DLSS_FRAME_RAY_RECONSTRUCTION offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_RR_ALBEDO_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_rr_albedo_tex)==1424, "Check GRAPHICS_SCREEN_RR_ALBEDO_TEX offset"); } }
namespace { namespace check_DLSS_FRAME_DIFFUSE_ALBEDO { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, diffuse_albedo)==64, "Check DLSS_FRAME_DIFFUSE_ALBEDO offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_RR_SPECULAR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_rr_specular_tex)==1428, "Check GRAPHICS_SCREEN_RR_SPECULAR_TEX offset"); } }
namespace { namespace check_DLSS_FRAME_SPECULAR_ALBEDO { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, specular_albedo)==68, "Check DLSS_FRAME_SPECULAR_ALBEDO offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_RR_NORMAL_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_rr_normal_tex)==1432, "Check GRAPHICS_SCREEN_RR_NORMAL_TEX offset"); } }
namespace { namespace check_DLSS_FRAME_NORMAL_ROUGHNESS { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, normal_roughness)==72, "Check DLSS_FRAME_NORMAL_ROUGHNESS offset"); } }
namespace { namespace check_DLSS_FRAME_WORLD_TO_VIEW { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, world_to_view)==76, "Check DLSS_FRAME_WORLD_TO_VIEW offset"); } }
namespace { namespace check_DLSS_FRAME_VIEW_TO_CLIP { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, view_to_clip)==140, "Check DLSS_FRAME_VIEW_TO_CLIP offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_FRAME_MS { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, frame_ms)==340, "Check TEMPORAL_HISTORY_FRAME_MS offset"); } }
namespace { namespace check_DLSS_FRAME_FRAME_MS { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, frame_ms)==204, "Check DLSS_FRAME_FRAME_MS offset"); } }
namespace { namespace check_DLSS_FRAME_RR_PRESET { using lc_type=VkNgx::DlssFrame; static_assert(__builtin_offsetof(lc_type, rr_preset)==208, "Check DLSS_FRAME_RR_PRESET offset"); } }
namespace { namespace check_FSR_FRAME_COLOR { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, color)==0, "Check FSR_FRAME_COLOR offset"); } }
namespace { namespace check_FSR_FRAME_DEPTH { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, depth)==4, "Check FSR_FRAME_DEPTH offset"); } }
namespace { namespace check_FSR_FRAME_MOTION { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, motion)==8, "Check FSR_FRAME_MOTION offset"); } }
namespace { namespace check_FSR_FRAME_OUTPUT { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, output)==12, "Check FSR_FRAME_OUTPUT offset"); } }
namespace { namespace check_FSR_FRAME_REACTIVE { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, reactive)==16, "Check FSR_FRAME_REACTIVE offset"); } }
namespace { namespace check_FSR_FRAME_RENDER_WIDTH { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, render_width)==20, "Check FSR_FRAME_RENDER_WIDTH offset"); } }
namespace { namespace check_FSR_FRAME_RENDER_HEIGHT { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, render_height)==24, "Check FSR_FRAME_RENDER_HEIGHT offset"); } }
namespace { namespace check_FSR_FRAME_OUTPUT_WIDTH { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, output_width)==28, "Check FSR_FRAME_OUTPUT_WIDTH offset"); } }
namespace { namespace check_FSR_FRAME_OUTPUT_HEIGHT { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, output_height)==32, "Check FSR_FRAME_OUTPUT_HEIGHT offset"); } }
namespace { namespace check_FSR_FRAME_JITTER_X { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, jitter_x)==36, "Check FSR_FRAME_JITTER_X offset"); } }
namespace { namespace check_FSR_FRAME_JITTER_Y { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, jitter_y)==40, "Check FSR_FRAME_JITTER_Y offset"); } }
namespace { namespace check_FSR_FRAME_MOTION_SCALE_X { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, motion_scale_x)==44, "Check FSR_FRAME_MOTION_SCALE_X offset"); } }
namespace { namespace check_FSR_FRAME_MOTION_SCALE_Y { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, motion_scale_y)==48, "Check FSR_FRAME_MOTION_SCALE_Y offset"); } }
namespace { namespace check_FSR_FRAME_RESET { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, reset)==52, "Check FSR_FRAME_RESET offset"); } }
namespace { namespace check_FSR_FRAME_SHARPNESS { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, sharpness)==56, "Check FSR_FRAME_SHARPNESS offset"); } }
namespace { namespace check_FSR_FRAME_FRAME_MS { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, frame_ms)==60, "Check FSR_FRAME_FRAME_MS offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_CAMERA_NEAR { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, camera_near)==332, "Check TEMPORAL_HISTORY_CAMERA_NEAR offset"); } }
namespace { namespace check_FSR_FRAME_CAMERA_NEAR { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, camera_near)==64, "Check FSR_FRAME_CAMERA_NEAR offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_FOV_VERTICAL { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, fov_vertical)==336, "Check TEMPORAL_HISTORY_FOV_VERTICAL offset"); } }
namespace { namespace check_FSR_FRAME_FOV_VERTICAL { using lc_type=VkFfx::FsrFrame; static_assert(__builtin_offsetof(lc_type, fov_vertical)==68, "Check FSR_FRAME_FOV_VERTICAL offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_JITTER { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, jitter)==44, "Check TEMPORAL_HISTORY_JITTER offset"); } }
namespace { namespace check_TEMPORAL_RESOLVE_TAA_HISTORY { using lc_type=Temporal::TemporalResolve; static_assert(__builtin_offsetof(lc_type, taa_history)==80, "Check TEMPORAL_RESOLVE_TAA_HISTORY offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_TEMPORAL_POST_SHARPNESS { using lc_type=Temporal::TemporalPost; static_assert(__builtin_offsetof(lc_type, sharpness)==12, "Check TEMPORAL_POST_SHARPNESS offset"); } }
namespace { namespace check_TEMPORAL_POST_SOURCE_WIDTH { using lc_type=Temporal::TemporalPost; static_assert(__builtin_offsetof(lc_type, source_width)==0, "Check TEMPORAL_POST_SOURCE_WIDTH offset"); } }
namespace { namespace check_TEMPORAL_POST_SOURCE_HEIGHT { using lc_type=Temporal::TemporalPost; static_assert(__builtin_offsetof(lc_type, source_height)==4, "Check TEMPORAL_POST_SOURCE_HEIGHT offset"); } }
namespace { namespace check_TEMPORAL_POST_RESIZE { using lc_type=Temporal::TemporalPost; static_assert(__builtin_offsetof(lc_type, resize)==16, "Check TEMPORAL_POST_RESIZE offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_VIEW_PROJ { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, view_proj)==52, "Check TEMPORAL_HISTORY_VIEW_PROJ offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_PREV_VIEW_PROJ { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, prev_view_proj)==116, "Check TEMPORAL_HISTORY_PREV_VIEW_PROJ offset"); } }
namespace { namespace check_TEMPORAL_HISTORY_FRAME { using lc_type=Temporal::TemporalHistory; static_assert(__builtin_offsetof(lc_type, frame)==0, "Check TEMPORAL_HISTORY_FRAME offset"); } }
static_assert(sizeof(Temporal::TemporalResolve)==88, "Check Temporal::TemporalResolve destruction");
static_assert(
    sizeof(VkNgx::DlssFrame)==212 &&
    __builtin_offsetof(VkNgx::DlssFrame,motion_scale_x)==40 &&
    sizeof(decltype(VkNgx::DlssFrame::motion_scale_x))==4 &&
    __builtin_offsetof(VkNgx::DlssFrame,motion_scale_y)==44 &&
    sizeof(decltype(VkNgx::DlssFrame::motion_scale_y))==4 &&
    __builtin_offsetof(VkNgx::DlssFrame,frame_ms)==204 &&
    sizeof(decltype(VkNgx::DlssFrame::frame_ms))==4, "Check dlss_frame defaults");
static_assert(
    sizeof(VkFfx::FsrFrame)==72 &&
    __builtin_offsetof(VkFfx::FsrFrame,motion_scale_x)==44 &&
    sizeof(decltype(VkFfx::FsrFrame::motion_scale_x))==4 &&
    __builtin_offsetof(VkFfx::FsrFrame,motion_scale_y)==48 &&
    sizeof(decltype(VkFfx::FsrFrame::motion_scale_y))==4 &&
    __builtin_offsetof(VkFfx::FsrFrame,frame_ms)==60 &&
    sizeof(decltype(VkFfx::FsrFrame::frame_ms))==4 &&
    __builtin_offsetof(VkFfx::FsrFrame,camera_near)==64 &&
    sizeof(decltype(VkFfx::FsrFrame::camera_near))==4 &&
    __builtin_offsetof(VkFfx::FsrFrame,fov_vertical)==68 &&
    sizeof(decltype(VkFfx::FsrFrame::fov_vertical))==4, "Check fsr_frame defaults");
