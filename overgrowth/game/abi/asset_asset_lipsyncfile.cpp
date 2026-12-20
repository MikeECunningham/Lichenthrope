// ABI storage, native library calls and class dispatch for Asset/Asset/lipsyncfile.
// Game logic lives in ../src/asset/asset/lipsyncfile.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: lipsyncfile.cpp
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

#include <Asset/Asset/lipsyncfile.h>

#include <Internal/filesystem.h>
#include <Internal/error.h>
#include <Internal/timer.h>

#include <Math/enginemath.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <Main/engine.h>





namespace { namespace check_LIP_SYNC_FILE_SUB_ERROR { using lc_type=LipSyncFile; static_assert(__builtin_offsetof(lc_type, sub_error)==88, "Check LIP_SYNC_FILE_SUB_ERROR offset"); } }
namespace { namespace check_LIP_SYNC_SYSTEM_PHN2VIS { using lc_type=LipSyncSystem; static_assert(__builtin_offsetof(lc_type, phn2vis)==0, "Check LIP_SYNC_SYSTEM_PHN2VIS offset"); } }
namespace { namespace check_LIP_SYNC_KEY_TIME { using lc_type=LipSyncKey; static_assert(__builtin_offsetof(lc_type, time)==24, "Check LIP_SYNC_KEY_TIME offset"); } }
namespace { namespace check_LIP_SYNC_KEY_KEYS { using lc_type=LipSyncKey; static_assert(__builtin_offsetof(lc_type, keys)==0, "Check LIP_SYNC_KEY_KEYS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_KEY_WEIGHT_ID { using lc_type=KeyWeight; static_assert(__builtin_offsetof(lc_type, id)==0, "Check KEY_WEIGHT_ID offset"); } }
namespace { namespace check_KEY_WEIGHT_WEIGHT { using lc_type=KeyWeight; static_assert(__builtin_offsetof(lc_type, weight)==4, "Check KEY_WEIGHT_WEIGHT offset"); } }
namespace { namespace check_LIP_SYNC_FILE_KEYS { using lc_type=LipSyncFile; static_assert(__builtin_offsetof(lc_type, keys)==56, "Check LIP_SYNC_FILE_KEYS offset"); } }
namespace { namespace check_LIP_SYNC_FILE_TIME_BOUND { using lc_type=LipSyncFile; static_assert(__builtin_offsetof(lc_type, time_bound)==80, "Check LIP_SYNC_FILE_TIME_BOUND offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_LIP_SYNC_FILE_READER_TIME { using lc_type=LipSyncFileReader; static_assert(__builtin_offsetof(lc_type, time)==0, "Check LIP_SYNC_FILE_READER_TIME offset"); } }
namespace { namespace check_LIP_SYNC_FILE_READER_LS_REF { using lc_type=LipSyncFileReader; static_assert(__builtin_offsetof(lc_type, ls_ref)==8, "Check LIP_SYNC_FILE_READER_LS_REF offset"); } }
namespace { namespace check_LIP_SYNC_FILE_READER_MARKER { using lc_type=LipSyncFileReader; static_assert(__builtin_offsetof(lc_type, marker)==24, "Check LIP_SYNC_FILE_READER_MARKER offset"); } }
namespace { namespace check_LIP_SYNC_FILE_READER_VIS_WEIGHTS { using lc_type=LipSyncFileReader; static_assert(__builtin_offsetof(lc_type, vis_weights)==32, "Check LIP_SYNC_FILE_READER_VIS_WEIGHTS offset"); } }
namespace { namespace check_LIP_SYNC_FILE_READER_MORPH_WEIGHTS { using lc_type=LipSyncFileReader; static_assert(__builtin_offsetof(lc_type, morph_weights)==104, "Check LIP_SYNC_FILE_READER_MORPH_WEIGHTS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_LIP_SYNC_FILE_READER_ID2MORPH { using lc_type=LipSyncFileReader; static_assert(__builtin_offsetof(lc_type, id2morph)==56, "Check LIP_SYNC_FILE_READER_ID2MORPH offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
static_assert(
    sizeof(LipSyncKey)==32 &&
    __builtin_offsetof(LipSyncKey,keys)==0 &&
    std::is_trivially_destructible<decltype(LipSyncKey::keys)::value_type>::value &&
    sizeof(decltype(LipSyncKey::keys))==24 &&
    alignof(decltype(LipSyncKey::keys)::value_type)<=alignof(long double), "Check LipSyncKey destruction");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(KeyWeight)==8, "Rust element width");
static_assert(sizeof(LipSyncKey)==32, "Rust element width");

static_assert(sizeof(LipSyncKey) == 32, "Rust construction layout");

static_assert(sizeof(LipSyncFile)==96 && alignof(LipSyncFile)==8,"asset object storage");
