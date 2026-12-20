// ABI storage, native library calls and class dispatch for GUI/IMUI/im_container.
// Game logic lives in ../src/gui/imui/im_container.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_container.cpp
//      Developer: Wolfire Games LLC
//    Description: Most basic container, fixed size that simply serves to
//                 contain a single element (and supports a number of
//                 'floating' elements)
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
#include "im_container.h"

#include <GUI/IMUI/imgui.h>

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param _defaultSize
 *
 */





/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param name Element name
 * @param size Size of this container
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param size Size of this container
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
 * @brief  Set’s the size policy objects for this container
 *
 * @param sizeX x dimension policy
 * @param sizeY y dimension policy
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
 * @brief  Sets the size of the region (not including padding)
 *
 * @param _size 2d size vector (-1 element implies undefined - or use UNDEFINEDSIZE)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the x dimension of a region
 *
 * @param x x dimension size (-1 implies undefined - or use UNDEFINEDSIZE)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the y dimension of a region
 *
 * @param y y dimension size (-1 implies undefined - or use UNDEFINEDSIZE)
 * @param resetBoundarySize Should we reset the boundary if it's too small?
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear the contents of this container, leaving everything else the same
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
 * @brief  When a resize, move, etc has happened do whatever is necessary
 *
 */

/*******************************************************************************************/
/**
 * @brief Rederive the regions for the various orientation containers - for internal use
 *
 */

/*******************************************************************************************/
/**
 * @brief  Do whatever is necessary when the resolution changes
 *
 */

/*******************************************************************************************/
/**
 * @brief Adds an arbitrarily placed element to the container
 *
 * @param newElement Element to add
 * @param name Name of the element (this *will* rename the element )
 * @param position Position relative to the upper right of this container (GUI Space) - if
 *         a parameter is undefined, it will center on that axis
 * @param z z ordering for the new element (relative to this container -- optional )
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the contained element
 *
 * @param element, element to add
 *
 */

/*******************************************************************************************/
/**
 * @brief  Adjust the offset position according to the alignments - used internally
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set’s the alignment of the contained object
 *
 * @param xAlignment horizontal alignment
 * @param yAlignment vertical alignment
 *
 */

/*******************************************************************************************/
/**
 * @brief Removes an element
 *
 * @param name Name of the element to remove
 *
 * @returns the element if it's there, NULL otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief  Moves and element to a new position
 *
 * @param name Name of the element to move
 * @param newPos new position of the element
 *
 */

/*******************************************************************************************/
/**
 * @brief  Moves and element to a new position relative to its old one
 *
 * @param name Name of the element to move
 * @param posChange change in element position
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
 * @brief  Set a backgound image for this container
 *
 * @param fileName file name for the image (empty string to clear)
 * @param color 4 component color vector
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

namespace { namespace check_SIZE_POLICY_ERROR_ON_OVERFLOW { using lc_type=SizePolicy; static_assert(__builtin_offsetof(lc_type, errorOnOverflow)==8, "Check SIZE_POLICY_ERROR_ON_OVERFLOW offset"); } }
namespace { namespace check_SIZE_POLICY_DEFAULT_SIZE { using lc_type=SizePolicy; static_assert(__builtin_offsetof(lc_type, defaultSize)==12, "Check SIZE_POLICY_DEFAULT_SIZE offset"); } }
namespace { namespace check_SIZE_POLICY_MAX_SIZE { using lc_type=SizePolicy; static_assert(__builtin_offsetof(lc_type, maxSize)==16, "Check SIZE_POLICY_MAX_SIZE offset"); } }
namespace { namespace check_SIZE_POLICY_EXPANSION_POLICY { using lc_type=SizePolicy; static_assert(__builtin_offsetof(lc_type, expansionPolicy)==20, "Check SIZE_POLICY_EXPANSION_POLICY offset"); } }
namespace { namespace check_AH_FLOATING_ELEMENT_ELEMENT { using lc_type=AHFloatingElement; static_assert(__builtin_offsetof(lc_type, element)==8, "Check AH_FLOATING_ELEMENT_ELEMENT offset"); } }
namespace { namespace check_IM_CONTAINER_CONTENTS { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, contents)==440, "Check IM_CONTAINER_CONTENTS offset"); } }
namespace { namespace check_IM_CONTAINER_CONTENTS_X_ALIGNMENT { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, contentsXAlignment)==456, "Check IM_CONTAINER_CONTENTS_X_ALIGNMENT offset"); } }
namespace { namespace check_IM_CONTAINER_CONTENTS_Y_ALIGNMENT { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, contentsYAlignment)==460, "Check IM_CONTAINER_CONTENTS_Y_ALIGNMENT offset"); } }
namespace { namespace check_IM_CONTAINER_BACKGROUND_IMAGE { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, backgroundImage)==464, "Check IM_CONTAINER_BACKGROUND_IMAGE offset"); } }
namespace { namespace check_IM_CONTAINER_SIZE_POLICY_X { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, sizePolicyX)==472, "Check IM_CONTAINER_SIZE_POLICY_X offset"); } }
namespace { namespace check_IM_CONTAINER_SIZE_POLICY_Y { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, sizePolicyY)==496, "Check IM_CONTAINER_SIZE_POLICY_Y offset"); } }
namespace { namespace check_IM_ELEMENT_OWNER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, owner)==160, "Check IM_ELEMENT_OWNER offset"); } }
namespace { namespace check_IM_ELEMENT_PARENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, parent)==152, "Check IM_ELEMENT_PARENT offset"); } }
namespace { namespace check_IM_CONTAINER_FLOATING_CONTENTS { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, floatingContents)==392, "Check IM_CONTAINER_FLOATING_CONTENTS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, AHFloatingElement *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_IM_ELEMENT_SIZE { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, size)==8, "Check IM_ELEMENT_SIZE offset"); } }
namespace { namespace check_IM_CONTAINER_CONTENTS_OFFSET { using lc_type=IMContainer; static_assert(__builtin_offsetof(lc_type, contentsOffset)==448, "Check IM_CONTAINER_CONTENTS_OFFSET offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_OVER { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseOver)==12, "Check GUI_STATE_INHERITED_MOUSE_OVER offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_DOWN { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseDown)==13, "Check GUI_STATE_INHERITED_MOUSE_DOWN offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_STATE { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseState)==16, "Check GUI_STATE_INHERITED_MOUSE_STATE offset"); } }
namespace { namespace check_IM_ELEMENT_DRAW_DISPLACEMENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, drawDisplacement)==24, "Check IM_ELEMENT_DRAW_DISPLACEMENT offset"); } }
namespace { namespace check_AH_FLOATING_ELEMENT_RELATIVE_POS { using lc_type=AHFloatingElement; static_assert(__builtin_offsetof(lc_type, relativePos)==20, "Check AH_FLOATING_ELEMENT_RELATIVE_POS offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<bool, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<bool, bool>; static_assert(__builtin_offsetof(lc_type, second)==1, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_IM_ELEMENT_NAME { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, name)==120, "Check IM_ELEMENT_NAME offset"); } }
static_assert(sizeof(UNDEFINEDSIZE) == 4, "Global layout of UNDEFINEDSIZE");
static_assert(sizeof(IMrefCountTracker) == 64, "Global layout of IMrefCountTracker");
static_assert(std::has_virtual_destructor<AHFloatingElement>::value, "Check ah_floating_element delete");
static_assert(sizeof(IMImage)==576 && alignof(IMImage)<=alignof(long double), "Check IMImage allocation");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<IMElement *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<IMElement *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(IMElement *) == 8, "Element size for IMElement *");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, AHFloatingElement *>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, AHFloatingElement *>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, AHFloatingElement *>>::Value,second)==32, "Rust Tree node");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(widget, im_element_do_relayout, IMElement, &IMElement::doRelayout, LichField::none);
LICH_SLOT(widget, im_element_do_screen_resize, IMElement, &IMElement::doScreenResize, LichField::none);
LICH_SLOT(widget, im_element_get_z_ordering, IMElement, &IMElement::getZOrdering, LichField::word);
LICH_SLOT(widget, im_element_on_error, IMElement, &IMElement::onError, LichField::none, LichField::address);
LICH_SLOT(widget, im_element_on_relayout, IMElement, &IMElement::onRelayout, LichField::none);
LICH_SLOT(widget, im_element_set_name, IMElement, &IMElement::setName, LichField::none, LichField::address);
LICH_SLOT(widget, im_element_set_owner_parent, IMElement, &IMElement::setOwnerParent, LichField::none, LichField::address, LichField::address);
LICH_SLOT(widget, im_element_set_pause_behaviors, IMElement, &IMElement::setPauseBehaviors, LichField::none, LichField::flag);
LICH_SLOT(widget, im_element_set_z_ordering, IMElement, &IMElement::setZOrdering, LichField::none, LichField::word);

static_assert(__builtin_offsetof(AHFloatingElement, element) == 8 && sizeof(((AHFloatingElement*)nullptr)->element) == 8, "Check AH_FLOATING_ELEMENT_ELEMENT view");
static_assert(__builtin_offsetof(AHFloatingElement, centerVal) == 16, "Check AH_FLOATING_ELEMENT_CENTER view");

#include "value_method.h"
LICH_VALUE(set_size, IMElement, setSize, void, vec2);
LICH_VALUE(set_color, IMElement, setColor, void, vec4);
LICH_VALUE(size, IMElement, getSize, vec2);
LICH_VALUE(update, IMElement, update, void, uint64_t, vec2, GUIState&);
LICH_VALUE(render, IMElement, render, void, vec2, vec2, vec2);
LICH_VALUE(displacement, IMElement, setDisplacement, void, vec2);
LICH_VALUE(color, IMElement, getColor, vec4);
LICH_VALUE(effect_color, IMElement, setEffectColor, void, vec4);
LICH_VALUE(border_color, IMElement, getBorderColor, vec4);
LICH_VALUE(set_border_color, IMElement, setBorderColor, void, vec4);
LICH_VALUE(default_size, IMElement, getDefaultSize, vec2);
LICH_VALUE(name, IMElement, getName, std::string);
LICH_VALUE(register_click, IMElement, addLeftMouseClickBehavior, void, IMMouseClickBehavior*, const std::string&);
static_assert(lich_direct_value<vec2, 2>() && lich_direct_value<vec4, 4>(), "UI coordinates");
static_assert(!std::is_trivially_destructible<std::string>::value, "indirect string result");

static_assert(sizeof(std::pair<bool,bool>)==2, "IMUI flags");

static_assert(sizeof(AHFloatingElement)==32 && sizeof(IMContainer)==520 && sizeof(SizePolicy)==24,"Floating and nested container sizes");
