// ABI storage, native library calls and class dispatch for GUI/IMUI/imui_script.
// Game logic lives in ../src/gui/imui/imui_script.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: imui_script.cpp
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
#include "imui_script.h"

#include <GUI/IMUI/imgui.h>
#include <GUI/IMUI/imui.h>
#include <GUI/IMUI/im_container.h>
#include <GUI/IMUI/im_divider.h>
#include <GUI/IMUI/im_element.h>
#include <GUI/IMUI/im_image.h>
#include <GUI/IMUI/im_message.h>
#include <GUI/IMUI/im_selection_list.h>
#include <GUI/IMUI/im_spacer.h>
#include <GUI/IMUI/im_text.h>
#include <GUI/IMUI/im_behaviors.h>
#include <GUI/IMUI/imui_state.h>
#include <GUI/IMUI/im_support.h>
#include <GUI/IMUI/im_tween.h>

#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>


static_assert(__builtin_offsetof(IMUpdateBehavior, refCount) == 12, "handle layout");
static_assert(sizeof(IMUpdateBehavior) == 16, "behavior size");
static_assert(__builtin_offsetof(IMMouseOverBehavior, refCount) == 8, "handle layout");
static_assert(sizeof(IMMouseOverBehavior) == 16, "behavior size");
static_assert(__builtin_offsetof(IMMouseClickBehavior, refCount) == 8, "handle layout");
static_assert(sizeof(IMMouseClickBehavior) == 16, "behavior size");


static_assert(__builtin_offsetof(IMElement, controllerItem) == 56, "Script controller property");

namespace { namespace check_IM_MESSAGE_NAME { using lc_type=IMMessage; static_assert(__builtin_offsetof(lc_type, name)==0, "Check IM_MESSAGE_NAME offset"); } }
namespace { namespace check_CONTROLLER_ITEM_EXECUTE_ON_SELECT { using lc_type=ControllerItem; static_assert(__builtin_offsetof(lc_type, execute_on_select)==48, "Check CONTROLLER_ITEM_EXECUTE_ON_SELECT offset"); } }
namespace { namespace check_CONTROLLER_ITEM_SKIP_SHOW_BORDER { using lc_type=ControllerItem; static_assert(__builtin_offsetof(lc_type, skip_show_border)==49, "Check CONTROLLER_ITEM_SKIP_SHOW_BORDER offset"); } }
namespace { namespace check_GUI_STATE_MOUSE_POSITION { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, mousePosition)==0, "Check GUI_STATE_MOUSE_POSITION offset"); } }
namespace { namespace check_GUI_STATE_LEFT_MOUSE_STATE { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, leftMouseState)==8, "Check GUI_STATE_LEFT_MOUSE_STATE offset"); } }
namespace { namespace check_FONT_SETUP_FONT_NAME { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, fontName)==0, "Check FONT_SETUP_FONT_NAME offset"); } }
namespace { namespace check_FONT_SETUP_SIZE { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, size)==32, "Check FONT_SETUP_SIZE offset"); } }
namespace { namespace check_FONT_SETUP_COLOR { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, color)==36, "Check FONT_SETUP_COLOR offset"); } }
namespace { namespace check_FONT_SETUP_ROTATION { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, rotation)==52, "Check FONT_SETUP_ROTATION offset"); } }
namespace { namespace check_FONT_SETUP_SHADOWED { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, shadowed)==56, "Check FONT_SETUP_SHADOWED offset"); } }
namespace { namespace check_SCREEN_METRICS_GUI_SPACE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUISpace)==16, "Check SCREEN_METRICS_GUI_SPACE offset"); } }
namespace { namespace check_SCREEN_METRICS_SCREEN_SIZE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, screenSize)==40, "Check SCREEN_METRICS_SCREEN_SIZE offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenXScale)==32, "Check SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenYScale)==36, "Check SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE offset"); } }
namespace { namespace check_IMGUI_GUISTATE { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, guistate)==436, "Check IMGUI_GUISTATE offset"); } }
namespace { namespace check_IMGUI_MENU_INPUT_PLAYER { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, menuInputPlayer)==432, "Check IMGUI_MENU_INPUT_PLAYER offset"); } }
static_assert(std::has_virtual_destructor<IMUIImage>::value, "Check IMUIImage destruction");
static_assert(std::has_virtual_destructor<IMUIText>::value, "Check IMUIText destruction");
static_assert(sizeof(IMUIContext)==18064, "Check imui_context delete");
static_assert(sizeof(IMGUI)==472 && alignof(IMGUI)<=alignof(long double), "Check IMGUI allocation");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<IMElement *>>(), "vector element requires destruction or custom allocation");

static_assert(sizeof(IMMessage) == 112 && offsetof(IMMessage, name) == 0 &&
              offsetof(IMMessage, stringParams) == 32 && offsetof(IMMessage, intParams) == 56 &&
              offsetof(IMMessage, floatParams) == 80 && offsetof(IMMessage, refCount) == 104);
static_assert(sizeof(ControllerItem) == 56 && offsetof(ControllerItem, message) == 0 &&
              offsetof(ControllerItem, messageOnSelect) == 8 && offsetof(ControllerItem, messageLeft) == 16 &&
              offsetof(ControllerItem, messageRight) == 24 && offsetof(ControllerItem, messageUp) == 32 &&
              offsetof(ControllerItem, messageDown) == 40 && offsetof(ControllerItem, refCount) == 52);

#include "tree_node.h"

static_assert(sizeof(FontSetup) == 64 && alignof(FontSetup) == 8, "FontSetup script storage");
static_assert(sizeof(SizePolicy) == 24 && alignof(SizePolicy) == 8, "SizePolicy script storage");

// Allocation sizes for the AngelScript factories in gui/imui/factory.rs
static_assert(sizeof(IMFadeIn) == 56 && alignof(IMFadeIn) <= 8, "IMFadeIn allocation");
static_assert(sizeof(IMMoveIn) == 56 && alignof(IMMoveIn) <= 8, "IMMoveIn allocation");
static_assert(sizeof(IMChangeTextFadeOutIn) == 104 && alignof(IMChangeTextFadeOutIn) <= 8, "IMChangeTextFadeOutIn allocation");
static_assert(sizeof(IMChangeImageFadeOutIn) == 104 && alignof(IMChangeImageFadeOutIn) <= 8, "IMChangeImageFadeOutIn allocation");
static_assert(sizeof(IMPulseAlpha) == 40 && alignof(IMPulseAlpha) <= 8, "IMPulseAlpha allocation");
static_assert(sizeof(IMPulseBorderAlpha) == 40 && alignof(IMPulseBorderAlpha) <= 8, "IMPulseBorderAlpha allocation");
static_assert(sizeof(IMMouseOverScale) == 128 && alignof(IMMouseOverScale) <= 8, "IMMouseOverScale allocation");
static_assert(sizeof(IMMouseOverMove) == 120 && alignof(IMMouseOverMove) <= 8, "IMMouseOverMove allocation");
static_assert(sizeof(IMMouseOverShowBorder) == 16 && alignof(IMMouseOverShowBorder) <= 8, "IMMouseOverShowBorder allocation");
static_assert(sizeof(IMMouseOverPulseColor) == 80 && alignof(IMMouseOverPulseColor) <= 8, "IMMouseOverPulseColor allocation");
static_assert(sizeof(IMMouseOverPulseBorder) == 80 && alignof(IMMouseOverPulseBorder) <= 8, "IMMouseOverPulseBorder allocation");
static_assert(sizeof(IMMouseOverPulseBorderAlpha) == 40 && alignof(IMMouseOverPulseBorderAlpha) <= 8, "IMMouseOverPulseBorderAlpha allocation");
static_assert(sizeof(IMFixedMessageOnMouseOver) == 40 && alignof(IMFixedMessageOnMouseOver) <= 8, "IMFixedMessageOnMouseOver allocation");
static_assert(sizeof(IMMouseOverFadeIn) == 56 && alignof(IMMouseOverFadeIn) <= 8, "IMMouseOverFadeIn allocation");
static_assert(sizeof(IMMouseOverSound) == 48 && alignof(IMMouseOverSound) <= 8, "IMMouseOverSound allocation");
static_assert(sizeof(IMFixedMessageOnClick) == 24 && alignof(IMFixedMessageOnClick) <= 8, "IMFixedMessageOnClick allocation");
static_assert(sizeof(IMSoundOnClick) == 48 && alignof(IMSoundOnClick) <= 8, "IMSoundOnClick allocation");
static_assert(sizeof(IMFuncOnClick) == 24 && alignof(IMFuncOnClick) <= 8, "IMFuncOnClick allocation");
static_assert(sizeof(IMSpacer) == 400 && alignof(IMSpacer) <= 8, "IMSpacer allocation");
static_assert(sizeof(IMContainer) == 520 && alignof(IMContainer) <= 8, "IMContainer allocation");
static_assert(sizeof(IMDivider) == 432 && alignof(IMDivider) <= 8, "IMDivider allocation");
static_assert(sizeof(IMTextSelectionList) == 528 && alignof(IMTextSelectionList) <= 8, "IMTextSelectionList allocation");
static_assert(sizeof(IMImage) == 576 && alignof(IMImage) <= 8, "IMImage allocation");
static_assert(sizeof(IMText) == 688 && alignof(IMText) <= 8, "IMText allocation");

static_assert(__builtin_offsetof(IMUIImage,enableClip) == 44);
static_assert(__builtin_offsetof(IMUIText,enableClip) == 44);
