// ABI storage, native library calls and class dispatch for Math/overgrowth_geometry.
// Game logic lives in ../src/math/overgrowth_geometry.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: overgrowth_geometry.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Simple geometry primitives and calculations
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
#include "overgrowth_geometry.h"

#include <Utility/assert.h>
// SPDX-License-Identifier: Apache-2.0
// Copy back only on success. Native callers may omit or alias output vectors.
static_assert(Box::NUM_FACES == 6 && Box::NUM_POINTS == 8, "geometry index table changed");
using GeometryInput = const float*;
extern "C" {
void lich_geometry_axis(int, int, float*);
void lich_geometry_point(GeometryInput, GeometryInput, int, bool, float*);
int lich_geometry_nearest(GeometryInput, GeometryInput, GeometryInput, float*);
int lich_geometry_hit_face(GeometryInput);
int lich_geometry_in_face(GeometryInput, GeometryInput, GeometryInput, int, float);
int lich_geometry_box_line(GeometryInput, GeometryInput, GeometryInput, GeometryInput, float*, float*);
float lich_geometry_box_face(GeometryInput, GeometryInput, GeometryInput, GeometryInput, int, float*, float*);
int lich_geometry_equal(GeometryInput, GeometryInput, GeometryInput, GeometryInput);
int lich_geometry_lines(GeometryInput, GeometryInput, GeometryInput, GeometryInput, float*, float*);
float lich_geometry_ray_plane(GeometryInput, GeometryInput, GeometryInput, GeometryInput);
int lich_geometry_ray_line(GeometryInput, GeometryInput, GeometryInput, GeometryInput, float*);
float lich_geometry_angle(GeometryInput, GeometryInput);
}

namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_BOX_CENTER { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, center)==0, "Check BOX_CENTER offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
