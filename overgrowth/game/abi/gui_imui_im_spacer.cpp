// ABI storage, native library calls and class dispatch for GUI/IMUI/im_spacer.
// Game logic lives in ../src/gui/imui/im_spacer.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_spacer.cpp
//      Developer: Wolfire Games LLC
//    Description: Blank space element class for creating adhoc GUIs as part
//                 of the UI tools. You probably don't want to create these
//                 yourself, instead use the method in Divider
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
#include "im_spacer.h"

/*******************************************************************************************/
/**
 * @brief  Constructor - static divider
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor - expanding divider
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
 * @brief  Destructor
 *
 */

namespace { namespace check_IM_SPACER_ORIENTATION { using lc_type=IMSpacer; static_assert(__builtin_offsetof(lc_type, orientation)==392, "Check IM_SPACER_ORIENTATION offset"); } }
namespace { namespace check_IM_SPACER_IS_STATIC { using lc_type=IMSpacer; static_assert(__builtin_offsetof(lc_type, isStatic)==396, "Check IM_SPACER_IS_STATIC offset"); } }
