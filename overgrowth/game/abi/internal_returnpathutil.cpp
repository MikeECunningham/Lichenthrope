// ABI storage, native library calls and class dispatch for Internal/returnpathutil.
// Game logic lives in ../src/internal/returnpathutil.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: returnpathutil.cpp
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
#include "returnpathutil.h"

#include <Asset/Asset/ambientsounds.h>
#include <Asset/Asset/soundgroup.h>
#include <Asset/Asset/syncedanimation.h>
#include <Asset/Asset/attacks.h>
#include <Asset/Asset/character.h>
#include <Asset/Asset/item.h>
#include <Asset/Asset/material.h>
#include <Asset/Asset/reactions.h>
#include <Asset/Asset/actorfile.h>
#include <Asset/Asset/decalfile.h>
#include <Asset/Asset/objectfile.h>
#include <Asset/Asset/hotspotfile.h>

#include <Main/engine.h>
#include <XML/xml_helper.h>

#include <tinyxml.h>

namespace {
}  // namespace
