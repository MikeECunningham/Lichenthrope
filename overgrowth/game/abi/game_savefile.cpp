// ABI storage, native library calls and class dispatch for Game/savefile.
// Game logic lives in ../src/game/savefile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: savefile.cpp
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
#include "savefile.h"

#include <Internal/integer.h>
#include <Internal/modloading.h>
#include <Internal/error.h>

#include <Memory/allocation.h>
#include <Game/savefile.h>
#include <Compat/fileio.h>
#include <Utility/assert.h>
#include <Logging/logdata.h>

#include <cstdlib>
#include <cstring>




namespace { namespace check_SAVED_LEVEL_MD5 { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, md5_)==240, "Check SAVED_LEVEL_MD5 offset"); } }
namespace { namespace check_SAVED_LEVEL_ARRAY_DATA { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, array_data_)==144, "Check SAVED_LEVEL_ARRAY_DATA offset"); } }
namespace { namespace check_SAVED_LEVEL_DATA { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, data_)==96, "Check SAVED_LEVEL_DATA offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, std::vector<std::string>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, std::vector<std::string>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_SAVED_LEVEL_DATA_INT32 { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, data_int32_)==192, "Check SAVED_LEVEL_DATA_INT32 offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::string, unsigned int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_SAVED_LEVEL_CAMPAIGN_ID { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, campaign_id_)==0, "Check SAVED_LEVEL_CAMPAIGN_ID offset"); } }
namespace { namespace check_SAVED_LEVEL_SAVE_CATEGORY { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, save_category_)==32, "Check SAVED_LEVEL_SAVE_CATEGORY offset"); } }
namespace { namespace check_SAVED_LEVEL_SAVE_NAME { using lc_type=SavedLevel; static_assert(__builtin_offsetof(lc_type, save_name_)==64, "Check SAVED_LEVEL_SAVE_NAME offset"); } }
namespace { namespace check_SAVE_FILE_LEVELS { using lc_type=SaveFile; static_assert(__builtin_offsetof(lc_type, levels_)==0, "Check SAVE_FILE_LEVELS offset"); } }
namespace { namespace check_SAVE_FILE_FILEPATH { using lc_type=SaveFile; static_assert(__builtin_offsetof(lc_type, filepath_)==24, "Check SAVE_FILE_FILEPATH offset"); } }
namespace { namespace check_SAVE_FILE_LOADED_VERSION { using lc_type=SaveFile; static_assert(__builtin_offsetof(lc_type, loaded_version)==56, "Check SAVE_FILE_LOADED_VERSION offset"); } }
namespace { namespace check_SAVE_FILE_QUEUE_WRITE_IN_PLACE { using lc_type=SaveFile; static_assert(__builtin_offsetof(lc_type, queue_write_in_place_)==58, "Check SAVE_FILE_QUEUE_WRITE_IN_PLACE offset"); } }
static_assert(
    sizeof(SavedLevel)==256 &&
    __builtin_offsetof(SavedLevel,campaign_id_)==0 &&
    sizeof(decltype(SavedLevel::campaign_id_))==32 &&
    __builtin_offsetof(SavedLevel,save_category_)==32 &&
    sizeof(decltype(SavedLevel::save_category_))==32 &&
    __builtin_offsetof(SavedLevel,save_name_)==64 &&
    sizeof(decltype(SavedLevel::save_name_))==32 &&
    __builtin_offsetof(SavedLevel,data_)==96 &&
    sizeof(decltype(SavedLevel::data_))==48 &&
    __builtin_offsetof(SavedLevel,array_data_)==144 &&
    sizeof(decltype(SavedLevel::array_data_))==48 &&
    __builtin_offsetof(SavedLevel,data_int32_)==192 &&
    sizeof(decltype(SavedLevel::data_int32_))==48, "Check saved_level defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(sizeof(std::vector<SavedLevel>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::string) == 32, "Element size for std::string");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");

#include "tree_node.h"

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(tools, disk_file_descriptor_read_bytes, DiskFileDescriptor, &DiskFileDescriptor::ReadBytes, LichField::flag, LichField::address, LichField::word);
LICH_SLOT(tools, disk_file_descriptor_write_bytes, DiskFileDescriptor, &DiskFileDescriptor::WriteBytes, LichField::flag, LichField::address, LichField::word);
LICH_SLOT(tools, mem_write_file_descriptor_write_bytes, MemWriteFileDescriptor, &MemWriteFileDescriptor::WriteBytes, LichField::flag, LichField::address, LichField::word);

static_assert(sizeof(uint128_holder) == 16 && std::is_trivially_copyable<uint128_holder>::value, "Rust value assignment");
