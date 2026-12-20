// ABI storage, native library calls and class dispatch for GUI/IMUI/imgui.
// Game logic lives in ../src/gui/imui/imgui.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: imgui.cpp
//      Developer: Wolfire Games LLC
//    Description: Main class for creating adhoc GUIs as part of the UI tools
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
#include "imgui.h"

#include <Internal/timer.h>
#include <UserInput/input.h>

#include <Graphics/hudimage.h>

#include <map>
#include <vector>
#include <string>

// SDL_main.h maps every `main` token to SDL_main on Windows.  input.h pulls
// that macro in indirectly, but this file also has an IMGUI::main member.
// Keep SDL's entry-point redirection local to the actual application entry
// point instead of letting it rewrite the member name below.
#ifdef main
#undef main
#endif

/*******************************************************************************************/
/**
 * @brief Constructor
 *
 * @param mainOrientation The orientation of the container
 *
 */

/*
IMGUI::IMGUI( IMGUI const& other ) {

    IMrefCountTracker.addRefCountObject( "IMGUI" );

    lastUpdateTime = other.lastUpdateTime;
    elementCount = other.elementCount;
    needsRelayout = other.needsRelayout;
    reportedErrors = other.reportedErrors;
    showGuides = other.showGuides;
    mousePosition = other.mousePosition;
    leftMouseState = other.leftMouseState;
    messageQueue = other.messageQueue;
    backgrounds = other.backgrounds;
    foregrounds = other.foregrounds;
    header = other.header;
    footer = other.footer;
    main = other.main;
    mainOffset = other.mainOffset;
    footerOffset = other.footerOffset;
    headerHeight = other.headerHeight;
    footerHeight = other.footerHeight;
    mainHeight = other.mainHeight;
    headerPanelWidths = other.headerPanelWidths;
    footerPanelWidths = other.footerPanelWidths;
    mainPanelWidths = other.mainPanelWidths;
    headerPanelGap = other.headerPanelGap;
    footerPanelGap = other.footerPanelGap;
    mainPanelGap = other.mainPanelGap;
    pendingFGLayers = other.pendingFGLayers;
    pendingBGLayers = other.pendingBGLayers;
    pendingHeaderHeight = other.pendingHeaderHeight;
    pendingFooterHeight = other.pendingFooterHeight;
    pendingHeaderPanels = other.pendingHeaderPanels;
    pendingMainPanels = other.pendingMainPanels;
    pendingFooterPanels = other.pendingFooterPanels;
    screenSize = other.screenSize;
    refCount = other.refCount;

    IMGUI_IMUIContext = new IMUIContext;
    IMGUI_IMUIContext->Init();

    imevents.RegisterListener(this);
}
*/

/*******************************************************************************************/
/**
 * @brief  Set the number and initializes the background layers
 *
 *  NOTE: This will destroy any existing layers
 *
 *  Background layers are rendered highest index value first
 *
 * @param numLayers number of layers required
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the number and initializes the background layers
 *
 *  NOTE: This will destroy any existing layers
 *
 *  Background layers are rendered highest index value first
 *
 * @param numLayers number of layers required
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the size of the header (0 for none)
 *
 *  NOTE: This will take effect when setup is called next
 *
 * @param _headerSize size in GUI space
 *
 */

/*******************************************************************************************/
/**
 * @brief  Set the size of the footer (0 for none)
 *
 *  NOTE: This will take effect when setup is called next
 *
 * @param _footerSize size in GUI space
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the sizes of the various header panels
 *
 * If not specified (specified means non-zero) there will be one panel, full width
 * If one is specified, it will be centered
 * If two are specified, they will be left and right justified
 * Three will be left, center, right justified
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the sizes of the various main panels
 *
 * If not specified (specified means non-zero) there will be one panel, full width
 * If one is specified, it will be centered
 * If two are specified, they will be left and right justified
 * Three will be left, center, right justified
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets the sizes of the various footer panels
 *
 * If not specified (specified means non-zero) there will be one panel, full width
 * If one is specified, it will be centered
 * If two are specified, they will be left and right justified
 * Three will be left, center, right justified
 *
 */

/*******************************************************************************************/
/**
 * @brief  Sets up main layer with header, footer and primary panel (clears any existing)
 *
 * @param _headerSize y size of the header (0 for none)
 * @param _footerSize y size of the footer (0 for none)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Figure out where we’re going to render the main panels - used internally
 *
 */

/*******************************************************************************************/
/**
 * @brief  Clear the GUI - you probably want resetMainLayer though
 *
 * @param mainOrientation The orientation of the container
 *
 */

/*******************************************************************************************/
/**
 * @brief  Turns on (or off) the visual guides
 *
 * @param setting True to turn on guides, false otherwise
 *
 */

/*******************************************************************************************/
/**
 * @brief  When this element is resized, moved, etc propagate this signal upwards
 *
 */

/*******************************************************************************************/
/**
 * @brief  Records all the errors reported by child elements
 *
 * @param newError Newly reported error string
 *
 */

/*******************************************************************************************/
/**
 * @brief  Receives a message - used internally
 *
 * Remember to increase the message's ref count if used internally!
 *
 * @param message The message in question
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the size of the waiting message queue
 *
 * @returns size of the queue (as an unsigned integer)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets the next available message in the queue (NULL if none)
 *
 * @returns A copy of the message (NULL if none)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Retrieves a reference to a specified background layer
 *
 * @param layerNum index of the background layer (starting at 0)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Retrieves a reference to a specified foreground layer
 *
 * @param layerNum index of the foreground layer (starting at 0)
 *
 */

/*******************************************************************************************/
/**
 * @brief  If a relayout is requested, perform it
 *
 */

/*******************************************************************************************/
/**
 * @brief  Updates the gui
 *
 */
extern Timer ui_timer;

/*******************************************************************************************/
/**
 * @brief  Fired when the screen resizes
 *
 */

/*******************************************************************************************/
/**
 * @brief  Render the GUI
 *
 */

/*******************************************************************************************/
/**
 * @brief  Draw a box (in *screen* coordinates) -- used internally
 *
 */

/*******************************************************************************************/
/**
 * @brief  Finds an element in the gui by a given name
 *
 * @param elementName the name of the element
 *
 * @returns handle to the element (NULL if not found)
 *
 */

/*******************************************************************************************/
/**
 * @brief  Gets a unique name for assigning to unnamed elements (used internally)
 *
 * @returns Unique name as string
 *
 */

/*******************************************************************************************/
/**
 * @brief  Remove all referenced object without releaseing references
 *
 */

/*******************************************************************************************/
/**
 * @brief Destructor
 *
 */

namespace { namespace check_IMGUI_ELEMENT_COUNT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, elementCount)==16, "Check IMGUI_ELEMENT_COUNT offset"); } }
namespace { namespace check_IMGUI_MAIN_OFFSET { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, mainOffset)==216, "Check IMGUI_MAIN_OFFSET offset"); } }
namespace { namespace check_IMGUI_FOOTER_OFFSET { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, footerOffset)==220, "Check IMGUI_FOOTER_OFFSET offset"); } }
namespace { namespace check_IMGUI_HEADER_HEIGHT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, headerHeight)==224, "Check IMGUI_HEADER_HEIGHT offset"); } }
namespace { namespace check_IMGUI_FOOTER_HEIGHT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, footerHeight)==228, "Check IMGUI_FOOTER_HEIGHT offset"); } }
namespace { namespace check_IMGUI_MAIN_HEIGHT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, mainHeight)==232, "Check IMGUI_MAIN_HEIGHT offset"); } }
namespace { namespace check_IMGUI_HEADER_PANEL_GAP { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, headerPanelGap)==312, "Check IMGUI_HEADER_PANEL_GAP offset"); } }
namespace { namespace check_IMGUI_FOOTER_PANEL_GAP { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, footerPanelGap)==316, "Check IMGUI_FOOTER_PANEL_GAP offset"); } }
namespace { namespace check_IMGUI_MAIN_PANEL_GAP { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, mainPanelGap)==320, "Check IMGUI_MAIN_PANEL_GAP offset"); } }
namespace { namespace check_IMGUI_PENDING_FG_LAYERS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingFGLayers)==324, "Check IMGUI_PENDING_FG_LAYERS offset"); } }
namespace { namespace check_IMGUI_PENDING_BG_LAYERS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingBGLayers)==328, "Check IMGUI_PENDING_BG_LAYERS offset"); } }
namespace { namespace check_IMGUI_PENDING_HEADER_HEIGHT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingHeaderHeight)==332, "Check IMGUI_PENDING_HEADER_HEIGHT offset"); } }
namespace { namespace check_IMGUI_PENDING_FOOTER_HEIGHT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingFooterHeight)==336, "Check IMGUI_PENDING_FOOTER_HEIGHT offset"); } }
namespace { namespace check_IMGUI_REF_COUNT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, refCount)==424, "Check IMGUI_REF_COUNT offset"); } }
namespace { namespace check_IMGUI_GUIID { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, guiid)==428, "Check IMGUI_GUIID offset"); } }
namespace { namespace check_IMGUI_SCREEN_SIZE { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, screenSize)==416, "Check IMGUI_SCREEN_SIZE offset"); } }
namespace { namespace check_IMGUI_LAST_UPDATE_TIME { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, lastUpdateTime)==8, "Check IMGUI_LAST_UPDATE_TIME offset"); } }
namespace { namespace check_IMGUI_NEEDS_RELAYOUT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, needsRelayout)==20, "Check IMGUI_NEEDS_RELAYOUT offset"); } }
namespace { namespace check_IMGUI_SHOW_GUIDES { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, showGuides)==56, "Check IMGUI_SHOW_GUIDES offset"); } }
namespace { namespace check_IMGUI_IMGUI_IMUI_CONTEXT { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, IMGUI_IMUIContext)==464, "Check IMGUI_IMGUI_IMUI_CONTEXT offset"); } }
namespace { namespace check_IMGUI_PENDING_HEADER_PANELS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingHeaderPanels)==344, "Check IMGUI_PENDING_HEADER_PANELS offset"); } }
namespace { namespace check_IMGUI_PENDING_MAIN_PANELS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingMainPanels)==368, "Check IMGUI_PENDING_MAIN_PANELS offset"); } }
namespace { namespace check_IMGUI_PENDING_FOOTER_PANELS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, pendingFooterPanels)==392, "Check IMGUI_PENDING_FOOTER_PANELS offset"); } }
namespace { namespace check_IMGUI_HEADER { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, header)==144, "Check IMGUI_HEADER offset"); } }
namespace { namespace check_IMGUI_FOOTER { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, footer)==168, "Check IMGUI_FOOTER offset"); } }
namespace { namespace check_IMGUI_MAIN { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, main)==192, "Check IMGUI_MAIN offset"); } }
namespace { namespace check_SCREEN_METRICS_MAIN_SIZE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, mainSize)==0, "Check SCREEN_METRICS_MAIN_SIZE offset"); } }
namespace { namespace check_SCREEN_METRICS_GUI_SPACE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUISpace)==16, "Check SCREEN_METRICS_GUI_SPACE offset"); } }
namespace { namespace check_IMGUI_FOREGROUNDS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, foregrounds)==120, "Check IMGUI_FOREGROUNDS offset"); } }
namespace { namespace check_IMGUI_BACKGROUNDS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, backgrounds)==96, "Check IMGUI_BACKGROUNDS offset"); } }
namespace { namespace check_IMGUI_MESSAGE_QUEUE { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, messageQueue)==72, "Check IMGUI_MESSAGE_QUEUE offset"); } }
namespace { namespace check_IMGUI_REPORTED_ERRORS { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, reportedErrors)==24, "Check IMGUI_REPORTED_ERRORS offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_SCREEN_METRICS_RENDER_OFFSET { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, renderOffset)==24, "Check SCREEN_METRICS_RENDER_OFFSET offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenXScale)==32, "Check SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE offset"); } }
namespace { namespace check_IMGUI_MOUSE_POSITION { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, mousePosition)==60, "Check IMGUI_MOUSE_POSITION offset"); } }
namespace { namespace check_SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUItoScreenYScale)==36, "Check SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE offset"); } }
namespace { namespace check_IMGUI_LEFT_MOUSE_STATE { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, leftMouseState)==68, "Check IMGUI_LEFT_MOUSE_STATE offset"); } }
namespace { namespace check_IMGUI_GUISTATE { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, guistate)==436, "Check IMGUI_GUISTATE offset"); } }
namespace { namespace check_GUI_STATE_MOUSE_POSITION { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, mousePosition)==0, "Check GUI_STATE_MOUSE_POSITION offset"); } }
namespace { namespace check_GUI_STATE_LEFT_MOUSE_STATE { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, leftMouseState)==8, "Check GUI_STATE_LEFT_MOUSE_STATE offset"); } }
namespace { namespace check_IMGUI_MENU_INPUT_PLAYER { using lc_type=IMGUI; static_assert(__builtin_offsetof(lc_type, menuInputPlayer)==432, "Check IMGUI_MENU_INPUT_PLAYER offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_DOWN { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseDown)==13, "Check GUI_STATE_INHERITED_MOUSE_DOWN offset"); } }
namespace { namespace check_GUI_STATE_INHERITED_MOUSE_OVER { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, inheritedMouseOver)==12, "Check GUI_STATE_INHERITED_MOUSE_OVER offset"); } }
namespace { namespace check_GUI_STATE_CLICK_HANDLED { using lc_type=GUIState; static_assert(__builtin_offsetof(lc_type, clickHandled)==20, "Check GUI_STATE_CLICK_HANDLED offset"); } }
static_assert(sizeof(int) == 4, "Global layout of guicount");
static_assert(sizeof(IMUIContext)==18064 && alignof(IMUIContext)<=alignof(long double), "Check IMUIContext allocation");
static_assert(std::has_virtual_destructor<IMGUI>::value, "Check imgui delete");
static_assert(sizeof(ui_timer) == 336, "Global layout of ui_timer");
static_assert(std::has_virtual_destructor<IMUIImage>::value, "Check IMUIImage destruction");
static_assert(sizeof(IMUIContext)==18064, "Check imui_context delete");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<IMContainer *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<IMMessage *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<IMContainer *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(IMContainer *) == 8, "Element size for IMContainer *");
static_assert(sizeof(IMMessage *) == 8, "Element size for IMMessage *");

static_assert(sizeof(IMGUI)==472 && offsetof(IMGUI,headerPanelWidths)==240 &&
              offsetof(IMGUI,footerPanelWidths)==264 && offsetof(IMGUI,mainPanelWidths)==288);
