// ABI storage, native library calls and class dispatch for AI/recast_dump.
// Game logic lives in ../src/ai/recast_dump.rs.
#include <cstdarg>
#include <type_traits>
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: recast_dump.cpp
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

#define _USE_MATH_DEFINES
#include <math.h>
#include <stdio.h>
#include <stdarg.h>
#include <string.h>
#include "Recast.h"
#include "RecastAlloc.h"
#include "recast_dump.h"



static const int CSET_MAGIC = ('c' << 24) | ('s' << 16) | ('e' << 8) | 't';
static const int CSET_VERSION = 2;

static const int CHF_MAGIC = ('r' << 24) | ('c' << 16) | ('h' << 8) | 'f';
static const int CHF_VERSION = 3;

namespace { namespace check_RC_POLY_MESH_NVP { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, nvp)==52, "Check RC_POLY_MESH_NVP offset"); } }
namespace { namespace check_RC_POLY_MESH_CS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, cs)==80, "Check RC_POLY_MESH_CS offset"); } }
namespace { namespace check_RC_POLY_MESH_CH { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, ch)==84, "Check RC_POLY_MESH_CH offset"); } }
namespace { namespace check_RC_POLY_MESH_BMIN { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, bmin)==56, "Check RC_POLY_MESH_BMIN offset"); } }
namespace { namespace check_RC_POLY_MESH_NVERTS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, nverts)==40, "Check RC_POLY_MESH_NVERTS offset"); } }
namespace { namespace check_RC_POLY_MESH_VERTS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check RC_POLY_MESH_VERTS offset"); } }
namespace { namespace check_RC_POLY_MESH_NPOLYS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, npolys)==44, "Check RC_POLY_MESH_NPOLYS offset"); } }
namespace { namespace check_RC_POLY_MESH_POLYS { using lc_type=rcPolyMesh; static_assert(__builtin_offsetof(lc_type, polys)==8, "Check RC_POLY_MESH_POLYS offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_NVERTS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, nverts)==28, "Check RC_POLY_MESH_DETAIL_NVERTS offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_VERTS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, verts)==8, "Check RC_POLY_MESH_DETAIL_VERTS offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_NMESHES { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, nmeshes)==24, "Check RC_POLY_MESH_DETAIL_NMESHES offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_MESHES { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, meshes)==0, "Check RC_POLY_MESH_DETAIL_MESHES offset"); } }
namespace { namespace check_RC_POLY_MESH_DETAIL_TRIS { using lc_type=rcPolyMeshDetail; static_assert(__builtin_offsetof(lc_type, tris)==16, "Check RC_POLY_MESH_DETAIL_TRIS offset"); } }
namespace { namespace check_RC_CONTOUR_SET_NCONTS { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, nconts)==8, "Check RC_CONTOUR_SET_NCONTS offset"); } }
namespace { namespace check_RC_CONTOUR_SET_BMIN { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, bmin)==12, "Check RC_CONTOUR_SET_BMIN offset"); } }
namespace { namespace check_RC_CONTOUR_SET_BMAX { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, bmax)==24, "Check RC_CONTOUR_SET_BMAX offset"); } }
namespace { namespace check_RC_CONTOUR_SET_CS { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, cs)==36, "Check RC_CONTOUR_SET_CS offset"); } }
namespace { namespace check_RC_CONTOUR_SET_CH { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, ch)==40, "Check RC_CONTOUR_SET_CH offset"); } }
namespace { namespace check_RC_CONTOUR_SET_WIDTH { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, width)==44, "Check RC_CONTOUR_SET_WIDTH offset"); } }
namespace { namespace check_RC_CONTOUR_SET_HEIGHT { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, height)==48, "Check RC_CONTOUR_SET_HEIGHT offset"); } }
namespace { namespace check_RC_CONTOUR_SET_BORDER_SIZE { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, borderSize)==52, "Check RC_CONTOUR_SET_BORDER_SIZE offset"); } }
namespace { namespace check_RC_CONTOUR_SET_CONTS { using lc_type=rcContourSet; static_assert(__builtin_offsetof(lc_type, conts)==0, "Check RC_CONTOUR_SET_CONTS offset"); } }
namespace { namespace check_RC_CONTOUR_NVERTS { using lc_type=rcContour; static_assert(__builtin_offsetof(lc_type, nverts)==8, "Check RC_CONTOUR_NVERTS offset"); } }
namespace { namespace check_RC_CONTOUR_NRVERTS { using lc_type=rcContour; static_assert(__builtin_offsetof(lc_type, nrverts)==24, "Check RC_CONTOUR_NRVERTS offset"); } }
namespace { namespace check_RC_CONTOUR_REG { using lc_type=rcContour; static_assert(__builtin_offsetof(lc_type, reg)==28, "Check RC_CONTOUR_REG offset"); } }
namespace { namespace check_RC_CONTOUR_AREA { using lc_type=rcContour; static_assert(__builtin_offsetof(lc_type, area)==30, "Check RC_CONTOUR_AREA offset"); } }
namespace { namespace check_RC_CONTOUR_VERTS { using lc_type=rcContour; static_assert(__builtin_offsetof(lc_type, verts)==0, "Check RC_CONTOUR_VERTS offset"); } }
namespace { namespace check_RC_CONTOUR_RVERTS { using lc_type=rcContour; static_assert(__builtin_offsetof(lc_type, rverts)==16, "Check RC_CONTOUR_RVERTS offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_WIDTH { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, width)==0, "Check RC_COMPACT_HEIGHTFIELD_WIDTH offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_HEIGHT { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, height)==4, "Check RC_COMPACT_HEIGHTFIELD_HEIGHT offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_SPAN_COUNT { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, spanCount)==8, "Check RC_COMPACT_HEIGHTFIELD_SPAN_COUNT offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_WALKABLE_HEIGHT { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, walkableHeight)==12, "Check RC_COMPACT_HEIGHTFIELD_WALKABLE_HEIGHT offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_WALKABLE_CLIMB { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, walkableClimb)==16, "Check RC_COMPACT_HEIGHTFIELD_WALKABLE_CLIMB offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_BORDER_SIZE { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, borderSize)==20, "Check RC_COMPACT_HEIGHTFIELD_BORDER_SIZE offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_MAX_DISTANCE { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, maxDistance)==24, "Check RC_COMPACT_HEIGHTFIELD_MAX_DISTANCE offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_MAX_REGIONS { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, maxRegions)==26, "Check RC_COMPACT_HEIGHTFIELD_MAX_REGIONS offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_BMIN { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, bmin)==28, "Check RC_COMPACT_HEIGHTFIELD_BMIN offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_BMAX { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, bmax)==40, "Check RC_COMPACT_HEIGHTFIELD_BMAX offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_CS { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, cs)==52, "Check RC_COMPACT_HEIGHTFIELD_CS offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_CH { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, ch)==56, "Check RC_COMPACT_HEIGHTFIELD_CH offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_CELLS { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, cells)==64, "Check RC_COMPACT_HEIGHTFIELD_CELLS offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_SPANS { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, spans)==72, "Check RC_COMPACT_HEIGHTFIELD_SPANS offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_DIST { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, dist)==80, "Check RC_COMPACT_HEIGHTFIELD_DIST offset"); } }
namespace { namespace check_RC_COMPACT_HEIGHTFIELD_AREAS { using lc_type=rcCompactHeightfield; static_assert(__builtin_offsetof(lc_type, areas)==88, "Check RC_COMPACT_HEIGHTFIELD_AREAS offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(tools, du_file_io_is_reading, duFileIO, &duFileIO::isReading, LichField::flag);
LICH_SLOT(tools, du_file_io_is_writing, duFileIO, &duFileIO::isWriting, LichField::flag);
LICH_SLOT(tools, du_file_io_read, duFileIO, &duFileIO::read, LichField::flag, LichField::address, LichField::wide);
LICH_SLOT(tools, du_file_io_write, duFileIO, &duFileIO::write, LichField::flag, LichField::address, LichField::wide);

static_assert(__builtin_offsetof(rcContext, m_logEnabled)==8, "Recast diagnostic flag");
LICH_SLOT(tools, rc_log, rcContext, &rcContext::doLog, LichField::none, LichField::word, LichField::address, LichField::word);
static_assert(__builtin_offsetof(rcContext, m_timerEnabled)==9, "Recast timing flag");
LICH_SLOT(tools, rc_accumulated, rcContext, &rcContext::doGetAccumulatedTime, LichField::word, LichField::word);
LICH_SLOT(tools, rc_reset_timers, rcContext, &rcContext::doResetTimers, LichField::none);
