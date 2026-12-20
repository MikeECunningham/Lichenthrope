// ABI storage, native library calls and class dispatch for GUI/local_player_menus.
// Game logic lives in ../src/gui/local_player_menus.rs.
#include "support.h"
// Copyright 2026. Licensed under the Apache License, Version 2.0.
#include "local_player_menus.h"

#include <GUI/scriptable_ui.h>
#include <Editors/map_editor.h>
#include <Game/level.h>
#include <Graphics/camera.h>
#include <Graphics/local_viewport.h>
#include <Internal/filesystem.h>
#include <Main/engine.h>
#include <Objects/movementobject.h>
#include <Online/online.h>
#include <Online/online_utility.h>
#include <Logging/logdata.h>
#include <UserInput/input.h>

#include <algorithm>

struct LocalPlayerMenus::Menu {
    LocalPlayerMenus* manager;
    unsigned local_index;
    std::unique_ptr<ScriptableUI> ui;
    bool shortcut_pause = false;
};


namespace { namespace check_LOCAL_PLAYER_MENUS_ENGINE { using lc_type=LocalPlayerMenus; static_assert(__builtin_offsetof(lc_type, engine_)==0, "Check LOCAL_PLAYER_MENUS_ENGINE offset"); } }
namespace { namespace check_ENGINE_NUM_AVATARS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, num_avatars)==20568, "Check ENGINE_NUM_AVATARS offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_CONTEXT_INPUT_ID { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, input_id)==0, "Check CONTEXT_INPUT_ID offset"); } }
namespace { namespace check_CONTEXT_LOCAL_INDEX { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, local_index)==4, "Check CONTEXT_LOCAL_INDEX offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_CONTEXT_X { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, x)==8, "Check CONTEXT_X offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }
namespace { namespace check_CONTEXT_Y { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, y)==12, "Check CONTEXT_Y offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_CONTEXT_WIDTH { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, width)==16, "Check CONTEXT_WIDTH offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_CONTEXT_HEIGHT { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, height)==20, "Check CONTEXT_HEIGHT offset"); } }
namespace { namespace check_CONTEXT_MOUSE_ENABLED { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, mouse_enabled)==24, "Check CONTEXT_MOUSE_ENABLED offset"); } }
namespace { namespace check_LOCAL_PLAYER_MENUS_MENUS { using lc_type=LocalPlayerMenus; static_assert(__builtin_offsetof(lc_type, menus_)==8, "Check LOCAL_PLAYER_MENUS_MENUS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, std::unique_ptr<LocalPlayerMenus::Menu>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MENU_UI { using lc_type=LocalPlayerMenus::Menu; static_assert(__builtin_offsetof(lc_type, ui)==16, "Check MENU_UI offset"); } }
namespace { namespace check_LOCAL_PLAYER_MENUS_PENDING { using lc_type=LocalPlayerMenus; static_assert(__builtin_offsetof(lc_type, pending_)==56, "Check LOCAL_PLAYER_MENUS_PENDING offset"); } }
namespace { namespace check_MENU_MANAGER { using lc_type=LocalPlayerMenus::Menu; static_assert(__builtin_offsetof(lc_type, manager)==0, "Check MENU_MANAGER offset"); } }
namespace { namespace check_MENU_LOCAL_INDEX { using lc_type=LocalPlayerMenus::Menu; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check MENU_LOCAL_INDEX offset"); } }
namespace { namespace check_MENU_SHORTCUT_PAUSE { using lc_type=LocalPlayerMenus::Menu; static_assert(__builtin_offsetof(lc_type, shortcut_pause)==24, "Check MENU_SHORTCUT_PAUSE offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_ENGINE_GUI { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, gui)==320, "Check ENGINE_GUI offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_LOCAL_PLAYER_MENUS_LAST_PAUSE { using lc_type=LocalPlayerMenus; static_assert(__builtin_offsetof(lc_type, last_pause_)==80, "Check LOCAL_PLAYER_MENUS_LAST_PAUSE offset"); } }
namespace { namespace check_LOCAL_PLAYER_MENUS_RESUME_CHECKS { using lc_type=LocalPlayerMenus; static_assert(__builtin_offsetof(lc_type, resume_checks_)==88, "Check LOCAL_PLAYER_MENUS_RESUME_CHECKS offset"); } }
namespace { namespace check_LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS { using lc_type=LocalPlayerMenus; static_assert(__builtin_offsetof(lc_type, next_resume_check_ms_)==136, "Check LOCAL_PLAYER_MENUS_NEXT_RESUME_CHECK_MS offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, std::unique_ptr<LocalPlayerMenus::Menu>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned int, double>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<unsigned int, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<unsigned int, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_ENGINE_USER_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, user_paused)==48, "Check ENGINE_USER_PAUSED offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_ENGINE_MENU_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, menu_paused)==81, "Check ENGINE_MENU_PAUSED offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const unsigned int, double>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_STATIC_CHAR { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, static_char)==795, "Check MOVEMENT_OBJECT_STATIC_CHAR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATED { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animated)==5896, "Check RIGGED_OBJECT_ANIMATED offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIM_CLIENT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, anim_client)==3104, "Check RIGGED_OBJECT_ANIM_CLIENT offset"); } }
namespace { namespace check_AS_CONTEXT_CTX { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, ctx)==32, "Check AS_CONTEXT_CTX offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NETWORK_PROXY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==1584, "Check MOVEMENT_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_REMOTE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, remote)==793, "Check MOVEMENT_OBJECT_REMOTE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_period)==1204, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_counter)==1200, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER offset"); } }
namespace { namespace check_ENGINE_CURRENT_MENU_PLAYER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_menu_player)==88, "Check ENGINE_CURRENT_MENU_PLAYER offset"); } }
namespace { namespace check_SCRIPTABLE_UI_AS_CONTEXT { using lc_type=ScriptableUI; static_assert(__builtin_offsetof(lc_type, as_context)==88, "Check SCRIPTABLE_UI_AS_CONTEXT offset"); } }
static_assert(
    sizeof(PlayerMenuUI::Context)==28 &&
    __builtin_offsetof(PlayerMenuUI::Context,width)==16 &&
    sizeof(decltype(PlayerMenuUI::Context::width))==4 &&
    __builtin_offsetof(PlayerMenuUI::Context,height)==20 &&
    sizeof(decltype(PlayerMenuUI::Context::height))==4, "Check context defaults");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<std::pair<unsigned int, std::string>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
using LcPair0 = std::pair<unsigned int, std::string>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==8, "pair construction layout");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<unsigned int, double>>::Node)==48 && sizeof(lc::TreeLayout<std::map<unsigned int, double>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, double>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<LocalPlayerMenus::Menu>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<ScriptableUI>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(LocalPlayerMenus::Menu) == 32 &&
              __builtin_offsetof(LocalPlayerMenus::Menu, ui) == 16, "Menu owner changed");
static_assert(sizeof(LocalPlayerMenus::Menu)==32, "Player menu storage");

static_assert(sizeof(LocalPlayerMenus)==144 && sizeof(LocalPlayerMenus::Menu)==32);
