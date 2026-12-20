// ABI storage, native library calls and class dispatch for GUI/dimgui/settings_screen.
// Game logic lives in ../src/gui/dimgui/settings_screen.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: settings_screen.cpp
//      Developer: Wolfire Games LLC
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
#include "settings_screen.h"

#include <Graphics/graphics.h>
#include <Graphics/textures.h>
#include <Graphics/sky.h>
#include <Graphics/shaders.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>

#include <Internal/config.h>
#include <Internal/modloading.h>
#include <Internal/timer.h>
#include <Internal/filesystem.h>
#include <Internal/common.h>

#include <Asset/Asset/animation.h>
#include <Asset/Asset/levelinfo.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Scripting/angelscript/ascrashdump.h>
#include <Scripting/angelscript/ascontext.h>

#include <Logging/logdata.h>
#include <UserInput/input.h>
#include <Editors/map_editor.h>
#include <Sound/sound.h>
#include <Math/vec3math.h>
#include <UserInput/keyTranslator.h>
#include <Compat/fileio.h>
#include <GUI/player_menu_context.h>
#include <Online/online.h>

#include <SDL_keycode.h>

#include <imgui.h>
#include <imgui_internal.h>

#include <sstream>

extern float imgui_scale;

extern Config config;
extern AnimationConfig animation_config;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_simple_water;
extern bool g_disable_fog;
extern bool g_draw_vr;
extern bool g_albedo_only;
extern bool g_no_reflection_capture;
extern bool g_no_detailmaps;
extern bool g_no_decals;
extern bool g_no_decal_elements;
extern bool g_single_pass_shadow_cascade;
extern bool g_perform_occlusion_query;
extern bool g_gamma_correct_final_output;
extern bool g_attrib_envobj_instancing_support;
extern bool g_attrib_envobj_instancing_enabled;
extern bool g_ubo_batch_multiplier_force_1x;
extern Timer game_timer;

void AddResolutionDropdownImGui();

namespace { namespace check_CONTEXT_LOCAL_INDEX { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, local_index)==4, "Check CONTEXT_LOCAL_INDEX offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_ENGINE_CURRENT_MENU_PLAYER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_menu_player)==88, "Check ENGINE_CURRENT_MENU_PLAYER offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, motion_blur_amount_)==4, "Check GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT offset"); } }
namespace { namespace check_RESOLUTION_W { using lc_type=Resolution; static_assert(__builtin_offsetof(lc_type, w)==0, "Check RESOLUTION_W offset"); } }
namespace { namespace check_RESOLUTION_H { using lc_type=Resolution; static_assert(__builtin_offsetof(lc_type, h)==4, "Check RESOLUTION_H offset"); } }
namespace { namespace check_GRAPHICS_RENDER_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, render_dims)==1756, "Check GRAPHICS_RENDER_DIMS offset"); } }
namespace { namespace check_CONFIG_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, map_)==0, "Check CONFIG_MAP offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_CONFIG_VAL_DATA { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, data)==0, "Check CONFIG_VAL_DATA offset"); } }
namespace { namespace check_INPUT_DEBUG_KEYS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, debug_keys)==1, "Check INPUT_DEBUG_KEYS offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, dynamic_character_cubemap_)==0, "Check GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP offset"); } }
namespace { namespace check_DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES { using lc_type=DebugDrawAux; static_assert(__builtin_offsetof(lc_type, visible_sound_spheres)==0, "Check DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_IK { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableIK)==0, "Check ANIMATION_CONFIG_K_DISABLE_IK offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_MODIFIERS { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableModifiers)==1, "Check ANIMATION_CONFIG_K_DISABLE_MODIFIERS offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_SOFT_ANIMATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableSoftAnimation)==2, "Check ANIMATION_CONFIG_K_DISABLE_SOFT_ANIMATION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_INTERPOLATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableInterpolation)==3, "Check ANIMATION_CONFIG_K_DISABLE_INTERPOLATION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationLayers)==4, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationMix)==5, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationTransition)==6, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisablePhysicsInterpolation)==7, "Check ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_FORCE_IDLE_ANIM { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kForceIdleAnim)==8, "Check ANIMATION_CONFIG_K_FORCE_IDLE_ANIM offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_CAMPAIGN_TITLE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, title)==65, "Check CAMPAIGN_TITLE offset"); } }
namespace { namespace check_LEVEL_TITLE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, title)==33, "Check LEVEL_TITLE offset"); } }
static_assert(sizeof(g_albedo_only) == 1, "Global layout of g_albedo_only");
static_assert(sizeof(g_no_decals) == 1, "Global layout of g_no_decals");
static_assert(sizeof(g_no_decal_elements) == 1, "Global layout of g_no_decal_elements");
static_assert(sizeof(g_single_pass_shadow_cascade) == 1, "Global layout of g_single_pass_shadow_cascade");
static_assert(sizeof(g_no_detailmaps) == 1, "Global layout of g_no_detailmaps");
static_assert(sizeof(g_disable_fog) == 1, "Global layout of g_disable_fog");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Resolution>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Resolution)==8, "Rust element width");
static_assert(offsetof(Resolution,w)==0 && offsetof(Resolution,h)==4, "pixel area");

static_assert(__builtin_offsetof(Input, mouse_sensitivity_) == 5568 && sizeof(((Input*)nullptr)->mouse_sensitivity_) == 4, "Check INPUT_MOUSE_SENSITIVITY view");
