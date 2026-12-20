// ABI storage, native library calls and class dispatch for Math/mat3.
// Game logic lives in ../src/math/mat3.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: mat3.cpp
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
#include "mat3.h"

#include <memory>
#include <cstring>

#include <cstddef>
static_assert(sizeof(mat3)==36 && sizeof(mat4)==64 && sizeof(vec3)==12 &&
    offsetof(mat3,entries)==0 && alignof(mat3)==alignof(float), "Review matrix.rs layout");
extern "C" {
void lich_m3_diagonal(float*,float);
void lich_m3_from(float*,const float*);
void lich_m3_vec(float*,const float*,const float*);
}

namespace { namespace check_MAT3_ENTRIES { using lc_type=mat3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT3_ENTRIES offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
