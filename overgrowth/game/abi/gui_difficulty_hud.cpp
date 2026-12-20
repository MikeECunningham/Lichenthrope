// ABI storage, native library calls and class dispatch for GUI/difficulty_hud.
// Game logic lives in ../src/gui/difficulty_hud.rs.
#include "support.h"
// Host-view difficulty conditions. Apache-2.0.
#include "difficulty_hud.h"

#include <Editors/map_editor.h>
#include <Asset/Asset/texture.h>
#include <Asset/assetmanager.h>
#include <Game/level.h>
#include <Graphics/graphics.h>
#include <Graphics/local_viewport.h>
#include <Graphics/textures.h>
#include <Internal/filesystem.h>
#include <Internal/config.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Online/online.h>
#include <Online/friendly_progression.h>
#include <UserInput/input.h>

#include <imgui.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>
#include <algorithm>
#include <cfloat>
#include <cmath>
#include <cstdio>
#include <string>
#include <vector>

namespace DifficultyHUD {
namespace {
static_assert(sizeof(Json::Value)==24 && sizeof(TextureAssetRef)==16, "HUD resources");

static_assert(sizeof(vec2)==8, "Check shop_inset storage");


}

}

namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::string) == 32, "Element size for std::string");
