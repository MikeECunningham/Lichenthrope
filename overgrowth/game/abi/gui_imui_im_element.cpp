// ABI storage, native library calls and class dispatch for GUI/IMUI/im_element.
// Game logic lives in ../src/gui/imui/im_element.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_element.cpp
//      Developer: Wolfire Games LLC
//    Description: Base class for all AdHoc Gui elements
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
#include "im_element.h"

#include <GUI/IMUI/imgui.h>

#include <algorithm>
#include <map>
#include <cmath>

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param _name Name for this object (incumbent on the programmer to make sure they're unique)
 *
 */


/*******
 *
 * Angelscript memory management boilerplate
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
 * @brief  Set the color for the element
 *
 * @param _color 4 component vector for the color
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the current color
 *
 * If the color is effected, it'll return the effected color
 *
 * @returns 4 component vector of the color
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the current color -- ignoring the effect color
 *
 * @returns 4 component vector of the color
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the effect color for the element
 *
 * @param _color 4 component vector for the color
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the effect current color
 *
 * @returns 4 component vector of the color
 *
 */

/*******************************************************************************************/
/**
 * @brief Clears any effect color (reseting to the base)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the red value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the red value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the green value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the green value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the blue value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the blue value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the alpha value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the alpha value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the effect red value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the effect red value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear effect red value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the effect green value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the effect green value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear effect green value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the blue value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the blue value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear effect blue value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the alpha value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the alpha value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear effect alpha value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Should this element have a border
 *
 * @param _border Show this border or not
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the border thickness
 *
 * @param thickness Thickness of the border in GUI space pixels
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the color for the border
 *
 * @param _color 4 component vector for the color
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the current border color
 *
 * @returns 4 component vector of the color
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the border red value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the border red value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the border green value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the border green value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the border blue value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the border blue value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Sets the border alpha value
 *
 * @param value Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the border alpha value
 *
 * @returns Color value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the z ordering (order of drawing, higher is drawing on top of lower)
 *
 * @param z new Z ordering value (expected to be greater then 0 and the parent container)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the z ordering (order of drawing - higher is drawing on top of lower)
 *
 * @returns current Z ordering value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the z ordering of this element to be higher than the given element
 *
 * @param element Element to be below this one
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the z ordering of this element to be lower than the given element
 *
 * (note that if the element parameter has a z value within 1 of the parent container
 *  this element will be assigned to the same value, which may not look nice )
 *
 * @param element Element to be below this one
 *
 */

/*******************************************************************************************/
/**
 * @brief  Show or hide this element
 *
 * @param _show Show this element or not
 *
 */

/*******************************************************************************************/
/**
 * @brief Should this element be including in the container clipping?
 *
 * @param _clip Clip this element or not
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
 * @brief  Checks to see if a point is inside this element
 *
 * @param drawOffset The upper left hand corner of where the boundary is drawn
 * @param point point in question
 *
 * @returns true if inside, false otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief  Add an update behavior
 *
 * @param behavior Handle to behavior in question
 * @param behaviorName name to identify the behavior
 *
 */

/*******************************************************************************************/
/**
 * @brief  Removes a named update behavior
 *
 * @param behaviorName name to identify the behavior
 *
 * @returns true if there was a behavior to remove, false otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief Indicates if a behavior exists, can be used to see if its finished.
 *
 * @param behaviorName name to identify the behavior
 *
 * @returns true if there was a behavior
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear update behaviors
 *
 */

/*******************************************************************************************/
/**
 * @brief  Add a mouse over behavior
 *
 * @param behavior Handle to behavior in question
 * @param behaviorName name to identify the behavior
 *
 */

/*******************************************************************************************/
/**
 * @brief  Removes a named update behavior
 *
 * @param behaviorName name to identify the behavior
 *
 * @returns true if there was a behavior to remove, false otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear mouse over behaviors
 *
 */

/*******************************************************************************************/
/**
 * @brief  Add a click behavior
 *
 * @param behavior Handle to behavior in question
 * @param behaviorName name to identify the behavior
 *
 */

/*******************************************************************************************/
/**
 * @brief  Removes a named click behavior
 *
 * @param behaviorName name to identify the behavior
 *
 * @returns true if there was a behavior to remove, false otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear mouse over behaviors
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
 * @brief  When this element is resized, moved, etc propagate this signal upwards
 *
 */

/*******************************************************************************************/
/**
 * @brief  When this element has an error, propagate it upwards
 *
 * @param newError Error message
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
 * @brief Set the name of this element
 *
 * @param _name New name (incumbent on the programmer to make sure they're unique)
 *
 */

/*******************************************************************************************/
/**
 * @brief Gets the name of this element
 *
 * @returns name of this element
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the padding for each direction on the element
 *
 * UNDEFINEDSIZE will cause no change
 *
 * @param U (minimum) Padding between the element and the upper boundary
 * @param D (minimum) Padding between the element and the lower boundary
 * @param L (minimum) Padding between the element and the left boundary
 * @param R (minimum) Padding between the element and the right boundary
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the padding above the element
 *
 * @param paddingSize The number of pixels (in GUI space) for the padding
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the padding below the element
 *
 * @param paddingSize The number of pixels (in GUI space) for the padding
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the padding to the left of the element
 *
 * @param paddingSize The number of pixels (in GUI space) for the padding
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the padding to the right of the element
 *
 * @param paddingSize The number of pixels (in GUI space) for the padding
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the drawing displacement (mostly used for tweening)
 *
 * @param newDisplacement newValues for the displacement
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the drawing displacement x component (mostly used for tweening)
 *
 * @param newDisplacement newValues for the displacement
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the drawing displacement y component (mostly used for tweening)
 *
 * @param newDisplacement newValues for the displacement
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the drawing displacement (mostly used for tweening)
 *
 * @returns Displacement vector
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the drawing displacement x component (mostly used for tweening)
 *
 * @returns Displacement value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the drawing displacement y component (mostly used for tweening)
 *
 * @returns Displacement value
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the default size
 *
 * @param newDefault the new default size
 *
 */

/*******************************************************************************************/
/**
 * @brief  Retrieves the default size
 *
 * @returns 2d integer vector of the default size
 *
 */

/*******************************************************************************************/
/**
 * @brief  For container type classes - resize event, called internally
 *
 */

/*******************************************************************************************/
/**
 * @brief  For container type classes - resize event, called internally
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
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the size vector
 *
 * @returns The size vector
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the size x component
 *
 * @returns The x size
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the size y component
 *
 * @returns The y size
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sends a message to the owning GUI
 *
 * @param theMessage the message
 *
 */

/*******************************************************************************************/
/**
 * @brief  Finds an element by a given name
 *
 * @param elementName the name of the element
 *
 * @returns handle to the element (NULL if not found)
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

namespace { namespace check_IM_ELEMENT_Z_ORDERING { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, zOrdering)==112, "Check IM_ELEMENT_Z_ORDERING offset"); } }
namespace { namespace check_IM_ELEMENT_PARENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, parent)==152, "Check IM_ELEMENT_PARENT offset"); } }
namespace { namespace check_IM_ELEMENT_OWNER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, owner)==160, "Check IM_ELEMENT_OWNER offset"); } }
namespace { namespace check_IM_ELEMENT_NUM_BEHAVIORS { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, numBehaviors)==168, "Check IM_ELEMENT_NUM_BEHAVIORS offset"); } }
namespace { namespace check_IM_ELEMENT_SHOW { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, show)==320, "Check IM_ELEMENT_SHOW offset"); } }
namespace { namespace check_IM_ELEMENT_SHOULD_CLIP { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, shouldClip)==321, "Check IM_ELEMENT_SHOULD_CLIP offset"); } }
namespace { namespace check_IM_ELEMENT_IS_COLOR_EFFECTED { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, isColorEffected)==356, "Check IM_ELEMENT_IS_COLOR_EFFECTED offset"); } }
namespace { namespace check_IM_ELEMENT_BORDER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, border)==357, "Check IM_ELEMENT_BORDER offset"); } }
namespace { namespace check_IM_ELEMENT_BORDER_SIZE { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, borderSize)==360, "Check IM_ELEMENT_BORDER_SIZE offset"); } }
namespace { namespace check_IM_ELEMENT_MOUSE_OVER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, mouseOver)==380, "Check IM_ELEMENT_MOUSE_OVER offset"); } }
namespace { namespace check_IM_ELEMENT_MOUSE_CLICKING { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, mouse_clicking)==381, "Check IM_ELEMENT_MOUSE_CLICKING offset"); } }
namespace { namespace check_IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, mouseDownForChildren)==382, "Check IM_ELEMENT_MOUSE_DOWN_FOR_CHILDREN offset"); } }
namespace { namespace check_IM_ELEMENT_MOUSE_OVER_FOR_CHILDREN { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, mouseOverForChildren)==383, "Check IM_ELEMENT_MOUSE_OVER_FOR_CHILDREN offset"); } }
namespace { namespace check_IM_ELEMENT_REF_COUNT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, refCount)==384, "Check IM_ELEMENT_REF_COUNT offset"); } }
namespace { namespace check_IM_ELEMENT_PAUSE_BEHAVIORS { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, pauseBehaviors)==388, "Check IM_ELEMENT_PAUSE_BEHAVIORS offset"); } }
namespace { namespace check_IM_ELEMENT_SCRIPT_MOUSE_OVER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, scriptMouseOver)==389, "Check IM_ELEMENT_SCRIPT_MOUSE_OVER offset"); } }
namespace { namespace check_IM_ELEMENT_NAME { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, name)==120, "Check IM_ELEMENT_NAME offset"); } }
namespace { namespace check_IM_ELEMENT_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, color)==324, "Check IM_ELEMENT_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_EFFECT_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, effectColor)==340, "Check IM_ELEMENT_EFFECT_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_BORDER_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, borderColor)==364, "Check IM_ELEMENT_BORDER_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_DRAW_DISPLACEMENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, drawDisplacement)==24, "Check IM_ELEMENT_DRAW_DISPLACEMENT offset"); } }
namespace { namespace check_IM_ELEMENT_PADDING_L { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, paddingL)==48, "Check IM_ELEMENT_PADDING_L offset"); } }
namespace { namespace check_IM_ELEMENT_PADDING_U { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, paddingU)==40, "Check IM_ELEMENT_PADDING_U offset"); } }
namespace { namespace check_IM_ELEMENT_SIZE { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, size)==8, "Check IM_ELEMENT_SIZE offset"); } }
namespace { namespace check_IM_ELEMENT_PADDING_R { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, paddingR)==52, "Check IM_ELEMENT_PADDING_R offset"); } }
namespace { namespace check_IM_ELEMENT_PADDING_D { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, paddingD)==44, "Check IM_ELEMENT_PADDING_D offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenXScale)==32, "Check SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE offset"); } }
namespace { namespace check_IM_ELEMENT_LAST_DRAW_OFFSET { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, lastDrawOffset)==32, "Check IM_ELEMENT_LAST_DRAW_OFFSET offset"); } }
namespace { namespace check_IM_ELEMENT_UPDATE_BEHAVIORS { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, updateBehaviors)==176, "Check IM_ELEMENT_UPDATE_BEHAVIORS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, IMUpdateBehavior *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_IM_UPDATE_BEHAVIOR_INITIALIZED { using lc_type=IMUpdateBehavior; static_assert(__builtin_offsetof(lc_type, initialized)==8, "Check IM_UPDATE_BEHAVIOR_INITIALIZED offset"); } }
namespace { namespace check_IM_ELEMENT_MOUSE_OVER_BEHAVIORS { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, mouseOverBehaviors)==224, "Check IM_ELEMENT_MOUSE_OVER_BEHAVIORS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, IMMouseOverBehavior *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, leftMouseClickBehaviors)==272, "Check IM_ELEMENT_LEFT_MOUSE_CLICK_BEHAVIORS offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, IMMouseClickBehavior *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, IMUpdateBehavior *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_GUI_STATE_MOUSE_POSITION { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, mousePosition)==0, "Check GUI_STATE_MOUSE_POSITION offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_OVER { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseOver)==12, "Check GUI_STATE_INHERITED_MOUSE_OVER offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, IMMouseOverBehavior *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_GUI_STATE_LEFT_MOUSE_STATE { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, leftMouseState)==8, "Check GUI_STATE_LEFT_MOUSE_STATE offset"); } }
namespace { namespace check_GUI_STATE_CLICK_HANDLED { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, clickHandled)==20, "Check GUI_STATE_CLICK_HANDLED offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_DOWN { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseDown)==13, "Check GUI_STATE_INHERITED_MOUSE_DOWN offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_STATE { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseState)==16, "Check GUI_STATE_INHERITED_MOUSE_STATE offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::string, IMMouseClickBehavior *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_IM_ELEMENT_DEFAULT_SIZE { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, defaultSize)==16, "Check IM_ELEMENT_DEFAULT_SIZE offset"); } }
static_assert(sizeof(imevents) == 24, "Global layout of imevents");
static_assert(sizeof(IMElement::deletion_schedule) == 24, "Global layout of IMElement::deletion_schedule");
static_assert(sizeof(screenMetrics) == 48, "Global layout of screenMetrics");
static_assert(std::has_virtual_destructor<IMElement>::value, "Check im_element delete");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(IMElement *) == 8, "Element size for IMElement *");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, IMUpdateBehavior *>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, IMUpdateBehavior *>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, IMUpdateBehavior *>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, IMMouseOverBehavior *>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, IMMouseOverBehavior *>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, IMMouseOverBehavior *>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, IMMouseClickBehavior *>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, IMMouseClickBehavior *>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, IMMouseClickBehavior *>>::Value,second)==32, "Rust Tree node");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(widget, im_element_set_padding, IMElement, &IMElement::setPadding, LichField::none, LichField::scalar, LichField::scalar, LichField::scalar, LichField::scalar);
LICH_SLOT(widget, im_element_remove_update_behavior, IMElement, &IMElement::removeUpdateBehavior, LichField::flag, LichField::address);
LICH_SLOT(widget, im_element_remove_mouse_over_behavior, IMElement, &IMElement::removeMouseOverBehavior, LichField::flag, LichField::address);
LICH_SLOT(widget, im_element_remove_left_mouse_click_behavior, IMElement, &IMElement::removeLeftMouseClickBehavior, LichField::flag, LichField::address);

LICH_SLOT(widget, im_update_behavior_clean_up, IMUpdateBehavior, &IMUpdateBehavior::cleanUp, LichField::none, LichField::address);

LICH_SLOT(widget, im_mouse_over_behavior_clean_up, IMMouseOverBehavior, &IMMouseOverBehavior::cleanUp, LichField::none, LichField::address);

LICH_SLOT(widget, im_mouse_click_behavior_clean_up, IMMouseClickBehavior, &IMMouseClickBehavior::cleanUp, LichField::none, LichField::address);

#include "value_method.h"
LICH_VALUE(element_type, IMElement, getElementTypeName, std::string);
LICH_VALUE(contains, IMElement, pointInElement, bool, vec2, vec2);

LICH_VALUE(dispatch_begin_update, IMUpdateBehavior, initialize, bool, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_evaluate, IMUpdateBehavior, update, bool, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_hover_begin, IMMouseOverBehavior, onStart, void, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_hover_continue, IMMouseOverBehavior, onContinue, void, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_hover_end, IMMouseOverBehavior, onFinish, bool, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_press, IMMouseClickBehavior, onDown, bool, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_hold, IMMouseClickBehavior, onStillDown, bool, IMElement*, uint64_t, vec2, GUIState&);

LICH_VALUE(dispatch_release, IMMouseClickBehavior, onUp, bool, IMElement*, uint64_t, vec2, GUIState&);
