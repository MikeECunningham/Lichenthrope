// ABI storage, native library calls and class dispatch for Objects/ambientsoundobject.
// Game logic lives in ../src/objects/ambientsoundobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: ambientsoundobject.cpp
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
#include "ambientsoundobject.h"

#include <Math/vec3math.h>
#include <Main/engine.h>

#include <Graphics/pxdebugdraw.h>
#include <Graphics/camera.h>

#include <Internal/memwrite.h>
#include <Internal/timer.h>

#include <Objects/group.h>

#include <Sound/sound.h>
#include <Asset/Asset/ambientsounds.h>
#include <Main/scenegraph.h>

#include <tinyxml.h>

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------



namespace { namespace check_AMBIENT_SOUND_OBJECT_AS_REF { using lc_type=AmbientSoundObject; static_assert(__builtin_offsetof(lc_type, as_ref)==656, "Check AMBIENT_SOUND_OBJECT_AS_REF offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_LOOPING { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, looping)==44, "Check SOUND_PLAY_INFO_LOOPING offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, position)==0, "Check SOUND_PLAY_INFO_POSITION offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_AMBIENT_SOUND_OBJECT_SOUND_HANDLE { using lc_type=AmbientSoundObject; static_assert(__builtin_offsetof(lc_type, sound_handle)==672, "Check AMBIENT_SOUND_OBJECT_SOUND_HANDLE offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_AMBIENT_SOUND_OBJECT_DELAY { using lc_type=AmbientSoundObject; static_assert(__builtin_offsetof(lc_type, delay)==648, "Check AMBIENT_SOUND_OBJECT_DELAY offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }

static_assert(sizeof(AmbientSoundObject) == 680 && _ambient_sound_object == 34, "Rust AmbientSoundObject");
