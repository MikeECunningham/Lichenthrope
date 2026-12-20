// ABI storage, native library calls and class dispatch for Math/mat4.
// Game logic lives in ../src/math/mat4.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: mat4.cpp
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
#include "mat4.h"

#include <Math/enginemath.h>
#include <Math/vec3math.h>

#include <cmath>
#include <memory.h>

#include <cstddef>
static_assert(sizeof(mat4)==64 && alignof(mat4)==alignof(float) &&
              sizeof(vec4)==16 && sizeof(vec3)==12 && offsetof(mat4,entries)==0 &&
              offsetof(vec4,entries)==0 && offsetof(vec3,entries)==0, "Review matrix.rs layout");

extern "C" {
void lich_m4_diagonal(float*,float);
void lich_m4_read(float*,const float*,int,bool);
void lich_m4_write(float*,int,bool,const float*,std::size_t);
float lich_m4_det(const float*);
void lich_m4_add(float*,const float*,const float*);
void lich_m4_sub(float*,const float*,const float*);
void lich_m4_mul(float*,const float*,const float*);
void lich_m4_product(float*,const float*,float);
void lich_m4_div(float*,const float*,float);
void lich_m4_neg(float*,const float*);
bool lich_m4_equal(const float*,const float*);
bool lich_m4_less(const float*,const float*);
void lich_m4_point(float*,const float*,const float*);
void lich_m4_rotate(float*,const float*,const float*,bool);
void lich_m4_translate(float*,const float*,const float*,bool);
void lich_m4_transpose(float*,const float*);
void lich_m4_affine(float*,const float*,bool);
void lich_m4_inverse_transpose(float*,const float*);
void lich_m4_scale(float*,const float*);
void lich_m4_axis(float*,double,const float*,bool);
void lich_m4_simple(float*,float,unsigned);
void lich_m4_euler(float*,double,double,double,bool);
void lich_m4_rotation(float*,const float*);
void lich_m4_perspective(float*,float,float,float,float,bool);
void lich_m4_ortho(float*,float,float,float,float,float,float);
void lich_m4_normalize(float*);
void lich_m4_orthogonal(float*,bool);
void lich_m4_look(float*,const float*,const float*,const float*);
void lich_m4_add_rotation(float*,const float*);
void lich_m4_axis_angle(float*,const float*);
}

namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_VEC4_ENTRIES { using lc_type=vec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC4_ENTRIES offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
