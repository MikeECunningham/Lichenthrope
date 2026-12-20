// ABI storage, native library calls and class dispatch for Main/altmain.
// Game logic lives in ../src/main/altmain.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: altmain.cpp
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
#include "altmain.h"

#include <Internal/levelxml.h>
#include <Internal/zip_util.h>
#include <Internal/casecorrectpath.h>
#include <Internal/textfile.h>
#include <Internal/snprintf.h>

#include <Compat/processpool.h>
#include <Compat/fileio.h>
#include <Compat/filepath.h>
#include <Compat/platformsetup.h>

#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/graphics.h>
#include <Graphics/text.h>
#include <Graphics/font_renderer.h>

#include <Asset/Asset/soundgroup.h>
#include <Asset/Asset/fzx_file.h>
#include <Asset/Asset/animation.h>

#include <Sound/sound.h>
#include <Editors/actors_editor.h>
#include <UserInput/mouse.h>
#include <Images/texture_data.h>
#include <Logging/logdata.h>
#include <Main/engine.h>
#include <Game/EntityDescription.h>

#include <SDL.h>
#include <utf8/utf8.h>
#include <tinyxml.h>

void CompressPathSet(PathSet path_set, const std::string& base_folder, const std::string& dst);

const char* GetSuffix(const char* path);

void LoadSoundGroup(const char* path, const char* data);

void LoadSound(const char* path, const char* data);

void LoadSoundGroupZipFile(const std::string& path);

void CheckCase(const char* path);

static const int FZX_VERSION_ = 1;


#include "Graphics/converttexture.h"


namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_FZX_ASSET_OBJECTS { using lc_type=FZXAsset; static_assert(__builtin_offsetof(lc_type, objects)==56, "Check FZX_ASSET_OBJECTS offset"); } }
namespace { namespace check_FZX_OBJECT_LABEL { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, label)==0, "Check FZX_OBJECT_LABEL offset"); } }
namespace { namespace check_FZX_OBJECT_ROTATION { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, rotation)==56, "Check FZX_OBJECT_ROTATION offset"); } }
namespace { namespace check_FZX_OBJECT_LOCATION { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, location)==32, "Check FZX_OBJECT_LOCATION offset"); } }
namespace { namespace check_FZX_OBJECT_SCALE { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, scale)==44, "Check FZX_OBJECT_SCALE offset"); } }
