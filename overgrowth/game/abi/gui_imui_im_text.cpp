// ABI storage, native library calls and class dispatch for GUI/IMUI/im_text.
// Game logic lives in ../src/gui/imui/im_text.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_text.cpp
//      Developer: Wolfire Games LLC
//    Description: Text element class for creating adhoc GUIs as part of the
//                 UI tools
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
#include "im_text.h"

#include <GUI/IMUI/imgui.h>

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param _name Name for this object (incumbent on the programmer to make sure they're unique)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the name of the type of this element — for autonaming and debugging
 *
 * @returns name of the element type as a string
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param _text String for the text
 * @param _fontName name of the font (assumed to be in Data/Fonts)
 * @param _fontSize height of the font
 * @param _color vec4 color rgba
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param _text String for the text
 * @param _fontSetup Font parameter structure
 *
 */

/*******************************************************************************************/
/**
 * @brief  Copy constructor
 *
 */

/*******************************************************************************************/
/**
 * @brief  Derives the various metrics for this text element
 *
 */

/*******************************************************************************************/
/**
 * @brief  When a resize, move, etc has happened do whatever is necessary
 *
 */

/*******************************************************************************************/
/**
 * @brief  Do whatever is necessary when the resolution changes
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the font attributes
 *
 * @param _fontSetup font description object
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the font attributes
 *
 * @param _fontName name of the font (assumed to be in Data/Fonts)
 * @param _fontSize height of the font
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the actual text
 *
 * @param _text String for the text
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the current text
 *
 * @returns String for the text
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the text to be shadowed
 *
 * @param shadow true (default) if the text should have a shadow, false otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the rotation for this image
 *
 * @param Rotation (in degrees)
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the rotation for this text
 *
 * @returns current rotation (in degrees)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Updates the element
 *
 * @param delta Number of millisecond elapsed since last update
 * @param drawOffset Absolute offset from the upper lefthand corner (GUI space)
 * @param guistate The state of the GUI at this update
 *
 */

/*******************************************************************************************/
/**
 * @brief  Rather counter-intuitively, this draws this object on the screen
 *
 * @param drawOffset Absolute offset from the upper lefthand corner (GUI space)
 * @param clipPos pixel location of upper lefthand corner of clipping region
 * @param clipSize size of clipping region
 *
 */

/*******************************************************************************************/
/**
 * @brief  Remove all referenced object without releaseing references
 *
 */


namespace { namespace check_IM_TEXT_FONT_OBJ_DIRTY { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, fontObjDirty)==568, "Check IM_TEXT_FONT_OBJ_DIRTY offset"); } }
namespace { namespace check_IM_TEXT_FONT_OBJ_INIT { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, fontObjInit)==569, "Check IM_TEXT_FONT_OBJ_INIT offset"); } }
namespace { namespace check_IM_TEXT_FONT_SETUP { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, fontSetup)==576, "Check IM_TEXT_FONT_SETUP offset"); } }
namespace { namespace check_IM_TEXT_TEXT { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, text)==640, "Check IM_TEXT_TEXT offset"); } }
namespace { namespace check_IM_TEXT_SCREEN_FONT_SIZE { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, screenFontSize)==672, "Check IM_TEXT_SCREEN_FONT_SIZE offset"); } }
namespace { namespace check_IM_TEXT_SCREEN_SIZE { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, screenSize)==676, "Check IM_TEXT_SCREEN_SIZE offset"); } }
namespace { namespace check_IM_ELEMENT_OWNER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, owner)==160, "Check IM_ELEMENT_OWNER offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenYScale)==36, "Check SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE offset"); } }
namespace { namespace check_FONT_SETUP_SIZE { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, size)==32, "Check FONT_SETUP_SIZE offset"); } }
namespace { namespace check_FONT_SETUP_FONT_NAME { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, fontName)==0, "Check FONT_SETUP_FONT_NAME offset"); } }
namespace { namespace check_IM_TEXT_IMUI_TEXT { using lc_type=IMText; static_assert(__builtin_offsetof(lc_type, imuiText)==392, "Check IM_TEXT_IMUI_TEXT offset"); } }
namespace { namespace check_IMGUI_IMGUI_IMUI_CONTEXT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, IMGUI_IMUIContext)==464, "Check IMGUI_IMGUI_IMUI_CONTEXT offset"); } }
namespace { namespace check_FONT_SETUP_SHADOWED { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, shadowed)==56, "Check FONT_SETUP_SHADOWED offset"); } }
namespace { namespace check_FONT_SETUP_ROTATION { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, rotation)==52, "Check FONT_SETUP_ROTATION offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenXScale)==32, "Check SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE offset"); } }
namespace { namespace check_FONT_SETUP_COLOR { using lc_type=FontSetup; static_assert(__builtin_offsetof(lc_type, color)==36, "Check FONT_SETUP_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_SHOW { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, show)==320, "Check IM_ELEMENT_SHOW offset"); } }
namespace { namespace check_IM_ELEMENT_PADDING_L { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, paddingL)==48, "Check IM_ELEMENT_PADDING_L offset"); } }
namespace { namespace check_IM_ELEMENT_PADDING_U { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, paddingU)==40, "Check IM_ELEMENT_PADDING_U offset"); } }
namespace { namespace check_IM_ELEMENT_DRAW_DISPLACEMENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, drawDisplacement)==24, "Check IM_ELEMENT_DRAW_DISPLACEMENT offset"); } }
namespace { namespace check_IM_ELEMENT_IS_COLOR_EFFECTED { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, isColorEffected)==356, "Check IM_ELEMENT_IS_COLOR_EFFECTED offset"); } }
namespace { namespace check_IM_ELEMENT_EFFECT_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, effectColor)==340, "Check IM_ELEMENT_EFFECT_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, color)==324, "Check IM_ELEMENT_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_SHOULD_CLIP { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, shouldClip)==321, "Check IM_ELEMENT_SHOULD_CLIP offset"); } }
static_assert(std::has_virtual_destructor<IMUIText>::value, "Check IMUIText destruction");

static_assert(__builtin_offsetof(IMUIText, renderFlags) == 156 && sizeof(((IMUIText*)nullptr)->renderFlags) == 4, "Check IMUI_TEXT_RENDER_FLAGS view");
