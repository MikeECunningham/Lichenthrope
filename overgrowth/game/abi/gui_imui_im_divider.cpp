// ABI storage, native library calls and class dispatch for GUI/IMUI/im_divider.
// Game logic lives in ../src/gui/imui/im_divider.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_divider.cpp
//      Developer: Wolfire Games LLC
//    Description: Specialized container element class for creating adhoc GUIs
//                 as part of the UI tools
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
#include "im_divider.h"

#include <sstream>

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param name IMElement name
 * @param _orientation The orientation of the container
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param name IMElement name
 * @param _orientation The orientation of the container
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
 * @brief  Set’s this element’s parent (and does nessesary logic)
 *
 * @param _parent New parent
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set’s the alignment of the contained object
 *
 * @param xAlignment horizontal alignment
 * @param yAlignment vertical alignment
 * @param reposition should we go through and reposition existing objects
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear the contents of this divider, leaving everything else the same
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
 * @brief Draw this object on the screen
 *
 * @param drawOffset Absolute offset from the upper lefthand corner (GUI space)
 * @param clipPos pixel location of upper lefthand corner of clipping region
 * @param clipSize size of clipping region
 *
 */

/*******************************************************************************************/
/**
 * @brief Rederive the regions for the various orientation containers - for internal use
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
 * @brief Convenience function to add a spacer element to this divider
 *
 * @param size Size of the element in terms of GUI space pixels
 *
 * @returns the space object created, just in case you need it
 *
 */

/*******************************************************************************************/
/**
 * @brief Convenience function to add a dynamic spacer element to this divider
 *         A dynamic spacer will eat up any extra space in the divider
 *
 * @param size Size of the element in terms of GUI space pixels
 *
 * @returns the space object created, just in case you need it
 *
 */

/*******************************************************************************************/
/**
 * @brief  Get the number of containers in this divider
 *
 * @returns count of the containers
 *
 */

/*******************************************************************************************/
/**
 * @brief  Fetch the container at the given index
 *
 *
 * @param i index of the container
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the container of a named element
 *
 * @param _name Name of the element
 *
 * @returns container of the element (NULL if none)
 *
 */

/*******************************************************************************************/
/**
 * @brief Adds an element to the divider
 *
 * @param newElement IMElement to add
 * @param direction Portion of the divider to add to (default top/left)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Find an element by name — called internally
 *
 *
 */

/*******************************************************************************************/
/**
 * @brief  Remove all referenced object without releaseing references
 *
 */

/*******************************************************************************************/
/**
 * @brief  Destructor
 *
 */

namespace { namespace check_IM_DIVIDER_ORIENTATION { using lc_type=IMDivider; static_assert(__builtin_offsetof(lc_type, orientation)==416, "Check IM_DIVIDER_ORIENTATION offset"); } }
namespace { namespace check_IM_DIVIDER_CONTENTS_NUM { using lc_type=IMDivider; static_assert(__builtin_offsetof(lc_type, contentsNum)==420, "Check IM_DIVIDER_CONTENTS_NUM offset"); } }
namespace { namespace check_IM_DIVIDER_CONTENTS_X_ALIGNMENT { using lc_type=IMDivider; static_assert(__builtin_offsetof(lc_type, contentsXAlignment)==424, "Check IM_DIVIDER_CONTENTS_X_ALIGNMENT offset"); } }
namespace { namespace check_IM_DIVIDER_CONTENTS_Y_ALIGNMENT { using lc_type=IMDivider; static_assert(__builtin_offsetof(lc_type, contentsYAlignment)==428, "Check IM_DIVIDER_CONTENTS_Y_ALIGNMENT offset"); } }
namespace { namespace check_IM_ELEMENT_OWNER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, owner)==160, "Check IM_ELEMENT_OWNER offset"); } }
namespace { namespace check_IM_ELEMENT_PARENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, parent)==152, "Check IM_ELEMENT_PARENT offset"); } }
namespace { namespace check_IM_DIVIDER_CONTAINERS { using lc_type=IMDivider; static_assert(__builtin_offsetof(lc_type, containers)==392, "Check IM_DIVIDER_CONTAINERS offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_OVER { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseOver)==12, "Check GUI_STATE_INHERITED_MOUSE_OVER offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_DOWN { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseDown)==13, "Check GUI_STATE_INHERITED_MOUSE_DOWN offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_STATE { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseState)==16, "Check GUI_STATE_INHERITED_MOUSE_STATE offset"); } }
namespace { namespace check_IM_ELEMENT_DRAW_DISPLACEMENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, drawDisplacement)==24, "Check IM_ELEMENT_DRAW_DISPLACEMENT offset"); } }
namespace { namespace check_IM_CONTAINER_CONTENTS { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, contents)==440, "Check IM_CONTAINER_CONTENTS offset"); } }
namespace { namespace check_IM_SPACER_IS_STATIC { using lc_type=IMSpacer; static_assert(__builtin_offsetof(lc_type, isStatic)==396, "Check IM_SPACER_IS_STATIC offset"); } }
namespace { namespace check_IM_ELEMENT_NAME { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, name)==120, "Check IM_ELEMENT_NAME offset"); } }
static_assert(sizeof(IMSpacer)==400 && alignof(IMSpacer)<=alignof(long double), "Check IMSpacer allocation");
static_assert(sizeof(IMSpacer)==400 && alignof(IMSpacer)<=alignof(long double), "Check IMSpacer allocation");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<IMContainer *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<IMSpacer *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<IMSpacer *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(IMContainer *) == 8, "Element size for IMContainer *");
static_assert(sizeof(IMSpacer *) == 8, "Element size for IMSpacer *");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(widget, im_container_do_relayout, IMContainer, &IMContainer::doRelayout, LichField::none);
LICH_SLOT(widget, im_container_do_screen_resize, IMContainer, &IMContainer::doScreenResize, LichField::none);
LICH_SLOT(widget, im_container_find_element, IMContainer, &IMContainer::findElement, LichField::address, LichField::address);
LICH_SLOT(widget, im_container_set_owner_parent, IMContainer, &IMContainer::setOwnerParent, LichField::none, LichField::address, LichField::address);
LICH_SLOT(widget, im_container_set_pause_behaviors, IMContainer, &IMContainer::setPauseBehaviors, LichField::none, LichField::flag);
LICH_SLOT(widget, im_container_set_size_x, IMContainer, &IMContainer::setSizeX, LichField::none, LichField::scalar);
LICH_SLOT(widget, im_container_set_size_y, IMContainer, &IMContainer::setSizeY, LichField::none, LichField::scalar);
