// ABI storage, native library calls and class dispatch for GUI/IMUI/im_image.
// Game logic lives in ../src/gui/imui/im_image.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_image.cpp
//      Developer: Wolfire Games LLC
//    Description: Image element class for creating adhoc GUIs as part of
//                 the UI tools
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
#include "im_image.h"

#include <GUI/IMUI/imgui.h>
#include <Math/vec2math.h>

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 */

/*******************************************************************************************/
/**
 * @brief  Copy constructor
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param imageName Filename for the image
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor
 *
 * @param imageName Path for the image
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
 * @brief  Sets the source for the image
 *
 * @param _fileName
 *
 */

/*******************************************************************************************/
/**
 * @brief  Rescales the image to a specified width
 *
 * @param newSize new x size
 *
 */

/*******************************************************************************************/
/**
 * @brief  Rescales the image to a specified height
 *
 * @param newSize new y size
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
 * @brief  Updates the element
 *
 * @param delta Number of millisecond elapsed since last update
 * @param drawOffset Absolute offset from the upper lefthand corner (GUI space)
 * @param guistate The state of the GUI at this update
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
 * @brief Gets the rotation for this image
 *
 * @returns current rotation (in degrees)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Render only part of this image
 *
 * (all coordinates are based on the original size of the image)
 *
 * @param offset position of the upper lefthand coordinate to source the rendering from
 * @param size size of the rectangle to use for the rendering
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

namespace { namespace check_IM_IMAGE_SKIP_ASPECT_FITTING { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, skip_aspect_fitting)==390, "Check IM_IMAGE_SKIP_ASPECT_FITTING offset"); } }
namespace { namespace check_IM_IMAGE_CENTER { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, center)==391, "Check IM_IMAGE_CENTER offset"); } }
namespace { namespace check_IM_IMAGE_ROTATION { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, rotation)==552, "Check IM_IMAGE_ROTATION offset"); } }
namespace { namespace check_IM_IMAGE_IMAGE_FILE_NAME { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, imageFileName)==392, "Check IM_IMAGE_IMAGE_FILE_NAME offset"); } }
namespace { namespace check_IM_IMAGE_ORIGINAL_IMAGE_SIZE { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, originalImageSize)==544, "Check IM_IMAGE_ORIGINAL_IMAGE_SIZE offset"); } }
namespace { namespace check_IM_IMAGE_TEXTURE_OFFSET { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, textureOffset)==556, "Check IM_IMAGE_TEXTURE_OFFSET offset"); } }
namespace { namespace check_IM_IMAGE_TEXTURE_SIZE { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, textureSize)==564, "Check IM_IMAGE_TEXTURE_SIZE offset"); } }
namespace { namespace check_IM_IMAGE_IMUI_IMAGE { using lc_type=IMImage; static_assert(__builtin_offsetof(lc_type, imuiImage)==424, "Check IM_IMAGE_IMUI_IMAGE offset"); } }
namespace { namespace check_IM_ELEMENT_SHOW { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, show)==320, "Check IM_ELEMENT_SHOW offset"); } }
namespace { namespace check_IMUI_RENDERABLE_SKIP_ASPECT_FITTING { using lc_type=IMUIRenderable; static_assert(__builtin_offsetof(lc_type, skip_aspect_fitting)==8, "Check IMUI_RENDERABLE_SKIP_ASPECT_FITTING offset"); } }
namespace { namespace check_IM_ELEMENT_DRAW_DISPLACEMENT { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, drawDisplacement)==24, "Check IM_ELEMENT_DRAW_DISPLACEMENT offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenXScale)==32, "Check SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenYScale)==36, "Check SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE offset"); } }
namespace { namespace check_IM_ELEMENT_IS_COLOR_EFFECTED { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, isColorEffected)==356, "Check IM_ELEMENT_IS_COLOR_EFFECTED offset"); } }
namespace { namespace check_IM_ELEMENT_EFFECT_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, effectColor)==340, "Check IM_ELEMENT_EFFECT_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_COLOR { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, color)==324, "Check IM_ELEMENT_COLOR offset"); } }
namespace { namespace check_IM_ELEMENT_SHOULD_CLIP { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, shouldClip)==321, "Check IM_ELEMENT_SHOULD_CLIP offset"); } }
namespace { namespace check_IM_ELEMENT_OWNER { using lc_type=IMElement; static_assert(__builtin_offsetof(lc_type, owner)==160, "Check IM_ELEMENT_OWNER offset"); } }
namespace { namespace check_IMGUI_IMGUI_IMUI_CONTEXT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, IMGUI_IMUIContext)==464, "Check IMGUI_IMGUI_IMUI_CONTEXT offset"); } }
