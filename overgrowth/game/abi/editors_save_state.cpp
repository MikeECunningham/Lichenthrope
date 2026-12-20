// ABI storage, native library calls and class dispatch for Editors/save_state.
// Game logic lives in ../src/editors/save_state.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: save_state.cpp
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
#include "save_state.h"



namespace { namespace check_SAVED_CHUNK_GLOBAL_CHUNK_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, global_chunk_id)==0, "Check SAVED_CHUNK_GLOBAL_CHUNK_ID offset"); } }
namespace { namespace check_SAVED_CHUNK_DESC { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, desc)==16, "Check SAVED_CHUNK_DESC offset"); } }
namespace { namespace check_SAVED_CHUNK_STATE_ID { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, state_id)==4, "Check SAVED_CHUNK_STATE_ID offset"); } }
namespace { namespace check_STATE_HISTORY_CHUNKS { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, chunks)==0, "Check STATE_HISTORY_CHUNKS offset"); } }
namespace { namespace check_STATE_HISTORY_CURRENT_STATE { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, current_state)==24, "Check STATE_HISTORY_CURRENT_STATE offset"); } }
namespace { namespace check_STATE_HISTORY_START_STATE { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, start_state)==28, "Check STATE_HISTORY_START_STATE offset"); } }
namespace { namespace check_STATE_HISTORY_NUM_STATES { using lc_type=StateHistory; static_assert(__builtin_offsetof(lc_type, num_states)==32, "Check STATE_HISTORY_NUM_STATES offset"); } }
static_assert(sizeof(SavedChunk::global_chunk_id_counter) == 4, "Global layout of SavedChunk::global_chunk_id_counter");

static_assert(sizeof(SavedChunk)==64 && sizeof(EntityDescription)==48, "Editor history");
