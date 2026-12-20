// ABI storage, native library calls and class dispatch for GUI/IMUI/im_events.
// Game logic lives in ../src/gui/imui/im_events.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: im_events.cpp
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
#include "im_events.h"

#include <GUI/IMUI/imgui.h>
#include <GUI/IMUI/im_element.h>



namespace { namespace check_IM_EVENTS_LISTENERS { using lc_type=IMEvents; static_assert(__builtin_offsetof(lc_type, listeners)==0, "Check IM_EVENTS_LISTENERS offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(IMEventListener *) == 8, "Element size for IMEventListener *");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(widget, im_event_listener_destroyed_im_element, IMEventListener, &IMEventListener::DestroyedIMElement, LichField::none, LichField::address);
LICH_SLOT(widget, im_event_listener_destroyed_imgui, IMEventListener, &IMEventListener::DestroyedIMGUI, LichField::none, LichField::address);

static_assert(sizeof(IMEvents)==24 && sizeof(IMEventListener)==8);
