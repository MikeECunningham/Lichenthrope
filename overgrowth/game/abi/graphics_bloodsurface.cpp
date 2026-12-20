// ABI storage, native library calls and class dispatch for Graphics/bloodsurface.
// Game logic lives in ../src/graphics/bloodsurface.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: bloodsurface.cpp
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
#include "bloodsurface.h"

#include <Graphics/reversez.h>
#include <Graphics/graphics.h>
#include <Graphics/textures.h>
#include <Graphics/model.h>
#include <Graphics/particles.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/vboringcontainer.h>
#include <Graphics/shaders.h>

#include <Math/vec3.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Internal/profiler.h>
#include <Internal/timer.h>

#include <Main/scenegraph.h>
#include <Physics/physics.h>
#include <Wrappers/glm.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

extern Timer game_timer;
extern bool g_debug_runtime_disable_blood_surface_pre_draw;
// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
#include <cstddef>
static_assert(sizeof(SurfaceWalker) == 40 && offsetof(SurfaceWalker, pos) == 12 &&
                  offsetof(SurfaceWalker, amount) == 24 && offsetof(SurfaceWalker, can_drip) == 32 &&
                  offsetof(SurfaceWalker, type) == 36 && sizeof(WalkLine) == 28 && sizeof(vec2) == 8 &&
                  sizeof(vec3) == 12 && SurfaceWalker::BLOOD == 0 && SurfaceWalker::WATER == 1 &&
                  SurfaceWalker::FIRE == 2,
              "Review surface layout");

// Overgrowth Online (GL 4.6 stage 2.4): texture-space 2D points (vert_coord only)


namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_SURFACE_WALKER_TYPE { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, type)==36, "Check SURFACE_WALKER_TYPE offset"); } }
namespace { namespace check_S_WRESULTS_DIST_MOVED { using lc_type=SWresults; static_assert(__builtin_offsetof(lc_type, dist_moved)==0, "Check S_WRESULTS_DIST_MOVED offset"); } }
namespace { namespace check_S_WRESULTS_AT_POINT { using lc_type=SWresults; static_assert(__builtin_offsetof(lc_type, at_point)==4, "Check S_WRESULTS_AT_POINT offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_tex_mipmap_dirty)==0, "Check BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_TEX { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_tex)==4, "Check BLOOD_SURFACE_BLOOD_TEX offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_WORK_TEX { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_work_tex)==8, "Check BLOOD_SURFACE_BLOOD_WORK_TEX offset"); } }
namespace { namespace check_BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, transformed_vertex_getter_)==16, "Check BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER offset"); } }
namespace { namespace check_BLOOD_SURFACE_DRIP_UPDATE_DELAY { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, drip_update_delay)==32, "Check BLOOD_SURFACE_DRIP_UPDATE_DELAY offset"); } }
namespace { namespace check_BLOOD_SURFACE_DRY_DELAY { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, dry_delay)==36, "Check BLOOD_SURFACE_DRY_DELAY offset"); } }
namespace { namespace check_BLOOD_SURFACE_DRY_STEPS { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, dry_steps)==40, "Check BLOOD_SURFACE_DRY_STEPS offset"); } }
namespace { namespace check_BLOOD_SURFACE_FRAMEBUFFER_CREATED { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, framebuffer_created)==44, "Check BLOOD_SURFACE_FRAMEBUFFER_CREATED offset"); } }
namespace { namespace check_BLOOD_SURFACE_SURFACE_WALKERS { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, surface_walkers)==48, "Check BLOOD_SURFACE_SURFACE_WALKERS offset"); } }
namespace { namespace check_BLOOD_SURFACE_CUT_LINES { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, cut_lines)==72, "Check BLOOD_SURFACE_CUT_LINES offset"); } }
namespace { namespace check_BLOOD_SURFACE_MODEL_SURFACE_WALKER { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, model_surface_walker)==96, "Check BLOOD_SURFACE_MODEL_SURFACE_WALKER offset"); } }
namespace { namespace check_BLOOD_SURFACE_SIMPLE_2D_ID { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, simple_2d_id)==120, "Check BLOOD_SURFACE_SIMPLE_2D_ID offset"); } }
namespace { namespace check_BLOOD_SURFACE_SIMPLE_2D_STAB_ID { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, simple_2d_stab_id)==124, "Check BLOOD_SURFACE_SIMPLE_2D_STAB_ID offset"); } }
namespace { namespace check_BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, character_accumulate_id)==128, "Check BLOOD_SURFACE_CHARACTER_ACCUMULATE_ID offset"); } }
namespace { namespace check_BLOOD_SURFACE_IGNITE_ID { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, ignite_id)==132, "Check BLOOD_SURFACE_IGNITE_ID offset"); } }
namespace { namespace check_BLOOD_SURFACE_EXTINGUISH_ID { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, extinguish_id)==136, "Check BLOOD_SURFACE_EXTINGUISH_ID offset"); } }
namespace { namespace check_BLOOD_SURFACE_SIMPLE_2D { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, simple_2d)==144, "Check BLOOD_SURFACE_SIMPLE_2D offset"); } }
namespace { namespace check_BLOOD_SURFACE_SIMPLE_2D_STAB_TEXTURE { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, simple_2d_stab_texture)==152, "Check BLOOD_SURFACE_SIMPLE_2D_STAB_TEXTURE offset"); } }
namespace { namespace check_BLOOD_SURFACE_CHARACTER_ACCUMULATE_DRY { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, character_accumulate_dry)==160, "Check BLOOD_SURFACE_CHARACTER_ACCUMULATE_DRY offset"); } }
namespace { namespace check_BLOOD_SURFACE_CHARACTER_ACCUMULATE_IGNITE { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, character_accumulate_ignite)==168, "Check BLOOD_SURFACE_CHARACTER_ACCUMULATE_IGNITE offset"); } }
namespace { namespace check_BLOOD_SURFACE_CHARACTER_ACCUMULATE_EXTINGUISH { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, character_accumulate_extinguish)==176, "Check BLOOD_SURFACE_CHARACTER_ACCUMULATE_EXTINGUISH offset"); } }
namespace { namespace check_BLOOD_SURFACE_MODEL { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, model)==24, "Check BLOOD_SURFACE_MODEL offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_SURFACE_WALKER_TRI { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, tri)==4, "Check SURFACE_WALKER_TRI offset"); } }
namespace { namespace check_SURFACE_WALKER_LAST_TRI { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, last_tri)==8, "Check SURFACE_WALKER_LAST_TRI offset"); } }
namespace { namespace check_SURFACE_WALKER_POS { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, pos)==12, "Check SURFACE_WALKER_POS offset"); } }
namespace { namespace check_SURFACE_WALKER_AMOUNT { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, amount)==24, "Check SURFACE_WALKER_AMOUNT offset"); } }
namespace { namespace check_SURFACE_WALKER_CAN_DRIP { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, can_drip)==32, "Check SURFACE_WALKER_CAN_DRIP offset"); } }
namespace { namespace check_SURFACE_WALKER_DELAY { using lc_type=SurfaceWalker; static_assert(__builtin_offsetof(lc_type, delay)==28, "Check SURFACE_WALKER_DELAY offset"); } }
namespace { namespace check_CUT_LINE_START { using lc_type=BloodSurface::CutLine; static_assert(__builtin_offsetof(lc_type, start)==0, "Check CUT_LINE_START offset"); } }
namespace { namespace check_CUT_LINE_END { using lc_type=BloodSurface::CutLine; static_assert(__builtin_offsetof(lc_type, end)==8, "Check CUT_LINE_END offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
static_assert(sizeof(g_debug_runtime_disable_blood_surface_pre_draw) == 1, "Global layout of g_debug_runtime_disable_blood_surface_pre_draw");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<BloodSurface::CutLine>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<WalkLine>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<SurfaceWalker>) == 24, "container ABI");
static_assert(sizeof(std::vector<BloodSurface::CutLine>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(BloodSurface::CutLine)==16, "Rust element width");

static_assert(sizeof(SurfaceWalker)==40, "Rust element width");

static_assert(sizeof(ModelSurfaceWalker) == 24, "Rust construction layout");
static_assert(sizeof(std::vector<WalkLine>[3]) == 72, "Rust construction layout");

#include "value_method.h"
LICH_VALUE(vertex, BloodSurface::TransformedVertexGetter, GetTransformedVertex, vec3, int);
static_assert(lich_direct_value<vec3, 3>(), "vertex");
