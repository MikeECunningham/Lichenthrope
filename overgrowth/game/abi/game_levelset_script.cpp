// ABI storage, native library calls and class dispatch for Game/levelset_script.
// Game logic lives in ../src/game/levelset_script.rs.
#include "support.h"
extern "C" void lich_game_levelset_script_rust_initialize_level_set_reader_level_set_reader(void*);
extern "C" void lich_game_levelset_script_rust_initialize_level_set_reader_level_set_reader_2(void*, void*);
extern "C" void lich_game_levelset_script_rust_level_set_reader_add_ref(void*);
extern "C" void lich_game_levelset_script_rust_level_set_reader_release(void*);
extern "C" bool lich_game_levelset_script_rust_level_set_reader_next(void*, void*);
//-----------------------------------------------------------------------------
//           Name: levelset_script.cpp
//      Developer: Wolfire Games LLC
//    Description:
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
#include "levelset_script.h"

#include <Asset/Asset/levelset.h>
#include <Scripting/angelscript/ascontext.h>
#include <Utility/assert.h>
#include <Main/engine.h>

#include <cassert>

class LevelSetReader {
   private:
    LevelSetRef lsr_;
    LevelSet::LevelPaths::const_iterator iter_;
    int ref_count_;

   public:
    LevelSetReader() {lich_game_levelset_script_rust_initialize_level_set_reader_level_set_reader(lc::pointer(this));}
    LevelSetReader(const std::string& path) {lich_game_levelset_script_rust_initialize_level_set_reader_level_set_reader_2(lc::pointer(this), lc::address(path));}
    void AddRef() {lich_game_levelset_script_rust_level_set_reader_add_ref(lc::pointer(this));}
    void Release() {lich_game_levelset_script_rust_level_set_reader_release(lc::pointer(this));}
    bool Next(std::string& str) {return static_cast<bool>(lich_game_levelset_script_rust_level_set_reader_next(lc::pointer(this), lc::address(str)));}
};

LevelSetReader* LevelSetReader_DefaultFactory();

LevelSetReader* LevelSetReader_Factory(const std::string& path);


namespace { namespace check_LEVEL_SET_READER_LSR { using lc_type=LevelSetReader; static_assert(__builtin_offsetof(lc_type, lsr_)==0, "Check LEVEL_SET_READER_LSR offset"); } }
namespace { namespace check_LEVEL_SET_READER_ITER { using lc_type=LevelSetReader; static_assert(__builtin_offsetof(lc_type, iter_)==16, "Check LEVEL_SET_READER_ITER offset"); } }
namespace { namespace check_LEVEL_SET_READER_REF_COUNT { using lc_type=LevelSetReader; static_assert(__builtin_offsetof(lc_type, ref_count_)==24, "Check LEVEL_SET_READER_REF_COUNT offset"); } }

static_assert(sizeof(LevelSetReader)==32 && sizeof(LevelSetRef)==16, "Script level-set reader");
