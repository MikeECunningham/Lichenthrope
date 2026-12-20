// ABI storage, native library calls and class dispatch for Graphics/pxdebugdraw.
// Game logic lives in ../src/graphics/pxdebugdraw.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: pxdebugdraw.cpp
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
#include "pxdebugdraw.h"

#include <Graphics/graphics.h>
#include <Graphics/geometry.h>
#include <Graphics/camera.h>
#include <Graphics/textures.h>
#include <Graphics/shaders.h>
#include <Graphics/model.h>
#include <Graphics/Billboard.h>
#include <Graphics/font_renderer.h>
#include <Graphics/text.h>
#include <Graphics/vboringcontainer.h>

#include <Internal/timer.h>
#include <Internal/profiler.h>
#include <Internal/common.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Logging/logdata.h>

#include <set>

extern Timer game_timer;

extern TextAtlas g_text_atlas[kNumTextAtlas];
extern TextAtlasRenderer g_text_atlas_renderer;

extern bool g_debug_runtime_disable_debug_draw;
extern bool g_debug_runtime_disable_debug_ribbon_draw;



namespace { namespace check_DEBUG_DRAW_ELEMENTS { using lc_type=DebugDraw; static_assert(__builtin_offsetof(lc_type, elements)==312, "Check DEBUG_DRAW_ELEMENTS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, DebugDrawElement *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_DEBUG_DRAW_DELETE_ON_UPDATE { using lc_type=DebugDraw; static_assert(__builtin_offsetof(lc_type, delete_on_update)==48, "Check DEBUG_DRAW_DELETE_ON_UPDATE offset"); } }
namespace { namespace check_DEBUG_DRAW_DELETE_ON_DRAW { using lc_type=DebugDraw; static_assert(__builtin_offsetof(lc_type, delete_on_draw)==136, "Check DEBUG_DRAW_DELETE_ON_DRAW offset"); } }
namespace { namespace check_TEMP_LINES_VERTS { using lc_type=TempLines; static_assert(__builtin_offsetof(lc_type, verts)==64, "Check TEMP_LINES_VERTS offset"); } }
namespace { namespace check_DEBUG_DRAW_ELEMENT_TYPE { using lc_type=DebugDrawElement; static_assert(__builtin_offsetof(lc_type, type)==20, "Check DEBUG_DRAW_ELEMENT_TYPE offset"); } }
namespace { namespace check_DEBUG_DRAW_ELEMENT_VISIBLE { using lc_type=DebugDrawElement; static_assert(__builtin_offsetof(lc_type, visible)==16, "Check DEBUG_DRAW_ELEMENT_VISIBLE offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const int, DebugDrawElement *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_DEBUG_DRAW_ELEMENT_FADE_AMOUNT { using lc_type=DebugDrawElement; static_assert(__builtin_offsetof(lc_type, fade_amount)==24, "Check DEBUG_DRAW_ELEMENT_FADE_AMOUNT offset"); } }
namespace { namespace check_DEBUG_DRAW_FREE_IDS { using lc_type=DebugDraw; static_assert(__builtin_offsetof(lc_type, free_ids)==224, "Check DEBUG_DRAW_FREE_IDS offset"); } }
namespace { namespace check_DEBUG_DRAW_ID_INDEX { using lc_type=DebugDraw; static_assert(__builtin_offsetof(lc_type, id_index)==304, "Check DEBUG_DRAW_ID_INDEX offset"); } }
namespace { namespace check_DEBUG_DRAW_MESH_EDGES_MAP { using lc_type=DebugDraw; static_assert(__builtin_offsetof(lc_type, mesh_edges_map)==0, "Check DEBUG_DRAW_MESH_EDGES_MAP offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, ReferenceCounter<VBOContainer>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_DEBUG_DRAW_WIRE_VBO { using lc_type=DebugDrawWire; static_assert(__builtin_offsetof(lc_type, vbo)==32, "Check DEBUG_DRAW_WIRE_VBO offset"); } }
namespace { namespace check_DEBUG_DRAW_WIRE_OPACITY { using lc_type=DebugDrawWire; static_assert(__builtin_offsetof(lc_type, opacity)==128, "Check DEBUG_DRAW_WIRE_OPACITY offset"); } }
namespace { namespace check_DEBUG_DRAW_WIRE_TRANSFORM { using lc_type=DebugDrawWire; static_assert(__builtin_offsetof(lc_type, transform)==48, "Check DEBUG_DRAW_WIRE_TRANSFORM offset"); } }
namespace { namespace check_DEBUG_DRAW_TEXT_SCALE { using lc_type=DebugDrawText; static_assert(__builtin_offsetof(lc_type, scale)==364, "Check DEBUG_DRAW_TEXT_SCALE offset"); } }
namespace { namespace check_DEBUG_DRAW_TEXT_TRANSFORM { using lc_type=DebugDrawText; static_assert(__builtin_offsetof(lc_type, transform)==300, "Check DEBUG_DRAW_TEXT_TRANSFORM offset"); } }
namespace { namespace check_DEBUG_DRAW_TEXT_TEXT { using lc_type=DebugDrawText; static_assert(__builtin_offsetof(lc_type, text)==28, "Check DEBUG_DRAW_TEXT_TEXT offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_TEXT_ATLAS_RENDERER_NUM_CHARACTERS { using lc_type=TextAtlasRenderer; static_assert(__builtin_offsetof(lc_type, num_characters)==0, "Check TEXT_ATLAS_RENDERER_NUM_CHARACTERS offset"); } }
namespace { namespace check_TEXT_METRICS_BOUNDS { using lc_type=TextMetrics; static_assert(__builtin_offsetof(lc_type, bounds)==8, "Check TEXT_METRICS_BOUNDS offset"); } }
namespace { namespace check_DEBUG_DRAW_TEXT_COLOR { using lc_type=DebugDrawText; static_assert(__builtin_offsetof(lc_type, color)==284, "Check DEBUG_DRAW_TEXT_COLOR offset"); } }
namespace { namespace check_DEBUG_DRAW_ELEMENT_FLAGS { using lc_type=DebugDrawElement; static_assert(__builtin_offsetof(lc_type, flags)==12, "Check DEBUG_DRAW_ELEMENT_FLAGS offset"); } }
namespace { namespace check_DEBUG_DRAW_POINT_TRANSFORM { using lc_type=DebugDrawPoint; static_assert(__builtin_offsetof(lc_type, transform)==44, "Check DEBUG_DRAW_POINT_TRANSFORM offset"); } }
namespace { namespace check_DEBUG_DRAW_POINT_COLOR { using lc_type=DebugDrawPoint; static_assert(__builtin_offsetof(lc_type, color)==28, "Check DEBUG_DRAW_POINT_COLOR offset"); } }
namespace { namespace check_DEBUG_DRAW_BILLBOARD_REF { using lc_type=DebugDrawBillboard; static_assert(__builtin_offsetof(lc_type, ref_)==28, "Check DEBUG_DRAW_BILLBOARD_REF offset"); } }
namespace { namespace check_DEBUG_DRAW_BILLBOARD_POSITION { using lc_type=DebugDrawBillboard; static_assert(__builtin_offsetof(lc_type, position_)==32, "Check DEBUG_DRAW_BILLBOARD_POSITION offset"); } }
namespace { namespace check_DEBUG_DRAW_BILLBOARD_SCALE { using lc_type=DebugDrawBillboard; static_assert(__builtin_offsetof(lc_type, scale_)==60, "Check DEBUG_DRAW_BILLBOARD_SCALE offset"); } }
namespace { namespace check_DEBUG_DRAW_BILLBOARD_MODE { using lc_type=DebugDrawBillboard; static_assert(__builtin_offsetof(lc_type, mode_)==64, "Check DEBUG_DRAW_BILLBOARD_MODE offset"); } }
namespace { namespace check_DEBUG_DRAW_BILLBOARD_COLOR { using lc_type=DebugDrawBillboard; static_assert(__builtin_offsetof(lc_type, color_)==44, "Check DEBUG_DRAW_BILLBOARD_COLOR offset"); } }
namespace { namespace check_DEBUG_DRAW_WIRE_COLOR { using lc_type=DebugDrawWire; static_assert(__builtin_offsetof(lc_type, color)==112, "Check DEBUG_DRAW_WIRE_COLOR offset"); } }
namespace { namespace check_DEBUG_DRAW_STIPPLE_MESH_TRANSFORM { using lc_type=DebugDrawStippleMesh; static_assert(__builtin_offsetof(lc_type, transform)==48, "Check DEBUG_DRAW_STIPPLE_MESH_TRANSFORM offset"); } }
namespace { namespace check_DEBUG_DRAW_STIPPLE_MESH_VBO { using lc_type=DebugDrawStippleMesh; static_assert(__builtin_offsetof(lc_type, vbo)==32, "Check DEBUG_DRAW_STIPPLE_MESH_VBO offset"); } }
namespace { namespace check_DEBUG_DRAW_RIBBON_RIBBON_POINTS { using lc_type=DebugDrawRibbon; static_assert(__builtin_offsetof(lc_type, ribbon_points)==32, "Check DEBUG_DRAW_RIBBON_RIBBON_POINTS offset"); } }
namespace { namespace check_RIBBON_POINT_POS { using lc_type=DebugDrawRibbon::RibbonPoint; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check RIBBON_POINT_POS offset"); } }
namespace { namespace check_RIBBON_POINT_COLOR { using lc_type=DebugDrawRibbon::RibbonPoint; static_assert(__builtin_offsetof(lc_type, color)==12, "Check RIBBON_POINT_COLOR offset"); } }
namespace { namespace check_RIBBON_POINT_WIDTH { using lc_type=DebugDrawRibbon::RibbonPoint; static_assert(__builtin_offsetof(lc_type, width)==28, "Check RIBBON_POINT_WIDTH offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_TEMP_LINES_VBO { using lc_type=TempLines; static_assert(__builtin_offsetof(lc_type, vbo)==0, "Check TEMP_LINES_VBO offset"); } }
static_assert(std::has_virtual_destructor<DebugDrawElement>::value, "Check debug_draw_element delete");
static_assert(sizeof(g_debug_runtime_disable_debug_draw) == 1, "Global layout of g_debug_runtime_disable_debug_draw");
static_assert(std::has_virtual_destructor<Model>::value, "Check Model destruction");
static_assert(sizeof(DebugDrawWireCylinder::wire_cylinder_vbo) == 16, "Global layout of DebugDrawWireCylinder::wire_cylinder_vbo");
static_assert(sizeof(DebugDrawWireSphere::wire_sphere_vbo) == 16, "Global layout of DebugDrawWireSphere::wire_sphere_vbo");
static_assert(sizeof(DebugDrawText::vbo) == 16, "Global layout of DebugDrawText::vbo");
static_assert(sizeof(g_text_atlas_renderer) == 90272, "Global layout of g_text_atlas_renderer");
static_assert(sizeof(g_text_atlas) == 80, "Global layout of g_text_atlas");
static_assert(sizeof(DebugDrawWireBox::wire_box_vbo) == 16, "Global layout of DebugDrawWireBox::wire_box_vbo");
static_assert(sizeof(DebugDrawPoint::vbo) == 16, "Global layout of DebugDrawPoint::vbo");
static_assert(sizeof(DebugDrawCircle::circle_vert_vbo) == 16, "Global layout of DebugDrawCircle::circle_vert_vbo");
static_assert(sizeof(g_debug_runtime_disable_debug_ribbon_draw) == 1, "Global layout of g_debug_runtime_disable_debug_ribbon_draw");
static_assert(
    sizeof(DebugDrawRibbon::RibbonPoint)==32 &&
    __builtin_offsetof(DebugDrawRibbon::RibbonPoint,color)==12 &&
    sizeof(decltype(DebugDrawRibbon::RibbonPoint::color))==16, "Check ribbon_point defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<int, DebugDrawElement *>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, ReferenceCounter<VBOContainer>>) == 48, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(DebugDrawRibbon::RibbonPoint)==32, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<int, DebugDrawElement *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, DebugDrawElement *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<int, DebugDrawElement *>>::Value,second)==8, "Rust Tree node");

#include "method.h"
using LichField = lich_method::Field;

static_assert(__builtin_offsetof(DebugDrawElement, lifespan) == 8, "Check DEBUG_DRAW_ELEMENT_LIFESPAN view");
static_assert(__builtin_offsetof(DebugDrawElement, lifespan)==8 && sizeof(DDLifespan)==4, "Debug draw lifespan");

static_assert(sizeof(DebugDraw)==360 && sizeof(TempLines)==88);
static_assert((kVBOStream | kVBOFloat | kVBOFrame)==82);

// Shape-specific payloads constructed in Rust.
static_assert(__builtin_offsetof(DebugDrawStippleMesh, color) == 112);
static_assert(sizeof(DebugDrawWire)==136 && sizeof(DebugDrawPoint)==112 && sizeof(DebugDrawText)==368);
static_assert(sizeof(DebugDrawBillboard)==72 && sizeof(DebugDrawStippleMesh)==128 && sizeof(DebugDrawRibbon)==56);
