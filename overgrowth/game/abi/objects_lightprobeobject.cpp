// ABI storage, native library calls and class dispatch for Objects/lightprobeobject.
// Game logic lives in ../src/objects/lightprobeobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: lightprobeobject.cpp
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
#include "lightprobeobject.h"

#include <Game/EntityDescription.h>
#include <Main/scenegraph.h>
#include <Utility/assert.h>




namespace { namespace check_LIGHT_PROBE_OBJECT_PROBE_ID { using lc_type=LightProbeObject; static_assert(__builtin_offsetof(lc_type, probe_id_)==648, "Check LIGHT_PROBE_OBJECT_PROBE_ID offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS { using lc_type=LightProbeObject; static_assert(__builtin_offsetof(lc_type, stored_coefficients)==656, "Check LIGHT_PROBE_OBJECT_STORED_COEFFICIENTS offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==20, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }

static_assert(sizeof(float) == 4 && std::is_trivially_destructible<float>::value, "Rust allocation layout");
static_assert(sizeof(float) == 4 && std::is_trivially_destructible<float>::value && std::is_trivially_default_constructible<float>::value, "Rust allocation layout");

static_assert(sizeof(LightProbeObject) == 664 && _light_probe_object == 36, "Rust LightProbeObject");
