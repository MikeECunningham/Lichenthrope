// ABI storage, native library calls and class dispatch for GUI/IMUI/im_support.
// Game logic lives in ../src/gui/imui/im_support.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: im_support.cpp
//      Developer: Wolfire Games LLC
//    Description: A set of support function and defines for putting together
//                 `ad hoc'/overlay GUIs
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
#include "im_support.h"
#include <GUI/player_menu_context.h>


/*******************************************************************************************/
/**
 * @brief  Helper class to derive and contain the scaling factors and offsets between GUI space
 *         and screen space
 *
 */

/*******************************************************************************************/
/**
 * @brief  Constructor, for constructing
 *
 */


/*******************************************************************************************/
/**
 * @brief  Gets the current screen dimensions
 *
 * @returns 2d vector of the screen dimenions
 *
 */

/*******************************************************************************************/
/**
 * @brief  Checks to see if the resolution has changed and if so rederive the values
 *
 * @returns true if the resolution has changed, false otherwise
 *
 */


/*******************************************************************************************/
/**
 * @brief  Compute various values this class is responsible for
 *
 */



// Scooping this from the Angelscript source to maintain compatibilty and avoid having to expose it


// Register a new ref counted object


// Register the destruction of a ref counted object


// Display a message if there are still live objects




namespace { namespace check_SCREEN_METRICS_MAIN_SIZE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, mainSize)==0, "Check SCREEN_METRICS_MAIN_SIZE offset"); } }
namespace { namespace check_SCREEN_METRICS_FOUR_THREE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, fourThree)==8, "Check SCREEN_METRICS_FOUR_THREE offset"); } }
namespace { namespace check_SCREEN_METRICS_GUI_SPACE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUISpace)==16, "Check SCREEN_METRICS_GUI_SPACE offset"); } }
namespace { namespace check_SCREEN_METRICS_RENDER_OFFSET { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, renderOffset)==24, "Check SCREEN_METRICS_RENDER_OFFSET offset"); } }
namespace { namespace check_SCREEN_METRICS_SCREEN_SIZE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, screenSize)==40, "Check SCREEN_METRICS_SCREEN_SIZE offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenXScale)==32, "Check SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenYScale)==36, "Check SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE offset"); } }
namespace { namespace check_IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS { using lc_type=IMReferenceCountTracker; static_assert(__builtin_offsetof(lc_type, totalRefCountObjs)==8, "Check IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS offset"); } }
namespace { namespace check_IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS { using lc_type=IMReferenceCountTracker; static_assert(__builtin_offsetof(lc_type, typeCounts)==16, "Check IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
