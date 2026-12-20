// ABI storage, native library calls and class dispatch for Testing/test_bridge.
// Game logic lives in ../src/testing/test_bridge.rs.
#include "support.h"
#include "tree_node.h"
//-----------------------------------------------------------------------------
//           Name: test_bridge.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See test_bridge.h. Protocol, one JSON object per line:
//                 request  {"id": 7, "cmd": "state", ...arguments}
//                 response {"id": 7, "ok": true, ...data}
//                       or {"id": 7, "ok": false, "error": "..."}
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "test_bridge.h"
#include <Editors/entity_type.h>
#include <Editors/actors_editor.h>

#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Game/level.h>
#include <Objects/movementobject.h>
#include <Objects/riggedobject.h>
#include <Graphics/flares.h>
#include <Objects/itemobject.h>
#include <Online/char_snapshot.h>
#include <Online/online.h>
#include <Online/match_score.h>
#include <Online/waypoint_hud.h>
#if ENABLE_STEAMWORKS
#include <Steam/steamworks.h>
#include <Steam/steamworks_matchmaking.h>
#endif
#include <Online/clock_sync.h>
#include <Editors/map_editor.h>
#include <Objects/reflectioncaptureobject.h>
#include <Scripting/scriptparams.h>
#include <Scripting/angelscript/ascontext.h>
#include <Internal/config.h>
#include <Internal/crashreport.h>
#include <UserInput/input.h>
#include <Graphics/graphics.h>
#include <Graphics/shaders.h>
#include <Graphics/camera.h>
#include <Graphics/frame_timers.h>
#include <GUI/difficulty_hud.h>
#include <GUI/progression_ui.h>
#include <Online/friendly_progression.h>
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

// Deterministic encounter equipment plans. Apache-2.0.

#include <algorithm>
#include <cmath>
#include <cstdint>

namespace CampaignEquipment {
enum Region { Front = 1, Back = 2, Head = 4, LeftForearm = 8, RightForearm = 16,
              LeftShoulder = 32, RightShoulder = 64, LeftThigh = 128, RightThigh = 256 };
constexpr int kAllRegions = 511;
enum Weapon { Unarmed = 0, Dagger = 1, Sword = 3, Spear = 4 };
struct Plan { int armor_regions = 0; Weapon weapon = Unarmed; };
extern "C" uint32_t lich_loadout_Mix(uint32_t value);
extern "C" double lich_loadout_Roll(uint32_t seed, uint32_t stream);
// Cubic onset, followed by a logarithmically slowing approach to saturation.
extern "C" double lich_loadout_Ease(double amount, double delay, double softness);
extern "C" double lich_loadout_Intensity(double effective_pressure, float weighted_allies);
extern "C" double lich_loadout_ArmoredFraction(double intensity);
// Material ranks follow the same frozen encounter intensity as coverage. Use a
// separate deterministic draw per slot so mixed suits are possible.
extern "C" int lich_loadout_ArmorTier(uint32_t seed, unsigned slot, double intensity);
extern "C" double lich_loadout_ArmedFraction(double intensity);
// Attach matrices include inverse bind translation but no character scale.
// Retarget offsets around the reference bone anchor, not around model origin.
extern "C" float lich_loadout_RetargetAnchor(float position, float reference_bind, float reference_com, float reference_scale, float target_bind, float target_com, float target_scale, float target_model_scale);
extern "C" Plan lich_loadout_ForUnit(uint32_t seed, double intensity, bool armor, bool weapons, bool wolf);
extern "C" int lich_loadout_Pieces(int mask);
extern "C" uint32_t lich_loadout_ExtraSeed(uint32_t source, uint32_t hotspot, int goal, int slot);
extern "C" int lich_loadout_ArmedCount(int count, double intensity);
extern "C" Weapon lich_loadout_WaveWeapon(uint32_t base, int slot, int count, double intensity, bool wolf);
}  // namespace CampaignEquipment

#include <Asset/Asset/attachmentasset.h>
#include <Testing/sampler.h>
#include <Threading/job_system.h>
#include <Threading/sdl_wrapper.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Graphics/Vulkan/vk_nrd.h>
#include <Graphics/Vulkan/vk_rt.h>
#include <Graphics/raytrace.h>
#include <Graphics/Vulkan/vk_draw.h>
#include <Graphics/textures.h>
#include <Internal/timer.h>
#include <Logging/logdata.h>
#include <JSON/json.h>
#include <imgui_internal.h>

#include <SDL_net.h>

#include <chrono>
#include <algorithm>
#include <cmath>
#include <cstring>
#include <exception>
#include <map>
#include <stdexcept>

extern Timer game_timer;
extern Config config;

namespace {

#if SDL_VERSION_ATLEAST(2, 0, 14)
// SDL virtual devices live in this process only. They exercise the real input
// event/ownership path without sending input to the desktop or a user's game.
static_assert(sizeof(lc::TreeLayout<std::map<int, SDL_Joystick*>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, SDL_Joystick*>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<int, SDL_Joystick*>>::Value,second)==8, "Rust Tree entry");

#endif

// This machine's own character: the session's own player online (other
// players' characters are controlled too there), else the first avatar

}  // namespace

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, _SDL_Joystick *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const int, _SDL_Joystick *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_ENGINE_NUM_AVATARS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, num_avatars)==20568, "Check ENGINE_NUM_AVATARS offset"); } }
namespace { namespace check_ENGINE_AVATAR_IDS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, avatar_ids)==20584, "Check ENGINE_AVATAR_IDS offset"); } }
namespace { namespace check_TEST_BRIDGE_RUNNING { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, running_)==88, "Check TEST_BRIDGE_RUNNING offset"); } }
namespace { namespace check_TEST_BRIDGE_PORT { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, port_)==296, "Check TEST_BRIDGE_PORT offset"); } }
namespace { namespace check_TEST_BRIDGE_THREAD { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, thread_)==80, "Check TEST_BRIDGE_THREAD offset"); } }
namespace { namespace check_TEST_BRIDGE_LOCK { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, lock_)==96, "Check TEST_BRIDGE_LOCK offset"); } }
namespace { namespace check_TEST_BRIDGE_INCOMING { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, incoming_)==136, "Check TEST_BRIDGE_INCOMING offset"); } }
namespace { namespace check_TEST_BRIDGE_OUTGOING { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, outgoing_)==216, "Check TEST_BRIDGE_OUTGOING offset"); } }
namespace { namespace check_TEST_BRIDGE_LEVEL_MESSAGES { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, level_messages_)==0, "Check TEST_BRIDGE_LEVEL_MESSAGES offset"); } }
namespace { namespace check_TEST_BRIDGE_FRAME { using lc_type=TestBridge; static_assert(__builtin_offsetof(lc_type, frame_)==304, "Check TEST_BRIDGE_FRAME offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_TIMER_TIME_SCALE { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, time_scale)==4, "Check TIMER_TIME_SCALE offset"); } }
namespace { namespace check_ENGINE_CURRENT_MENU_PLAYER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_menu_player)==88, "Check ENGINE_CURRENT_MENU_PLAYER offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_ID { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavId)==7704, "Check IM_GUI_CONTEXT_NAV_ID offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_IO { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, IO)==8, "Check IM_GUI_CONTEXT_IO offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_DRAW_CURSOR { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MouseDrawCursor)==200, "Check IM_GUI_IO_MOUSE_DRAW_CURSOR offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_CAPTURE_MOUSE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantCaptureMouse)==916, "Check IM_GUI_IO_WANT_CAPTURE_MOUSE offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_WINDOW { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavWindow)==7696, "Check IM_GUI_CONTEXT_NAV_WINDOW offset"); } }
namespace { namespace check_IM_GUI_WINDOW_ID { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, ID)==8, "Check IM_GUI_WINDOW_ID offset"); } }
namespace { namespace check_IM_GUI_WINDOW_NAME { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, Name)==0, "Check IM_GUI_WINDOW_NAME offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_STATS_DRAWS { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, draws)==0, "Check STATS_DRAWS offset"); } }
namespace { namespace check_STATS_SKIPPED { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, skipped)==24, "Check STATS_SKIPPED offset"); } }
namespace { namespace check_STATS_PIPELINES { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, pipelines)==8, "Check STATS_PIPELINES offset"); } }
namespace { namespace check_STATS_PASSES { using lc_type=VkDraw::Stats; static_assert(__builtin_offsetof(lc_type, passes)==16, "Check STATS_PASSES offset"); } }
namespace { namespace check_ONLINE_NET_BYTES_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_bytes_out)==8, "Check ONLINE_NET_BYTES_OUT offset"); } }
namespace { namespace check_ONLINE_NET_BYTES_IN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_bytes_in)==16, "Check ONLINE_NET_BYTES_IN offset"); } }
namespace { namespace check_ONLINE_NET_MSGS_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_msgs_out)==24, "Check ONLINE_NET_MSGS_OUT offset"); } }
namespace { namespace check_ONLINE_NET_MSGS_IN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_msgs_in)==32, "Check ONLINE_NET_MSGS_IN offset"); } }
namespace { namespace check_ONLINE_NET_SIM_DROPPED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_dropped)==40, "Check ONLINE_NET_SIM_DROPPED offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_RECORDS_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_records_out)==2376, "Check ONLINE_SNAPSHOT_RECORDS_OUT offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_RECORDS_IN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_records_in)==2384, "Check ONLINE_SNAPSHOT_RECORDS_IN offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_BYTES_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_bytes_out)==2392, "Check ONLINE_SNAPSHOT_BYTES_OUT offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_IDLE_SKIPS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_idle_skips)==2200, "Check ONLINE_SNAPSHOT_IDLE_SKIPS offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_OUTGOING_MESSAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, outgoing_messages_lock)==560, "Check ONLINE_SESSION_OUTGOING_MESSAGES_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_OUTGOING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, outgoing_messages)==600, "Check ONLINE_SESSION_OUTGOING_MESSAGES offset"); } }
namespace { namespace check_ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, persistent_outgoing_messages)==624, "Check ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_BONES_CAPTURED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_bones_captured)==2552, "Check ONLINE_SNAPSHOT_BONES_CAPTURED offset"); } }
namespace { namespace check_ONLINE_HITS_REQUESTED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hits_requested)==2400, "Check ONLINE_HITS_REQUESTED offset"); } }
namespace { namespace check_ONLINE_HITS_RESOLVED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hits_resolved)==2408, "Check ONLINE_HITS_RESOLVED offset"); } }
namespace { namespace check_ONLINE_HITS_OUT_OF_RANGE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hits_out_of_range)==2416, "Check ONLINE_HITS_OUT_OF_RANGE offset"); } }
namespace { namespace check_ONLINE_HIT_RESULTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hit_results)==2424, "Check ONLINE_HIT_RESULTS offset"); } }
namespace { namespace check_ONLINE_STALE_HIT_RESULTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stale_hit_results)==5696, "Check ONLINE_STALE_HIT_RESULTS offset"); } }
namespace { namespace check_ONLINE_ITEM_UPDATES_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_updates_sent)==5632, "Check ONLINE_ITEM_UPDATES_SENT offset"); } }
namespace { namespace check_ONLINE_ITEM_UPDATES_IDLE_SKIPPED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_updates_idle_skipped)==5640, "Check ONLINE_ITEM_UPDATES_IDLE_SKIPPED offset"); } }
namespace { namespace check_ONLINE_TAKEOVERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, takeovers)==2432, "Check ONLINE_TAKEOVERS offset"); } }
namespace { namespace check_ONLINE_ITEM_LAUNCHES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_launches)==5728, "Check ONLINE_ITEM_LAUNCHES offset"); } }
namespace { namespace check_ONLINE_ITEM_HITS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_hits)==5736, "Check ONLINE_ITEM_HITS offset"); } }
namespace { namespace check_ONLINE_SOUNDS_FROM_CLIENTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, sounds_from_clients)==6440, "Check ONLINE_SOUNDS_FROM_CLIENTS offset"); } }
namespace { namespace check_ONLINE_OWNER_OVERRIDES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, owner_overrides)==2440, "Check ONLINE_OWNER_OVERRIDES offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_POSITIONS_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_positions_sent)==2560, "Check ONLINE_SNAPSHOT_POSITIONS_SENT offset"); } }
namespace { namespace check_ONLINE_NET_SIM_LATENCY_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_latency_ms)==48, "Check ONLINE_NET_SIM_LATENCY_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_JITTER_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_jitter_ms)==52, "Check ONLINE_NET_SIM_JITTER_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_LOSS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_loss)==56, "Check ONLINE_NET_SIM_LOSS offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_PEER_CURRENT_PING_DELTA { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, current_ping_delta)==68, "Check PEER_CURRENT_PING_DELTA offset"); } }
namespace { namespace check_CONNECTION_STATUS_USEC_QUEUE_TIME { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, usec_queue_time)==48, "Check CONNECTION_STATUS_USEC_QUEUE_TIME offset"); } }
namespace { namespace check_CONNECTION_STATUS_PENDING_RELIABLE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, pending_reliable)==36, "Check CONNECTION_STATUS_PENDING_RELIABLE offset"); } }
namespace { namespace check_CONNECTION_STATUS_PENDING_UNRELIABLE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, pending_unreliable)==32, "Check CONNECTION_STATUS_PENDING_UNRELIABLE offset"); } }
namespace { namespace check_CONNECTION_STATUS_SENT_UNACKED_RELIABLE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, sent_unacked_reliable)==40, "Check CONNECTION_STATUS_SENT_UNACKED_RELIABLE offset"); } }
namespace { namespace check_CONNECTION_STATUS_SEND_RATE_BYTES_PER_SECOND { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, send_rate_bytes_per_second)==28, "Check CONNECTION_STATUS_SEND_RATE_BYTES_PER_SECOND offset"); } }
namespace { namespace check_CONNECTION_STATUS_OUT_BYTES_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, out_bytes_per_sec)==16, "Check CONNECTION_STATUS_OUT_BYTES_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_IN_BYTES_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, in_bytes_per_sec)==24, "Check CONNECTION_STATUS_IN_BYTES_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_OUT_PACKETS_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, out_packets_per_sec)==12, "Check CONNECTION_STATUS_OUT_PACKETS_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_IN_PACKETS_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, in_packets_per_sec)==20, "Check CONNECTION_STATUS_IN_PACKETS_PER_SEC offset"); } }
namespace { namespace check_PEER_CLOCK { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, clock)==72, "Check PEER_CLOCK offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_REMOTE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, remote)==793, "Check MOVEMENT_OBJECT_REMOTE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NETWORK_PROXY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==1584, "Check MOVEMENT_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_RIGGED_OBJECT_SKELETON { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, skeleton_)==2744, "Check RIGGED_OBJECT_SKELETON offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_RIGGED_OBJECT_MORPH_TARGETS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, morph_targets)==6096, "Check RIGGED_OBJECT_MORPH_TARGETS offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_ATTACHED_ITEM_BONE_ID { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, bone_id)==152, "Check ATTACHED_ITEM_BONE_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_BONE_CONNECT_NUM_CONNECTIONS { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, num_connections)==4, "Check BONE_CONNECT_NUM_CONNECTIONS offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_BONE_CONNECT_REL_MAT { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, rel_mat)==8, "Check BONE_CONNECT_REL_MAT offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_transforms)==2472, "Check RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_ROTATION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_rotation)==40, "Check PHYSICS_BONE_INITIAL_ROTATION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ITEM_CONNECTIONS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, item_connections)==1176, "Check MOVEMENT_OBJECT_ITEM_CONNECTIONS offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_path)==856, "Check MOVEMENT_OBJECT_CHARACTER_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_PROFILE_OUTFIT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, profile_outfit)==2072, "Check MOVEMENT_OBJECT_PROFILE_OUTFIT offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_SKELETON_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_skeleton_id)==2388, "Check RIGGED_OBJECT_NETWORK_SKELETON_ID offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const char *, const char *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const char *, const char *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_BUFFER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_buffer)==1592, "Check MOVEMENT_OBJECT_NET_BUFFER offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_PLAYER_INPUT { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, player_input)==432, "Check JOYSTICK_STRUCT_PLAYER_INPUT offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_JOYSTICK { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, joystick)==40, "Check JOYSTICK_STRUCT_JOYSTICK offset"); } }
namespace { namespace check_JOYSTICK_LOOK_SENSITIVITY { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, look_sensitivity_)==200, "Check JOYSTICK_LOOK_SENSITIVITY offset"); } }
namespace { namespace check_LEVEL_AS_CONTEXTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, as_contexts_)==24, "Check LEVEL_AS_CONTEXTS offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CONTEXT_NAME { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, context_name)==4192, "Check HOOKED_AS_CONTEXT_CONTEXT_NAME offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_PATH { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, path)==84, "Check HOOKED_AS_CONTEXT_PATH offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CTX { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, ctx)==4224, "Check HOOKED_AS_CONTEXT_CTX offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_PLAYER_INPUT_REMOTE_CONTROLLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, remote_controlled)==1, "Check PLAYER_INPUT_REMOTE_CONTROLLED offset"); } }
namespace { namespace check_INJECTED_KEY_DEPTH { using lc_type=Input::InjectedKey; static_assert(__builtin_offsetof(lc_type, depth)==0, "Check INJECTED_KEY_DEPTH offset"); } }
namespace { namespace check_INJECTED_KEY_STEPS_LEFT { using lc_type=Input::InjectedKey; static_assert(__builtin_offsetof(lc_type, steps_left)==4, "Check INJECTED_KEY_STEPS_LEFT offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_dialog_is_finished)==85, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED offset"); } }
namespace { namespace check_ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, check_save_level_changes_last_result)==86, "Check ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT offset"); } }
namespace { namespace check_SNAPSHOT_WINDOW_S { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, window_s)==0, "Check SNAPSHOT_WINDOW_S offset"); } }
namespace { namespace check_SNAPSHOT_FRAMES { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frames)==8, "Check SNAPSHOT_FRAMES offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_MS { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_ms)==16, "Check SNAPSHOT_FRAME_MS offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_MS_MAX { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_ms_max)==24, "Check SNAPSHOT_FRAME_MS_MAX offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_MS_P99 { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_ms_p99)==32, "Check SNAPSHOT_FRAME_MS_P99 offset"); } }
namespace { namespace check_SNAPSHOT_WORKER_BUSY_MS { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, worker_busy_ms)==40, "Check SNAPSHOT_WORKER_BUSY_MS offset"); } }
namespace { namespace check_SNAPSHOT_FRAME_LIST { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, frame_list)==48, "Check SNAPSHOT_FRAME_LIST offset"); } }
namespace { namespace check_SNAPSHOT_ZONES { using lc_type=FrameTimers::Snapshot; static_assert(__builtin_offsetof(lc_type, zones)==72, "Check SNAPSHOT_ZONES offset"); } }
namespace { namespace check_ZONE_PATH { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, path)==0, "Check ZONE_PATH offset"); } }
namespace { namespace check_ZONE_DEPTH { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, depth)==32, "Check ZONE_DEPTH offset"); } }
namespace { namespace check_ZONE_GPU_MS { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, gpu_ms)==40, "Check ZONE_GPU_MS offset"); } }
namespace { namespace check_ZONE_CPU_MS { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, cpu_ms)==48, "Check ZONE_CPU_MS offset"); } }
namespace { namespace check_ZONE_CALLS { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, calls)==56, "Check ZONE_CALLS offset"); } }
namespace { namespace check_ZONE_CPU_ONLY { using lc_type=FrameTimers::Zone; static_assert(__builtin_offsetof(lc_type, cpu_only)==64, "Check ZONE_CPU_ONLY offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_)==49, "Check ENGINE_VIEW_OVERRIDE offset"); } }
namespace { namespace check_ENGINE_USER_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, user_paused)==48, "Check ENGINE_USER_PAUSED offset"); } }
namespace { namespace check_TIMER_RENDER_TIME_FROZEN { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, render_time_frozen)==48, "Check TIMER_RENDER_TIME_FROZEN offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_POS { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_pos_)==52, "Check ENGINE_VIEW_OVERRIDE_POS offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_TARGET { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_target_)==64, "Check ENGINE_VIEW_OVERRIDE_TARGET offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_FOV { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_fov_)==76, "Check ENGINE_VIEW_OVERRIDE_FOV offset"); } }
namespace { namespace check_ENGINE_VIEW_OVERRIDE_GUI { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, view_override_gui_)==80, "Check ENGINE_VIEW_OVERRIDE_GUI offset"); } }
namespace { namespace check_TIMER_FROZEN_RENDER_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, frozen_render_time)==52, "Check TIMER_FROZEN_RENDER_TIME offset"); } }
namespace { namespace check_TIMER_TIMESTEP_ERROR { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep_error)==12, "Check TIMER_TIMESTEP_ERROR offset"); } }
namespace { namespace check_SHADERS_COMPILE_FAILURES { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, compile_failures)==4200, "Check SHADERS_COMPILE_FAILURES offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_TO_PROCESS { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, to_process)==144, "Check LIGHT_PROBE_COLLECTION_TO_PROCESS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBES { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probes)==8, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBES offset"); } }
namespace { namespace check_LIGHT_PROBE_AMBIENT_CUBE_COLOR { using lc_type=LightProbe; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==20, "Check LIGHT_PROBE_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_DIGEST_NAME { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, name)==0, "Check DIGEST_NAME offset"); } }
namespace { namespace check_DIGEST_WIDTH { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, width)==32, "Check DIGEST_WIDTH offset"); } }
namespace { namespace check_DIGEST_HEIGHT { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, height)==36, "Check DIGEST_HEIGHT offset"); } }
namespace { namespace check_DIGEST_LAYERS { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, layers)==40, "Check DIGEST_LAYERS offset"); } }
namespace { namespace check_DIGEST_FORMAT { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, format)==44, "Check DIGEST_FORMAT offset"); } }
namespace { namespace check_DIGEST_HASH { using lc_type=Textures::Digest; static_assert(__builtin_offsetof(lc_type, hash)==48, "Check DIGEST_HASH offset"); } }
namespace { namespace check_STATS_IMAGES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, images)==0, "Check STATS_IMAGES offset"); } }
namespace { namespace check_STATS_IMAGE_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, image_bytes)==8, "Check STATS_IMAGE_BYTES offset"); } }
namespace { namespace check_STATS_BUFFERS { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, buffers)==16, "Check STATS_BUFFERS offset"); } }
namespace { namespace check_STATS_BUFFER_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, buffer_bytes)==24, "Check STATS_BUFFER_BYTES offset"); } }
namespace { namespace check_STATS_SAMPLERS { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, samplers)==32, "Check STATS_SAMPLERS offset"); } }
namespace { namespace check_STATS_STAGING_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, staging_bytes)==40, "Check STATS_STAGING_BYTES offset"); } }
namespace { namespace check_STATS_UPLOADS { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, uploads)==48, "Check STATS_UPLOADS offset"); } }
namespace { namespace check_STATS_UPLOAD_BYTES { using lc_type=vkgl::Stats; static_assert(__builtin_offsetof(lc_type, upload_bytes)==56, "Check STATS_UPLOAD_BYTES offset"); } }
namespace { namespace check_GRAPHICS_SDL_WINDOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, sdl_window_)==184, "Check GRAPHICS_SDL_WINDOW offset"); } }
namespace { namespace check_SDL_EVENT_TYPE { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SDL_EVENT_TYPE offset"); } }
namespace { namespace check_SDL_EVENT_MOTION { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, motion)==0, "Check SDL_EVENT_MOTION offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_WINDOW_ID { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, windowID)==8, "Check SDL_MOUSE_MOTION_EVENT_WINDOW_ID offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_X { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, x)==20, "Check SDL_MOUSE_MOTION_EVENT_X offset"); } }
namespace { namespace check_SDL_MOUSE_MOTION_EVENT_Y { using lc_type=SDL_MouseMotionEvent; static_assert(__builtin_offsetof(lc_type, y)==24, "Check SDL_MOUSE_MOTION_EVENT_Y offset"); } }
namespace { namespace check_SDL_EVENT_WHEEL { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, wheel)==0, "Check SDL_EVENT_WHEEL offset"); } }
namespace { namespace check_SDL_MOUSE_WHEEL_EVENT_WINDOW_ID { using lc_type=SDL_MouseWheelEvent; static_assert(__builtin_offsetof(lc_type, windowID)==8, "Check SDL_MOUSE_WHEEL_EVENT_WINDOW_ID offset"); } }
namespace { namespace check_SDL_MOUSE_WHEEL_EVENT_Y { using lc_type=SDL_MouseWheelEvent; static_assert(__builtin_offsetof(lc_type, y)==20, "Check SDL_MOUSE_WHEEL_EVENT_Y offset"); } }
namespace { namespace check_SDL_EVENT_BUTTON { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, button)==0, "Check SDL_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_WINDOW_ID { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, windowID)==8, "Check SDL_MOUSE_BUTTON_EVENT_WINDOW_ID offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_BUTTON { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, button)==16, "Check SDL_MOUSE_BUTTON_EVENT_BUTTON offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_STATE { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, state)==17, "Check SDL_MOUSE_BUTTON_EVENT_STATE offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_X { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, x)==20, "Check SDL_MOUSE_BUTTON_EVENT_X offset"); } }
namespace { namespace check_SDL_MOUSE_BUTTON_EVENT_Y { using lc_type=SDL_MouseButtonEvent; static_assert(__builtin_offsetof(lc_type, y)==24, "Check SDL_MOUSE_BUTTON_EVENT_Y offset"); } }
namespace { namespace check_SDL_EVENT_TEXT { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, text)==0, "Check SDL_EVENT_TEXT offset"); } }
namespace { namespace check_SDL_TEXT_INPUT_EVENT_WINDOW_ID { using lc_type=SDL_TextInputEvent; static_assert(__builtin_offsetof(lc_type, windowID)==8, "Check SDL_TEXT_INPUT_EVENT_WINDOW_ID offset"); } }
namespace { namespace check_SDL_TEXT_INPUT_EVENT_TEXT { using lc_type=SDL_TextInputEvent; static_assert(__builtin_offsetof(lc_type, text)==12, "Check SDL_TEXT_INPUT_EVENT_TEXT offset"); } }
namespace { namespace check_IM_RECT_MIN { using lc_type=ImRect; static_assert(__builtin_offsetof(lc_type, Min)==0, "Check IM_RECT_MIN offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_IM_RECT_MAX { using lc_type=ImRect; static_assert(__builtin_offsetof(lc_type, Max)==8, "Check IM_RECT_MAX offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_ACTIVE_ID { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, ActiveId)==7268, "Check IM_GUI_CONTEXT_ACTIVE_ID offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_HOVERED_ID { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, HoveredId)==7248, "Check IM_GUI_CONTEXT_HOVERED_ID offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_WINDOWING_TARGET { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavWindowingTarget)==7992, "Check IM_GUI_CONTEXT_NAV_WINDOWING_TARGET offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_TEXT_INPUT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantTextInput)==918, "Check IM_GUI_IO_WANT_TEXT_INPUT offset"); } }
namespace { namespace check_IM_GUI_WINDOW_NAV_RECT_REL { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, NavRectRel)==880, "Check IM_GUI_WINDOW_NAV_RECT_REL offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_LAYER { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavLayer)==7760, "Check IM_GUI_CONTEXT_NAV_LAYER offset"); } }
namespace { namespace check_IM_GUI_WINDOW_POS { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, Pos)==16, "Check IM_GUI_WINDOW_POS offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_WINDOWS { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, Windows)==7096, "Check IM_GUI_CONTEXT_WINDOWS offset"); } }
namespace { namespace check_IM_GUI_WINDOW_WAS_ACTIVE { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, WasActive)==143, "Check IM_GUI_WINDOW_WAS_ACTIVE offset"); } }
namespace { namespace check_IM_GUI_WINDOW_CLIP_RECT { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, ClipRect)==520, "Check IM_GUI_WINDOW_CLIP_RECT offset"); } }
namespace { namespace check_IM_GUI_WINDOW_SCROLL { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, Scroll)==92, "Check IM_GUI_WINDOW_SCROLL offset"); } }
namespace { namespace check_IM_GUI_WINDOW_SCROLL_MAX { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, ScrollMax)==100, "Check IM_GUI_WINDOW_SCROLL_MAX offset"); } }
namespace { namespace check_SDL_EVENT_KEY { using lc_type=SDL_Event; static_assert(__builtin_offsetof(lc_type, key)==0, "Check SDL_EVENT_KEY offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_WINDOW_ID { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, windowID)==8, "Check SDL_KEYBOARD_EVENT_WINDOW_ID offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_STATE { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, state)==12, "Check SDL_KEYBOARD_EVENT_STATE offset"); } }
namespace { namespace check_SDL_KEYBOARD_EVENT_KEYSYM { using lc_type=SDL_KeyboardEvent; static_assert(__builtin_offsetof(lc_type, keysym)==16, "Check SDL_KEYBOARD_EVENT_KEYSYM offset"); } }
namespace { namespace check_SDL_KEYSYM_SCANCODE { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, scancode)==0, "Check SDL_KEYSYM_SCANCODE offset"); } }
namespace { namespace check_SDL_KEYSYM_SYM { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, sym)==4, "Check SDL_KEYSYM_SYM offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT_PATH { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot_path)==256, "Check GRAPHICS_QUEUED_SCREENSHOT_PATH offset"); } }
namespace { namespace check_GRAPHICS_SCREENSHOT_MODE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screenshot_mode)==292, "Check GRAPHICS_SCREENSHOT_MODE offset"); } }
namespace { namespace check_GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, pre_screenshot_media_mode_state)==288, "Check GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE offset"); } }
namespace { namespace check_GRAPHICS_QUEUED_SCREENSHOT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, queued_screenshot)==248, "Check GRAPHICS_QUEUED_SCREENSHOT offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_SCENE_GRAPH_FLARES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, flares)==56, "Check SCENE_GRAPH_FLARES offset"); } }
namespace { namespace check_FLARES_FLARES { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flares)==8, "Check FLARES_FLARES offset"); } }
namespace { namespace check_FLARE_VISIBLE_MULT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, visible_mult)==96, "Check FLARE_VISIBLE_MULT offset"); } }
namespace { namespace check_FLARE_DISTANT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, distant)==56, "Check FLARE_DISTANT offset"); } }
namespace { namespace check_FLARE_VISIBLE { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, visible)==60, "Check FLARE_VISIBLE offset"); } }
namespace { namespace check_FLARE_POSITION { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, position)==24, "Check FLARE_POSITION offset"); } }
namespace { namespace check_ONLINE_TEST_NAN_STREAM_UNTIL_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, test_nan_stream_until_ms)==2112, "Check ONLINE_TEST_NAN_STREAM_UNTIL_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_CONN_LATENCY_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_conn_latency_ms)==60, "Check ONLINE_NET_SIM_CONN_LATENCY_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_CONN_JITTER_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_conn_jitter_ms)==1084, "Check ONLINE_NET_SIM_CONN_JITTER_MS offset"); } }
namespace { namespace check_RIGGED_OBJECT_STUCK_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, stuck_items)==2536, "Check RIGGED_OBJECT_STUCK_ITEMS offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, legacy_obj_id)==16, "Check ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_counter)==1200, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_STATIC_CHAR { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, static_char)==795, "Check MOVEMENT_OBJECT_STATIC_CHAR offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIM_CLIENT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, anim_client)==3104, "Check RIGGED_OBJECT_ANIM_CLIENT offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const int, Online::OwnerOverrideEntry>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_OWNER { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, owner)==0, "Check OWNER_OVERRIDE_ENTRY_OWNER offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_SINCE_MS { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, since_ms)==8, "Check OWNER_OVERRIDE_ENTRY_SINCE_MS offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_MAX_MS { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, max_ms)==16, "Check OWNER_OVERRIDE_ENTRY_MAX_MS offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_PROXY { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==2328, "Check RIGGED_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_SKELETON_PARENTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, parents)==88, "Check SKELETON_PARENTS offset"); } }
namespace { namespace check_SKELETON_POINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, points)==160, "Check SKELETON_POINTS offset"); } }
namespace { namespace check_RIG_LINKS { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, links)==0, "Check RIG_LINKS offset"); } }
namespace { namespace check_BONE_LINK_PARENT { using lc_type=CharSnapshot::BoneLink; static_assert(__builtin_offsetof(lc_type, parent)==0, "Check BONE_LINK_PARENT offset"); } }
namespace { namespace check_PHYSICS_BONE_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bullet_object)==8, "Check PHYSICS_BONE_BULLET_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_BONE_LINK_JOINT_IN_PARENT { using lc_type=CharSnapshot::BoneLink; static_assert(__builtin_offsetof(lc_type, joint_in_parent)==4, "Check BONE_LINK_JOINT_IN_PARENT offset"); } }
namespace { namespace check_BONE_LINK_JOINT_IN_CHILD { using lc_type=CharSnapshot::BoneLink; static_assert(__builtin_offsetof(lc_type, joint_in_child)==16, "Check BONE_LINK_JOINT_IN_CHILD offset"); } }
namespace { namespace check_PHYSICS_BONE_BONE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bone)==0, "Check PHYSICS_BONE_BONE offset"); } }
namespace { namespace check_SKELETON_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, bones)==184, "Check SKELETON_BONES offset"); } }
namespace { namespace check_BONE_POINTS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, points)==0, "Check BONE_POINTS offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_matrices)==2392, "Check RIGGED_OBJECT_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_display_bone_matrices)==2304, "Check RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_RIG { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_rig)==2336, "Check RIGGED_OBJECT_NETWORK_RIG offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_POSITION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_position)==28, "Check PHYSICS_BONE_INITIAL_POSITION offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_RIG_SCALE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_rig_scale)==2384, "Check RIGGED_OBJECT_NETWORK_RIG_SCALE offset"); } }
namespace { namespace check_ONLINE_BUILDERS_MAY_SAVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, builders_may_save)==5529, "Check ONLINE_BUILDERS_MAY_SAVE offset"); } }
namespace { namespace check_ONLINE_NAV_BUILDS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, nav_builds)==5540, "Check ONLINE_NAV_BUILDS offset"); } }
namespace { namespace check_ONLINE_NAV_BUILD_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, nav_build_ms)==5552, "Check ONLINE_NAV_BUILD_MS offset"); } }
namespace { namespace check_ONLINE_REFL_REFRESHES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_refreshes)==5544, "Check ONLINE_REFL_REFRESHES offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
namespace { namespace check_ONLINE_LEVEL_FILES_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_files_sent)==5532, "Check ONLINE_LEVEL_FILES_SENT offset"); } }
namespace { namespace check_ONLINE_LEVEL_FILES_RECEIVED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_files_received)==5536, "Check ONLINE_LEVEL_FILES_RECEIVED offset"); } }
namespace { namespace check_ONLINE_EVERYONE_BUILDS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, everyone_builds)==5530, "Check ONLINE_EVERYONE_BUILDS offset"); } }
namespace { namespace check_ONLINE_REFL_LAST_COUNT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_last_count)==5548, "Check ONLINE_REFL_LAST_COUNT offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_DIRTY { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, dirty)==648, "Check REFLECTION_CAPTURE_OBJECT_DIRTY offset"); } }
namespace { namespace check_ONLINE_CHAT_LOG { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, chat_log)==5560, "Check ONLINE_CHAT_LOG offset"); } }
namespace { namespace check_ONLINE_EDIT_SYNC { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_sync)==5008, "Check ONLINE_EDIT_SYNC offset"); } }
namespace { namespace check_EDIT_SYNC_BATCHES_SENT { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, batches_sent)==8, "Check EDIT_SYNC_BATCHES_SENT offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_EDIT_SYNC_SCANS { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, scans)==4, "Check EDIT_SYNC_SCANS offset"); } }
namespace { namespace check_EDIT_SYNC_BATCHES_APPLIED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, batches_applied)==12, "Check EDIT_SYNC_BATCHES_APPLIED offset"); } }
namespace { namespace check_EDIT_SYNC_REFUSED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, refused)==16, "Check EDIT_SYNC_REFUSED offset"); } }
namespace { namespace check_ONLINE_PRESENCE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, presence_)==5432, "Check ONLINE_PRESENCE offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const int, Online::Presence>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_PRESENCE_EDITING { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, editing)==12, "Check PRESENCE_EDITING offset"); } }
namespace { namespace check_PRESENCE_CAMERA { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, camera)==0, "Check PRESENCE_CAMERA offset"); } }
namespace { namespace check_PRESENCE_SELECTION { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, selection)==16, "Check PRESENCE_SELECTION offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const int, Online::Presence>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_ONLINE_CLAIMS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, claims_)==5480, "Check ONLINE_CLAIMS offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_ONLINE_TRACK_SAMPLES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, track_samples)==2568, "Check ONLINE_TRACK_SAMPLES offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<const int, std::vector<Online::TrackSample>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_TRACK_SAMPLE_CLOCK_MS { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, clock_ms)==0, "Check TRACK_SAMPLE_CLOCK_MS offset"); } }
namespace { namespace check_TRACK_SAMPLE_RENDER_SRC_MS { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, render_src_ms)==8, "Check TRACK_SAMPLE_RENDER_SRC_MS offset"); } }
namespace { namespace check_TRACK_SAMPLE_POSITION { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, position)==16, "Check TRACK_SAMPLE_POSITION offset"); } }
namespace { namespace check_TRACK_SAMPLE_BONES { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, bones)==28, "Check TRACK_SAMPLE_BONES offset"); } }
namespace { namespace check_PAIR_FIRST_7 { using lc_type=std::pair<const int, std::vector<Online::TrackSample>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_7 offset"); } }
namespace { namespace check_ENGINE_QUITTING { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, quitting_)==46, "Check ENGINE_QUITTING offset"); } }
static_assert(
    sizeof(Input::InjectedKey)==8 &&
    __builtin_offsetof(Input::InjectedKey,depth)==0 &&
    sizeof(decltype(Input::InjectedKey::depth))==4 &&
    __builtin_offsetof(Input::InjectedKey,steps_left)==4 &&
    sizeof(decltype(Input::InjectedKey::steps_left))==4, "Check injected_key defaults");
static_assert(
    sizeof(FrameTimers::Snapshot)==96 &&
    __builtin_offsetof(FrameTimers::Snapshot,frame_list)==48 &&
    std::is_trivially_destructible<decltype(FrameTimers::Snapshot::frame_list)::value_type>::value &&
    sizeof(decltype(FrameTimers::Snapshot::frame_list))==24 &&
    alignof(decltype(FrameTimers::Snapshot::frame_list)::value_type)<=alignof(long double) &&
    __builtin_offsetof(FrameTimers::Snapshot,zones)==72 &&
    std::is_same<decltype(FrameTimers::Snapshot::zones),std::vector<FrameTimers::Zone>>::value &&
    sizeof(FrameTimers::Zone)==72 &&
    __builtin_offsetof(FrameTimers::Zone,path)==0, "Check FrameTimers::Snapshot destruction");
static_assert(sizeof(AttachedEnvObject)==312, "Check AttachedEnvObject destruction");
static_assert(
    sizeof(Online::OwnerOverrideEntry)==32 &&
    __builtin_offsetof(Online::OwnerOverrideEntry,settled_ms)==24 &&
    sizeof(decltype(Online::OwnerOverrideEntry::settled_ms))==8, "Check owner_override_entry defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(Textures::Digest)==56, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<int, _SDL_Joystick *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, _SDL_Joystick *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<int, _SDL_Joystick *>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, Input::InjectedKey>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, Input::InjectedKey>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, Input::InjectedKey>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, Input::InjectedKey>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, Input::InjectedKey>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, Input::InjectedKey>>::Value,second)==32, "Rust Tree entry");

#include "hash_node.h"
static_assert(sizeof(std::vector<Online::TrackSample>)==24 && alignof(std::vector<Online::TrackSample>)==8,"Session record layout");
static_assert(sizeof(std::initializer_list<std::pair<const char *, const char *>>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::pair<const char *, const char *>)==16,"braced range stride");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(Input::InjectedKey) == 8 && std::is_trivially_copyable<Input::InjectedKey>::value, "Rust value assignment");
static_assert(sizeof(Online::OwnerOverrideEntry) == 32 && std::is_trivially_copyable<Online::OwnerOverrideEntry>::value, "Rust value assignment");
static_assert(sizeof(ImVec2)==8 && sizeof(ImRect)==16 &&
              __builtin_offsetof(ImGuiWindow, Pos)==16 && __builtin_offsetof(ImGuiWindow, Size)==24,
              "Rust ImGui window bounds");
static_assert(sizeof(ImVector<ImVec2>)==16 &&
              __builtin_offsetof(ImVector<ImVec2>, Size)==0 &&
              __builtin_offsetof(ImVector<ImVec2>, Capacity)==4 &&
              __builtin_offsetof(ImVector<ImVec2>, Data)==8 &&
              __builtin_offsetof(ImDrawList, _Path)==120 &&
              __builtin_offsetof(ImGuiTextFilter, Filters)==256 && sizeof(ImDrawCmd)==56,
              "Rust ImGui draw buffers");
