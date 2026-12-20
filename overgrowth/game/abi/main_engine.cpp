// ABI storage, native library calls and class dispatch for Main/engine.
// Game logic lives in ../src/main/engine.rs.
#include "support.h"
extern "C" bool lich_viewer_command(int,bool,bool);
extern "C" void lich_viewer_draw(float,float);
//-----------------------------------------------------------------------------
//           Name: engine.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#include <Online/match_score.h>
#include <Online/player_sight.h>
#include <Online/waypoint_hud.h>
#include "engine.h"

#include <Graphics/reversez.h>
#include <Graphics/frame_timers.h>
#include <Graphics/render_backend.h>
#include <Graphics/raytrace.h>
#include <Graphics/temporal.h>
#include <Graphics/Vulkan/vk_draw.h>
#include <Game/hardcoded_assets.h>
#include <Game/level.h>
#include <Game/savefile.h>
#include <Game/avatar_control_manager.h>

#include <GUI/gui.h>
#include <GUI/widgetframework.h>
#include <GUI/scriptable_ui.h>
#include <GUI/local_player_menus.h>
#include <GUI/difficulty_hud.h>
#include <GUI/progression_ui.h>
#include <Online/friendly_progression.h>
#include <Online/session_saves.h>
#include <Online/session_mods.h>
#include <GUI/dimgui/dimgui.h>
#include <GUI/dimgui/modmenu.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>
#include <GUI/IMUI/im_element.h>
#include <GUI/IMUI/im_support.h>

#include <Graphics/cubemap.h>
#include <Graphics/flares.h>
#include <Graphics/models.h>
#include <Graphics/particles.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/retargetfile.h>
#include <Graphics/sky.h>
#include <Graphics/camera.h>
#include <Graphics/local_viewport.h>
#include <Graphics/shaders.h>
#include <Graphics/font_renderer.h>
#include <Graphics/simplify.hpp>
#include <Graphics/text.h>
#include <Graphics/lightprobecollection.hpp>
#include <Graphics/halfedge.h>

#include <XML/level_loader.h>
#include <XML/Parsers/manifestparser.h>

#include <Objects/cameraobject.h>
#include <Objects/hotspot.h>
#include <Objects/terrainobject.h>
#include <Objects/movementobject.h>
#include <Objects/reflectioncaptureobject.h>
#include <Objects/placeholderobject.h>
#include <Objects/envobject.h>
#include <Objects/lightprobeobject.h>
#include <Objects/lightvolume.h>
#include <Objects/decalobject.h>
#include <Objects/itemobject.h>
#include <Objects/dynamiclightobject.h>
#include <Objects/prefab.h>

#include <Editors/map_editor.h>
#include <Editors/sky_editor.h>
#include <Editors/actors_editor.h>

#include <Internal/hardware_specs.h>
#include <Internal/config.h>
#include <Internal/timer.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>
#include <Internal/memwrite.h>
#include <Internal/locale.h>
#include <Internal/filesystem.h>
#include <Internal/modloading.h>
#include <Internal/detect_settings.h>
#include <Internal/dialogues.h>
#include <Internal/stopwatch.h>
#include <Internal/spawneritem.h>
#include <Internal/assetpreload.h>
#include <Internal/referencecounter.h>
#include <Internal/profiler.h>
#include <Internal/zip_util.h>

#include <Asset/Asset/levelinfo.h>
#include <Asset/Asset/levelset.h>
#include <Asset/Asset/syncedanimation.h>
#include <Asset/Asset/attacks.h>
#include <Asset/Asset/reactions.h>
#include <Asset/Asset/animation.h>

#include <Compat/fileio.h>
#include <Compat/filepath.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Memory/stack_allocator.h>
#include <Memory/allocation.h>

#include <Physics/bulletworld.h>
#include <Physics/physics.h>

#include <Math/vec2math.h>
#include <Math/vec3math.h>

#include <Logging/logdata.h>

#include <Utility/assert.h>
#include <Utility/strings.h>

#include <Online/online.h>
#include <Scripting/angelscript/lobby_bindings.h>
#include <Online/online_utility.h>

#include <UserInput/keyTranslator.h>
#include <UserInput/keycommands.h>

#include <Wrappers/glm.h>
#include <Images/image_export.hpp>
#include <Threading/thread_name.h>
#include <Network/asnetwork.h>
#include <Version/version.h>
#include <Steam/steamworks.h>
#include <JSON/json.h>
#include <Scripting/scriptfile.h>
#include <Sound/sound.h>

#include <SDL.h>

#include <algorithm>
#include <cmath>
#include <limits>

extern char imgui_ini_path[kPathSize];
extern bool asdebugger_enabled;
extern bool asprofiler_enabled;

// #define OpenVR
#ifdef OpenVR
#include "openvr.h"
#endif

// #define OculusVR
#ifdef OculusVR
#include "OVR_CAPI_GL.h"
#include "Extras/OVR_Math.h"
bool g_oculus_vr_activated = false;

#ifndef UNREFERENCED_PARAMETER
#define UNREFERENCED_PARAMETER(k)
#endif

namespace OVR {

struct DepthBuffer {
    GLuint texId;

    DepthBuffer(Sizei size, int sampleCount) {
        UNREFERENCED_PARAMETER(sampleCount);

        assert(sampleCount <= 1);  // The code doesn't currently handle MSAA textures.

        glGenTextures(1, &texId);
        glBindTexture(GL_TEXTURE_2D, texId);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);

        GLenum internalFormat = GL_DEPTH_COMPONENT24;
        GLenum type = GL_UNSIGNED_INT;
        if (GLEW_ARB_depth_buffer_float) {
            internalFormat = GL_DEPTH_COMPONENT32F;
            type = GL_FLOAT;
        }

        glTexImage2D(GL_TEXTURE_2D, 0, internalFormat, size.w, size.h, 0, GL_DEPTH_COMPONENT, type, NULL);
    }
    ~DepthBuffer() {
        if (texId) {
            glDeleteTextures(1, &texId);
            texId = 0;
        }
    }
};

struct TextureBuffer {
    ovrSession Session;
    ovrTextureSwapChain TextureChain;
    GLuint texId;
    GLuint fboId;
    Sizei texSize;

    TextureBuffer(ovrSession session, bool rendertarget, bool displayableOnHmd, Sizei size, int mipLevels, unsigned char* data, int sampleCount) : Session(session),
                                                                                                                                                   TextureChain(NULL),
                                                                                                                                                   texId(0),
                                                                                                                                                   fboId(0),
                                                                                                                                                   texSize(0, 0) {
        UNREFERENCED_PARAMETER(sampleCount);

        assert(sampleCount <= 1);  // The code doesn't currently handle MSAA textures.

        texSize = size;

        if (displayableOnHmd) {
            // This texture isn't necessarily going to be a rendertarget, but it usually is.
            assert(session);           // No HMD? A little odd.
            assert(sampleCount == 1);  // ovr_CreateSwapTextureSetD3D11 doesn't support MSAA.

            ovrTextureSwapChainDesc desc = {};
            desc.Type = ovrTexture_2D;
            desc.ArraySize = 1;
            desc.Width = size.w;
            desc.Height = size.h;
            desc.MipLevels = 1;
            desc.Format = OVR_FORMAT_R8G8B8A8_UNORM_SRGB;
            desc.SampleCount = 1;
            desc.StaticImage = ovrFalse;

            ovrResult result = ovr_CreateTextureSwapChainGL(Session, &desc, &TextureChain);

            int length = 0;
            ovr_GetTextureSwapChainLength(session, TextureChain, &length);

            if (OVR_SUCCESS(result)) {
                for (int i = 0; i < length; ++i) {
                    GLuint chainTexId;
                    ovr_GetTextureSwapChainBufferGL(Session, TextureChain, i, &chainTexId);
                    glBindTexture(GL_TEXTURE_2D, chainTexId);

                    if (rendertarget) {
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
                    } else {
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT);
                        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
                    }
                }
            }
        } else {
            glGenTextures(1, &texId);
            glBindTexture(GL_TEXTURE_2D, texId);

            if (rendertarget) {
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
            } else {
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
            }

            glTexImage2D(GL_TEXTURE_2D, 0, GL_SRGB8_ALPHA8, texSize.w, texSize.h, 0, GL_RGBA, GL_UNSIGNED_BYTE, data);
        }

        if (mipLevels > 1) {
            glGenerateMipmap(GL_TEXTURE_2D);
        }

        Graphics::Instance()->genFramebuffers(&fboId, "texture_buffer");
    }

    ~TextureBuffer() {
        if (TextureChain) {
            ovr_DestroyTextureSwapChain(Session, TextureChain);
            TextureChain = NULL;
        }
        if (texId) {
            glDeleteTextures(1, &texId);
            texId = 0;
        }
        if (fboId) {
            Graphics::Instance()->deleteFramebuffer(&fboId);
            fboId = 0;
        }
    }

    Sizei GetSize() const {
        return texSize;
    }

    void SetAndClearRenderSurface(DepthBuffer* dbuffer) {
        GLuint curTexId;
        if (TextureChain) {
            int curIndex;
            ovr_GetTextureSwapChainCurrentIndex(Session, TextureChain, &curIndex);
            ovr_GetTextureSwapChainBufferGL(Session, TextureChain, curIndex, &curTexId);
        } else {
            curTexId = texId;
        }

        glBindFramebuffer(GL_FRAMEBUFFER, fboId);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, curTexId, 0);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D, dbuffer->texId, 0);

        glViewport(0, 0, texSize.w, texSize.h);
        glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        glEnable(GL_FRAMEBUFFER_SRGB);
    }

    void UnsetRenderSurface() {
        glBindFramebuffer(GL_FRAMEBUFFER, fboId);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, 0, 0);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D, 0, 0);
    }

    void Commit() {
        if (TextureChain) {
            ovr_CommitTextureSwapChain(Session, TextureChain);
        }
    }
};

};  // namespace OVR

OVR::TextureBuffer* eyeRenderTexture[2] = {NULL, NULL};
OVR::DepthBuffer* eyeDepthBuffer[2] = {NULL, NULL};
ovrMirrorTexture mirrorTexture = NULL;
GLuint mirrorFBO = 0;
long long frameIndex = 0;
ovrSession session;
ovrHmdDesc hmdDesc;

#endif

extern ASTextContext g_as_text_context;

extern SceneLight* primary_light;

// We cannot allow the loading screen to call anything in input unless input is mutex locked
// this is because the loading loops modify the state of the input class.
extern std::queue<SDL_Event> queued_events;

extern Timer game_timer;
extern Timer ui_timer;
extern TextAtlas g_text_atlas[kNumTextAtlas];
extern TextAtlasRenderer g_text_atlas_renderer;

#define THREADED 1

extern const char* new_empty_level_path;
extern Config config;
extern Config default_config;
extern NativeLoadingText native_loading_text;
extern bool g_simple_water;
extern bool g_disable_fog;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_albedo_only;
extern bool g_no_reflection_capture;
extern bool g_no_detailmaps;
extern bool g_no_decals;
extern bool g_no_decal_elements;
extern bool g_single_pass_shadow_cascade;
extern bool g_draw_vr;
extern bool g_gamma_correct_final_output;
extern bool g_draw_collision;
extern bool g_make_invisible_visible;

extern std::string script_dir_path;

// Overgrowth Online (TAA): the frame has one screen (split screen draws without it)

  // Dimensions in world space of square for each shadow cascade

extern const char* font_path;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

// #define USE_NVTX_PROFILER true

#ifdef OpenVR
vr::IVRSystem* m_pHMD;

std::string GetTrackedDeviceString(vr::IVRSystem* pHmd, vr::TrackedDeviceIndex_t unDevice, vr::TrackedDeviceProperty prop, vr::TrackedPropertyError* peError = NULL) {
    uint32_t unRequiredBufferLen = pHmd->GetStringTrackedDeviceProperty(unDevice, prop, NULL, 0, peError);
    if (unRequiredBufferLen == 0)
        return "";

    char* pchBuffer = new char[unRequiredBufferLen];
    unRequiredBufferLen = pHmd->GetStringTrackedDeviceProperty(unDevice, prop, pchBuffer, unRequiredBufferLen, peError);
    std::string sResult = pchBuffer;
    delete[] pchBuffer;
    return sResult;
}

void ProcessVREvent(const vr::VREvent_t& event) {
    switch (event.eventType) {
        case vr::VREvent_TrackedDeviceActivated: {
            // SetupRenderModelForTrackedDevice( event.trackedDeviceIndex );
            LOGI << "Device " << event.trackedDeviceIndex << " attached. Setting up render model." << std::endl;
        } break;
        case vr::VREvent_TrackedDeviceDeactivated: {
            LOGI << "Device " << event.trackedDeviceIndex << " detached." << std::endl;
        } break;
        case vr::VREvent_TrackedDeviceUpdated: {
            LOGI << "Device " << event.trackedDeviceIndex << " updated." << std::endl;
        } break;
    }
}
#endif

extern VBOContainer quad_vert_vbo;
extern VBOContainer quad_index_vbo;

extern int live_update_countdown;



// Overgrowth Online: F1. The editor opens or closes; in a session, building follows it (the host
// plays or builds the way F1 does offline: Online::EditorKeyPressed)

// Overgrowth Online: F1's switch, for the test bridge too. Refused while this machine may not
// use the editor (a session where it isn't building)

struct VoxelSpan {
    int height[2];  // start and end height (0 = top, 1 = bottom)
};

bool VoxelSpanHeightSort(const VoxelSpan& a, const VoxelSpan& b);

typedef std::list<VoxelSpan> VoxelSpanList;
typedef std::vector<VoxelSpanList> VoxelSpanField;

struct VoxelField {
    VoxelSpanField spans;
    int voxel_field_dims[3];
    vec3 voxel_field_bounds[2];
    float voxel_size;
};


void GetColumnNeighbors(int num_spans[2], VoxelSpan* spans[2], int span_start[2], std::vector<std::list<int> >* span_neighbors);

extern const char* stress_levels[122];

// Update the simulation
// Views borrowed for the duration of one Engine::Update dispatch. No script
// pointer or mutable reference is retained by the replay stream.
#include <UserInput/input.h>
#include <cstdint>
#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>
#include <Objects/riggedobject.h>
#include <Graphics/skeleton.h>
#include <btBulletDynamicsCommon.h>
#include <Scripting/angelscript/ascontext.h>
extern "C" {
bool lich_fixed_simulation();
void lich_checkpoint(SceneGraph*, Timer*);
bool lich_prediction_anchor(SceneGraph*,Timer*,bool);
uint32_t lich_sim_millis(uint32_t);
void lich_read_key(unsigned, const char*, size_t, const KeyState*);
void lich_write_keys(unsigned, void*, void(*)(void*, const char*, size_t, const KeyState*));
}
static_assert(sizeof(KeyState)==12 && offsetof(KeyState, depth)==8, "Invalid KeyState layout");
extern "C" void lich_stream_enter(uint32_t);
extern "C" void lich_stream_leave();
struct LichStream {
    bool enabled;
};

extern "C" {
void lich_rules_ready();
void lich_active_mod(void*,const std::string&,const std::string&,const std::string&,const std::string&,const std::string&);
void lich_data_path(void*, const char*);
void lich_level_path(void*,const std::string&);
void lich_rule_sources(void* ctx);
void lich_rule_level(void* ctx,const char* name);
float lich_rule_number(const char* key);
}

// Script values have engine lifetime. Save the user's shadow values and
// campaign data until the replay's own level and script contexts are gone.
extern "C" {
bool lich_menu_film();
void lich_finish_film();
void lich_auto_film(const std::string&,bool);
bool lich_library_ready();
void lich_library_config(bool save);
}
struct LichState { bool skip, same_type, same_id; };
static_assert(sizeof(LichState) == 3 && kEngineStateActionPopState == 1 &&
              kEngineStateActionPopUntilType == 2 && kEngineStateActionPopUntilID == 3,
              "Update lich_destination");
extern "C" size_t lich_destination(int, const LichState*, size_t);

extern std::vector<vec3> sphere_points;

static_assert(sizeof(TextureRef)==4, "Texture reference");
static const int kHistogramBuckets = 256;
static const int kHistogramRes = 128;
static const bool kDrawHistogram = false;

// Overgrowth Online (GL 4.6 stage 2.4): the screen quad's 2D corners, for this post
// program; draw it with DrawElements(GL_TRIANGLES, 6, ...), then EndVertexLayout

// Overgrowth Online (GL 4.6 stage 2.4): simple_2d's textured quad, corner and uv
// interleaved (4 floats a vertex); draw it, then EndVertexLayout

extern std::vector<GLfloat> shadow_cache_verts;
extern std::vector<GLuint> shadow_cache_indices;
extern const bool kUseShadowCache;
extern bool shadow_cache_dirty;
extern bool shadow_cache_dirty_sun_moved;
extern bool shadow_cache_dirty_level_loaded;
extern VBOContainer shadow_cache_verts_vbo;
extern VBOContainer shadow_cache_indices_vbo;

void DrawShadowCache(const mat4& proj_view_matrix, const char* special);

#define NUM_SHADOW_CASCADES 4

struct uvec4 {
    union {
        unsigned int v[4];
        struct {
            unsigned int x, y, z, w;
        };
    };

    uvec4() {}

    uvec4(unsigned int x_, unsigned int y_, unsigned int z_, unsigned int w_)
        : x(x_), y(y_), z(z_), w(w_) {
    }
};

struct ShadowCascadeParams {
    mat4 proj_view_matrix[NUM_SHADOW_CASCADES];
    vec4 frustum_planes[NUM_SHADOW_CASCADES][6];
    uvec4 viewport[NUM_SHADOW_CASCADES];
};

void GetShadowableTris(SceneGraph* scenegraph);

extern float last_shadow_update_time;

void ReadAverageColorsFromCubemap(vec3* avg_color, TextureRef cubemap);

extern int num_detail_object_draw_calls;

static const int kCollisionNormalVersion = 2;

// Overgrowth Online: while the menus compile shaders (Vulkan's warm-up), a
// notice in the top right corner with its progress, then "ready" a moment

// Draw the current frame

/*
void Engine::OpenChallengeMenu() {
    LOG_ASSERT(!scriptable_menu_);
    scriptable_menu_ = new ScriptableUI((void*)this, &Engine::StaticHandleChallengeLevelSelect);
    ASData as_data;
    as_data.scenegraph = scenegraph_;
    as_data.gui = &gui;
    scriptable_menu_->Initialize(script_dir_path + "campaignchallengemenu.as", "void SetChallengeListMode()", as_data);
}
*/

/*
void Engine::OpenCampaignMenu()
{
    LOG_ASSERT(!scriptable_menu_);
    scriptable_menu_ = new ScriptableUI((void*)this, &Engine::StaticHandleChallengeLevelSelect);
    ASData as_data;
    as_data.scenegraph = scenegraph_;
    as_data.gui = &gui;
    scriptable_menu_->Initialize(script_dir_path + "campaignmenu.as", "void SetCampaignListMode()", as_data);
}

class NewMenuScenegraph: public SceneGraph{
    public:
        NewMenuScenegraph():SceneGraph(){}
        Sound * sound;
};
*/

void DumpScenegraphState();

namespace { namespace check_DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES { using lc_type=DebugDrawAux; static_assert(__builtin_offsetof(lc_type, visible_sound_spheres)==0, "Check DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_SCRIPT_CONTEXT { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, script_context_)==8, "Check PARTICLE_SYSTEM_SCRIPT_CONTEXT offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_ENGINE_STATE_POP_PAST { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, pop_past)==4, "Check ENGINE_STATE_POP_PAST offset"); } }
namespace { namespace check_ENGINE_STATE_ID { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, id)==8, "Check ENGINE_STATE_ID offset"); } }
namespace { namespace check_ENGINE_STATE_PATH { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, path)==40, "Check ENGINE_STATE_PATH offset"); } }
namespace { namespace check_ENGINE_STATE_CAMPAIGN { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, campaign)==4152, "Check ENGINE_STATE_CAMPAIGN offset"); } }
namespace { namespace check_ENGINE_PLAYER_MENUS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, player_menus_)==16448, "Check ENGINE_PLAYER_MENUS offset"); } }
namespace { namespace check_ENGINE_SCENEGRAPH { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, scenegraph_)==16256, "Check ENGINE_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_GUI { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check MAP_EDITOR_GUI offset"); } }
namespace { namespace check_ENGINE_SCRIPTABLE_MENU { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, scriptable_menu_)==16440, "Check ENGINE_SCRIPTABLE_MENU offset"); } }
namespace { namespace check_ENGINE_PARTICLE_TYPES { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, particle_types)==16088, "Check ENGINE_PARTICLE_TYPES offset"); } }
namespace { namespace check_ENGINE_SOUND { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, sound)==15328, "Check ENGINE_SOUND offset"); } }
namespace { namespace check_ENGINE_ASSET_MANAGER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, asset_manager)==15344, "Check ENGINE_ASSET_MANAGER offset"); } }
namespace { namespace check_ENGINE_AS_NETWORK { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, as_network)==16144, "Check ENGINE_AS_NETWORK offset"); } }
namespace { namespace check_ENGINE_LIP_SYNC_SYSTEM { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, lip_sync_system)==16096, "Check ENGINE_LIP_SYNC_SYSTEM offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_SDL_EVENT_TYPE { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SDL_EVENT_TYPE offset"); } }
namespace { namespace check_ENGINE_LOADING_MUTEX { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_mutex_)==16392, "Check ENGINE_LOADING_MUTEX offset"); } }
namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_ENGINE_LAST_LOADING_INPUT_TIME { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, last_loading_input_time)==16244, "Check ENGINE_LAST_LOADING_INPUT_TIME offset"); } }
namespace { namespace check_SDL_EVENT_KEY { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, key)==0, "Check SDL_EVENT_KEY offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_KEYSYM { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, keysym)==16, "Check SDL_KEYBOARD_EVENT_KEYSYM offset"); } }
namespace { namespace check_SDL_KEYSYM_SCANCODE { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, scancode)==0, "Check SDL_KEYSYM_SCANCODE offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_REPEAT { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, repeat)==13, "Check SDL_KEYBOARD_EVENT_REPEAT offset"); } }
namespace { namespace check_SDL_EVENT_CBUTTON { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, cbutton)==0, "Check SDL_EVENT_CBUTTON offset"); } }
namespace { namespace check_SDL_CONTROLLER_BUTTON_EVENT_BUTTON { using lc_type=SDL_ControllerButtonEvent; static_assert(__builtin_offsetof(lc_type, button)==12, "Check SDL_CONTROLLER_BUTTON_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_KEYSYM_SYM { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, sym)==4, "Check SDL_KEYSYM_SYM offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_SDL_EVENT_WINDOW { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, window)==0, "Check SDL_EVENT_WINDOW offset"); } }
namespace { namespace check_SDL_WINDOW_EVENT_EVENT { using lc_type=SDL_WindowEvent; static_assert(__builtin_offsetof(lc_type, event)==12, "Check SDL_WINDOW_EVENT_EVENT offset"); } }
namespace { namespace check_ENGINE_RESIZE_EVENT_FRAME_COUNTER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, resize_event_frame_counter)==20632, "Check ENGINE_RESIZE_EVENT_FRAME_COUNTER offset"); } }
namespace { namespace check_ENGINE_RESIZE_VALUE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, resize_value)==20636, "Check ENGINE_RESIZE_VALUE offset"); } }
namespace { namespace check_SDL_WINDOW_EVENT_DATA1 { using lc_type=SDL_WindowEvent; static_assert(__builtin_offsetof(lc_type, data1)==16, "Check SDL_WINDOW_EVENT_DATA1 offset"); } }
namespace { namespace check_SDL_WINDOW_EVENT_DATA2 { using lc_type=SDL_WindowEvent; static_assert(__builtin_offsetof(lc_type, data2)==20, "Check SDL_WINDOW_EVENT_DATA2 offset"); } }
namespace { namespace check_INPUT_IGNORE_MOUSE_FRAME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, ignore_mouse_frame)==16, "Check INPUT_IGNORE_MOUSE_FRAME offset"); } }
namespace { namespace check_ENGINE_LEVEL_LOADED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, level_loaded_)==20564, "Check ENGINE_LEVEL_LOADED offset"); } }
namespace { namespace check_INPUT_DEBUG_KEYS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, debug_keys)==1, "Check INPUT_DEBUG_KEYS offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_ENGINE_SLOW_MOTION { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, slow_motion)==82, "Check ENGINE_SLOW_MOTION offset"); } }
namespace { namespace check_ENGINE_USER_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, user_paused)==48, "Check ENGINE_USER_PAUSED offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot)==248, "Check GRAPHICS_QUEUED_SCREENSHOT offset"); } }
namespace { namespace check_GRAPHICS_SCREENSHOT_MODE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screenshot_mode)==292, "Check GRAPHICS_SCREENSHOT_MODE offset"); } }
namespace { namespace check_GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, pre_screenshot_media_mode_state)==288, "Check GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_ENGINE_CURRENT_MENU_PLAYER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_menu_player)==88, "Check ENGINE_CURRENT_MENU_PLAYER offset"); } }
namespace { namespace check_SHADERS_CREATE_PROGRAM_WARNING { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, create_program_warning)==4196, "Check SHADERS_CREATE_PROGRAM_WARNING offset"); } }
namespace { namespace check_ENGINE_CURSOR { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, cursor)==15112, "Check ENGINE_CURSOR offset"); } }
namespace { namespace check_VOXEL_SPAN_HEIGHT { using lc_type=VoxelSpan; static_assert(__builtin_offsetof(lc_type, height)==0, "Check VOXEL_SPAN_HEIGHT offset"); } }
namespace { namespace check_VOXEL_FIELD_VOXEL_FIELD_DIMS { using lc_type=VoxelField; static_assert(__builtin_offsetof(lc_type, voxel_field_dims)==24, "Check VOXEL_FIELD_VOXEL_FIELD_DIMS offset"); } }
namespace { namespace check_VOXEL_FIELD_VOXEL_SIZE { using lc_type=VoxelField; static_assert(__builtin_offsetof(lc_type, voxel_size)==60, "Check VOXEL_FIELD_VOXEL_SIZE offset"); } }
namespace { namespace check_VOXEL_FIELD_VOXEL_FIELD_BOUNDS { using lc_type=VoxelField; static_assert(__builtin_offsetof(lc_type, voxel_field_bounds)==36, "Check VOXEL_FIELD_VOXEL_FIELD_BOUNDS offset"); } }
namespace { namespace check_VOXEL_FIELD_SPANS { using lc_type=VoxelField; static_assert(__builtin_offsetof(lc_type, spans)==0, "Check VOXEL_FIELD_SPANS offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_SCENE_GRAPH_COLLIDE_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, collide_objects_)==13144, "Check SCENE_GRAPH_COLLIDE_OBJECTS offset"); } }
namespace { namespace check_ENV_OBJECT_BULLET_OBJECT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, bullet_object_)==680, "Check ENV_OBJECT_BULLET_OBJECT offset"); } }
namespace { namespace check_ENV_OBJECT_MODEL_ID { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, model_id_)==1072, "Check ENV_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_TERRAIN_OBJECT_BULLET_OBJECT { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, bullet_object_)==656, "Check TERRAIN_OBJECT_BULLET_OBJECT offset"); } }
namespace { namespace check_TERRAIN_OBJECT_TERRAIN { using lc_type=TerrainObject; static_assert(__builtin_offsetof(lc_type, terrain_)==664, "Check TERRAIN_OBJECT_TERRAIN offset"); } }
namespace { namespace check_BULLET_OBJECT_SHAPE { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, shape)==160, "Check BULLET_OBJECT_SHAPE offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_counter)==1200, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_period)==1204, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }
namespace { namespace check_AS_CONTEXT_MODULE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, module)==4488, "Check AS_CONTEXT_MODULE offset"); } }
namespace { namespace check_AS_CONTEXT_ENGINE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, engine)==40, "Check AS_CONTEXT_ENGINE offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_BULLET_WORLD_DYNAMIC_OBJECTS { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, dynamic_objects_)==168, "Check BULLET_WORLD_DYNAMIC_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_ABSTRACT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, abstract_bullet_world_)==33408, "Check SCENE_GRAPH_ABSTRACT_BULLET_WORLD offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_PHYSICS_BONE_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bullet_object)==8, "Check PHYSICS_BONE_BULLET_OBJECT offset"); } }
namespace { namespace check_LICH_STREAM_ENABLED { using lc_type=LichStream; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check LICH_STREAM_ENABLED offset"); } }
namespace { namespace check_MOD_INSTANCE_PATH { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, path)==264, "Check MOD_INSTANCE_PATH offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_VERSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, version)==555, "Check MOD_INSTANCE_VERSION offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_CONFIG_SHADOW_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, shadow_map_)==48, "Check CONFIG_SHADOW_MAP offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_dialog_is_showing)==83, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
namespace { namespace check_ENGINE_QUEUED_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, queued_engine_state_)==14968, "Check ENGINE_QUEUED_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_dialog_is_finished)==85, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_dialog_quit_if_not_cancelled)==84, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_last_result)==86, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT offset"); } }
namespace { namespace check_ENGINE_STATE_ACTION_TYPE { using lc_type=EngineStateAction; static_assert(__builtin_offsetof(lc_type, type)==4176, "Check ENGINE_STATE_ACTION_TYPE offset"); } }
namespace { namespace check_ENGINE_STATE_HISTORY { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, state_history)==6656, "Check ENGINE_STATE_HISTORY offset"); } }
namespace { namespace check_ENGINE_STATE_ACTION_STATE { using lc_type=EngineStateAction; static_assert(__builtin_offsetof(lc_type, state)==8, "Check ENGINE_STATE_ACTION_STATE offset"); } }
namespace { namespace check_LICH_STATE_SKIP { using lc_type=LichState; static_assert(__builtin_offsetof(lc_type, skip)==0, "Check LICH_STATE_SKIP offset"); } }
namespace { namespace check_LICH_STATE_SAME_TYPE { using lc_type=LichState; static_assert(__builtin_offsetof(lc_type, same_type)==1, "Check LICH_STATE_SAME_TYPE offset"); } }
namespace { namespace check_LICH_STATE_SAME_ID { using lc_type=LichState; static_assert(__builtin_offsetof(lc_type, same_id)==2, "Check LICH_STATE_SAME_ID offset"); } }
namespace { namespace check_ENGINE_STATE_ACTION_ALLOW_GAME_EXIT { using lc_type=EngineStateAction; static_assert(__builtin_offsetof(lc_type, allow_game_exit)==0, "Check ENGINE_STATE_ACTION_ALLOW_GAME_EXIT offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_ENGINE_GUI { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, gui)==320, "Check ENGINE_GUI offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_ENGINE_LATEST_MENU_PATH { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, latest_menu_path_)==10856, "Check ENGINE_LATEST_MENU_PATH offset"); } }
namespace { namespace check_ENGINE_QUEUED_LEVEL { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, queued_level_)==16456, "Check ENGINE_QUEUED_LEVEL offset"); } }
namespace { namespace check_TIMER_UPDATES_SINCE_LAST_FRAME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, updates_since_last_frame)==28, "Check TIMER_UPDATES_SINCE_LAST_FRAME offset"); } }
namespace { namespace check_ENGINE_QUITTING { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, quitting_)==46, "Check ENGINE_QUITTING offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_ENGINE_POPUP_MUTEX { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, popup_mutex_)==15048, "Check ENGINE_POPUP_MUTEX offset"); } }
namespace { namespace check_ENGINE_PENDING_POPUPS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, pending_popups_)==15088, "Check ENGINE_PENDING_POPUPS offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_ENGINE_FINISHED_LOADING_TIME { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, finished_loading_time)==16432, "Check ENGINE_FINISHED_LOADING_TIME offset"); } }
namespace { namespace check_ENGINE_LOAD_SCREEN_TIP { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, load_screen_tip)==4600, "Check ENGINE_LOAD_SCREEN_TIP offset"); } }
namespace { namespace check_TIMER_TIMESTEP_ERROR { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep_error)==12, "Check TIMER_TIMESTEP_ERROR offset"); } }
namespace { namespace check_TIMER_WALL_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, wall_time)==20, "Check TIMER_WALL_TIME offset"); } }
namespace { namespace check_TIMER_WALL_TICKS { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, wall_ticks)==24, "Check TIMER_WALL_TICKS offset"); } }
namespace { namespace check_ENGINE_AVATAR_CONTROL_MANAGER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, avatar_control_manager)==20664, "Check ENGINE_AVATAR_CONTROL_MANAGER offset"); } }
namespace { namespace check_SCENE_GRAPH_FLARES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, flares)==56, "Check SCENE_GRAPH_FLARES offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_)==13192, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECT_IDS_TO_DELETE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, object_ids_to_delete)==13552, "Check SCENE_GRAPH_OBJECT_IDS_TO_DELETE offset"); } }
namespace { namespace check_AS_CONTEXT_PROFILER { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, profiler)==4392, "Check AS_CONTEXT_PROFILER offset"); } }
namespace { namespace check_TIMER_TIME_SCALE { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, time_scale)==4, "Check TIMER_TIME_SCALE offset"); } }
namespace { namespace check_ENGINE_CURRENT_GLOBAL_SCALE_MULT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_global_scale_mult)==20644, "Check ENGINE_CURRENT_GLOBAL_SCALE_MULT offset"); } }
namespace { namespace check_ENGINE_LEVEL_UPDATED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, level_updated_)==16248, "Check ENGINE_LEVEL_UPDATED offset"); } }
namespace { namespace check_ENGINE_TRACKED_LEVEL_FOCUS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, tracked_level_focus_)==45, "Check ENGINE_TRACKED_LEVEL_FOCUS offset"); } }
namespace { namespace check_ENGINE_CACHE_GENERATION_PATHS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, cache_generation_paths)==16, "Check ENGINE_CACHE_GENERATION_PATHS offset"); } }
namespace { namespace check_ENGINE_BACK_TO_MENU { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, back_to_menu)==8, "Check ENGINE_BACK_TO_MENU offset"); } }
namespace { namespace check_ENGINE_FRAME_COUNTER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, frame_counter)==20648, "Check ENGINE_FRAME_COUNTER offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_BLEND_SRC { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_src)==4, "Check GL_STATE_BLEND_SRC offset"); } }
namespace { namespace check_GL_STATE_BLEND_DST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend_dst)==8, "Check GL_STATE_BLEND_DST offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_framebuffer_exists)==1160, "Check GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_color_tex)==1404, "Check GRAPHICS_SCREEN_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCENE_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, scene_dims)==1440, "Check GRAPHICS_SCENE_DIMS offset"); } }
namespace { namespace check_GRAPHICS_POST_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_color_tex)==1456, "Check GRAPHICS_POST_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_GRAPHICS_POST_EFFECTS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_effects)==196, "Check GRAPHICS_POST_EFFECTS offset"); } }
namespace { namespace check_POST_EFFECTS_TEMP_SCREEN_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, temp_screen_tex)==0, "Check POST_EFFECTS_TEMP_SCREEN_TEX offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, motion_blur_amount_)==4, "Check GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_PREV_VIEW_MAT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, prev_view_mat)==596, "Check CAMERA_PREV_VIEW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_VEL_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_vel_tex)==1408, "Check GRAPHICS_SCREEN_VEL_TEX offset"); } }
namespace { namespace check_GRAPHICS_PURE_NOISE_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, pure_noise_ref)==232, "Check GRAPHICS_PURE_NOISE_REF offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_POST_EFFECTS_MOTION_BLUR_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, motion_blur_tex)==8, "Check POST_EFFECTS_MOTION_BLUR_TEX offset"); } }
namespace { namespace check_CAMERA_FAR_BLUR_AMOUNT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_blur_amount)==664, "Check CAMERA_FAR_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_NEAR_BLUR_AMOUNT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_blur_amount)==660, "Check CAMERA_NEAR_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_NEAR_SHARP_DIST { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_sharp_dist)==668, "Check CAMERA_NEAR_SHARP_DIST offset"); } }
namespace { namespace check_CAMERA_FAR_SHARP_DIST { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_sharp_dist)==672, "Check CAMERA_FAR_SHARP_DIST offset"); } }
namespace { namespace check_CAMERA_NEAR_BLUR_TRANSITION_SIZE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_blur_transition_size)==676, "Check CAMERA_NEAR_BLUR_TRANSITION_SIZE offset"); } }
namespace { namespace check_CAMERA_FAR_BLUR_TRANSITION_SIZE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_blur_transition_size)==680, "Check CAMERA_FAR_BLUR_TRANSITION_SIZE offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLACK_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_black_point)==992, "Check GRAPHICS_HDR_BLACK_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_WHITE_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_white_point)==988, "Check GRAPHICS_HDR_WHITE_POINT offset"); } }
namespace { namespace check_CAMERA_TINT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, tint)==572, "Check CAMERA_TINT offset"); } }
namespace { namespace check_CAMERA_VIGNETTE_TINT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, vignette_tint)==584, "Check CAMERA_VIGNETTE_TINT offset"); } }
namespace { namespace check_POST_EFFECTS_TONE_MAPPED_TEX { using lc_type=PostEffects; static_assert(__builtin_offsetof(lc_type, tone_mapped_tex)==4, "Check POST_EFFECTS_TONE_MAPPED_TEX offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLOOM_MULT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_bloom_mult)==996, "Check GRAPHICS_HDR_BLOOM_MULT offset"); } }
namespace { namespace check_GRAPHICS_NOISE_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, noise_ref)==216, "Check GRAPHICS_NOISE_REF offset"); } }
namespace { namespace check_GRAPHICS_MULTISAMPLE_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, multisample_target)==1164, "Check GRAPHICS_MULTISAMPLE_TARGET offset"); } }
namespace { namespace check_GRAPHICS_SCENE_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, scene_target)==1292, "Check GRAPHICS_SCENE_TARGET offset"); } }
namespace { namespace check_RENDER_TARGET_NUM_COLOR { using lc_type=RenderTarget; static_assert(__builtin_offsetof(lc_type, num_color)==96, "Check RENDER_TARGET_NUM_COLOR offset"); } }
namespace { namespace check_GRAPHICS_DRAWING_SHADOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, drawing_shadow)==1004, "Check GRAPHICS_DRAWING_SHADOW offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_)==49, "Check ENGINE_VIEW_OVERRIDE offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_POS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_pos_)==52, "Check ENGINE_VIEW_OVERRIDE_POS offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_TARGET { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_target_)==64, "Check ENGINE_VIEW_OVERRIDE_TARGET offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_FOV { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_fov_)==76, "Check ENGINE_VIEW_OVERRIDE_FOV offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_ENGINE_ACTIVE_SCREEN_START { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, active_screen_start)==4584, "Check ENGINE_ACTIVE_SCREEN_START offset"); } }
namespace { namespace check_ENGINE_ACTIVE_SCREEN_END { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, active_screen_end)==4592, "Check ENGINE_ACTIVE_SCREEN_END offset"); } }
namespace { namespace check_GRAPHICS_DEPTH_PREPASS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, depth_prepass)==192, "Check GRAPHICS_DEPTH_PREPASS offset"); } }
namespace { namespace check_CAMERA_FRUSTUM_PLANES { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, frustumPlanes)==684, "Check CAMERA_FRUSTUM_PLANES offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_light_collection)==584, "Check SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION offset"); } }
namespace { namespace check_GRAPHICS_POST_SHADER_NAME { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, post_shader_name)==1464, "Check GRAPHICS_POST_SHADER_NAME offset"); } }
namespace { namespace check_ENGINE_STARTED_LOADING_TIME { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, started_loading_time)==16240, "Check ENGINE_STARTED_LOADING_TIME offset"); } }
namespace { namespace check_ENGINE_LEVEL_HAS_SCREENSHOT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, level_has_screenshot)==224, "Check ENGINE_LEVEL_HAS_SCREENSHOT offset"); } }
namespace { namespace check_ENGINE_LOADING_SCREEN_LOGO { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_screen_logo)==144, "Check ENGINE_LOADING_SCREEN_LOGO offset"); } }
namespace { namespace check_ENGINE_LEVEL_SCREENSHOT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, level_screenshot)==232, "Check ENGINE_LEVEL_SCREENSHOT offset"); } }
namespace { namespace check_ENGINE_LOADING_SCREEN_OG_LOGO { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_screen_og_logo)==160, "Check ENGINE_LOADING_SCREEN_OG_LOGO offset"); } }
namespace { namespace check_ENGINE_FONT_RENDERER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, font_renderer)==16232, "Check ENGINE_FONT_RENDERER offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_NUM_CHARACTERS { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, num_characters)==0, "Check TEXT_ATLAS_RENDERER_NUM_CHARACTERS offset"); } }
namespace { namespace check_NATIVE_LOADING_TEXT_BUF { using lc_type=NativeLoadingText; static_assert(__builtin_offsetof(lc_type, buf)==40, "Check NATIVE_LOADING_TEXT_BUF offset"); } }
namespace { namespace check_TEXT_METRICS_BOUNDS { using lc_type=TextMetrics; static_assert(__builtin_offsetof(lc_type, bounds)==8, "Check TEXT_METRICS_BOUNDS offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_CAMERA_FLEXIBLE_FOV { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, flexible_fov)==1232, "Check CAMERA_FLEXIBLE_FOV offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_MODEL_MAX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, max_coords)==380, "Check MODEL_MAX_COORDS offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, visible_static_meshes_shadow_cache_bounds_)==13216, "Check SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS offset"); } }
namespace { namespace check_SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED { using lc_type=ShadowCacheObjectLightBounds; static_assert(__builtin_offsetof(lc_type, is_ignored)==17, "Check SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED offset"); } }
namespace { namespace check_SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED { using lc_type=ShadowCacheObjectLightBounds; static_assert(__builtin_offsetof(lc_type, is_calculated)==16, "Check SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_objects_shadow_cache_bounds_)==13288, "Check SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS offset"); } }
namespace { namespace check_ENV_OBJECT_ATTACHED { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, attached_)==1080, "Check ENV_OBJECT_ATTACHED offset"); } }
namespace { namespace check_SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS { using lc_type=ShadowCacheObjectLightBounds; static_assert(__builtin_offsetof(lc_type, min_bounds)==0, "Check SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_objects_)==13264, "Check SCENE_GRAPH_TERRAIN_OBJECTS offset"); } }
namespace { namespace check_SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS { using lc_type=ShadowCacheObjectLightBounds; static_assert(__builtin_offsetof(lc_type, max_bounds)==8, "Check SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_target)==428, "Check GRAPHICS_STATIC_SHADOW_TARGET offset"); } }
namespace { namespace check_GRAPHICS_SHADOW_RES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, shadow_res)==1000, "Check GRAPHICS_SHADOW_RES offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_RES { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_res)==312, "Check GRAPHICS_CASCADE_SHADOW_RES offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_COLOR_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_color_target)==540, "Check GRAPHICS_CASCADE_SHADOW_COLOR_TARGET offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_COLOR_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_color_ref)==308, "Check GRAPHICS_CASCADE_SHADOW_COLOR_REF offset"); } }
namespace { namespace check_SHADOW_CASCADE_PARAMS_VIEWPORT { using lc_type=ShadowCascadeParams; static_assert(__builtin_offsetof(lc_type, viewport)==640, "Check SHADOW_CASCADE_PARAMS_VIEWPORT offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_SHADOW_CASCADE_PARAMS_PROJ_VIEW_MATRIX { using lc_type=ShadowCascadeParams; static_assert(__builtin_offsetof(lc_type, proj_view_matrix)==0, "Check SHADOW_CASCADE_PARAMS_PROJ_VIEW_MATRIX offset"); } }
namespace { namespace check_SHADOW_CASCADE_PARAMS_FRUSTUM_PLANES { using lc_type=ShadowCascadeParams; static_assert(__builtin_offsetof(lc_type, frustum_planes)==256, "Check SHADOW_CASCADE_PARAMS_FRUSTUM_PLANES offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_TARGET { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_target)==316, "Check GRAPHICS_CASCADE_SHADOW_TARGET offset"); } }
namespace { namespace check_TEXTURE_REF_ID { using lc_type=TextureRef; static_assert(__builtin_offsetof(lc_type, id)==0, "Check TEXTURE_REF_ID offset"); } }
namespace { namespace check_ENGINE_DEBUG_LOCAL_SPLIT_SCREEN { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, debug_local_split_screen_)==44, "Check ENGINE_DEBUG_LOCAL_SPLIT_SCREEN offset"); } }
namespace { namespace check_ENGINE_FORCED_SPLIT_SCREEN_MODE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, forced_split_screen_mode)==40, "Check ENGINE_FORCED_SPLIT_SCREEN_MODE offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PATH_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, source)==4100, "Check PATH_SOURCE offset"); } }
namespace { namespace check_PATH_MOD_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, mod_source)==0, "Check PATH_MOD_SOURCE offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_custom)==1016, "Check ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM offset"); } }
namespace { namespace check_ENV_OBJECT_LEDGE_LINES { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, ledge_lines)==1040, "Check ENV_OBJECT_LEDGE_LINES offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_buffer_dirty)==1068, "Check ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY offset"); } }
namespace { namespace check_IM_GUI_IO_FONT_GLOBAL_SCALE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, FontGlobalScale)==176, "Check IM_GUI_IO_FONT_GLOBAL_SCALE offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_ENGINE_DRAW_FRAME { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, draw_frame)==6736, "Check ENGINE_DRAW_FRAME offset"); } }
namespace { namespace check_GAME_CURSOR_VISIBLE { using lc_type=GameCursor; static_assert(__builtin_offsetof(lc_type, visible)==0, "Check GAME_CURSOR_VISIBLE offset"); } }
namespace { namespace check_ENGINE_AVATAR_IDS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, avatar_ids)==20584, "Check ENGINE_AVATAR_IDS offset"); } }
namespace { namespace check_ENGINE_NUM_AVATARS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, num_avatars)==20568, "Check ENGINE_NUM_AVATARS offset"); } }
namespace { namespace check_ENGINE_RENDERED_VIEW_COUNT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, rendered_view_count_)==20572, "Check ENGINE_RENDERED_VIEW_COUNT offset"); } }
namespace { namespace check_SCENE_GRAPH_REFLECTION_DATA_LOADED { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, reflection_data_loaded)==697, "Check SCENE_GRAPH_REFLECTION_DATA_LOADED offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, cube_map_ref)==652, "Check REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_SUB_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sub_cubemaps)==672, "Check SCENE_GRAPH_SUB_CUBEMAPS offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS_NEED_REFRESH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps_need_refresh)==696, "Check SCENE_GRAPH_CUBEMAPS_NEED_REFRESH offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, dynamic_character_cubemap_)==0, "Check GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_RIGGED_OBJECT_CUBE_MAP { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, cube_map)==1040, "Check RIGGED_OBJECT_CUBE_MAP offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TO_PROCESS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, to_process)==144, "Check LIGHT_PROBE_COLLECTION_TO_PROCESS offset"); } }
namespace { namespace check_LIGHT_PROBE_UPDATE_ENTRY_ID { using lc_type=LightProbeUpdateEntry; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LIGHT_PROBE_UPDATE_ENTRY_ID offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_LIGHT_PROBE_UPDATE_ENTRY_PASS { using lc_type=LightProbeUpdateEntry; static_assert(__builtin_offsetof(lc_type, pass)==4, "Check LIGHT_PROBE_UPDATE_ENTRY_PASS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_CUBE_MAP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, cube_map)==0, "Check LIGHT_PROBE_COLLECTION_CUBE_MAP offset"); } }
namespace { namespace check_LIGHT_PROBE_POS { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check LIGHT_PROBE_POS offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==20, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR_BUF { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color_buf)==92, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR_BUF offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probes)==8, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBES offset"); } }
namespace { namespace check_GRAPHICS_RENDER_OUTPUT_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_output_dims)==1764, "Check GRAPHICS_RENDER_OUTPUT_DIMS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_LIGHT_VOLUME_OBJECT_DIRTY { using lc_type=LightVolumeObject; static_assert(__builtin_offsetof(lc_type, dirty)==648, "Check LIGHT_VOLUME_OBJECT_DIRTY offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_DIRTY { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, dirty)==648, "Check REFLECTION_CAPTURE_OBJECT_DIRTY offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_AVG_COLOR { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, avg_color)==656, "Check REFLECTION_CAPTURE_OBJECT_AVG_COLOR offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_GUI { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_gui_)==80, "Check ENGINE_VIEW_OVERRIDE_GUI offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_GRAPHICS_NAV_MESH_OUT_OF_DATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, nav_mesh_out_of_date)==1720, "Check GRAPHICS_NAV_MESH_OUT_OF_DATE offset"); } }
namespace { namespace check_ENGINE_FPS_LABEL_STR { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, fps_label_str)==16264, "Check ENGINE_FPS_LABEL_STR offset"); } }
namespace { namespace check_ENGINE_FRAME_TIME_LABEL_STR { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, frame_time_label_str)==16328, "Check ENGINE_FRAME_TIME_LABEL_STR offset"); } }
namespace { namespace check_ENGINE_FIRST_LEVEL_DRAWN { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, first_level_drawn)==248, "Check ENGINE_FIRST_LEVEL_DRAWN offset"); } }
namespace { namespace check_ENGINE_PRINTED_RENDERING_ERROR_MESSAGE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, printed_rendering_error_message)==20656, "Check ENGINE_PRINTED_RENDERING_ERROR_MESSAGE offset"); } }
namespace { namespace check_SHADERS_SHADER_DIR_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, shader_dir_path)==56, "Check SHADERS_SHADER_DIR_PATH offset"); } }
namespace { namespace check_ASSET_ALL_LEVELS { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, all_levels)==64, "Check ASSET_ALL_LEVELS offset"); } }
namespace { namespace check_ASSET_LEVEL_NAME { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, level_name)==32, "Check ASSET_LEVEL_NAME offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ASSET_PATH offset"); } }
namespace { namespace check_ASSET_ASSET_TYPE { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, asset_type)==68, "Check ASSET_ASSET_TYPE offset"); } }
namespace { namespace check_ASSET_LOAD_FLAGS { using lc_type=LevelAssetPreloadParser::Asset; static_assert(__builtin_offsetof(lc_type, load_flags)==72, "Check ASSET_LOAD_FLAGS offset"); } }
namespace { namespace check_PHYSICS_GRAVITY { using lc_type=Physics; static_assert(__builtin_offsetof(lc_type, gravity)==0, "Check PHYSICS_GRAVITY offset"); } }
namespace { namespace check_SCENE_GRAPH_PLANT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, plant_bullet_world_)==33416, "Check SCENE_GRAPH_PLANT_BULLET_WORLD offset"); } }
namespace { namespace check_ENGINE_LOADING_IN_PROGRESS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_in_progress_)==6744, "Check ENGINE_LOADING_IN_PROGRESS offset"); } }
namespace { namespace check_ENGINE_NPC_AVATAR_IDS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, npc_avatar_ids)==20608, "Check ENGINE_NPC_AVATAR_IDS offset"); } }
namespace { namespace check_ENGINE_NUM_NPC_AVATARS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, num_npc_avatars)==20576, "Check ENGINE_NUM_NPC_AVATARS offset"); } }
namespace { namespace check_SHADERS_LEVEL_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, level_path)==88, "Check SHADERS_LEVEL_PATH offset"); } }
namespace { namespace check_ENGINE_LATEST_LEVEL_PATH { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, latest_level_path_)==6748, "Check ENGINE_LATEST_LEVEL_PATH offset"); } }
namespace { namespace check_ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_screen_og_logo_casual)==176, "Check ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL offset"); } }
namespace { namespace check_ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_screen_og_logo_hardcore)==192, "Check ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE offset"); } }
namespace { namespace check_ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, loading_screen_og_logo_expert)==208, "Check ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT offset"); } }
namespace { namespace check_TIMER_FRAME_COUNT { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, frame_count)==40, "Check TIMER_FRAME_COUNT offset"); } }
namespace { namespace check_ENGINE_MENU_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, menu_paused)==81, "Check ENGINE_MENU_PAUSED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_PARTICLE_TYPES { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, particle_types)==0, "Check PARTICLE_SYSTEM_PARTICLE_TYPES offset"); } }
namespace { namespace check_FLARES_SCENEGRAPH { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check FLARES_SCENEGRAPH offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_SHOW_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, show_probes)==289, "Check LIGHT_PROBE_COLLECTION_SHOW_PROBES offset"); } }
namespace { namespace check_ONLINE_EDIT_SYNC { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_sync)==5008, "Check ONLINE_EDIT_SYNC offset"); } }
namespace { namespace check_LEVEL_LOADING_SCREEN { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, loading_screen_)==80, "Check LEVEL_LOADING_SCREEN offset"); } }
namespace { namespace check_LOADING_SCREEN_IMAGE { using lc_type=LoadingScreen; static_assert(__builtin_offsetof(lc_type, image)==0, "Check LOADING_SCREEN_IMAGE offset"); } }
namespace { namespace check_MOD_INSTANCE_LEVELS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, levels)==9040, "Check MOD_INSTANCE_LEVELS offset"); } }
namespace { namespace check_LEVEL_PATH { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, path)==355, "Check LEVEL_PATH offset"); } }
namespace { namespace check_MOD_INSTANCE_CAMPAIGNS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, campaigns)==9064, "Check MOD_INSTANCE_CAMPAIGNS offset"); } }
namespace { namespace check_INPUT_CURSOR { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, cursor)==24, "Check INPUT_CURSOR offset"); } }
namespace { namespace check_MANIFEST_XML_PARSER_MANIFEST { using lc_type=ManifestXMLParser; static_assert(__builtin_offsetof(lc_type, manifest)==8, "Check MANIFEST_XML_PARSER_MANIFEST offset"); } }
namespace { namespace check_MANIFEST_BUILDER_RESULTS { using lc_type=ManifestXMLParser::Manifest; static_assert(__builtin_offsetof(lc_type, builder_results)==0, "Check MANIFEST_BUILDER_RESULTS offset"); } }
namespace { namespace check_BUILDER_RESULT_TYPE { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, type)==128, "Check BUILDER_RESULT_TYPE offset"); } }
namespace { namespace check_BUILDER_RESULT_DEST { using lc_type=ManifestXMLParser::BuilderResult; static_assert(__builtin_offsetof(lc_type, dest)==0, "Check BUILDER_RESULT_DEST offset"); } }
namespace { namespace check_TIMER_TARGET_TIME_SCALE { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, target_time_scale)==0, "Check TIMER_TARGET_TIME_SCALE offset"); } }
namespace { namespace check_SCRIPTABLE_UI_AS_CONTEXT { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, as_context)==88, "Check SCRIPTABLE_UI_AS_CONTEXT offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_MAIN_SCRIPT { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, main_script)==644, "Check CAMPAIGN_MAIN_SCRIPT offset"); } }
namespace { namespace check_SCRIPT_FILE_CACHE_FILES { using lc_type=ScriptFileCache; static_assert(__builtin_offsetof(lc_type, files)==0, "Check SCRIPT_FILE_CACHE_FILES offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, ScriptFile>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_SCRIPT_FILE_LATEST_MODIFICATION { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, latest_modification)==4232, "Check SCRIPT_FILE_LATEST_MODIFICATION offset"); } }
static_assert(sizeof(live_update_countdown) == 4, "Global layout of live_update_countdown");
static_assert(sizeof(SceneGraph)==33896, "Check scene_graph delete");
static_assert(sizeof(Engine::instance_) == 8, "Global layout of Engine::instance_");
static_assert(sizeof(queued_events) == 80, "Global layout of queued_events");
static_assert(sizeof(LocalPlayerMenus)==144 && alignof(LocalPlayerMenus)<=alignof(long double), "Check LocalPlayerMenus allocation");
static_assert(sizeof(VoxelField) == 64, "Global layout of g_voxel_field");
static_assert(sizeof(break_on_script_change) == 1, "Global layout of break_on_script_change");
static_assert(sizeof(stress_levels) == 976, "Global layout of stress_levels");
static_assert(sizeof(sphere_points) == 24, "Global layout of sphere_points");
static_assert(sizeof(quad_vert_vbo) == 20, "Global layout of quad_vert_vbo");
static_assert(sizeof(quad_index_vbo) == 20, "Global layout of quad_index_vbo");
static_assert(sizeof(LichStream)==1, "Check LichStream destruction");
static_assert(sizeof(font_path) == 8, "Global layout of font_path");
static_assert(sizeof(shadow_cache_verts_vbo) == 20, "Global layout of shadow_cache_verts_vbo");
static_assert(sizeof(shadow_cache_indices_vbo) == 20, "Global layout of shadow_cache_indices_vbo");
static_assert(sizeof(shadow_cache_indices) == 24, "Global layout of shadow_cache_indices");
static_assert(sizeof(shadow_cache_dirty_level_loaded) == 1, "Global layout of shadow_cache_dirty_level_loaded");
static_assert(sizeof(shadow_cache_verts) == 24, "Global layout of shadow_cache_verts");
static_assert(sizeof(ShadowCascadeParams)==704, "Check ShadowCascadeParams destruction");
static_assert(sizeof(new_empty_level_path) == 8, "Global layout of new_empty_level_path");
static_assert(sizeof(default_config) == 168, "Global layout of default_config");
static_assert(sizeof(SceneGraph)==33896 && alignof(SceneGraph)<=alignof(long double), "Check SceneGraph allocation");
static_assert(sizeof(ParticleSystem)==16320 && alignof(ParticleSystem)<=alignof(long double), "Check ParticleSystem allocation");
static_assert(sizeof(Sky)==3008 && alignof(Sky)<=alignof(long double), "Check Sky allocation");
static_assert(sizeof(MapEditor)==23392 && alignof(MapEditor)<=alignof(long double), "Check MapEditor allocation");
static_assert(sizeof(Level)==1624 && alignof(Level)<=alignof(long double), "Check Level allocation");
static_assert(sizeof(SaveFile::kCurrentVersion) == 2, "Global layout of SaveFile::kCurrentVersion");
static_assert(sizeof(ScriptableCampaign)==80 && alignof(ScriptableCampaign)<=alignof(long double), "Check ScriptableCampaign allocation");

// loading.rs takes a private copy before the display loop can process input.
static_assert(std::is_trivially_copyable<Path>::value && sizeof(Path)==4108 &&
              alignof(Path)<=4, "Level path layout changed");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<LichState>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Path>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VoxelSpan>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec4>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<BulletObject *, std::vector<int>>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, ConfigVal>) == 48, "container ABI");
static_assert(sizeof(std::vector<LichState>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");
static_assert(sizeof(std::vector<TextureRef>) == 24, "container ABI");
static_assert(sizeof(std::vector<VoxelSpan>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::list<VoxelSpan>>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::list<int>>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(int) == 4, "Element size for int");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
static_assert(sizeof(vec4) == 16, "Element size for vec4");
using LcPair0 = std::pair<std::string, std::string>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==32, "pair construction layout");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, KeyState>>::Node)==80 && sizeof(lc::TreeLayout<std::map<std::string, KeyState>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, KeyState>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, KeyState>>::Node)==80 && sizeof(lc::TreeLayout<std::map<std::string, KeyState>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, KeyState>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<BulletObject *, std::vector<int>>>::Node)==64 && sizeof(lc::TreeLayout<std::map<BulletObject *, std::vector<int>>>::Value)==32 && __builtin_offsetof(lc::TreeLayout<std::map<BulletObject *, std::vector<int>>>::Value,second)==8, "Rust Tree node");


static_assert(sizeof(SDL_Event)==56, "Rust element width");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<LocalPlayerMenus>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<SaveFile>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, manifest_xml_parser_load, ManifestXMLParser, &ManifestXMLParser::Load, LichField::flag, LichField::address);
LICH_SLOT(world, camera_object_update, CameraObject, &CameraObject::Update, LichField::none, LichField::scalar);
LICH_SLOT(world, env_object_update, EnvObject, &EnvObject::Update, LichField::none, LichField::scalar);

static_assert(std::is_trivially_default_constructible<VoxelSpan>::value, "Rust static storage lifetime");

static_assert(sizeof(KeyState) == 12 && std::is_trivially_copyable<KeyState>::value, "Rust value assignment");
static_assert(sizeof(VoxelSpan) == 8 && std::is_trivially_copyable<VoxelSpan>::value, "Rust value assignment");
static_assert(sizeof(ivec2) == 8, "Rust vector assignment");
static_assert(sizeof(uvec4) == 16 && std::is_trivially_copyable<uvec4>::value, "Rust value assignment");


static_assert(__builtin_offsetof(Input, keyboard_menu_shared_) == 4472 && sizeof(((Input*)nullptr)->keyboard_menu_shared_) == 1, "Check INPUT_KEYBOARD_MENU_SHARED view");

static_assert(sizeof(unsigned char) == 1 && std::is_trivially_destructible<unsigned char>::value, "Rust allocation layout");

static_assert(sizeof(ScriptFileCache)==48 && sizeof(AnimationRetargeter)==136);
static_assert(sizeof(Models)==176 && sizeof(ActiveCameras)==1360 && alignof(ActiveCameras)<=16);
static_assert(sizeof(DebugDrawAux)==1);

static_assert(sizeof(SaveFile)==64 && __builtin_offsetof(SaveFile,levels_)==0 &&
    __builtin_offsetof(SaveFile,filepath_)==24 && __builtin_offsetof(SaveFile,loaded_version)==56 &&
    __builtin_offsetof(SaveFile,queue_write_in_place_)==58, "Save backup fields");

static_assert(sizeof(vec4)==16 && sizeof(uvec4)==16, "Rust fixed array layout");

static_assert(sizeof(EngineState)==4168 && sizeof(EngineStateAction)==4184, "Rust engine states");

static_assert(sizeof(VoxelSpan)==8 && sizeof(VoxelSpanList)==24 && sizeof(LichState)==3);
