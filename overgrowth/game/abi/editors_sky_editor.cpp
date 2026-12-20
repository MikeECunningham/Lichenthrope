// ABI storage, native library calls and class dispatch for Editors/sky_editor.
// Game logic lives in ../src/editors/sky_editor.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: sky_editor.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Editor for the sky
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
#include "sky_editor.h"

#include <Editors/map_editor.h>
#include <Editors/editor_utilities.h>

#include <Graphics/sky.h>
#include <Graphics/flares.h>
#include <Graphics/camera.h>
#include <Graphics/camera.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/Cursor.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Internal/datemodified.h>
#include <Internal/memwrite.h>

#include <UserInput/input.h>
#include <Objects/cameraobject.h>
#include <Main/scenegraph.h>
#include <XML/xml_helper.h>

#include <tinyxml.h>

#include <cmath>

extern bool shadow_cache_dirty;
extern bool shadow_cache_dirty_sun_moved;

// Transforms

// white -> yellow -> orange -> red -> violet -> blue-white

namespace { namespace check_SKY_EDITOR_SUN_DIR { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, sun_dir_)==16, "Check SKY_EDITOR_SUN_DIR offset"); } }
namespace { namespace check_SKY_EDITOR_TRANSLATION_OFFSET { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, translation_offset_)==28, "Check SKY_EDITOR_TRANSLATION_OFFSET offset"); } }
namespace { namespace check_SKY_EDITOR_ROTATION_ZERO { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, rotation_zero_)==48, "Check SKY_EDITOR_ROTATION_ZERO offset"); } }
namespace { namespace check_SKY_EDITOR_M_GL_STATE { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_gl_state)==76, "Check SKY_EDITOR_M_GL_STATE offset"); } }
namespace { namespace check_SKY_EDITOR_M_VIEWING_TRANSFORM { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_viewing_transform)==96, "Check SKY_EDITOR_M_VIEWING_TRANSFORM offset"); } }
namespace { namespace check_SKY_EDITOR_SCENEGRAPH { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, scenegraph_)==160, "Check SKY_EDITOR_SCENEGRAPH offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_SELECTED { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_selected)==0, "Check SKY_EDITOR_M_SUN_SELECTED offset"); } }
namespace { namespace check_SKY_EDITOR_M_TOOL { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_tool)==4, "Check SKY_EDITOR_M_TOOL offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_ANGULAR_RAD { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_angular_rad)==60, "Check SKY_EDITOR_M_SUN_ANGULAR_RAD offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_COLOR_ANGLE { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_color_angle)==68, "Check SKY_EDITOR_M_SUN_COLOR_ANGLE offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_TRANSLATING { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_translating)==72, "Check SKY_EDITOR_M_SUN_TRANSLATING offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_SCALING { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_scaling)==73, "Check SKY_EDITOR_M_SUN_SCALING offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_ROTATING { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_rotating)==74, "Check SKY_EDITOR_M_SUN_ROTATING offset"); } }
namespace { namespace check_SKY_EDITOR_M_LIGHTING_CHANGED { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_lighting_changed)==168, "Check SKY_EDITOR_M_LIGHTING_CHANGED offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_LINE_SEGMENT_END { using lc_type=LineSegment; static_assert(__builtin_offsetof(lc_type, end)==12, "Check LINE_SEGMENT_END offset"); } }
namespace { namespace check_LINE_SEGMENT_START { using lc_type=LineSegment; static_assert(__builtin_offsetof(lc_type, start)==0, "Check LINE_SEGMENT_START offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOUBLE_CLICK { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_double_click_)==168, "Check MOUSE_MOUSE_DOUBLE_CLICK offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }
namespace { namespace check_SKY_EDITOR_SCALE_ANGLE_ZERO { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, scale_angle_zero_)==44, "Check SKY_EDITOR_SCALE_ANGLE_ZERO offset"); } }
namespace { namespace check_CAMERA_M_CAMERA_OBJECT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, m_camera_object)==1240, "Check CAMERA_M_CAMERA_OBJECT offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_SKY_DOME_TEXTURE_NAME { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, dome_texture_name)==2912, "Check SKY_DOME_TEXTURE_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SKY_EDITOR_FLARE { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, flare)==8, "Check SKY_EDITOR_FLARE offset"); } }
namespace { namespace check_FLARE_POSITION { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, position)==24, "Check FLARE_POSITION offset"); } }
namespace { namespace check_SKY_EDITOR_M_SUN_BRIGHTNESS { using lc_type=SkyEditor; static_assert(__builtin_offsetof(lc_type, m_sun_brightness)==64, "Check SKY_EDITOR_M_SUN_BRIGHTNESS offset"); } }
namespace { namespace check_FLARE_DIFFUSE { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, diffuse)==52, "Check FLARE_DIFFUSE offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_FLARE_COLOR { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, color)==68, "Check FLARE_COLOR offset"); } }
namespace { namespace check_SAVED_CHUNK_OBJ_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, obj_id)==12, "Check SAVED_CHUNK_OBJ_ID offset"); } }
namespace { namespace check_SAVED_CHUNK_TYPE { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, type)==8, "Check SAVED_CHUNK_TYPE offset"); } }
namespace { namespace check_SAVED_CHUNK_DESC { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, desc)==16, "Check SAVED_CHUNK_DESC offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_SKY_INFO_DOME_TEXTURE_PATH { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, dome_texture_path)==0, "Check SKY_INFO_DOME_TEXTURE_PATH offset"); } }
namespace { namespace check_SKY_INFO_RAY_TO_SUN { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, ray_to_sun)==40, "Check SKY_INFO_RAY_TO_SUN offset"); } }
namespace { namespace check_SKY_INFO_SUN_ANGULAR_RAD { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, sun_angular_rad)==32, "Check SKY_INFO_SUN_ANGULAR_RAD offset"); } }
namespace { namespace check_SKY_INFO_SUN_COLOR_ANGLE { using lc_type=SkyInfo; static_assert(__builtin_offsetof(lc_type, sun_color_angle)==36, "Check SKY_INFO_SUN_COLOR_ANGLE offset"); } }
namespace { namespace check_SKY_LEVEL_NAME { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, level_name)==2944, "Check SKY_LEVEL_NAME offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
static_assert(sizeof(shadow_cache_dirty_sun_moved) == 1, "Global layout of shadow_cache_dirty_sun_moved");

static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");
