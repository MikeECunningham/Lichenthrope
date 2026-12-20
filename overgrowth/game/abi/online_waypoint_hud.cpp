// ABI storage, native library calls and class dispatch for Online/waypoint_hud.
// Game logic lives in ../src/online/waypoint_hud.rs.
#include "support.h"
// Screen-space objective pins. Only the local HUD chooses artwork and layout.
// The match state, editor labels and network marker captions stay independent.
// Apache-2.0.
#include <Online/waypoint_hud.h>
#include <Online/online.h>
#include <Online/match_score.h>
#include <Graphics/camera.h>
#include <Graphics/local_viewport.h>
#include <Main/engine.h>
#include <Objects/movementobject.h>
#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/asfuncs.h>
#include <JSON/json.h>
#include <imgui.h>
#include <imgui_internal.h>
#include <algorithm>
#include <cmath>
#include <vector>

namespace WaypointHUD {
namespace {
enum Icon {
    Flag,
    FlagStand,
    FlagGoal,
    FlagRunner,
    Base,
    BaseGoal,
    DropOff,
    Sword,
    SwordRunner,
    Plant,
    BasePlant,
    Arming,
    Planted,
    Hill,
    Territory,
    Locked,
    Contested,
    Destination,
    Crown,
    Wolf,
    Bot,
    Count
};
struct Pin {
    Icon icon;
    int screen, follow, number;
    float r, progress;
    ImVec2 center;
};
static_assert(sizeof(Pin)==32, "Rust element width");

// Coordinates are centered on the badge. The silhouettes use thick strokes
// and negative space so they still read in a small split-screen view.
struct Glyph {
    ImDrawList* draw;
    ImVec2 center;
    float scale;
    ImU32 paper, dark;
    ImVec2 at(float x, float y) const;
    void line(float x, float y, float u, float v, float width = 2) const;
    void tri(float x, float y, float u, float v, float a, float b, ImU32 ink = 0) const;
    void rect(float l, float t, float r, float b) const;
    void tray() const;
    void person(float x, float y, float s) const;
    void sword(float x, float y, float dir, float s) const;
    void drawIcon(Icon icon, int number) const;
};

// Use the same local camera projection as sight markers. Only actual
// objectives and explicitly tracked enemies may pin to a screen edge.

}  // namespace

// A carrier or role marker already identifies this actor in this view.

}  // namespace WaypointHUD

namespace { namespace check_GLYPH_CENTER { using lc_type=WaypointHUD::Glyph; static_assert(__builtin_offsetof(lc_type, center)==8, "Check GLYPH_CENTER offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_GLYPH_SCALE { using lc_type=WaypointHUD::Glyph; static_assert(__builtin_offsetof(lc_type, scale)==16, "Check GLYPH_SCALE offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_GLYPH_DRAW { using lc_type=WaypointHUD::Glyph; static_assert(__builtin_offsetof(lc_type, draw)==0, "Check GLYPH_DRAW offset"); } }
namespace { namespace check_GLYPH_PAPER { using lc_type=WaypointHUD::Glyph; static_assert(__builtin_offsetof(lc_type, paper)==20, "Check GLYPH_PAPER offset"); } }
namespace { namespace check_GLYPH_DARK { using lc_type=WaypointHUD::Glyph; static_assert(__builtin_offsetof(lc_type, dark)==24, "Check GLYPH_DARK offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_WITHIN_FRAME_SCOPE { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, WithinFrameScope)==7076, "Check IM_GUI_CONTEXT_WITHIN_FRAME_SCOPE offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_PIN_SCREEN { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, screen)==4, "Check PIN_SCREEN offset"); } }
namespace { namespace check_PIN_R { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, r)==16, "Check PIN_R offset"); } }
namespace { namespace check_PIN_CENTER { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, center)==24, "Check PIN_CENTER offset"); } }
namespace { namespace check_PIN_ICON { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, icon)==0, "Check PIN_ICON offset"); } }
namespace { namespace check_PIN_FOLLOW { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, follow)==8, "Check PIN_FOLLOW offset"); } }
namespace { namespace check_PIN_NUMBER { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, number)==12, "Check PIN_NUMBER offset"); } }
namespace { namespace check_PIN_PROGRESS { using lc_type=WaypointHUD::Pin; static_assert(__builtin_offsetof(lc_type, progress)==20, "Check PIN_PROGRESS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
static_assert(sizeof(GImGui) == 8, "Global layout of GImGui");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<WaypointHUD::Pin>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(WaypointHUD::Pin)==32, "Rust element width");
static_assert(sizeof(ImVec2)==8,"point ABI");

static_assert(sizeof(ImVec2) == 8 && std::is_trivially_copyable<ImVec2>::value, "Rust value assignment");
