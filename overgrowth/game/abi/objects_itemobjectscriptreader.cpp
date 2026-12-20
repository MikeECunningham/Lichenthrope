// ABI storage, native library calls and class dispatch for Objects/itemobjectscriptreader.
// Game logic lives in ../src/objects/itemobjectscriptreader.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: itemobjectscriptreader.cpp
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
#include "itemobjectscriptreader.h"

#include <Objects/itemobject.h>
#include <Scripting/angelscript/ascontext.h>

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------






namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_INVALIDATE_CALLBACK { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, invalidate_callback)==136, "Check ITEM_OBJECT_SCRIPT_READER_INVALIDATE_CALLBACK offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_CALLBACK_PTR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, callback_ptr_)==128, "Check ITEM_OBJECT_SCRIPT_READER_CALLBACK_PTR offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_OBJ { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, obj)==8, "Check ITEM_OBJECT_SCRIPT_READER_OBJ offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_CONSTRAINT { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, constraint)==16, "Check ITEM_OBJECT_SCRIPT_READER_CONSTRAINT offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_JUST_CREATED { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, just_created)==88, "Check ITEM_OBJECT_SCRIPT_READER_JUST_CREATED offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_HOLDING { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, holding)==89, "Check ITEM_OBJECT_SCRIPT_READER_HOLDING offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_STUCK { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, stuck)==90, "Check ITEM_OBJECT_SCRIPT_READER_STUCK offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_CHAR_ID { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, char_id)==92, "Check ITEM_OBJECT_SCRIPT_READER_CHAR_ID offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
