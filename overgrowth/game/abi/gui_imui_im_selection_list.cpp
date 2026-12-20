// ABI storage, native library calls and class dispatch for GUI/IMUI/im_selection_list.
// Game logic lives in ../src/gui/imui/im_selection_list.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_selection_list.cpp
//      Developer: Wolfire Games LLC
//    Description: Divider types for making selection lists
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
#include "im_selection_list.h"

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set’s the alignment of the list objects
 *
 * @param xAlignment horizontal alignment
 * @param yAlignment vertical alignment
 *
 */


/*******************************************************************************************/
/**
 * @brief  Add an update behavior to each subsequent item
 *
 * @param behavior Handle to behavior in question
 *
 */


/*******************************************************************************************/
/**
 * @brief  Add a new entry to this list
 *
 * @param name GUI name for this text
 * @param text Text to display
 * @param name Text to send as a message when this item is selected
 *
 */


/*******************************************************************************************/
/**
 * @brief  Destructor
 *
 */

namespace { namespace check_IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR { using lc_type=IMTextSelectionList; static_assert(__builtin_offsetof(lc_type, itemBehavior)==432, "Check IM_TEXT_SELECTION_LIST_ITEM_BEHAVIOR offset"); } }
namespace { namespace check_IM_TEXT_SELECTION_LIST_ITEM_X_ALIGNMENT { using lc_type=IMTextSelectionList; static_assert(__builtin_offsetof(lc_type, itemXAlignment)==520, "Check IM_TEXT_SELECTION_LIST_ITEM_X_ALIGNMENT offset"); } }
namespace { namespace check_IM_TEXT_SELECTION_LIST_ITEM_Y_ALIGNMENT { using lc_type=IMTextSelectionList; static_assert(__builtin_offsetof(lc_type, itemYAlignment)==524, "Check IM_TEXT_SELECTION_LIST_ITEM_Y_ALIGNMENT offset"); } }
namespace { namespace check_IM_TEXT_SELECTION_LIST_FONT { using lc_type=IMTextSelectionList; static_assert(__builtin_offsetof(lc_type, font)==440, "Check IM_TEXT_SELECTION_LIST_FONT offset"); } }
namespace { namespace check_IM_TEXT_SELECTION_LIST_BETWEEN_SPACE { using lc_type=IMTextSelectionList; static_assert(__builtin_offsetof(lc_type, betweenSpace)==504, "Check IM_TEXT_SELECTION_LIST_BETWEEN_SPACE offset"); } }
namespace { namespace check_IM_TEXT_SELECTION_LIST_MOUSE_OVER { using lc_type=IMTextSelectionList; static_assert(__builtin_offsetof(lc_type, mouseOver)==512, "Check IM_TEXT_SELECTION_LIST_MOUSE_OVER offset"); } }
static_assert(sizeof(IMFixedMessageOnClick)==24 && alignof(IMFixedMessageOnClick)<=alignof(long double), "Check IMFixedMessageOnClick allocation");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(widget, im_element_add_mouse_over_behavior, IMElement, &IMElement::addMouseOverBehavior, LichField::none, LichField::address, LichField::address);
LICH_SLOT(widget, im_element_add_update_behavior, IMElement, &IMElement::addUpdateBehavior, LichField::none, LichField::address, LichField::address);
LICH_SLOT(widget, im_mouse_over_behavior_clone, IMMouseOverBehavior, &IMMouseOverBehavior::clone, LichField::address);
LICH_SLOT(widget, im_update_behavior_clone, IMUpdateBehavior, &IMUpdateBehavior::clone, LichField::address);

static_assert(sizeof(IMText)==688 && sizeof(FontSetup)==64, "Styled text sizes");
