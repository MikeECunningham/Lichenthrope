// ABI storage, native library calls and class dispatch for AI/mesh_loader_obj.
// Game logic lives in ../src/ai/mesh_loader_obj.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: mesh_loader_obj.cpp
//      Developer: External
//         Author:
//    Description: This is a utility file from the Recast project which has been
//                 extracted and modified by Wolfire Games LLC
//        License: Read below
//-----------------------------------------------------------------------------

//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//

#include "mesh_loader_obj.h"
#include <stdio.h>
#include <stdlib.h>
#include <cstring>
#define _USE_MATH_DEFINES
#include <math.h>
#include <Compat/fileio.h>

using std::string;




#include <memory>
#include <vector>
extern "C" bool lich_nav_geometry(const char*,size_t,float,void*,
    void(*)(void*,const float*,int,const int*,const float*,int));


namespace { namespace check_RC_MESH_LOADER_OBJ_M_FILENAME { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_filename)==0, "Check RC_MESH_LOADER_OBJ_M_FILENAME offset"); } }
namespace { namespace check_RC_MESH_LOADER_OBJ_M_SCALE { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_scale)==32, "Check RC_MESH_LOADER_OBJ_M_SCALE offset"); } }
namespace { namespace check_RC_MESH_LOADER_OBJ_M_VERTS { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_verts)==40, "Check RC_MESH_LOADER_OBJ_M_VERTS offset"); } }
namespace { namespace check_RC_MESH_LOADER_OBJ_M_TRIS { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_tris)==48, "Check RC_MESH_LOADER_OBJ_M_TRIS offset"); } }
namespace { namespace check_RC_MESH_LOADER_OBJ_M_NORMALS { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_normals)==56, "Check RC_MESH_LOADER_OBJ_M_NORMALS offset"); } }
namespace { namespace check_RC_MESH_LOADER_OBJ_M_VERT_COUNT { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_vertCount)==64, "Check RC_MESH_LOADER_OBJ_M_VERT_COUNT offset"); } }
namespace { namespace check_RC_MESH_LOADER_OBJ_M_TRI_COUNT { using lc_type=rcMeshLoaderObj; static_assert(__builtin_offsetof(lc_type, m_triCount)==68, "Check RC_MESH_LOADER_OBJ_M_TRI_COUNT offset"); } }
static_assert(sizeof(std::unique_ptr<_IO_FILE, int (*)(_IO_FILE *)>)==2*sizeof(void*),"deleter layout");

static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value, "Rust allocation layout");
static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value && std::is_trivially_default_constructible<int>::value, "Rust allocation layout");
static_assert(sizeof(float) == 4 && std::is_trivially_destructible<float>::value, "Rust allocation layout");
static_assert(sizeof(float) == 4 && std::is_trivially_destructible<float>::value && std::is_trivially_default_constructible<float>::value, "Rust allocation layout");
