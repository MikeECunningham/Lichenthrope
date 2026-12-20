// ABI storage, native library calls and class dispatch for Graphics/lightprobecollection.
// Game logic lives in ../src/graphics/lightprobecollection.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: lightprobecollection.cpp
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
#include "lightprobecollection.hpp"

#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/sky.h>
#include <Graphics/textures.h>
#include <Graphics/models.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Physics/bulletworld.h>
#include <Memory/allocation.h>
#include <Internal/profiler.h>
#include <Game/hardcoded_assets.h>
#include <Math/vec3math.h>
#include <Wrappers/glm.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#include <cfloat>

static_assert(sizeof(LightProbeCollection)==312 && sizeof(LightProbe)==164 &&
              sizeof(LightProbeUpdateEntry)==8 && sizeof(TetMesh)==104 &&
              sizeof(GridLookup)==64, "Lighting storage");

float GetTetrahedronVolume(vec3 points[4]);

// The following is adapted from http://dennis2society.de/main/painless-tetrahedral-barycentric-mapping
namespace {

/**
 * Calculate the determinant for a 4x4 matrix based on this example:
 * http://www.euclideanspace.com/maths/algebra/matrix/functions/determinant/fourD/index.htm
 * This function takes four Vec4f as row vectors and calculates the resulting matrix' determinant
 * using the Laplace expansion.
 *
 */

/**
 * Calculate the actual barycentric coordinate from a point p0_ and the four
 * vertices v0_ .. v3_ from a tetrahedron.
 */

}  // namespace

namespace { namespace check_LIGHT_PROBE_COLLECTION_CUBE_MAP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, cube_map)==0, "Check LIGHT_PROBE_COLLECTION_CUBE_MAP offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probes)==8, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBES offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TET_MESH { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, tet_mesh)==32, "Check LIGHT_PROBE_COLLECTION_TET_MESH offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probe_texture_buffer)==136, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_texture_buffer)==140, "Check LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TO_PROCESS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, to_process)==144, "Check LIGHT_PROBE_COLLECTION_TO_PROCESS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, tet_mesh_viz_enabled)==288, "Check LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_SHOW_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, show_probes)==289, "Check LIGHT_PROBE_COLLECTION_SHOW_PROBES offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, show_probes_through_walls)==290, "Check LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_model_id)==296, "Check LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_NEXT_ID { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, next_id)==304, "Check LIGHT_PROBE_COLLECTION_NEXT_ID offset"); } }
namespace { namespace check_TET_MESH_DISPLAY_ID { using lc_type=TetMesh; static_assert(__builtin_offsetof(lc_type, display_id)==96, "Check TET_MESH_DISPLAY_ID offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, tet_mesh_needs_update)==300, "Check LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_GRID_LOOKUP_SUBDIVISIONS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, subdivisions)==24, "Check GRID_LOOKUP_SUBDIVISIONS offset"); } }
namespace { namespace check_LIGHT_PROBE_POS { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check LIGHT_PROBE_POS offset"); } }
namespace { namespace check_LIGHT_PROBE_NEGATIVE { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, negative)==16, "Check LIGHT_PROBE_NEGATIVE offset"); } }
namespace { namespace check_LIGHT_PROBE_ID { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LIGHT_PROBE_ID offset"); } }
namespace { namespace check_LIGHT_PROBE_UPDATE_ENTRY_ID { using lc_type=LightProbeUpdateEntry; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LIGHT_PROBE_UPDATE_ENTRY_ID offset"); } }
namespace { namespace check_LIGHT_PROBE_UPDATE_ENTRY_PASS { using lc_type=LightProbeUpdateEntry; static_assert(__builtin_offsetof(lc_type, pass)==4, "Check LIGHT_PROBE_UPDATE_ENTRY_PASS offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==20, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_TET_MESH_POINTS { using lc_type=TetMesh; static_assert(__builtin_offsetof(lc_type, points)==0, "Check TET_MESH_POINTS offset"); } }
namespace { namespace check_TET_MESH_POINT_ID { using lc_type=TetMesh; static_assert(__builtin_offsetof(lc_type, point_id)==72, "Check TET_MESH_POINT_ID offset"); } }
namespace { namespace check_TET_MESH_TET_POINTS { using lc_type=TetMesh; static_assert(__builtin_offsetof(lc_type, tet_points)==24, "Check TET_MESH_TET_POINTS offset"); } }
namespace { namespace check_TET_MESH_NEIGHBORS { using lc_type=TetMesh; static_assert(__builtin_offsetof(lc_type, neighbors)==48, "Check TET_MESH_NEIGHBORS offset"); } }
namespace { namespace check_GRID_LOOKUP_CELL_TET { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, cell_tet)==40, "Check GRID_LOOKUP_CELL_TET offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
static_assert(sizeof(TetMesh)==104, "Check tet_mesh defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<LightProbe>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<LightProbe>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(LightProbe)==164, "Rust element width");

static_assert(sizeof(vec4) == 16 && sizeof(vec3) == 12, "Rust xyz assignment");

static_assert(sizeof(char) == 1 && std::is_trivially_destructible<char>::value, "Rust allocation layout");

static_assert(sizeof(GridLookup) == 64, "Rust construction layout");
