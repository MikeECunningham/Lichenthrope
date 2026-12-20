// ABI storage, native library calls and class dispatch for GUI/progression_ui.
// Game logic lives in ../src/gui/progression_ui.rs.
#include "support.h"
#include "tree_node.h"
// Per-seat experience readout and progression shop. Apache-2.0.
#include "progression_ui.h"
#include "difficulty_hud.h"

#include <imgui.h>
#include <GUI/dimgui/dimgui.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>
#include <Asset/assetmanager.h>
#include <Asset/Asset/texture.h>
#include <Editors/map_editor.h>
#include <Graphics/graphics.h>
#include <Graphics/textures.h>
#include <Internal/filesystem.h>
#include <Internal/config.h>
#include <Graphics/local_viewport.h>
#include <Game/level.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Online/friendly_progression.h>
#include <Online/weapon_categories.h>
// Preserve every caller's C++ signature and stored slot index.
#ifndef LICH_ARMOR_API
#define LICH_ARMOR_API
#include <array>
#include <string>
class Object;
namespace ArmorProtection {
void ApplyMaterial(Object&,int);
enum Material {Wood=1, Chitin=2, Dog=3, Grey=4, Leather=Wood, Reinforced=Chitin, Metal=Dog};
using Coverage=std::array<int,9>;
extern "C" {
bool lich_armor_guard(unsigned);
int lich_material_next(unsigned,int);
int lich_material_restore(unsigned,int,bool);
const char* lich_material_name(int);
int lich_material(const char*,size_t,int);
float lich_armor_rating(const int*);
}
}
#endif

#include <Online/online.h>
#include <UserInput/input.h>
#include <algorithm>
#include <cmath>
#include <limits>
#include <map>
#include <set>
#include <sstream>
#include <iomanip>
#include <string>
#include <vector>

namespace ProgressionUI {
namespace {
constexpr ImU32 ink = IM_COL32(24, 21, 19, 249);
constexpr ImU32 ivory = IM_COL32(244, 236, 213, 255);
constexpr ImU32 muted = IM_COL32(196, 184, 160, 255);
constexpr ImU32 gold = IM_COL32(249, 201, 111, 255);
constexpr ImU32 green = IM_COL32(133, 225, 140, 255);
constexpr ImU32 purple = IM_COL32(207, 158, 246, 255);

struct Box {
    float x, y, w, h;
    ImVec2 min() const;
    ImVec2 max() const;
    bool contains(ImVec2 p) const;
};

// The Arena script draws a single scoreboard at the window's top left. Its
// occupied bounds last only for the frame in which the script actually drew it.
static_assert(sizeof(Box)==16, "Check arena_score storage");

static_assert(sizeof(Box)==16, "Check arena_announcement storage");

constexpr float stats_width = 174.0f;
constexpr float stats_line_height = 22.0f;
// Reserve room for armor effects and regional coverage lines.
constexpr float full_stats_height = 19 * stats_line_height + 25.0f;

// Keep the interpolated amounts across level loads. A commit moves XP between
// the two bars even when the server sends both new totals in one snapshot.
struct Wallet {
    bool seen = false;
    double held = 0, pool = 0, held_from = 0, pool_from = 0;
    double held_goal = 0, pool_goal = 0;
    unsigned commit = 0;
    double started = 0, duration = 0.4, strength = 0;
    double world_remaining = 0, encounter_expected = 0;
    double projected_held() const;
    double held_fraction() const;
    double pooled_fraction() const;
    void update(const Json::Value& view, double now);
    float pulse(double now) const;
};

enum class Page { Shop, Loadout };
struct Seat {
    Wallet wallet;
    bool shopping = false, dropdown = false;
    Page page = Page::Shop;
    unsigned target = UINT32_MAX;
    std::string focus, notice, socket_menu;
    double notice_until = 0, purchase_until = 0;
    unsigned purchase_serial = 0;
    std::array<float, 2> scroll{};
    int drag_column = -1;
    float drag_offset = 0;
    int old_dx = 0, old_dy = 0;
    bool stick_latched = false;
    double next_move = 0;
    bool accept_down = false, back_down = false, heal_down = false, ready_down = false, sell_floor_down = false;
    unsigned reward_generation = 0;
    uint16_t next_reward_key = 0, next_shop_key = 0;
    uint32_t next_reward_pad = 0;
    ImVec2 previous_mouse{-10000,-10000};
    void reset_list();
};
static_assert(sizeof(Json::Value)==24 && sizeof(TextureAssetRef)==16, "HUD resources");

struct Artwork {
    const char* path;
    const char* abbreviation;
    bool mirror = false, blade = false, horizontal = false;
};

enum class Action { TargetMenu, Target, PageShop, PageLoadout, Buy, Heal, SocketMenu, Equip, EquipRace, Sell, SellFloor, Ready, ForceFinish, Loop };
struct Button {
    std::string id, title, detail, badge;
    Action action;
    Box box;
    bool active = true, in_list = false;
    uint32_t target = UINT32_MAX;
    unsigned rarity = 0;
    int armor_material = 0;
    unsigned column = 0;
    bool unaffordable = false;
    int tier_owned = 0, tier_total = 0;
};
struct Panel {
    Box bounds, wallet, heading, note, stats;
    std::array<Box, 2> list{};
    std::array<float, 2> total{};
    float scale;
    bool columns = false, compact_cards = false;
    std::vector<Button> buttons;
    struct Heading { const char* title; float y; };
    std::vector<Heading> sections;
    std::string empty_upgrades;
    Box empty_text{};
    float empty_font_size = 0;
};

// The buffer contains physical presses, including a tap released between frames.

// Only list items scroll. Navigation through a row can reach partially visible
// cards without ever moving the focus belonging to another local player.
}

}

namespace { namespace check_BOX_X { using lc_type=ProgressionUI::Box; static_assert(__builtin_offsetof(lc_type, x)==0, "Check BOX_X offset"); } }
namespace { namespace check_BOX_Y { using lc_type=ProgressionUI::Box; static_assert(__builtin_offsetof(lc_type, y)==4, "Check BOX_Y offset"); } }
namespace { namespace check_BOX_W { using lc_type=ProgressionUI::Box; static_assert(__builtin_offsetof(lc_type, w)==8, "Check BOX_W offset"); } }
namespace { namespace check_BOX_H { using lc_type=ProgressionUI::Box; static_assert(__builtin_offsetof(lc_type, h)==12, "Check BOX_H offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_WALLET_HELD { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, held)==8, "Check WALLET_HELD offset"); } }
namespace { namespace check_WALLET_WORLD_REMAINING { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, world_remaining)==88, "Check WALLET_WORLD_REMAINING offset"); } }
namespace { namespace check_WALLET_POOL { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, pool)==16, "Check WALLET_POOL offset"); } }
namespace { namespace check_WALLET_ENCOUNTER_EXPECTED { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, encounter_expected)==96, "Check WALLET_ENCOUNTER_EXPECTED offset"); } }
namespace { namespace check_WALLET_STARTED { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, started)==64, "Check WALLET_STARTED offset"); } }
namespace { namespace check_WALLET_DURATION { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, duration)==72, "Check WALLET_DURATION offset"); } }
namespace { namespace check_WALLET_HELD_FROM { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, held_from)==24, "Check WALLET_HELD_FROM offset"); } }
namespace { namespace check_WALLET_HELD_GOAL { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, held_goal)==40, "Check WALLET_HELD_GOAL offset"); } }
namespace { namespace check_WALLET_POOL_FROM { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, pool_from)==32, "Check WALLET_POOL_FROM offset"); } }
namespace { namespace check_WALLET_POOL_GOAL { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, pool_goal)==48, "Check WALLET_POOL_GOAL offset"); } }
namespace { namespace check_WALLET_SEEN { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, seen)==0, "Check WALLET_SEEN offset"); } }
namespace { namespace check_WALLET_COMMIT { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, commit)==56, "Check WALLET_COMMIT offset"); } }
namespace { namespace check_WALLET_STRENGTH { using lc_type=ProgressionUI::Wallet; static_assert(__builtin_offsetof(lc_type, strength)==80, "Check WALLET_STRENGTH offset"); } }
namespace { namespace check_SEAT_SOCKET_MENU { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, socket_menu)==184, "Check SEAT_SOCKET_MENU offset"); } }
namespace { namespace check_SEAT_FOCUS { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, focus)==120, "Check SEAT_FOCUS offset"); } }
namespace { namespace check_SEAT_SCROLL { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, scroll)==236, "Check SEAT_SCROLL offset"); } }
namespace { namespace check_SEAT_DROPDOWN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, dropdown)==105, "Check SEAT_DROPDOWN offset"); } }
namespace { namespace check_SEAT_DRAG_COLUMN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, drag_column)==244, "Check SEAT_DRAG_COLUMN offset"); } }
namespace { namespace check_ARTWORK_PATH { using lc_type=ProgressionUI::Artwork; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ARTWORK_PATH offset"); } }
namespace { namespace check_ARTWORK_ABBREVIATION { using lc_type=ProgressionUI::Artwork; static_assert(__builtin_offsetof(lc_type, abbreviation)==8, "Check ARTWORK_ABBREVIATION offset"); } }
namespace { namespace check_ARTWORK_MIRROR { using lc_type=ProgressionUI::Artwork; static_assert(__builtin_offsetof(lc_type, mirror)==16, "Check ARTWORK_MIRROR offset"); } }
namespace { namespace check_ARTWORK_BLADE { using lc_type=ProgressionUI::Artwork; static_assert(__builtin_offsetof(lc_type, blade)==17, "Check ARTWORK_BLADE offset"); } }
namespace { namespace check_ARTWORK_HORIZONTAL { using lc_type=ProgressionUI::Artwork; static_assert(__builtin_offsetof(lc_type, horizontal)==18, "Check ARTWORK_HORIZONTAL offset"); } }
namespace { namespace check_CATEGORY_SKINS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, skins)==112, "Check CATEGORY_SKINS offset"); } }
namespace { namespace check_SKIN_ARTWORK { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, artwork)==64, "Check SKIN_ARTWORK offset"); } }
namespace { namespace check_CATEGORY_OFFHAND { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, offhand)==101, "Check CATEGORY_OFFHAND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const std::string, AssetRef<TextureAsset>>>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, AssetRef<TextureAsset>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<int, const char *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<int, const char *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_KEY_STATE_DEPTH { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check KEY_STATE_DEPTH offset"); } }
namespace { namespace check_PANEL_BOUNDS { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check PANEL_BOUNDS offset"); } }
namespace { namespace check_PANEL_WALLET { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, wallet)==16, "Check PANEL_WALLET offset"); } }
namespace { namespace check_PANEL_HEADING { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, heading)==32, "Check PANEL_HEADING offset"); } }
namespace { namespace check_PANEL_NOTE { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, note)==48, "Check PANEL_NOTE offset"); } }
namespace { namespace check_PANEL_STATS { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, stats)==64, "Check PANEL_STATS offset"); } }
namespace { namespace check_PANEL_LIST { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, list)==80, "Check PANEL_LIST offset"); } }
namespace { namespace check_ARRAY_M_ELEMS { using lc_type=std::array<ProgressionUI::Box, 2>; static_assert(__builtin_offsetof(lc_type, _M_elems)==0, "Check ARRAY_M_ELEMS offset"); } }
namespace { namespace check_PANEL_TOTAL { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, total)==112, "Check PANEL_TOTAL offset"); } }
namespace { namespace check_PANEL_COLUMNS { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, columns)==124, "Check PANEL_COLUMNS offset"); } }
namespace { namespace check_PANEL_COMPACT_CARDS { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, compact_cards)==125, "Check PANEL_COMPACT_CARDS offset"); } }
namespace { namespace check_PANEL_BUTTONS { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, buttons)==128, "Check PANEL_BUTTONS offset"); } }
namespace { namespace check_PANEL_SECTIONS { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, sections)==152, "Check PANEL_SECTIONS offset"); } }
namespace { namespace check_PANEL_EMPTY_UPGRADES { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, empty_upgrades)==176, "Check PANEL_EMPTY_UPGRADES offset"); } }
namespace { namespace check_PANEL_EMPTY_TEXT { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, empty_text)==208, "Check PANEL_EMPTY_TEXT offset"); } }
namespace { namespace check_PANEL_EMPTY_FONT_SIZE { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, empty_font_size)==224, "Check PANEL_EMPTY_FONT_SIZE offset"); } }
namespace { namespace check_PANEL_SCALE { using lc_type=ProgressionUI::Panel; static_assert(__builtin_offsetof(lc_type, scale)==120, "Check PANEL_SCALE offset"); } }
namespace { namespace check_BUTTON_ID { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, id)==0, "Check BUTTON_ID offset"); } }
namespace { namespace check_BUTTON_TITLE { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, title)==32, "Check BUTTON_TITLE offset"); } }
namespace { namespace check_BUTTON_DETAIL { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, detail)==64, "Check BUTTON_DETAIL offset"); } }
namespace { namespace check_BUTTON_BADGE { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, badge)==96, "Check BUTTON_BADGE offset"); } }
namespace { namespace check_BUTTON_ACTION { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, action)==128, "Check BUTTON_ACTION offset"); } }
namespace { namespace check_BUTTON_BOX { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, box)==132, "Check BUTTON_BOX offset"); } }
namespace { namespace check_BUTTON_ACTIVE { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, active)==148, "Check BUTTON_ACTIVE offset"); } }
namespace { namespace check_BUTTON_IN_LIST { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, in_list)==149, "Check BUTTON_IN_LIST offset"); } }
namespace { namespace check_BUTTON_TARGET { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, target)==152, "Check BUTTON_TARGET offset"); } }
namespace { namespace check_BUTTON_RARITY { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, rarity)==156, "Check BUTTON_RARITY offset"); } }
namespace { namespace check_BUTTON_ARMOR_MATERIAL { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, armor_material)==160, "Check BUTTON_ARMOR_MATERIAL offset"); } }
namespace { namespace check_BUTTON_COLUMN { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, column)==164, "Check BUTTON_COLUMN offset"); } }
namespace { namespace check_BUTTON_UNAFFORDABLE { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, unaffordable)==168, "Check BUTTON_UNAFFORDABLE offset"); } }
namespace { namespace check_BUTTON_TIER_OWNED { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, tier_owned)==172, "Check BUTTON_TIER_OWNED offset"); } }
namespace { namespace check_BUTTON_TIER_TOTAL { using lc_type=ProgressionUI::Button; static_assert(__builtin_offsetof(lc_type, tier_total)==176, "Check BUTTON_TIER_TOTAL offset"); } }
namespace { namespace check_SEAT_PAGE { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, page)==108, "Check SEAT_PAGE offset"); } }
namespace { namespace check_SEAT_TARGET { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, target)==112, "Check SEAT_TARGET offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_HEADING_TITLE { using lc_type=ProgressionUI::Panel::Heading; static_assert(__builtin_offsetof(lc_type, title)==0, "Check HEADING_TITLE offset"); } }
namespace { namespace check_HEADING_Y { using lc_type=ProgressionUI::Panel::Heading; static_assert(__builtin_offsetof(lc_type, y)==8, "Check HEADING_Y offset"); } }
namespace { namespace check_CATEGORY_LABEL { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, label)==32, "Check CATEGORY_LABEL offset"); } }
namespace { namespace check_CATEGORY_ID { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CATEGORY_ID offset"); } }
namespace { namespace check_SEAT_NOTICE { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, notice)==152, "Check SEAT_NOTICE offset"); } }
namespace { namespace check_SEAT_NOTICE_UNTIL { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, notice_until)==216, "Check SEAT_NOTICE_UNTIL offset"); } }
namespace { namespace check_KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keycode_input_buffer_sequence_counter)==316, "Check KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER offset"); } }
namespace { namespace check_KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keycode_input_buffer_count)==576, "Check KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT offset"); } }
namespace { namespace check_SEAT_NEXT_REWARD_KEY { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, next_reward_key)==284, "Check SEAT_NEXT_REWARD_KEY offset"); } }
namespace { namespace check_KEYBOARD_KEYCODE_INPUT_BUFFER { using lc_type=Keyboard; static_assert(__builtin_offsetof(lc_type, keycode_input_buffer)==320, "Check KEYBOARD_KEYCODE_INPUT_BUFFER offset"); } }
namespace { namespace check_KEYBOARD_PRESS_MOD { using lc_type=Keyboard::KeyboardPress; static_assert(__builtin_offsetof(lc_type, mod)==12, "Check KEYBOARD_PRESS_MOD offset"); } }
namespace { namespace check_KEYBOARD_PRESS_SCANCODE { using lc_type=Keyboard::KeyboardPress; static_assert(__builtin_offsetof(lc_type, scancode)==8, "Check KEYBOARD_PRESS_SCANCODE offset"); } }
namespace { namespace check_SEAT_NEXT_SHOP_KEY { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, next_shop_key)==286, "Check SEAT_NEXT_SHOP_KEY offset"); } }
namespace { namespace check_SEAT_REWARD_GENERATION { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, reward_generation)==280, "Check SEAT_REWARD_GENERATION offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_TEXT_INPUT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantTextInput)==918, "Check IM_GUI_IO_WANT_TEXT_INPUT offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_CAPTURE_KEYBOARD { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantCaptureKeyboard)==917, "Check IM_GUI_IO_WANT_CAPTURE_KEYBOARD offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_JOYSTICK_PRESS_S_ID { using lc_type=Joystick::JoystickPress; static_assert(__builtin_offsetof(lc_type, s_id)==0, "Check JOYSTICK_PRESS_S_ID offset"); } }
namespace { namespace check_SEAT_NEXT_REWARD_PAD { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, next_reward_pad)==288, "Check SEAT_NEXT_REWARD_PAD offset"); } }
namespace { namespace check_JOYSTICK_PRESS_INPUT { using lc_type=Joystick::JoystickPress; static_assert(__builtin_offsetof(lc_type, input)==4, "Check JOYSTICK_PRESS_INPUT offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_PLAYER_INPUT { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, player_input)==432, "Check JOYSTICK_STRUCT_PLAYER_INPUT offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_POS { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MousePos)==296, "Check IM_GUI_IO_MOUSE_POS offset"); } }
namespace { namespace check_IM_GUI_IO_DELTA_TIME { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DeltaTime)==16, "Check IM_GUI_IO_DELTA_TIME offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_WHEEL { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MouseWheel)==312, "Check IM_GUI_IO_MOUSE_WHEEL offset"); } }
namespace { namespace check_SEAT_DRAG_OFFSET { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, drag_offset)==248, "Check SEAT_DRAG_OFFSET offset"); } }
namespace { namespace check_SEAT_STICK_LATCHED { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, stick_latched)==260, "Check SEAT_STICK_LATCHED offset"); } }
namespace { namespace check_SEAT_OLD_DX { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, old_dx)==252, "Check SEAT_OLD_DX offset"); } }
namespace { namespace check_SEAT_OLD_DY { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, old_dy)==256, "Check SEAT_OLD_DY offset"); } }
namespace { namespace check_SEAT_NEXT_MOVE { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, next_move)==264, "Check SEAT_NEXT_MOVE offset"); } }
namespace { namespace check_SEAT_SELL_FLOOR_DOWN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, sell_floor_down)==276, "Check SEAT_SELL_FLOOR_DOWN offset"); } }
namespace { namespace check_SEAT_ACCEPT_DOWN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, accept_down)==272, "Check SEAT_ACCEPT_DOWN offset"); } }
namespace { namespace check_SEAT_BACK_DOWN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, back_down)==273, "Check SEAT_BACK_DOWN offset"); } }
namespace { namespace check_SEAT_PURCHASE_SERIAL { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, purchase_serial)==232, "Check SEAT_PURCHASE_SERIAL offset"); } }
namespace { namespace check_SEAT_PURCHASE_UNTIL { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, purchase_until)==224, "Check SEAT_PURCHASE_UNTIL offset"); } }
namespace { namespace check_SEAT_WALLET { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, wallet)==0, "Check SEAT_WALLET offset"); } }
namespace { namespace check_SEAT_PREVIOUS_MOUSE { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, previous_mouse)==292, "Check SEAT_PREVIOUS_MOUSE offset"); } }
namespace { namespace check_SEAT_HEAL_DOWN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, heal_down)==274, "Check SEAT_HEAL_DOWN offset"); } }
namespace { namespace check_SEAT_READY_DOWN { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, ready_down)==275, "Check SEAT_READY_DOWN offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<float, float>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<float, float>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const unsigned int, ProgressionUI::Seat>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_LEVEL_SHOWING_RESULTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, showing_results)==48, "Check LEVEL_SHOWING_RESULTS offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_SEAT_SHOPPING { using lc_type=ProgressionUI::Seat; static_assert(__builtin_offsetof(lc_type, shopping)==104, "Check SEAT_SHOPPING offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const unsigned int, ProgressionUI::Seat>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
static_assert(
    sizeof(ProgressionUI::Button)==184 &&
    __builtin_offsetof(ProgressionUI::Button,id)==0 &&
    std::is_same<decltype(ProgressionUI::Button::id),std::string>::value &&
    __builtin_offsetof(ProgressionUI::Button,title)==32 &&
    std::is_same<decltype(ProgressionUI::Button::title),std::string>::value &&
    __builtin_offsetof(ProgressionUI::Button,detail)==64 &&
    std::is_same<decltype(ProgressionUI::Button::detail),std::string>::value &&
    __builtin_offsetof(ProgressionUI::Button,badge)==96 &&
    std::is_same<decltype(ProgressionUI::Button::badge),std::string>::value, "Check ProgressionUI::Button destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Joystick::JoystickPress>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<std::pair<float, float>>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<ProgressionUI::Button>) == 24, "container ABI");
static_assert(sizeof(std::vector<ProgressionUI::Panel::Heading>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<float, float>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(const Json::Value *) == 8, "Element size for const Json::Value *");
using LcPair0 = std::pair<float, float>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==4, "pair construction layout");

#include "tree_node.h"
static_assert(sizeof(std::initializer_list<std::pair<int, const char *>>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::pair<int, const char *>)==16,"braced range stride");
static_assert(sizeof(ImVec2) == 8 && alignof(ImVec2) <= 16 &&
              std::is_trivially_copy_constructible<ImVec2>::value && std::is_trivially_destructible<ImVec2>::value);
static_assert(sizeof(ProgressionUI::Box) == 16 && alignof(ProgressionUI::Box) <= 16 &&
              std::is_trivially_copy_constructible<ProgressionUI::Box>::value && std::is_trivially_destructible<ProgressionUI::Box>::value);

static_assert(sizeof(ImVec2) == 8 && std::is_trivially_copyable<ImVec2>::value, "Rust value assignment");
static_assert(sizeof(ProgressionUI::Box) == 16 && std::is_trivially_copyable<ProgressionUI::Box>::value, "Rust value assignment");
static_assert(sizeof(std::array<float,2>)==8 && std::is_trivially_copyable<std::array<float,2>>::value, "Fixed assignment");

static_assert(sizeof(ProgressionUI::Panel)==232 && sizeof(ProgressionUI::Seat)==304 &&
    sizeof(ProgressionUI::Panel::Heading)==16 && offsetof(ProgressionUI::Seat,previous_mouse)==292);
static_assert(sizeof(TextureAssetRef)==16);
