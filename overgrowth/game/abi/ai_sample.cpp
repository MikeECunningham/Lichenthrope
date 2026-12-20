// ABI storage, native library calls and class dispatch for AI/sample.
// Game logic lives in ../src/ai/sample.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: sample.cpp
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
#include "sample.h"
#include "input_geom.h"
#include "Recast.h"
#include "DetourNavMesh.h"
#include "DetourNavMeshQuery.h"
#include "DetourCrowd.h"

#ifdef WIN32
#define snprintf _snprintf
#endif



namespace { namespace check_SAMPLE_M_GEOM { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_geom)==8, "Check SAMPLE_M_GEOM offset"); } }
namespace { namespace check_SAMPLE_M_NAV_MESH { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_navMesh)==16, "Check SAMPLE_M_NAV_MESH offset"); } }
namespace { namespace check_SAMPLE_M_NAV_QUERY { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_navQuery)==24, "Check SAMPLE_M_NAV_QUERY offset"); } }
namespace { namespace check_SAMPLE_M_CROWD { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_crowd)==32, "Check SAMPLE_M_CROWD offset"); } }
namespace { namespace check_SAMPLE_M_TOOL { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_tool)==104, "Check SAMPLE_M_TOOL offset"); } }
namespace { namespace check_SAMPLE_M_CTX { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_ctx)==184, "Check SAMPLE_M_CTX offset"); } }
namespace { namespace check_SAMPLE_M_TOOL_STATES { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_toolStates)==112, "Check SAMPLE_M_TOOL_STATES offset"); } }
namespace { namespace check_BUILD_SETTINGS_CELL_SIZE { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, cellSize)==0, "Check BUILD_SETTINGS_CELL_SIZE offset"); } }
namespace { namespace check_SAMPLE_M_CELL_SIZE { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_cellSize)==44, "Check SAMPLE_M_CELL_SIZE offset"); } }
namespace { namespace check_BUILD_SETTINGS_CELL_HEIGHT { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, cellHeight)==4, "Check BUILD_SETTINGS_CELL_HEIGHT offset"); } }
namespace { namespace check_SAMPLE_M_CELL_HEIGHT { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_cellHeight)==48, "Check SAMPLE_M_CELL_HEIGHT offset"); } }
namespace { namespace check_BUILD_SETTINGS_AGENT_HEIGHT { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, agentHeight)==8, "Check BUILD_SETTINGS_AGENT_HEIGHT offset"); } }
namespace { namespace check_SAMPLE_M_AGENT_HEIGHT { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_agentHeight)==52, "Check SAMPLE_M_AGENT_HEIGHT offset"); } }
namespace { namespace check_BUILD_SETTINGS_AGENT_RADIUS { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, agentRadius)==12, "Check BUILD_SETTINGS_AGENT_RADIUS offset"); } }
namespace { namespace check_SAMPLE_M_AGENT_RADIUS { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_agentRadius)==56, "Check SAMPLE_M_AGENT_RADIUS offset"); } }
namespace { namespace check_BUILD_SETTINGS_AGENT_MAX_CLIMB { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, agentMaxClimb)==16, "Check BUILD_SETTINGS_AGENT_MAX_CLIMB offset"); } }
namespace { namespace check_SAMPLE_M_AGENT_MAX_CLIMB { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_agentMaxClimb)==60, "Check SAMPLE_M_AGENT_MAX_CLIMB offset"); } }
namespace { namespace check_BUILD_SETTINGS_AGENT_MAX_SLOPE { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, agentMaxSlope)==20, "Check BUILD_SETTINGS_AGENT_MAX_SLOPE offset"); } }
namespace { namespace check_SAMPLE_M_AGENT_MAX_SLOPE { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_agentMaxSlope)==64, "Check SAMPLE_M_AGENT_MAX_SLOPE offset"); } }
namespace { namespace check_BUILD_SETTINGS_REGION_MIN_SIZE { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, regionMinSize)==24, "Check BUILD_SETTINGS_REGION_MIN_SIZE offset"); } }
namespace { namespace check_SAMPLE_M_REGION_MIN_SIZE { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_regionMinSize)==68, "Check SAMPLE_M_REGION_MIN_SIZE offset"); } }
namespace { namespace check_BUILD_SETTINGS_REGION_MERGE_SIZE { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, regionMergeSize)==28, "Check BUILD_SETTINGS_REGION_MERGE_SIZE offset"); } }
namespace { namespace check_SAMPLE_M_REGION_MERGE_SIZE { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_regionMergeSize)==72, "Check SAMPLE_M_REGION_MERGE_SIZE offset"); } }
namespace { namespace check_BUILD_SETTINGS_EDGE_MAX_LEN { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, edgeMaxLen)==32, "Check BUILD_SETTINGS_EDGE_MAX_LEN offset"); } }
namespace { namespace check_SAMPLE_M_EDGE_MAX_LEN { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_edgeMaxLen)==76, "Check SAMPLE_M_EDGE_MAX_LEN offset"); } }
namespace { namespace check_BUILD_SETTINGS_EDGE_MAX_ERROR { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, edgeMaxError)==36, "Check BUILD_SETTINGS_EDGE_MAX_ERROR offset"); } }
namespace { namespace check_SAMPLE_M_EDGE_MAX_ERROR { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_edgeMaxError)==80, "Check SAMPLE_M_EDGE_MAX_ERROR offset"); } }
namespace { namespace check_BUILD_SETTINGS_VERTS_PER_POLY { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, vertsPerPoly)==40, "Check BUILD_SETTINGS_VERTS_PER_POLY offset"); } }
namespace { namespace check_SAMPLE_M_VERTS_PER_POLY { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_vertsPerPoly)==84, "Check SAMPLE_M_VERTS_PER_POLY offset"); } }
namespace { namespace check_BUILD_SETTINGS_DETAIL_SAMPLE_DIST { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, detailSampleDist)==44, "Check BUILD_SETTINGS_DETAIL_SAMPLE_DIST offset"); } }
namespace { namespace check_SAMPLE_M_DETAIL_SAMPLE_DIST { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_detailSampleDist)==88, "Check SAMPLE_M_DETAIL_SAMPLE_DIST offset"); } }
namespace { namespace check_BUILD_SETTINGS_DETAIL_SAMPLE_MAX_ERROR { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, detailSampleMaxError)==48, "Check BUILD_SETTINGS_DETAIL_SAMPLE_MAX_ERROR offset"); } }
namespace { namespace check_SAMPLE_M_DETAIL_SAMPLE_MAX_ERROR { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_detailSampleMaxError)==92, "Check SAMPLE_M_DETAIL_SAMPLE_MAX_ERROR offset"); } }
namespace { namespace check_BUILD_SETTINGS_PARTITION_TYPE { using lc_type=BuildSettings; static_assert(__builtin_offsetof(lc_type, partitionType)==52, "Check BUILD_SETTINGS_PARTITION_TYPE offset"); } }
namespace { namespace check_SAMPLE_M_PARTITION_TYPE { using lc_type=Sample; static_assert(__builtin_offsetof(lc_type, m_partitionType)==96, "Check SAMPLE_M_PARTITION_TYPE offset"); } }
static_assert(std::has_virtual_destructor<SampleTool>::value, "Check sample_tool delete");
static_assert(std::has_virtual_destructor<SampleToolState>::value, "Check sample_tool_state delete");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(tools, sample_tool_handle_click, SampleTool, &SampleTool::handleClick, LichField::none, LichField::address, LichField::address, LichField::flag);
LICH_SLOT(tools, sample_tool_handle_step, SampleTool, &SampleTool::handleStep, LichField::none);
LICH_SLOT(tools, sample_tool_handle_toggle, SampleTool, &SampleTool::handleToggle, LichField::none);
LICH_SLOT(tools, sample_tool_handle_update, SampleTool, &SampleTool::handleUpdate, LichField::none, LichField::scalar);
LICH_SLOT(tools, sample_tool_init, SampleTool, &SampleTool::init, LichField::none, LichField::address);
LICH_SLOT(tools, sample_tool_state_handle_render, SampleToolState, &SampleToolState::handleRender, LichField::none);
LICH_SLOT(tools, sample_tool_state_handle_render_overlay, SampleToolState, &SampleToolState::handleRenderOverlay, LichField::none, LichField::address, LichField::address, LichField::address);
LICH_SLOT(tools, sample_tool_state_handle_update, SampleToolState, &SampleToolState::handleUpdate, LichField::none, LichField::scalar);
LICH_SLOT(tools, sample_tool_state_init, SampleToolState, &SampleToolState::init, LichField::none, LichField::address);
LICH_SLOT(tools, sample_tool_state_reset, SampleToolState, &SampleToolState::reset, LichField::none);

static_assert(sizeof(Sample)==192,"Rust Sample");
