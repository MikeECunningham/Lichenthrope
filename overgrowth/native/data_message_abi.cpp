// SPDX-License-Identifier: Apache-2.0
// Bridge STL containers. Byte counts are checked by the Rust decoder.
#include <Main/engine.h>
#include <Online/online.h>
#include <Objects/movementobject.h>
#include <new>
using Bytes=std::vector<char>;
using Words=std::vector<uint32_t>;
using Hits=std::vector<int>;
static_assert(sizeof(Bytes)==24 && sizeof(Hits)==24 && sizeof(Words)==24 && sizeof(int)==4,
              "vector ABI");
static_assert(sizeof(OnlineMessageRef)==4 && sizeof(AngelScriptUpdate)==32 &&
              offsetof(AngelScriptUpdate,data)==8, "script update ABI");
// Native layout assertions
#include <Online/Message/angelscript_data.h>
#include <Online/Message/angelscript_object_data.h>
#include <Online/Message/cut_line.h>
static_assert(sizeof(OnlineMessages::AngelscriptData)==48,"AngelscriptData");
static_assert(sizeof(OnlineMessages::AngelscriptObjectData)==40,"AngelscriptObjectData");
static_assert(sizeof(OnlineMessages::CutLine)==120,"CutLine");
