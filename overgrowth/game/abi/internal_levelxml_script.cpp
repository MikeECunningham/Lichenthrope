// ABI storage, native library calls and class dispatch for Internal/levelxml_script.
// Game logic lives in ../src/internal/levelxml_script.rs.
#include "support.h"
extern "C" void lich_internal_levelxml_script_rust_level_info_reader_load(void*, void*);
extern "C" void* lich_internal_levelxml_script_rust_level_info_reader_visible_name(void*);
extern "C" void* lich_internal_levelxml_script_rust_level_info_reader_visible_description(void*);
//-----------------------------------------------------------------------------
//           Name: levelxml_script.cpp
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
#include "levelxml_script.h"

#include <Internal/levelxml.h>
#include <Internal/filesystem.h>

#include <Scripting/angelscript/ascontext.h>

namespace {
struct LevelInfoReader {
    LevelInfo li;
    void Load(const std::string& rel_path) {lich_internal_levelxml_script_rust_level_info_reader_load(lc::pointer(this), lc::address(rel_path));}
    const std::string& visible_name() {return lc::deref<const std::string>(lich_internal_levelxml_script_rust_level_info_reader_visible_name(lc::pointer(this)));}
    const std::string& visible_description() {return lc::deref<const std::string>(lich_internal_levelxml_script_rust_level_info_reader_visible_description(lc::pointer(this)));}
};
}  // ANONYMOUS NAMESPACE

namespace { namespace check_LEVEL_INFO_READER_LI { using lc_type=LevelInfoReader; static_assert(__builtin_offsetof(lc_type, li)==0, "Check LEVEL_INFO_READER_LI offset"); } }
namespace { namespace check_LEVEL_INFO_VISIBLE_NAME { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, visible_name_)==224, "Check LEVEL_INFO_VISIBLE_NAME offset"); } }
namespace { namespace check_LEVEL_INFO_VISIBLE_DESCRIPTION { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, visible_description_)==256, "Check LEVEL_INFO_VISIBLE_DESCRIPTION offset"); } }

static_assert(sizeof(LevelInfoReader)==784 && sizeof(LevelInfo)==784 && offsetof(LevelInfo,visible_description_)==256 &&
        offsetof(LevelInfo,loading_screen_)==344 && offsetof(LevelInfo,spm_)==680 && offsetof(LevelInfo,recently_created_items_)==752,
        "Level descriptor storage");
static_assert(sizeof(TerrainInfo)==216 && sizeof(DetailMapInfo)==96 && sizeof(DetailObjectLayer)==112 && offsetof(SkyInfo,dome_texture_path)==0,
        "Terrain descriptors");
