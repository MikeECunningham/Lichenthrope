// ABI storage, native library calls and class dispatch for Online/online.
// Game logic lives in ../src/online/online.rs.
#include "support.h"
extern "C" void* lich_online_online_rust_checkpoint_party();
//-----------------------------------------------------------------------------
//           Name: online.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#include <Online/match_score.h>
#include <Online/player_sight.h>
#include <Online/pvp_rules.h>
#include <Online/local_profiles.h>
#include <Online/host_directory.h>
#include <thread>
#include <chrono>
#include "online.h"
#include <Online/friendly_progression.h>
#include <Online/session_saves.h>
#include <Online/session_mods.h>
#include <Scripting/angelscript/ascontext.h>
#include <algorithm>

#include <Game/level.h>
#include <Game/connection_closed_reason.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Steam/steamworks.h>
#include <Steam/steamworks_util.h>

#include <Objects/object.h>
#include <Objects/envobject.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Objects/envobjectattach.h>
#include <Objects/riggedobject.h>
#include <Objects/cameraobject.h>
#include <Objects/hotspot.h>

#include <Editors/map_editor.h>
#include <Editors/actors_editor.h>

#include <Online/online_file_transfer_handler.h>
#include <Online/online_utility.h>
#include <Online/package_header.h>
#include <Online/network_scheduling.h>
#include <unordered_set>

#include <Compat/compat.h>
#include <Compat/time.h>

#include <Graphics/pxdebugdraw.h>
#include <Internal/filesystem.h>
#include <Compat/fileio.h>
#include <XML/level_loader.h>
#include <fstream>
#include <iomanip>
#include <sstream>
#include <iterator>
#include <cctype>
#include <Objects/reflectioncaptureobject.h>
#include <Editors/map_editor.h>
#include <Game/level.h>
#include <Graphics/graphics.h>
#include <Main/scenegraph.h>
#include <Internal/config.h>
#include <Internal/modloading.h>
#include <Game/scriptablecampaign.h>
#include <Physics/bulletworld.h>
#include <BulletCollision/NarrowPhaseCollision/btRaycastCallback.h>

#include <Logging/logdata.h>

#if ENABLE_STEAMWORKS
#include <isteamnetworkingutils.h>
#include <isteamfriends.h>
#endif

#include <zstd.h>

#include <limits>

extern Timer game_timer;

// The binary uses the Rust table in online/message/handler/codec.rs.
// Check each declaration here, without emitting a second copy of the table.
namespace {
static_assert(sizeof(OnlineMessageRef)==4 && offsetof(Peer,conn_id)==1, "online message ABI");
static_assert(OnlineMessageHandler::COUNT == 64, "wire message count");
template<class M> constexpr bool packet_abi(size_t bytes,size_t align) {
   return sizeof(M)==bytes && alignof(M)==align
       && std::is_same<decltype(&M::Construct),void*(*)(void*)>::value
       && std::is_same<decltype(&M::Destroy),void(*)(void*)>::value
       && std::is_same<decltype(&M::Serialize),binn*(*)(void*)>::value
       && std::is_same<decltype(&M::Deserialize),void(*)(void*,binn*)>::value
       && std::is_same<decltype(&M::Execute),void(*)(const OnlineMessageRef&,void*,PeerID)>::value;
}
static_assert(packet_abi<OnlineMessages::TestMessage>(40, 8), "packet 0");
static_assert(packet_abi<OnlineMessages::AudioPlayGroupPriorityMessage>(56, 8), "packet 1");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundLoopMessage>(48, 8), "packet 2");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundGroupGainMessage>(56, 8), "packet 3");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundLocationMessage>(56, 8), "packet 4");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundMessage>(40, 8), "packet 5");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundLoopAtLocationMessage>(56, 8), "packet 6");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundGroupRelativeMessage>(40, 8), "packet 7");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundGroupMessage>(56, 8), "packet 8");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundGroupVoiceMessage>(48, 8), "packet 9");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundImpactItemMessage>(40, 4), "packet 10");
static_assert(packet_abi<OnlineMessages::AudioPlaySoundGroupRelativeGainMessage>(48, 8), "packet 11");
static_assert(packet_abi<OnlineMessages::WhooshSoundMessage>(16, 4), "packet 12");
static_assert(packet_abi<OnlineMessages::ChatEntryMessage>(40, 8), "packet 13");
static_assert(packet_abi<OnlineMessages::SetObjectEnabledMessage>(16, 4), "packet 14");
static_assert(packet_abi<OnlineMessages::PlayerInputMessage>(24, 4), "packet 15");
static_assert(packet_abi<OnlineMessages::AttachToMessage>(368, 8), "packet 16");
static_assert(packet_abi<OnlineMessages::CameraTransformMessage>(72, 4), "packet 17");
static_assert(packet_abi<OnlineMessages::CharacterSnapshots>(32, 8), "packet 18");
static_assert(packet_abi<OnlineMessages::PCSBuildVersionRequestMessage>(8, 4), "packet 19");
static_assert(packet_abi<OnlineMessages::PCSBuildVersionMessage>(48, 8), "packet 20");
static_assert(packet_abi<OnlineMessages::PCSLoadingCompletedMessage>(40, 8), "packet 21");
static_assert(packet_abi<OnlineMessages::PCSSessionParametersMessage>(64, 8), "packet 22");
static_assert(packet_abi<OnlineMessages::PCSClientParametersMessage>(160, 8), "packet 23");
static_assert(packet_abi<OnlineMessages::PCSAssignPlayerID>(12, 4), "packet 24");
static_assert(packet_abi<OnlineMessages::PCSFileTransferMetadataMessage>(80, 8), "packet 25");
static_assert(packet_abi<OnlineMessages::SetPlayerState>(80, 8), "packet 26");
static_assert(packet_abi<OnlineMessages::RemovePlayerState>(12, 4), "packet 27");
static_assert(packet_abi<OnlineMessages::SPStringMessage>(120, 8), "packet 28");
static_assert(packet_abi<OnlineMessages::SPUnionMessage>(96, 8), "packet 29");
static_assert(packet_abi<OnlineMessages::SPRemoveMessage>(48, 8), "packet 30");
static_assert(packet_abi<OnlineMessages::SPRenameMessage>(80, 8), "packet 31");
static_assert(packet_abi<OnlineMessages::MorphTargetUpdate>(148, 4), "packet 32");
static_assert(packet_abi<OnlineMessages::ItemUpdate>(80, 4), "packet 33");
static_assert(packet_abi<OnlineMessages::EnvObjectUpdate>(80, 4), "packet 34");
static_assert(packet_abi<OnlineMessages::CutLine>(120, 8), "packet 35");
static_assert(packet_abi<OnlineMessages::AngelscriptData>(48, 8), "packet 36");
static_assert(packet_abi<OnlineMessages::AngelscriptObjectData>(40, 8), "packet 37");
static_assert(packet_abi<OnlineMessages::MaterialSoundEvent>(64, 8), "packet 38");
static_assert(packet_abi<OnlineMessages::HostSessionFlag>(16, 4), "packet 39");
static_assert(packet_abi<OnlineMessages::TimedSlowMotion>(20, 4), "packet 40");
static_assert(packet_abi<OnlineMessages::CreateEntity>(64, 8), "packet 41");
static_assert(packet_abi<OnlineMessages::RemoveObject>(16, 4), "packet 42");
static_assert(packet_abi<OnlineMessages::SetAvatarPalette>(28, 4), "packet 43");
static_assert(packet_abi<OnlineMessages::SendLevelMessage>(40, 8), "packet 44");
static_assert(packet_abi<OnlineMessages::EditorTransformChange>(52, 4), "packet 45");
static_assert(packet_abi<OnlineMessages::Ping>(24, 8), "packet 46");
static_assert(packet_abi<OnlineMessages::Pong>(32, 8), "packet 47");
static_assert(packet_abi<OnlineMessages::HitRequest>(120, 8), "packet 48");
static_assert(packet_abi<OnlineMessages::HitResult>(56, 8), "packet 49");
static_assert(packet_abi<OnlineMessages::OwnerOverride>(28, 4), "packet 50");
static_assert(packet_abi<OnlineMessages::ItemLaunch>(80, 4), "packet 51");
static_assert(packet_abi<OnlineMessages::ItemHit>(184, 8), "packet 52");
static_assert(packet_abi<OnlineMessages::ItemDrop>(16, 4), "packet 53");
static_assert(packet_abi<OnlineMessages::AvatarCharacter>(48, 8), "packet 54");
static_assert(packet_abi<OnlineMessages::ItemUnstick>(16, 4), "packet 55");
static_assert(packet_abi<OnlineMessages::ScriptMessage>(80, 8), "packet 56");
static_assert(packet_abi<OnlineMessages::EditBatch>(48, 8), "packet 57");
static_assert(packet_abi<OnlineMessages::BuildStateMessage>(56, 8), "packet 58");
static_assert(packet_abi<OnlineMessages::BuilderPresence>(56, 8), "packet 59");
static_assert(packet_abi<OnlineMessages::BuildRequest>(12, 4), "packet 60");
static_assert(packet_abi<OnlineMessages::LevelFileChunk>(80, 8), "packet 61");
static_assert(packet_abi<OnlineMessages::LobbyControl>(40, 8), "packet 62");
static_assert(packet_abi<OnlineMessages::CampaignScale>(40, 4), "packet 63");
}

// Adapted from Overgrowth Online, Source/Online/online.cpp.
// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
struct CheckpointPlan;
struct CheckpointPlayer {
    ObjectID id;
    vec3 position, facing;
    float scale;
    bool main_team, bot, avatar, awake;
};
struct CheckpointBody {
    ObjectID id;
    vec3 position;
    float scale;
};
struct CheckpointPlacement {
    ObjectID member, anchor;
    vec3 position, facing;
};
struct CheckpointScene {
    Online* online;
    SceneGraph* graph;
    bool (*safe)(Online*, const vec3&, const vec3&, int, vec3&, ObjectID);
    bool (*blocked)(SceneGraph*, const vec3&, const vec3&);
};
static_assert(sizeof(vec3) == 3 * sizeof(float) && sizeof(CheckpointPlayer) == 36 &&
              sizeof(CheckpointBody) == 20 && sizeof(CheckpointPlacement) == 32, "regroup ABI changed");
}  // namespace

extern "C" {
    CheckpointPlan* lich_regroup_new();
    void lich_regroup_reset(CheckpointPlan*, bool);
    bool lich_regroup_pending(const CheckpointPlan*);
    void lich_regroup_begin(CheckpointPlan*, ObjectID, const CheckpointPlayer*, size_t);
    bool lich_regroup_due(CheckpointPlan*, double, bool, SceneGraph*, bool (*)(SceneGraph*, ObjectID));
    size_t lich_regroup_plan(CheckpointPlan*, const CheckpointScene&, const CheckpointPlayer*, size_t,
                             const CheckpointBody*, size_t, CheckpointPlacement*);
}

// Online::Instance() is the engine singleton. Keep the Rust allocation beside
// it without changing Online's class layout in any other translation unit.
static CheckpointPlan* CheckpointParty() {return reinterpret_cast<CheckpointPlan *>(lich_online_online_rust_checkpoint_party());}

static bool AvatarUp(SceneGraph*, ObjectID);

// Overgrowth Online: what arrives from another machine is finite, or it is
// dropped (a NaN there must not reach the physics here)

// Logging takes these integral constants by reference, requiring storage.


// Client side sending camera info to host

// Source/Online/online.cpp. Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
namespace {
static_assert(sizeof(KeyState)==12 && offsetof(KeyState,depth)==8 &&
              sizeof(OnlineMessageType)==2 && sizeof(NetConnectionID)==1 &&
              sizeof(OnlineMessageCategory)==4 && OnlineMessageHandler::COUNT<=128,
              "Check transport.rs ABI");

}

// What only the host sends: the world, the session, the players' states

// Overgrowth Online: ownership streaming. Every machine captures the characters
// it simulates (30 Hz) and sends them: a client to the host; the host to every
// client, along with the players' characters it relays. The rate per receiver
// falls with the distance to that receiver's character; a record that did not
// change (a still character, a settled ragdoll) goes out once a second.
// Source/Online/online.cpp, Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
namespace {
static_assert(sizeof(Online::StreamSent)==40 && offsetof(Online::StreamSent,vitals_ms)==32);
static_assert(sizeof(CharSnapshot::Morph)==12 && sizeof(CommonObjectID)==4 && sizeof(PlayerID)==4);
extern "C" {
    bool lich_item_due(const float*, const float*, double);
}
}  // namespace

namespace {
enum class LichImpact : int { Miss, Reach, BlockOnly };
enum class LichGrab : int { Denied, Allowed, CheckSight };
static_assert(CharSnapshot::Buffer::kMaxExtrapolateMs == 100., "Review owner pose expiry");
extern "C" {
    double lich_hit_wait(bool, uint32_t, double);
    bool lich_hit_validate(const vec3*, const vec3*, float*, float*);
    LichImpact lich_hit_resolve(const vec3*, const vec3*, float, bool, uint32_t, uint32_t, uint32_t);
    bool lich_hit_answer(uint32_t, uint32_t, uint32_t);
    LichGrab lich_remote_grab(const vec3*, bool, float, bool, int);
    bool lich_handoff_due(double*, double, double, double, bool, bool, int, int, const vec3*);
}
}  // namespace

// Source/Online/online.cpp. Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
static_assert(CharSnapshot::kContentOffset == 8, "Review character stream hash");

// Overgrowth Online, Phase 4: a message about a character goes to the machine
// that runs it. A client sends to the host; the host forwards what it doesn't
// run to that player's connection. (Inside message handling the peers lock
// is already held.)

// Host, inside message handling (peers lock held): pass a client's message on
// to every other client
// ---- Overgrowth Online: building a level together (edit_sync.h) -------------------------------

// A build session: builders may use the editor; the game runs on (realtime). Its end closes the
// guests' editors (Engine: MayUseEditor)

// Freeze time: the session paused for everyone (builders' editors work on)

// F1 in a session: the editor opens or closes here only (the game runs on). A guest's refused F1
// says why

namespace {

}  // namespace

// ---- Building together: saving, chat lines, the navmesh, reflection captures ------------------

// The chat line once a player's edits pause (3 s), or every 15 s while it keeps editing

// Going to Play: the AI walks the navmesh, and only the host runs the AI. Rebuilt when anything
// changed since it was built, for levels that have one (or make one when loading)

// ---- Level files from the host ----------------------------------------------------------------

static const size_t kLevelFileMaxBytes = 64u << 20;  // (as written; the biggest stock level is ~3 MB)
static const size_t kLevelChunkBytes = 256u << 10;

// ---- Overgrowth Online: the script API (see online.h) ----------------------------------------

// The host about a guest's message: its channel and size, and at most 240 a second from one guest

namespace {

}  // namespace

// A script of ours hit a character another machine runs: ask its owner, and
// give the attack the usual guess meanwhile (aschar.as values: _miss 0,
// _hit 2, _block_impact 3). The reach the defender checks against is ours.

// We run the defender: decide the hit on its own state, as its player saw it

// Every 10 s: how each connection does (a drop shows what led to it)

// Held hits whose attacker we now show landing them (main thread, LateUpdate)

// We run the attacker: act on the defender's answer (a block or dodge staggers us)

// ---- temporary ownership (throws, chokes, drags) ----------------------------------

// Take a character another machine runs, for a throw, choke or drag that
// starts now on ours. True if we run it now (or always did).

// Ours to hand back: when the grabbed one is free and settled, or the time is up

// ---- thrown weapons ---------------------------------------------------------------

// Client, end of the step: the throw's velocity and spin are set by now

// Host: our thrown item hit a character. Everyone sticks it in; its owner takes the hit.

// Host: the character's machine lets go of an item someone else got first

// A weapon came out of a character here (a script's UnStickItem)

// An item another machine has in a hand or the air, still stuck in a body here
// (its unstick message is on the way): out, quietly

/// Queue termination of a connection

/// Close a connection right away, possibly unsafe to call from anywhere

/// Hosts will add their name here, clients will have their name added by the host later

// "#<id>" tokens: our ids to the host's (to_common) or the host's to ours

// A standing character's position over its ground (aschar.as: legs and char sphere)

// A point in a hotspot's box (its local -2..2 on each axis; Hotspot::UpdateCollisionShape)

// A fall death checkpoint kills only once the level's progress has reached it (its
// level script acts on the message only then). Before, its box is air over the climb:
// Sky Ark's checkpoint 7 box holds checkpoints 0-4, and every spot there was refused

// A center hit can be the lip of a cliff, a sloping bevel or even a rail.
// Check the leg collider's footprint, including the diagonals. PvP also needs
// room for the first step in any direction after control returns to the player.

// Every quarter second: where each player's character stands safely

// A spot for player number `index` beside the character `anchor_id` (where it
// is, else where it last stood safely), and the way it faces

// ---- Your online character -----------------------------------------------------

// ---- Co-op rules (story campaigns) -------------------------------------------

// Host, from the level's "coop_checkpoint" message (Level::Message): everyone
// who is down gets up beside the one who reached the checkpoint (else the
// host, else another human up), on safe ground. Surviving AI cannot rescue a
// human-team wipe; downed bots are revived beside the same human anchors.

// Every machine, every frame. The authored story actor keeps its scripted
// choreography. Extra humans, including later joins, wait outside that scene.

// Every machine, once a frame after the game updates: while our own character
// is down and another player's is up, the camera looks at theirs. The
// character script still turns it (mouse look); only its centre moves, set
// twice so the smoothing goes from our last centre to this one

// Client: "ohg revive <common id> x y z"; runs in LateUpdate

// Our player's character (by the player states: a teammate dragging it runs it for now)

// Host: a player's character up at `pos` (facing `facing`, if any) on the
// machine whose player it is (online arenas: round starts; co-op revives)

// Client: a level script's request to the host ("ohr ...")

// Overgrowth Online (host, Steam): friends reach us through Steam (P2P), the
// lobby carries the invite and "Join Game"; open from the level's start, so
// friends can join without one (Join a friend)

// Overgrowth Online (host, Steam): what friends see in Join a friend: the
// campaign and level, the player count, our mods (they must match)

// Overgrowth Online: Join a friend works (Steam runs, we are signed in)

// Overgrowth Online: Join a friend (see SteamworksMatchmaking::FriendGames)

// Overgrowth Online: the server browser (public games of Overgrowth Online)

// Main thread only (LateUpdate): CloseConnectionImmediate removes the player's
// character from the scene (scripts, GL resources). It used to run on the
// network thread, which crashed the host when a player dropped.

namespace { namespace check_ONLINE_MESSAGE_REF_MESSAGE_ID { using lc_type=OnlineMessageRef; static_assert(__builtin_offsetof(lc_type, message_id)==0, "Check ONLINE_MESSAGE_REF_MESSAGE_ID offset"); } }
namespace { namespace check_ONLINE_NET { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net)==2744, "Check ONLINE_NET offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_ONLINE_TO_OBJECT_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, to_object_id)==3904, "Check ONLINE_TO_OBJECT_ID offset"); } }
namespace { namespace check_ONLINE_TO_COMMON_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, to_common_id)==3960, "Check ONLINE_TO_COMMON_ID offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_ONLINE_COOP_CUTSCENE_PLAYERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_cutscene_players)==6072, "Check ONLINE_COOP_CUTSCENE_PLAYERS offset"); } }
namespace { namespace check_ONLINE_COOP_HIDDEN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_hidden)==6048, "Check ONLINE_COOP_HIDDEN offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_ID { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CHECKPOINT_PLAYER_ID offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_POSITION { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, position)==4, "Check CHECKPOINT_PLAYER_POSITION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_FACING { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, facing)==16, "Check CHECKPOINT_PLAYER_FACING offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_SCALE { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, scale)==28, "Check CHECKPOINT_PLAYER_SCALE offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_MAIN_TEAM { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, main_team)==32, "Check CHECKPOINT_PLAYER_MAIN_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_BOT { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, bot)==33, "Check CHECKPOINT_PLAYER_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_AVATAR { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, avatar)==34, "Check CHECKPOINT_PLAYER_AVATAR offset"); } }
namespace { namespace check_CHECKPOINT_PLAYER_AWAKE { using lc_type=CheckpointPlayer; static_assert(__builtin_offsetof(lc_type, awake)==35, "Check CHECKPOINT_PLAYER_AWAKE offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_ONLINE_COOP_CUTSCENE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_cutscene)==6041, "Check ONLINE_COOP_CUTSCENE offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_CHECKPOINT_BODY_ID { using lc_type=CheckpointBody; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CHECKPOINT_BODY_ID offset"); } }
namespace { namespace check_CHECKPOINT_BODY_POSITION { using lc_type=CheckpointBody; static_assert(__builtin_offsetof(lc_type, position)==4, "Check CHECKPOINT_BODY_POSITION offset"); } }
namespace { namespace check_CHECKPOINT_BODY_SCALE { using lc_type=CheckpointBody; static_assert(__builtin_offsetof(lc_type, scale)==16, "Check CHECKPOINT_BODY_SCALE offset"); } }
namespace { namespace check_CHECKPOINT_SCENE_ONLINE { using lc_type=CheckpointScene; static_assert(__builtin_offsetof(lc_type, online)==0, "Check CHECKPOINT_SCENE_ONLINE offset"); } }
namespace { namespace check_CHECKPOINT_SCENE_GRAPH { using lc_type=CheckpointScene; static_assert(__builtin_offsetof(lc_type, graph)==8, "Check CHECKPOINT_SCENE_GRAPH offset"); } }
namespace { namespace check_CHECKPOINT_SCENE_SAFE { using lc_type=CheckpointScene; static_assert(__builtin_offsetof(lc_type, safe)==16, "Check CHECKPOINT_SCENE_SAFE offset"); } }
namespace { namespace check_CHECKPOINT_SCENE_BLOCKED { using lc_type=CheckpointScene; static_assert(__builtin_offsetof(lc_type, blocked)==24, "Check CHECKPOINT_SCENE_BLOCKED offset"); } }
namespace { namespace check_CHECKPOINT_PLACEMENT_MEMBER { using lc_type=CheckpointPlacement; static_assert(__builtin_offsetof(lc_type, member)==0, "Check CHECKPOINT_PLACEMENT_MEMBER offset"); } }
namespace { namespace check_CHECKPOINT_PLACEMENT_POSITION { using lc_type=CheckpointPlacement; static_assert(__builtin_offsetof(lc_type, position)==8, "Check CHECKPOINT_PLACEMENT_POSITION offset"); } }
namespace { namespace check_CHECKPOINT_PLACEMENT_FACING { using lc_type=CheckpointPlacement; static_assert(__builtin_offsetof(lc_type, facing)==20, "Check CHECKPOINT_PLACEMENT_FACING offset"); } }
namespace { namespace check_CHECKPOINT_PLACEMENT_ANCHOR { using lc_type=CheckpointPlacement; static_assert(__builtin_offsetof(lc_type, anchor)==4, "Check CHECKPOINT_PLACEMENT_ANCHOR offset"); } }
namespace { namespace check_ONLINE_PROGRESSION_EQUIPMENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, progression_equipment)==5928, "Check ONLINE_PROGRESSION_EQUIPMENT offset"); } }
namespace { namespace check_ONLINE_COOP_RESTART_AVATAR { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_restart_avatar)==5960, "Check ONLINE_COOP_RESTART_AVATAR offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_MAIN_AVATAR_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_main_avatar_id_)==6584, "Check ONLINE_CAMPAIGN_MAIN_AVATAR_ID offset"); } }
namespace { namespace check_ONLINE_HELD_HITS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, held_hits)==6448, "Check ONLINE_HELD_HITS offset"); } }
namespace { namespace check_ONLINE_PENDING_REVIVES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_revives)==6376, "Check ONLINE_PENDING_REVIVES offset"); } }
namespace { namespace check_ONLINE_PENDING_AVATAR_CHARACTERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_avatar_characters)==6480, "Check ONLINE_PENDING_AVATAR_CHARACTERS offset"); } }
namespace { namespace check_ONLINE_PENDING_UNSTICKS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_unsticks)==5768, "Check ONLINE_PENDING_UNSTICKS offset"); } }
namespace { namespace check_ONLINE_PENDING_DROP_ORDERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_drop_orders)==5744, "Check ONLINE_PENDING_DROP_ORDERS offset"); } }
namespace { namespace check_ONLINE_PENDING_ITEM_LAUNCHES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_item_launches)==5704, "Check ONLINE_PENDING_ITEM_LAUNCHES offset"); } }
namespace { namespace check_ONLINE_OWNER_OVERRIDES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, owner_overrides)==2440, "Check ONLINE_OWNER_OVERRIDES offset"); } }
namespace { namespace check_ONLINE_HANDED_BACK_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, handed_back_ms)==2496, "Check ONLINE_HANDED_BACK_MS offset"); } }
namespace { namespace check_ONLINE_STREAM_LATEST { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_latest)==2208, "Check ONLINE_STREAM_LATEST offset"); } }
namespace { namespace check_ONLINE_STREAM_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_sent)==2264, "Check ONLINE_STREAM_SENT offset"); } }
namespace { namespace check_ONLINE_STREAM_OWNED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_owned)==2312, "Check ONLINE_STREAM_OWNED offset"); } }
namespace { namespace check_ONLINE_STREAM_NEXT_CAPTURE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_next_capture_ms)==2368, "Check ONLINE_STREAM_NEXT_CAPTURE_MS offset"); } }
namespace { namespace check_ONLINE_ITEM_STREAM_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_stream_sent)==5584, "Check ONLINE_ITEM_STREAM_SENT offset"); } }
namespace { namespace check_ONLINE_PENDING_HIT_REQUESTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_hit_requests)==5648, "Check ONLINE_PENDING_HIT_REQUESTS offset"); } }
namespace { namespace check_ONLINE_LAST_SAFE_GROUND { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_safe_ground)==6184, "Check ONLINE_LAST_SAFE_GROUND offset"); } }
namespace { namespace check_ONLINE_COOP_LOST_SINCE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_lost_since_ms)==6032, "Check ONLINE_COOP_LOST_SINCE_MS offset"); } }
namespace { namespace check_ONLINE_CLIENT_PLAYER_KEY_STATES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, client_player_key_states_)==4216, "Check ONLINE_CLIENT_PLAYER_KEY_STATES offset"); } }
namespace { namespace check_ONLINE_OWN_CHARACTER_APPLIED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, own_character_applied)==6504, "Check ONLINE_OWN_CHARACTER_APPLIED offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_INPUTS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_inputs)==504, "Check ONLINE_SESSION_PLAYER_INPUTS offset"); } }
namespace { namespace check_ONLINE_SESSION_FREE_AVATARS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, free_avatars)==792, "Check ONLINE_SESSION_FREE_AVATARS offset"); } }
namespace { namespace check_ONLINE_SESSION_TAKEN_AVATARS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, taken_avatars)==816, "Check ONLINE_SESSION_TAKEN_AVATARS offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_ONLINE_LOADING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, loading)==4036, "Check ONLINE_LOADING offset"); } }
namespace { namespace check_ONLINE_LOBBY_WAITING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_waiting_)==6576, "Check ONLINE_LOBBY_WAITING offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::pair<unsigned char, int>, Online::StreamSent>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<unsigned char, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_OBJECT_ONLINE_LOCAL { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, online_local)==229, "Check OBJECT_ONLINE_LOCAL offset"); } }
namespace { namespace check_ONLINE_MODE_TEAMS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_teams_)==6760, "Check ONLINE_MODE_TEAMS offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_id)==2696, "Check ONLINE_CAMPAIGN_ID offset"); } }
namespace { namespace check_ONLINE_LOBBY_START_PENDING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_start_pending_)==6588, "Check ONLINE_LOBBY_START_PENDING offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
namespace { namespace check_ONLINE_REMOTE_CUTSCENE_ACTIVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, remote_cutscene_active_)==6040, "Check ONLINE_REMOTE_CUTSCENE_ACTIVE offset"); } }
namespace { namespace check_ONLINE_SESSION_OUTGOING_MESSAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, outgoing_messages_lock)==560, "Check ONLINE_SESSION_OUTGOING_MESSAGES_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, persistent_outgoing_messages)==624, "Check ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES offset"); } }
namespace { namespace check_ONLINE_MESSAGE_BASE_CAT { using lc_type=OnlineMessageBase; static_assert(__builtin_offsetof(lc_type, cat)==4, "Check ONLINE_MESSAGE_BASE_CAT offset"); } }
namespace { namespace check_ONLINE_SESSION_CONNECTED_PEERS_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, connected_peers_lock)==168, "Check ONLINE_SESSION_CONNECTED_PEERS_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_CLIENT_CONNECTION_MANAGER { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, client_connection_manager)==232, "Check ONLINE_SESSION_CLIENT_CONNECTION_MANAGER offset"); } }
namespace { namespace check_ONLINE_COMPRESSION_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, compression_level)==0, "Check ONLINE_COMPRESSION_LEVEL offset"); } }
namespace { namespace check_ONLINE_ATTACH_AVATAR_CAMERA { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, attach_avatar_camera)==4016, "Check ONLINE_ATTACH_AVATAR_CAMERA offset"); } }
namespace { namespace check_ONLINE_INITIAL_TS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, initial_ts)==4024, "Check ONLINE_INITIAL_TS offset"); } }
namespace { namespace check_ONLINE_NEXT_AVAILABLE_STATE_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, next_available_state_id)==4032, "Check ONLINE_NEXT_AVAILABLE_STATE_ID offset"); } }
namespace { namespace check_ONLINE_NEXT_FREE_PEER_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, next_free_peer_id)==4037, "Check ONLINE_NEXT_FREE_PEER_ID offset"); } }
namespace { namespace check_ONLINE_ZSTD_C_CONTEXT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, zstdCContext)==4152, "Check ONLINE_ZSTD_C_CONTEXT offset"); } }
namespace { namespace check_ONLINE_ZSTD_D_CONTEXT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, zstdDContext)==4160, "Check ONLINE_ZSTD_D_CONTEXT offset"); } }
namespace { namespace check_ONLINE_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode)==4017, "Check ONLINE_MODE offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_LABELED_COLOR_CHANNEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, channel)==44, "Check LABELED_COLOR_CHANNEL offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, default_hot_join_characte_path)==4120, "Check ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_ONLINE_LOBBY_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_mode_)==6824, "Check ONLINE_LOBBY_MODE offset"); } }
namespace { namespace check_ONLINE_LOBBY_CAMPAIGN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_campaign_)==6856, "Check ONLINE_LOBBY_CAMPAIGN offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const unsigned int, MovementObject *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const unsigned int, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const unsigned int, MovementObject *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_ONLINE_NO_DATA_INTERPSTEP_OVERRIDE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, no_data_interpstep_override)==4104, "Check ONLINE_NO_DATA_INTERPSTEP_OVERRIDE offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_ONLINE_SESSION_HOST_SUPPORTS_COMPACT_CAMERA { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, host_supports_compact_camera)==992, "Check ONLINE_SESSION_HOST_SUPPORTS_COMPACT_CAMERA offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_ONLINE_SESSION_BINDING_ID_MAP { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, binding_id_map_)==896, "Check ONLINE_SESSION_BINDING_ID_MAP offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const std::string, unsigned char>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_KEY_STATE_DEPTH { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check KEY_STATE_DEPTH offset"); } }
namespace { namespace check_KEY_STATE_DEPTH_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth_count)==4, "Check KEY_STATE_DEPTH_COUNT offset"); } }
namespace { namespace check_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const std::string, unsigned char>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_ONLINE_SOCKET_THREAD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, socket_thread)==3840, "Check ONLINE_SOCKET_THREAD offset"); } }
namespace { namespace check_ONLINE_SENT_ROLE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, sent_role)==4272, "Check ONLINE_SENT_ROLE offset"); } }
namespace { namespace check_ONLINE_LAST_ROLE_MESSAGE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_role_message_ms)==4264, "Check ONLINE_LAST_ROLE_MESSAGE_MS offset"); } }
namespace { namespace check_TIMER_WALL_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, wall_time)==20, "Check TIMER_WALL_TIME offset"); } }
namespace { namespace check_ONLINE_SESSION_LAST_PING_TIME { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, last_ping_time)==996, "Check ONLINE_SESSION_LAST_PING_TIME offset"); } }
namespace { namespace check_ONLINE_SESSION_PING_COUNTER { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, ping_counter)==1000, "Check ONLINE_SESSION_PING_COUNTER offset"); } }
namespace { namespace check_ONLINE_SESSION_LAST_PING_ID { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, last_ping_id)==1004, "Check ONLINE_SESSION_LAST_PING_ID offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ONLINE_LAST_LINK_LOG_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_link_log_ms)==6472, "Check ONLINE_LAST_LINK_LOG_MS offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<int, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<int, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_ONLINE_SESSION_CONNECTED_PEERS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, connected_peers)==208, "Check ONLINE_SESSION_CONNECTED_PEERS offset"); } }
namespace { namespace check_ONLINE_SESSION_HOST_SESSION_FLAGS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, host_session_flags)==840, "Check ONLINE_SESSION_HOST_SESSION_FLAGS offset"); } }
namespace { namespace check_PEER_HOST_SESSION_FLAGS { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, host_session_flags)==16, "Check PEER_HOST_SESSION_FLAGS offset"); } }
namespace { namespace check_PAIR_FIRST_7 { using lc_type=std::pair<const OnlineFlags, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_7 offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<const OnlineFlags, bool>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_MORPHS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_morphs)==768, "Check RIGGED_OBJECT_NETWORK_MORPHS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_ONLINE_PRELOADED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, preloaded_level)==2656, "Check ONLINE_PRELOADED_LEVEL offset"); } }
namespace { namespace check_ONLINE_PRELOAD_LOADED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, preload_loaded)==2688, "Check ONLINE_PRELOAD_LOADED offset"); } }
namespace { namespace check_ONLINE_LOCAL_ONLY_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, local_only_session_)==6579, "Check ONLINE_LOCAL_ONLY_SESSION offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_MAIN_PLAYER_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_main_player_id_)==6580, "Check ONLINE_CAMPAIGN_MAIN_PLAYER_ID offset"); } }
namespace { namespace check_ONLINE_SESSION_INCOMING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, incoming_messages)==688, "Check ONLINE_SESSION_INCOMING_MESSAGES offset"); } }
namespace { namespace check_ONLINE_SESSION_OUTGOING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, outgoing_messages)==600, "Check ONLINE_SESSION_OUTGOING_MESSAGES offset"); } }
namespace { namespace check_ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, peer_queued_level_updates)==8, "Check ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES offset"); } }
namespace { namespace check_ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, peer_queued_sync_updates)==88, "Check ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES offset"); } }
namespace { namespace check_ANGEL_SCRIPT_UPDATE_STATE { using lc_type=AngelScriptUpdate; static_assert(__builtin_offsetof(lc_type, state)==0, "Check ANGEL_SCRIPT_UPDATE_STATE offset"); } }
namespace { namespace check_ANGEL_SCRIPT_UPDATE_DATA { using lc_type=AngelScriptUpdate; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ANGEL_SCRIPT_UPDATE_DATA offset"); } }
namespace { namespace check_ONLINE_SESSION_STATE_PACKAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, state_packages_lock)==288, "Check ONLINE_SESSION_STATE_PACKAGES_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_STATE_PACKAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, state_packages)==328, "Check ONLINE_SESSION_STATE_PACKAGES offset"); } }
namespace { namespace check_ONLINE_STATES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, states)==3848, "Check ONLINE_STATES offset"); } }
namespace { namespace check_ONLINE_TICK_PERIOD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, tick_period)==4040, "Check ONLINE_TICK_PERIOD offset"); } }
namespace { namespace check_ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_migration_transport_lost_)==6599, "Check ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST offset"); } }
namespace { namespace check_ONLINE_LOCAL_LOBBY_PROFILES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, local_lobby_profiles_)==6552, "Check ONLINE_LOCAL_LOBBY_PROFILES offset"); } }
namespace { namespace check_LOCAL_LOBBY_PROFILE_NAME { using lc_type=Online::LocalLobbyProfile; static_assert(__builtin_offsetof(lc_type, name)==0, "Check LOCAL_LOBBY_PROFILE_NAME offset"); } }
namespace { namespace check_ONLINE_LOBBY_SLOTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_slots_)==6936, "Check ONLINE_LOBBY_SLOTS offset"); } }
namespace { namespace check_ONLINE_LOBBY_AI_STYLE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_ai_style_)==6592, "Check ONLINE_LOBBY_AI_STYLE offset"); } }
namespace { namespace check_ONLINE_LOBBY_AUTO_ADMISSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_auto_admission_)==6984, "Check ONLINE_LOBBY_AUTO_ADMISSION offset"); } }
namespace { namespace check_ONLINE_LOBBY_ALLOW_LATECOMERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_allow_latecomers_)==6985, "Check ONLINE_LOBBY_ALLOW_LATECOMERS offset"); } }
namespace { namespace check_ONLINE_LOBBY_HONOUR_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_honour_mode_)==6596, "Check ONLINE_LOBBY_HONOUR_MODE offset"); } }
namespace { namespace check_ONLINE_SESSION_LOCAL_PLAYER_ID { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, local_player_id)==0, "Check ONLINE_SESSION_LOCAL_PLAYER_ID offset"); } }
namespace { namespace check_ONLINE_NEXT_LOCAL_PLAYER_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, next_local_player_id_)==6928, "Check ONLINE_NEXT_LOCAL_PLAYER_ID offset"); } }
namespace { namespace check_ENGINE_MENU_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, menu_paused)==81, "Check ENGINE_MENU_PAUSED offset"); } }
namespace { namespace check_ONLINE_LISTEN_SOCKETS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, listen_sockets)==4048, "Check ONLINE_LISTEN_SOCKETS offset"); } }
namespace { namespace check_ONLINE_SINGLE_PLAYER_RUN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, single_player_run_)==6578, "Check ONLINE_SINGLE_PLAYER_RUN offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_ONLINE_DIRECT_LOOKUP { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, direct_lookup_)==6256, "Check ONLINE_DIRECT_LOOKUP offset"); } }
namespace { namespace check_ONLINE_DIRECT_ADDRESS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, direct_address_)==6272, "Check ONLINE_DIRECT_ADDRESS offset"); } }
namespace { namespace check_ONLINE_DIRECT_CANDIDATES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, direct_candidates_)==6304, "Check ONLINE_DIRECT_CANDIDATES offset"); } }
namespace { namespace check_ONLINE_DIRECT_ALTERNATIVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, direct_alternative_)==6328, "Check ONLINE_DIRECT_ALTERNATIVE offset"); } }
namespace { namespace check_ONLINE_RETRY_DIRECT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, retry_direct_)==6329, "Check ONLINE_RETRY_DIRECT offset"); } }
namespace { namespace check_ONLINE_REMOTE_LOBBY_SAVE_SLOT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, remote_lobby_save_slot_)==6924, "Check ONLINE_REMOTE_LOBBY_SAVE_SLOT offset"); } }
namespace { namespace check_ONLINE_NET_SIM_QUEUE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_queue)==6992, "Check ONLINE_NET_SIM_QUEUE offset"); } }
namespace { namespace check_ONLINE_HAS_PENDING_CONNECTION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, has_pending_connection)==6249, "Check ONLINE_HAS_PENDING_CONNECTION offset"); } }
namespace { namespace check_ONLINE_PENDING_CONNECTION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_connection)==6248, "Check ONLINE_PENDING_CONNECTION offset"); } }
namespace { namespace check_ONLINE_P2P_SOCKETS_ACTIVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, p2p_sockets_active)==4044, "Check ONLINE_P2P_SOCKETS_ACTIVE offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_PAIR_SECOND_11 { using lc_type=std::pair<const int, Online::OwnerOverrideEntry>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_11 offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_OWNER { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, owner)==0, "Check OWNER_OVERRIDE_ENTRY_OWNER offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_ONLINE_BUILD_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, build_session_)==4808, "Check ONLINE_BUILD_SESSION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NETWORK_PROXY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==1584, "Check MOVEMENT_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_PAIR_SECOND_12 { using lc_type=std::pair<const int, Online::StreamOwned>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_12 offset"); } }
namespace { namespace check_STREAM_OWNED_HAS_LAST { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, has_last)==224, "Check STREAM_OWNED_HAS_LAST offset"); } }
namespace { namespace check_FRAME_SRC_MS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, src_ms)==4, "Check FRAME_SRC_MS offset"); } }
namespace { namespace check_ONLINE_TEST_NAN_STREAM_UNTIL_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, test_nan_stream_until_ms)==2112, "Check ONLINE_TEST_NAN_STREAM_UNTIL_MS offset"); } }
namespace { namespace check_FRAME_POSITION { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, position)==12, "Check FRAME_POSITION offset"); } }
namespace { namespace check_STREAM_OWNED_SENT_MORPHS { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, sent_morphs)==8, "Check STREAM_OWNED_SENT_MORPHS offset"); } }
namespace { namespace check_FRAME_MORPHS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, morphs)==80, "Check FRAME_MORPHS offset"); } }
namespace { namespace check_STREAM_OWNED_CAPTURES { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, captures)==0, "Check STREAM_OWNED_CAPTURES offset"); } }
namespace { namespace check_STREAM_OWNED_LAST_SENT { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, last_sent)==32, "Check STREAM_OWNED_LAST_SENT offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_IDLE_SKIPS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_idle_skips)==2200, "Check ONLINE_SNAPSHOT_IDLE_SKIPS offset"); } }
namespace { namespace check_STREAM_OWNED_IDLE { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, idle)==312, "Check STREAM_OWNED_IDLE offset"); } }
namespace { namespace check_FRAME_RESUMED { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, resumed)==104, "Check FRAME_RESUMED offset"); } }
namespace { namespace check_FRAME_HAS_MORPHS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, has_morphs)==72, "Check FRAME_HAS_MORPHS offset"); } }
namespace { namespace check_FRAME_VITALS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, vitals)==108, "Check FRAME_VITALS offset"); } }
namespace { namespace check_STREAM_OWNED_LAST_VITALS { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, last_vitals)==228, "Check STREAM_OWNED_LAST_VITALS offset"); } }
namespace { namespace check_STREAM_OWNED_VITALS_VERSION { using lc_type=Online::StreamOwned; static_assert(__builtin_offsetof(lc_type, vitals_version)==308, "Check STREAM_OWNED_VITALS_VERSION offset"); } }
namespace { namespace check_STREAM_RECORD_BYTES { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, bytes)==0, "Check STREAM_RECORD_BYTES offset"); } }
namespace { namespace check_STREAM_RECORD_LITE { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, lite)==24, "Check STREAM_RECORD_LITE offset"); } }
namespace { namespace check_VITALS_VALID { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, valid)==0, "Check VITALS_VALID offset"); } }
namespace { namespace check_STREAM_RECORD_VITALS_VERSION { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, vitals_version)==80, "Check STREAM_RECORD_VITALS_VERSION offset"); } }
namespace { namespace check_VITALS_TARGET_ID { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, target_id)==28, "Check VITALS_TARGET_ID offset"); } }
namespace { namespace check_STREAM_RECORD_TARGET { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, target)==84, "Check STREAM_RECORD_TARGET offset"); } }
namespace { namespace check_VITALS_ATTACKED_BY { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, attacked_by)==48, "Check VITALS_ATTACKED_BY offset"); } }
namespace { namespace check_STREAM_RECORD_ATTACKER { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, attacker)==88, "Check STREAM_RECORD_ATTACKER offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_POSITIONS_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_positions_sent)==2560, "Check ONLINE_SNAPSHOT_POSITIONS_SENT offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_BONES_CAPTURED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_bones_captured)==2552, "Check ONLINE_SNAPSHOT_BONES_CAPTURED offset"); } }
namespace { namespace check_FRAME_BONES { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, bones)==48, "Check FRAME_BONES offset"); } }
namespace { namespace check_STREAM_RECORD_SRC_MS { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, src_ms)==48, "Check STREAM_RECORD_SRC_MS offset"); } }
namespace { namespace check_STREAM_RECORD_HASH { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, hash)==56, "Check STREAM_RECORD_HASH offset"); } }
namespace { namespace check_STREAM_RECORD_POSITION { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, position)==64, "Check STREAM_RECORD_POSITION offset"); } }
namespace { namespace check_STREAM_RECORD_OWNER { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, owner)==76, "Check STREAM_RECORD_OWNER offset"); } }
namespace { namespace check_STREAM_RECORD_PLAYER { using lc_type=Online::StreamRecord; static_assert(__builtin_offsetof(lc_type, player)==92, "Check STREAM_RECORD_PLAYER offset"); } }
namespace { namespace check_PAIR_SECOND_13 { using lc_type=std::pair<const int, Online::StreamRecord>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_13 offset"); } }
namespace { namespace check_PAIR_FIRST_8 { using lc_type=std::pair<const int, Online::StreamRecord>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_8 offset"); } }
namespace { namespace check_PLAYER_STATE_CAMERA_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, camera_id)==68, "Check PLAYER_STATE_CAMERA_ID offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_BYTES_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_bytes_out)==2392, "Check ONLINE_SNAPSHOT_BYTES_OUT offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_RECORDS_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_records_out)==2376, "Check ONLINE_SNAPSHOT_RECORDS_OUT offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_SKELETON_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_skeleton_id)==2388, "Check RIGGED_OBJECT_NETWORK_SKELETON_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_SLOTS_SRC_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_slots_src_ms)==2164, "Check MOVEMENT_OBJECT_NET_SLOTS_SRC_MS offset"); } }
namespace { namespace check_RIG_LINKS { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, links)==0, "Check RIG_LINKS offset"); } }
namespace { namespace check_RIG_ORDER { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, order)==24, "Check RIG_ORDER offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_OTHER_SKELETON { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_other_skeleton)==2128, "Check ONLINE_SNAPSHOT_OTHER_SKELETON offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_NON_FINITE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_non_finite)==2120, "Check ONLINE_SNAPSHOT_NON_FINITE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_BUFFER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_buffer)==1592, "Check MOVEMENT_OBJECT_NET_BUFFER offset"); } }
namespace { namespace check_FRAME_ID { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, id)==0, "Check FRAME_ID offset"); } }
namespace { namespace check_ONLINE_SNAPSHOT_RECORDS_IN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, snapshot_records_in)==2384, "Check ONLINE_SNAPSHOT_RECORDS_IN offset"); } }
namespace { namespace check_MORPH_INDEX { using lc_type=CharSnapshot::Morph; static_assert(__builtin_offsetof(lc_type, index)==0, "Check MORPH_INDEX offset"); } }
namespace { namespace check_RIGGED_OBJECT_MORPH_TARGETS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, morph_targets)==6096, "Check RIGGED_OBJECT_MORPH_TARGETS offset"); } }
namespace { namespace check_MORPH_TARGET_NAME { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, name)==0, "Check MORPH_TARGET_NAME offset"); } }
namespace { namespace check_RIGGED_OBJECT_INCOMING_NETWORK_MORPHS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, incoming_network_morphs)==792, "Check RIGGED_OBJECT_INCOMING_NETWORK_MORPHS offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_NAME { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, name)==16, "Check MORPH_TARGET_STATE_STORAGE_NAME offset"); } }
namespace { namespace check_MORPH_DISP_WEIGHT { using lc_type=CharSnapshot::Morph; static_assert(__builtin_offsetof(lc_type, disp_weight)==4, "Check MORPH_DISP_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, disp_weight)==0, "Check MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT offset"); } }
namespace { namespace check_MORPH_MOD_WEIGHT { using lc_type=CharSnapshot::Morph; static_assert(__builtin_offsetof(lc_type, mod_weight)==8, "Check MORPH_MOD_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, mod_weight)==4, "Check MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_DIRTY { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, dirty)==8, "Check MORPH_TARGET_STATE_STORAGE_DIRTY offset"); } }
namespace { namespace check_ONLINE_BUILDERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, builders_)==4488, "Check ONLINE_BUILDERS offset"); } }
namespace { namespace check_ONLINE_BUILD_STATE_DIRTY { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, build_state_dirty_)==4512, "Check ONLINE_BUILD_STATE_DIRTY offset"); } }
namespace { namespace check_ONLINE_MENU_PAUSERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, menu_pausers_)==4432, "Check ONLINE_MENU_PAUSERS offset"); } }
namespace { namespace check_ONLINE_TIME_FROZEN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, time_frozen_)==4480, "Check ONLINE_TIME_FROZEN offset"); } }
namespace { namespace check_ONLINE_REBASELINE_AT_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, rebaseline_at_ms_)==4744, "Check ONLINE_REBASELINE_AT_MS offset"); } }
namespace { namespace check_LEVEL_NAV_MESH_PARAMETERS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, nav_mesh_parameters_)==52, "Check LEVEL_NAV_MESH_PARAMETERS offset"); } }
namespace { namespace check_NAV_MESH_PARAMETERS_GENERATE { using lc_type=NavMeshParameters; static_assert(__builtin_offsetof(lc_type, generate)==0, "Check NAV_MESH_PARAMETERS_GENERATE offset"); } }
namespace { namespace check_ONLINE_EDIT_SYNC { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_sync)==5008, "Check ONLINE_EDIT_SYNC offset"); } }
namespace { namespace check_EDIT_SYNC_BATCHES_SENT { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, batches_sent)==8, "Check EDIT_SYNC_BATCHES_SENT offset"); } }
namespace { namespace check_EDIT_SYNC_BATCHES_APPLIED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, batches_applied)==12, "Check EDIT_SYNC_BATCHES_APPLIED offset"); } }
namespace { namespace check_ONLINE_NAV_MARK { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, nav_mark_)==4708, "Check ONLINE_NAV_MARK offset"); } }
namespace { namespace check_ONLINE_LAST_HINT_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_hint_ms_)==4816, "Check ONLINE_LAST_HINT_MS offset"); } }
namespace { namespace check_ONLINE_BUILD_STATE_SEEN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, build_state_seen_)==4809, "Check ONLINE_BUILD_STATE_SEEN offset"); } }
namespace { namespace check_ONLINE_GUEST_SAVED_AGO { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, guest_saved_ago_)==4632, "Check ONLINE_GUEST_SAVED_AGO offset"); } }
namespace { namespace check_ONLINE_GUEST_AUTOSAVED_AGO { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, guest_autosaved_ago_)==4636, "Check ONLINE_GUEST_AUTOSAVED_AGO offset"); } }
namespace { namespace check_ONLINE_GUEST_UNSAVED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, guest_unsaved_)==4640, "Check ONLINE_GUEST_UNSAVED offset"); } }
namespace { namespace check_ONLINE_GUEST_SAVE_STATE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, guest_save_state_ms_)==4648, "Check ONLINE_GUEST_SAVE_STATE_MS offset"); } }
namespace { namespace check_ONLINE_PRESENCE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, presence_)==5432, "Check ONLINE_PRESENCE offset"); } }
namespace { namespace check_PRESENCE_CAMERA { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, camera)==0, "Check PRESENCE_CAMERA offset"); } }
namespace { namespace check_PRESENCE_EDITING { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, editing)==12, "Check PRESENCE_EDITING offset"); } }
namespace { namespace check_PRESENCE_SELECTION { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, selection)==16, "Check PRESENCE_SELECTION offset"); } }
namespace { namespace check_PRESENCE_MS { using lc_type=Online::Presence; static_assert(__builtin_offsetof(lc_type, ms)==40, "Check PRESENCE_MS offset"); } }
namespace { namespace check_ONLINE_CLAIMS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, claims_)==5480, "Check ONLINE_CLAIMS offset"); } }
namespace { namespace check_PAIR_FIRST_9 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_9 offset"); } }
namespace { namespace check_PAIR_SECOND_14 { using lc_type=std::pair<const int, Online::Presence>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_14 offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_CENTER { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, center)==0, "Check BOX_CENTER offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_ONLINE_EDIT_CAUGHT_UP { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_caught_up_)==4544, "Check ONLINE_EDIT_CAUGHT_UP offset"); } }
namespace { namespace check_ONLINE_EDITOR_WAS_OPEN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, editor_was_open_)==4536, "Check ONLINE_EDITOR_WAS_OPEN offset"); } }
namespace { namespace check_ONLINE_EVERYONE_BUILDS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, everyone_builds)==5530, "Check ONLINE_EVERYONE_BUILDS offset"); } }
namespace { namespace check_ONLINE_AUTO_BUILDERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, auto_builders_)==4760, "Check ONLINE_AUTO_BUILDERS offset"); } }
namespace { namespace check_ONLINE_RECEIVED_LEVELS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, received_levels_)==4880, "Check ONLINE_RECEIVED_LEVELS offset"); } }
namespace { namespace check_ONLINE_INCOMING_PARTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, incoming_parts_)==4856, "Check ONLINE_INCOMING_PARTS offset"); } }
namespace { namespace check_ONLINE_REFL_MARK { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_mark_)==4704, "Check ONLINE_REFL_MARK offset"); } }
namespace { namespace check_ONLINE_REFL_EDIT_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_edit_ms_)==4712, "Check ONLINE_REFL_EDIT_MS offset"); } }
namespace { namespace check_ONLINE_REFL_PENDING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_pending_)==4720, "Check ONLINE_REFL_PENDING offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_REFLECTION_CAPTURE_OBJECT_DIRTY { using lc_type=ReflectionCaptureObject; static_assert(__builtin_offsetof(lc_type, dirty)==648, "Check REFLECTION_CAPTURE_OBJECT_DIRTY offset"); } }
namespace { namespace check_ONLINE_REFL_REFRESHES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_refreshes)==5544, "Check ONLINE_REFL_REFRESHES offset"); } }
namespace { namespace check_ONLINE_REFL_LAST_COUNT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, refl_last_count)==5548, "Check ONLINE_REFL_LAST_COUNT offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_ONLINE_LAST_EDIT_SCAN_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_edit_scan_ms_)==4528, "Check ONLINE_LAST_EDIT_SCAN_MS offset"); } }
namespace { namespace check_ONLINE_LAST_PRESENCE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_presence_ms_)==4592, "Check ONLINE_LAST_PRESENCE_MS offset"); } }
namespace { namespace check_ONLINE_PRESENCE_SENT_EDITING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, presence_sent_editing_)==4612, "Check ONLINE_PRESENCE_SENT_EDITING offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_PAIR_FIRST_10 { using lc_type=std::pair<const int, Online::Presence>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_10 offset"); } }
namespace { namespace check_ONLINE_BUILD_ON_LOAD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, build_on_load_)==4752, "Check ONLINE_BUILD_ON_LOAD offset"); } }
namespace { namespace check_PAIR_SECOND_15 { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_15 offset"); } }
namespace { namespace check_ONLINE_LAST_BUILD_STATE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_build_state_ms_)==4520, "Check ONLINE_LAST_BUILD_STATE_MS offset"); } }
namespace { namespace check_ONLINE_SAVE_REQUEST_FROM { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, save_request_from_)==4724, "Check ONLINE_SAVE_REQUEST_FROM offset"); } }
namespace { namespace check_ONLINE_BUILDERS_MAY_SAVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, builders_may_save)==5529, "Check ONLINE_BUILDERS_MAY_SAVE offset"); } }
namespace { namespace check_ONLINE_SAVE_REQUEST_TOLD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, save_request_told_)==4728, "Check ONLINE_SAVE_REQUEST_TOLD offset"); } }
namespace { namespace check_ONLINE_AUTOSAVE_MARK { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, autosave_mark_)==4608, "Check ONLINE_AUTOSAVE_MARK offset"); } }
namespace { namespace check_ONLINE_LAST_AUTOSAVE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_autosave_ms_)==4600, "Check ONLINE_LAST_AUTOSAVE_MS offset"); } }
namespace { namespace check_ONLINE_AUTOSAVED_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, autosaved_ms_)==4624, "Check ONLINE_AUTOSAVED_MS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_ONLINE_SAVED_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, saved_ms_)==4616, "Check ONLINE_SAVED_MS offset"); } }
namespace { namespace check_ONLINE_EDIT_TALLIES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_tallies_)==4656, "Check ONLINE_EDIT_TALLIES offset"); } }
namespace { namespace check_ONLINE_NAV_CURRENT_UNSAVED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, nav_current_unsaved_)==4721, "Check ONLINE_NAV_CURRENT_UNSAVED offset"); } }
namespace { namespace check_EDIT_TALLY_FIRST_MS { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, first_ms)==152, "Check EDIT_TALLY_FIRST_MS offset"); } }
namespace { namespace check_EDIT_TALLY_LAST_MS { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, last_ms)==160, "Check EDIT_TALLY_LAST_MS offset"); } }
namespace { namespace check_ENTRY_KIND { using lc_type=EditSync::Entry; static_assert(__builtin_offsetof(lc_type, kind)==0, "Check ENTRY_KIND offset"); } }
namespace { namespace check_EDIT_TALLY_PLACED { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, placed)==0, "Check EDIT_TALLY_PLACED offset"); } }
namespace { namespace check_ENTRY_ID { using lc_type=EditSync::Entry; static_assert(__builtin_offsetof(lc_type, id)==4, "Check ENTRY_ID offset"); } }
namespace { namespace check_EDIT_TALLY_REMOVED { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, removed)==96, "Check EDIT_TALLY_REMOVED offset"); } }
namespace { namespace check_EDIT_TALLY_CHANGED { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, changed)==48, "Check EDIT_TALLY_CHANGED offset"); } }
namespace { namespace check_EDIT_TALLY_SKY { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, sky)==144, "Check EDIT_TALLY_SKY offset"); } }
namespace { namespace check_EDIT_TALLY_PARAMS { using lc_type=Online::EditTally; static_assert(__builtin_offsetof(lc_type, params)==145, "Check EDIT_TALLY_PARAMS offset"); } }
namespace { namespace check_PAIR_SECOND_16 { using lc_type=std::pair<const int, Online::EditTally>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_16 offset"); } }
namespace { namespace check_ONLINE_EDIT_CHAT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, edit_chat)==5528, "Check ONLINE_EDIT_CHAT offset"); } }
namespace { namespace check_PAIR_FIRST_11 { using lc_type=std::pair<const int, Online::EditTally>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_11 offset"); } }
namespace { namespace check_ONLINE_LAST_SAVE_REQUEST_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_save_request_ms_)==4736, "Check ONLINE_LAST_SAVE_REQUEST_MS offset"); } }
namespace { namespace check_ONLINE_NAV_BUILD_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, nav_build_ms)==5552, "Check ONLINE_NAV_BUILD_MS offset"); } }
namespace { namespace check_ONLINE_NAV_BUILDS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, nav_builds)==5540, "Check ONLINE_NAV_BUILDS offset"); } }
namespace { namespace check_ONLINE_LEVEL_FILE_BROADCAST { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_file_broadcast_)==4928, "Check ONLINE_LEVEL_FILE_BROADCAST offset"); } }
namespace { namespace check_ONLINE_LEVEL_FILE_BROADCAST_TO { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_file_broadcast_to_)==4960, "Check ONLINE_LEVEL_FILE_BROADCAST_TO offset"); } }
namespace { namespace check_PATH_SOURCE { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, source)==4100, "Check PATH_SOURCE offset"); } }
namespace { namespace check_ONLINE_LEVEL_FILES_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_files_sent)==5532, "Check ONLINE_LEVEL_FILES_SENT offset"); } }
namespace { namespace check_ONLINE_INCOMING_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, incoming_level_)==4824, "Check ONLINE_INCOMING_LEVEL offset"); } }
namespace { namespace check_ONLINE_LEVEL_FILES_RECEIVED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_files_received)==5536, "Check ONLINE_LEVEL_FILES_RECEIVED offset"); } }
namespace { namespace check_PAIR_SECOND_17 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_17 offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_OUTGOING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_outgoing)==4280, "Check ONLINE_SCRIPT_API_OUTGOING offset"); } }
namespace { namespace check_SCRIPT_API_OUTGOING_TO { using lc_type=Online::ScriptApiOutgoing; static_assert(__builtin_offsetof(lc_type, to)==0, "Check SCRIPT_API_OUTGOING_TO offset"); } }
namespace { namespace check_SCRIPT_API_OUTGOING_CHANNEL { using lc_type=Online::ScriptApiOutgoing; static_assert(__builtin_offsetof(lc_type, channel)==8, "Check SCRIPT_API_OUTGOING_CHANNEL offset"); } }
namespace { namespace check_SCRIPT_API_OUTGOING_TEXT { using lc_type=Online::ScriptApiOutgoing; static_assert(__builtin_offsetof(lc_type, text)==40, "Check SCRIPT_API_OUTGOING_TEXT offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_RATE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_rate)==4376, "Check ONLINE_SCRIPT_API_RATE offset"); } }
namespace { namespace check_PAIR_FIRST_12 { using lc_type=std::pair<double, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_12 offset"); } }
namespace { namespace check_PAIR_SECOND_18 { using lc_type=std::pair<double, int>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_18 offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_DROPPED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_dropped)==4424, "Check ONLINE_SCRIPT_API_DROPPED offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_DELIVERIES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_deliveries)==4304, "Check ONLINE_SCRIPT_API_DELIVERIES offset"); } }
namespace { namespace check_SCRIPT_API_DELIVERY_FROM { using lc_type=Online::ScriptApiDelivery; static_assert(__builtin_offsetof(lc_type, from)==0, "Check SCRIPT_API_DELIVERY_FROM offset"); } }
namespace { namespace check_SCRIPT_API_DELIVERY_CHANNEL { using lc_type=Online::ScriptApiDelivery; static_assert(__builtin_offsetof(lc_type, channel)==8, "Check SCRIPT_API_DELIVERY_CHANNEL offset"); } }
namespace { namespace check_SCRIPT_API_DELIVERY_TEXT { using lc_type=Online::ScriptApiDelivery; static_assert(__builtin_offsetof(lc_type, text)==40, "Check SCRIPT_API_DELIVERY_TEXT offset"); } }
namespace { namespace check_SCRIPT_MESSAGE_TO { using lc_type=OnlineMessages::ScriptMessage; static_assert(__builtin_offsetof(lc_type, to)==8, "Check SCRIPT_MESSAGE_TO offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_PLAYERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_players)==4328, "Check ONLINE_SCRIPT_API_PLAYERS offset"); } }
namespace { namespace check_PAIR_FIRST_13 { using lc_type=std::pair<const int, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_13 offset"); } }
namespace { namespace check_PAIR_SECOND_19 { using lc_type=std::pair<const int, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_19 offset"); } }
namespace { namespace check_HIT_REQUEST_SRC_MS { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, src_ms)==116, "Check HIT_REQUEST_SRC_MS offset"); } }
namespace { namespace check_HIT_REQUEST_ATTACKER { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, attacker)==8, "Check HIT_REQUEST_ATTACKER offset"); } }
namespace { namespace check_HIT_REQUEST_TARGET { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, target)==12, "Check HIT_REQUEST_TARGET offset"); } }
namespace { namespace check_ONLINE_HITS_REQUESTED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hits_requested)==2400, "Check ONLINE_HITS_REQUESTED offset"); } }
namespace { namespace check_HIT_REQUEST_TYPE { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, type)==16, "Check HIT_REQUEST_TYPE offset"); } }
namespace { namespace check_HIT_REQUEST_ATTACK_PATH { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, attack_path)==48, "Check HIT_REQUEST_ATTACK_PATH offset"); } }
namespace { namespace check_HIT_REQUEST_DIR { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, dir)==80, "Check HIT_REQUEST_DIR offset"); } }
namespace { namespace check_HIT_REQUEST_POS { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, pos)==92, "Check HIT_REQUEST_POS offset"); } }
namespace { namespace check_HIT_REQUEST_DAMAGE_MULT { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, damage_mult)==104, "Check HIT_REQUEST_DAMAGE_MULT offset"); } }
namespace { namespace check_HIT_REQUEST_KNOCKBACK_MULT { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, knockback_mult)==108, "Check HIT_REQUEST_KNOCKBACK_MULT offset"); } }
namespace { namespace check_HELD_HIT_REF { using lc_type=Online::HeldHit; static_assert(__builtin_offsetof(lc_type, ref)==0, "Check HELD_HIT_REF offset"); } }
namespace { namespace check_HELD_HIT_FROM { using lc_type=Online::HeldHit; static_assert(__builtin_offsetof(lc_type, from)==4, "Check HELD_HIT_FROM offset"); } }
namespace { namespace check_HELD_HIT_RESOLVE_AT_MS { using lc_type=Online::HeldHit; static_assert(__builtin_offsetof(lc_type, resolve_at_ms)==8, "Check HELD_HIT_RESOLVE_AT_MS offset"); } }
namespace { namespace check_CONNECTION_STATUS_MS_PING { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, ms_ping)==0, "Check CONNECTION_STATUS_MS_PING offset"); } }
namespace { namespace check_CONNECTION_STATUS_CONNECTION_QUALITY_LOCAL { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, connection_quality_local)==4, "Check CONNECTION_STATUS_CONNECTION_QUALITY_LOCAL offset"); } }
namespace { namespace check_CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, connection_quality_remote)==8, "Check CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE offset"); } }
namespace { namespace check_CONNECTION_STATUS_OUT_BYTES_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, out_bytes_per_sec)==16, "Check CONNECTION_STATUS_OUT_BYTES_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_IN_BYTES_PER_SEC { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, in_bytes_per_sec)==24, "Check CONNECTION_STATUS_IN_BYTES_PER_SEC offset"); } }
namespace { namespace check_CONNECTION_STATUS_SEND_RATE_BYTES_PER_SECOND { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, send_rate_bytes_per_second)==28, "Check CONNECTION_STATUS_SEND_RATE_BYTES_PER_SECOND offset"); } }
namespace { namespace check_CONNECTION_STATUS_PENDING_RELIABLE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, pending_reliable)==36, "Check CONNECTION_STATUS_PENDING_RELIABLE offset"); } }
namespace { namespace check_CONNECTION_STATUS_PENDING_UNRELIABLE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, pending_unreliable)==32, "Check CONNECTION_STATUS_PENDING_UNRELIABLE offset"); } }
namespace { namespace check_CONNECTION_STATUS_SENT_UNACKED_RELIABLE { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, sent_unacked_reliable)==40, "Check CONNECTION_STATUS_SENT_UNACKED_RELIABLE offset"); } }
namespace { namespace check_CONNECTION_STATUS_USEC_QUEUE_TIME { using lc_type=ConnectionStatus; static_assert(__builtin_offsetof(lc_type, usec_queue_time)==48, "Check CONNECTION_STATUS_USEC_QUEUE_TIME offset"); } }
namespace { namespace check_HIT_REQUEST_MAX_RANGE { using lc_type=OnlineMessages::HitRequest; static_assert(__builtin_offsetof(lc_type, max_range)==112, "Check HIT_REQUEST_MAX_RANGE offset"); } }
namespace { namespace check_ONLINE_HITS_OUT_OF_RANGE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hits_out_of_range)==2416, "Check ONLINE_HITS_OUT_OF_RANGE offset"); } }
namespace { namespace check_ONLINE_OWNED_SCRIPT_DEPTH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, owned_script_depth)==6436, "Check ONLINE_OWNED_SCRIPT_DEPTH offset"); } }
namespace { namespace check_ONLINE_HITS_RESOLVED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hits_resolved)==2408, "Check ONLINE_HITS_RESOLVED offset"); } }
namespace { namespace check_HIT_RESULT_TYPE { using lc_type=OnlineMessages::HitResult; static_assert(__builtin_offsetof(lc_type, type)==16, "Check HIT_RESULT_TYPE offset"); } }
namespace { namespace check_HIT_RESULT_ATTACKER { using lc_type=OnlineMessages::HitResult; static_assert(__builtin_offsetof(lc_type, attacker)==8, "Check HIT_RESULT_ATTACKER offset"); } }
namespace { namespace check_HIT_RESULT_TARGET { using lc_type=OnlineMessages::HitResult; static_assert(__builtin_offsetof(lc_type, target)==12, "Check HIT_RESULT_TARGET offset"); } }
namespace { namespace check_PAIR_SECOND_20 { using lc_type=std::pair<const std::tuple<int, int, std::string>, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==40, "Check PAIR_SECOND_20 offset"); } }
namespace { namespace check_HIT_RESULT_REQUEST_MS { using lc_type=OnlineMessages::HitResult; static_assert(__builtin_offsetof(lc_type, request_ms)==52, "Check HIT_RESULT_REQUEST_MS offset"); } }
namespace { namespace check_ONLINE_STALE_HIT_RESULTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stale_hit_results)==5696, "Check ONLINE_STALE_HIT_RESULTS offset"); } }
namespace { namespace check_ONLINE_HIT_RESULTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hit_results)==2424, "Check ONLINE_HIT_RESULTS offset"); } }
namespace { namespace check_HIT_RESULT_RESULT { using lc_type=OnlineMessages::HitResult; static_assert(__builtin_offsetof(lc_type, result)==48, "Check HIT_RESULT_RESULT offset"); } }
namespace { namespace check_OWNER_OVERRIDE_CHOKE_ACTOR { using lc_type=OnlineMessages::OwnerOverride; static_assert(__builtin_offsetof(lc_type, choke_actor)==24, "Check OWNER_OVERRIDE_CHOKE_ACTOR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }
namespace { namespace check_RIGGED_OBJECT_SKELETON { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, skeleton_)==2744, "Check RIGGED_OBJECT_SKELETON offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_PHYSICS_BONE_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bullet_object)==8, "Check PHYSICS_BONE_BULLET_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_PAIR_SECOND_21 { using lc_type=std::pair<const int, double>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_21 offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_SINCE_MS { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, since_ms)==8, "Check OWNER_OVERRIDE_ENTRY_SINCE_MS offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_MAX_MS { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, max_ms)==16, "Check OWNER_OVERRIDE_ENTRY_MAX_MS offset"); } }
namespace { namespace check_ONLINE_TAKEOVERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, takeovers)==2432, "Check ONLINE_TAKEOVERS offset"); } }
namespace { namespace check_PAIR_FIRST_14 { using lc_type=std::pair<const int, Online::OwnerOverrideEntry>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_14 offset"); } }
namespace { namespace check_OWNER_OVERRIDE_ENTRY_SETTLED_MS { using lc_type=Online::OwnerOverrideEntry; static_assert(__builtin_offsetof(lc_type, settled_ms)==24, "Check OWNER_OVERRIDE_ENTRY_SETTLED_MS offset"); } }
namespace { namespace check_ITEM_LAUNCH_ITEM { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ITEM_LAUNCH_ITEM offset"); } }
namespace { namespace check_ITEM_OBJECT_LAST_HELD_CHAR_ID { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, last_held_char_id_)==656, "Check ITEM_OBJECT_LAST_HELD_CHAR_ID offset"); } }
namespace { namespace check_ITEM_LAUNCH_THROWER { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, thrower)==12, "Check ITEM_LAUNCH_THROWER offset"); } }
namespace { namespace check_ITEM_LAUNCH_POSITION { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, position)==16, "Check ITEM_LAUNCH_POSITION offset"); } }
namespace { namespace check_ITEM_LAUNCH_ROTATION_X { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, rotation_x)==28, "Check ITEM_LAUNCH_ROTATION_X offset"); } }
namespace { namespace check_ITEM_LAUNCH_ROTATION_Y { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, rotation_y)==40, "Check ITEM_LAUNCH_ROTATION_Y offset"); } }
namespace { namespace check_ITEM_LAUNCH_LINEAR_VELOCITY { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, linear_velocity)==52, "Check ITEM_LAUNCH_LINEAR_VELOCITY offset"); } }
namespace { namespace check_ITEM_LAUNCH_ANGULAR_VELOCITY { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, angular_velocity)==64, "Check ITEM_LAUNCH_ANGULAR_VELOCITY offset"); } }
namespace { namespace check_ITEM_LAUNCH_STRAIGHT { using lc_type=OnlineMessages::ItemLaunch; static_assert(__builtin_offsetof(lc_type, straight)==76, "Check ITEM_LAUNCH_STRAIGHT offset"); } }
namespace { namespace check_ONLINE_ITEM_LAUNCHES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_launches)==5728, "Check ONLINE_ITEM_LAUNCHES offset"); } }
namespace { namespace check_ITEM_OBJECT_NET_RELEASED_MS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, net_released_ms)==648, "Check ITEM_OBJECT_NET_RELEASED_MS offset"); } }
namespace { namespace check_ITEM_HIT_CHARACTER { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, character)==8, "Check ITEM_HIT_CHARACTER offset"); } }
namespace { namespace check_ITEM_HIT_ITEM { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, item)==12, "Check ITEM_HIT_ITEM offset"); } }
namespace { namespace check_ITEM_HIT_POINT { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, point)==16, "Check ITEM_HIT_POINT offset"); } }
namespace { namespace check_ITEM_HIT_MATERIAL { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, material)==32, "Check ITEM_HIT_MATERIAL offset"); } }
namespace { namespace check_ITEM_HIT_TYPE { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, type)==64, "Check ITEM_HIT_TYPE offset"); } }
namespace { namespace check_ITEM_HIT_VELOCITY { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, velocity)==68, "Check ITEM_HIT_VELOCITY offset"); } }
namespace { namespace check_ITEM_HIT_STICK_START { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, stick_start)==80, "Check ITEM_HIT_STICK_START offset"); } }
namespace { namespace check_ITEM_HIT_STICK_END { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, stick_end)==92, "Check ITEM_HIT_STICK_END offset"); } }
namespace { namespace check_ITEM_HIT_STICK_POS { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, stick_pos)==104, "Check ITEM_HIT_STICK_POS offset"); } }
namespace { namespace check_ITEM_HIT_STICK_X { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, stick_x)==116, "Check ITEM_HIT_STICK_X offset"); } }
namespace { namespace check_ITEM_HIT_STICK_Y { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, stick_y)==128, "Check ITEM_HIT_STICK_Y offset"); } }
namespace { namespace check_RIGGED_OBJECT_STUCK_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, stuck_items)==2536, "Check RIGGED_OBJECT_STUCK_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_ATTACHED_ITEM_BONE_ID { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, bone_id)==152, "Check ATTACHED_ITEM_BONE_ID offset"); } }
namespace { namespace check_ITEM_HIT_BONE { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, bone)==140, "Check ITEM_HIT_BONE offset"); } }
namespace { namespace check_ITEM_HIT_REL_POS { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, rel_pos)==144, "Check ITEM_HIT_REL_POS offset"); } }
namespace { namespace check_ATTACHED_ITEM_REL_MAT { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, rel_mat)==156, "Check ATTACHED_ITEM_REL_MAT offset"); } }
namespace { namespace check_ITEM_HIT_REL_X { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, rel_x)==156, "Check ITEM_HIT_REL_X offset"); } }
namespace { namespace check_ITEM_HIT_REL_Y { using lc_type=OnlineMessages::ItemHit; static_assert(__builtin_offsetof(lc_type, rel_y)==168, "Check ITEM_HIT_REL_Y offset"); } }
namespace { namespace check_ONLINE_ITEM_HITS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_hits)==5736, "Check ONLINE_ITEM_HITS offset"); } }
namespace { namespace check_ONLINE_APPLYING_UNSTICK { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, applying_unstick)==5792, "Check ONLINE_APPLYING_UNSTICK offset"); } }
namespace { namespace check_PLAYER_STATE_PING { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, ping)==60, "Check PLAYER_STATE_PING offset"); } }
namespace { namespace check_ONLINE_SESSION_CHAT_MESSAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, chat_messages_lock)==384, "Check ONLINE_SESSION_CHAT_MESSAGES_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_CHAT_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, chat_messages)==424, "Check ONLINE_SESSION_CHAT_MESSAGES offset"); } }
namespace { namespace check_CHAT_MESSAGE_TIME { using lc_type=ChatMessage; static_assert(__builtin_offsetof(lc_type, time)==0, "Check CHAT_MESSAGE_TIME offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_CHAT_MESSAGE_MESSAGE { using lc_type=ChatMessage; static_assert(__builtin_offsetof(lc_type, message)==8, "Check CHAT_MESSAGE_MESSAGE offset"); } }
namespace { namespace check_ONLINE_CHAT_LOG { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, chat_log)==5560, "Check ONLINE_CHAT_LOG offset"); } }
namespace { namespace check_NET_FRAMEWORK_CONNECTION_STATUS_CHANGED_CONN_ID { using lc_type=NetFrameworkConnectionStatusChanged; static_assert(__builtin_offsetof(lc_type, conn_id)==0, "Check NET_FRAMEWORK_CONNECTION_STATUS_CHANGED_CONN_ID offset"); } }
namespace { namespace check_PEER_M_INFO { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, m_info)==4, "Check PEER_M_INFO offset"); } }
namespace { namespace check_NET_FRAMEWORK_CONNECTION_STATUS_CHANGED_CONN_INFO { using lc_type=NetFrameworkConnectionStatusChanged; static_assert(__builtin_offsetof(lc_type, conn_info)==4, "Check NET_FRAMEWORK_CONNECTION_STATUS_CHANGED_CONN_INFO offset"); } }
namespace { namespace check_CONNECTION_TO_BE_CLOSED_CONN_ID { using lc_type=ConnectionToBeClosed; static_assert(__builtin_offsetof(lc_type, conn_id)==0, "Check CONNECTION_TO_BE_CLOSED_CONN_ID offset"); } }
namespace { namespace check_CONNECTION_TO_BE_CLOSED_REASON { using lc_type=ConnectionToBeClosed; static_assert(__builtin_offsetof(lc_type, reason)==4, "Check CONNECTION_TO_BE_CLOSED_REASON offset"); } }
namespace { namespace check_ONLINE_CLOSE_QUEUE_LOCK { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, close_queue_lock)==2160, "Check ONLINE_CLOSE_QUEUE_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, connections_waiting_to_be_closed)==712, "Check ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_REMOTE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, remote)==793, "Check MOVEMENT_OBJECT_REMOTE offset"); } }
namespace { namespace check_PLAYER_STATE_CONTROLLER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, controller_id)==64, "Check PLAYER_STATE_CONTROLLER_ID offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_ONLINE_SESSION_INCOMING_MESSAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, incoming_messages_lock)==648, "Check ONLINE_SESSION_INCOMING_MESSAGES_LOCK offset"); } }
namespace { namespace check_INCOMING_MESSAGE_MESSAGE { using lc_type=OnlineSession::IncomingMessage; static_assert(__builtin_offsetof(lc_type, message)==4, "Check INCOMING_MESSAGE_MESSAGE offset"); } }
namespace { namespace check_ONLINE_NET_REFUSED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_refused)==2144, "Check ONLINE_NET_REFUSED offset"); } }
namespace { namespace check_INCOMING_MESSAGE_FROM { using lc_type=OnlineSession::IncomingMessage; static_assert(__builtin_offsetof(lc_type, from)==0, "Check INCOMING_MESSAGE_FROM offset"); } }
namespace { namespace check_ONLINE_SOUNDS_FROM_CLIENTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, sounds_from_clients)==6440, "Check ONLINE_SOUNDS_FROM_CLIENTS offset"); } }
namespace { namespace check_PAIR_FIRST_15 { using lc_type=std::pair<const unsigned int, std::list<OnlineMessageRef>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_15 offset"); } }
namespace { namespace check_PAIR_SECOND_22 { using lc_type=std::pair<const unsigned int, std::list<OnlineMessageRef>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_22 offset"); } }
namespace { namespace check_ONLINE_SESSION_BINDING_NAME_MAP { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, binding_name_map_)==944, "Check ONLINE_SESSION_BINDING_NAME_MAP offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_ID { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, id)==16, "Check PLAYER_INPUT_MESSAGE_ID offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_COUNT { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, count)==14, "Check PLAYER_INPUT_MESSAGE_COUNT offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_DEPTH_COUNT { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, depth_count)==12, "Check PLAYER_INPUT_MESSAGE_DEPTH_COUNT offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_DEPTH { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check PLAYER_INPUT_MESSAGE_DEPTH offset"); } }
namespace { namespace check_PAIR_SECOND_23 { using lc_type=std::pair<const unsigned char, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_23 offset"); } }
namespace { namespace check_ONLINE_OWN_STATE_MISSING_LOGGED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, own_state_missing_logged)==4273, "Check ONLINE_OWN_STATE_MISSING_LOGGED offset"); } }
namespace { namespace check_OUTGOING_MESSAGE_BROADCAST { using lc_type=OnlineSession::OutgoingMessage; static_assert(__builtin_offsetof(lc_type, broadcast)==0, "Check OUTGOING_MESSAGE_BROADCAST offset"); } }
namespace { namespace check_OUTGOING_MESSAGE_TARGET { using lc_type=OnlineSession::OutgoingMessage; static_assert(__builtin_offsetof(lc_type, target)==1, "Check OUTGOING_MESSAGE_TARGET offset"); } }
namespace { namespace check_OUTGOING_MESSAGE_MESSAGE { using lc_type=OnlineSession::OutgoingMessage; static_assert(__builtin_offsetof(lc_type, message)==4, "Check OUTGOING_MESSAGE_MESSAGE offset"); } }
namespace { namespace check_PAIR_FIRST_16 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_16 offset"); } }
namespace { namespace check_PAIR_SECOND_24 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_24 offset"); } }
namespace { namespace check_ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, delivering_network_level_message)==5793, "Check ONLINE_DELIVERING_NETWORK_LEVEL_MESSAGE offset"); } }
namespace { namespace check_ONLINE_COOP_RESTART_PEER { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_restart_peer)==5964, "Check ONLINE_COOP_RESTART_PEER offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_FLAGS { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_flags)==32, "Check RAY_RESULT_CALLBACK_M_FLAGS offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_normal)==36, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL offset"); } }
namespace { namespace check_ONLINE_LAST_SAFE_GROUND_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_safe_ground_ms)==6240, "Check ONLINE_LAST_SAFE_GROUND_MS offset"); } }
namespace { namespace check_ONLINE_LAST_SAFE_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_safe_level)==6336, "Check ONLINE_LAST_SAFE_LEVEL offset"); } }
namespace { namespace check_PAIR_SECOND_25 { using lc_type=std::pair<const int, vec3>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_25 offset"); } }
namespace { namespace check_ONLINE_COOP_CAMPAIGN_FOR { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_campaign_for)==6400, "Check ONLINE_COOP_CAMPAIGN_FOR offset"); } }
namespace { namespace check_ONLINE_COOP_CAMPAIGN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_campaign)==6432, "Check ONLINE_COOP_CAMPAIGN offset"); } }
namespace { namespace check_MOD_INSTANCE_CAMPAIGNS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, campaigns)==9064, "Check MOD_INSTANCE_CAMPAIGNS offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_MAIN_SCRIPT { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, main_script)==644, "Check CAMPAIGN_MAIN_SCRIPT offset"); } }
namespace { namespace check_PENDING_REVIVE_ID { using lc_type=Online::PendingRevive; static_assert(__builtin_offsetof(lc_type, id)==0, "Check PENDING_REVIVE_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_LOCAL_SINCE_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_local_since_ms)==2104, "Check MOVEMENT_OBJECT_NET_LOCAL_SINCE_MS offset"); } }
namespace { namespace check_PENDING_REVIVE_QUEUED_MS { using lc_type=Online::PendingRevive; static_assert(__builtin_offsetof(lc_type, queued_ms)==32, "Check PENDING_REVIVE_QUEUED_MS offset"); } }
namespace { namespace check_PENDING_REVIVE_COURSE_ANCHOR { using lc_type=Online::PendingRevive; static_assert(__builtin_offsetof(lc_type, course_anchor)==40, "Check PENDING_REVIVE_COURSE_ANCHOR offset"); } }
namespace { namespace check_PENDING_REVIVE_POS { using lc_type=Online::PendingRevive; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check PENDING_REVIVE_POS offset"); } }
namespace { namespace check_PENDING_REVIVE_FACING { using lc_type=Online::PendingRevive; static_assert(__builtin_offsetof(lc_type, facing)==16, "Check PENDING_REVIVE_FACING offset"); } }
namespace { namespace check_PENDING_REVIVE_VITALS { using lc_type=Online::PendingRevive; static_assert(__builtin_offsetof(lc_type, vitals)==44, "Check PENDING_REVIVE_VITALS offset"); } }
namespace { namespace check_SAVED_VITALS_KNOCKED_OUT { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, knocked_out)==0, "Check SAVED_VITALS_KNOCKED_OUT offset"); } }
namespace { namespace check_SAVED_VITALS_TEMP_HEALTH { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, temp_health)==4, "Check SAVED_VITALS_TEMP_HEALTH offset"); } }
namespace { namespace check_SAVED_VITALS_BLOOD_HEALTH { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, blood_health)==8, "Check SAVED_VITALS_BLOOD_HEALTH offset"); } }
namespace { namespace check_SAVED_VITALS_PERMANENT_HEALTH { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, permanent_health)==12, "Check SAVED_VITALS_PERMANENT_HEALTH offset"); } }
namespace { namespace check_ONLINE_COOP_ALL_DOWN_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_all_down_ms)==6368, "Check ONLINE_COOP_ALL_DOWN_MS offset"); } }
namespace { namespace check_PAIR_FIRST_17 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const int, double>>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_17 offset"); } }
namespace { namespace check_PAIR_SECOND_26 { using lc_type=std::pair<float, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_26 offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_VISIBLE { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, visible)==0, "Check CUTSCENE_PLAYER_STATE_VISIBLE offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_POSITION { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, position)==4, "Check CUTSCENE_PLAYER_STATE_POSITION offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_DIALOGUE_CONTROL { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, dialogue_control)==1, "Check CUTSCENE_PLAYER_STATE_DIALOGUE_CONTROL offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_HOLD { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, hold)==2, "Check CUTSCENE_PLAYER_STATE_HOLD offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_DIALOGUE_POSITION { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, dialogue_position)==16, "Check CUTSCENE_PLAYER_STATE_DIALOGUE_POSITION offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_DIALOGUE_ROTATION { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, dialogue_rotation)==28, "Check CUTSCENE_PLAYER_STATE_DIALOGUE_ROTATION offset"); } }
namespace { namespace check_CUTSCENE_PLAYER_STATE_BONES { using lc_type=Online::CutscenePlayerState; static_assert(__builtin_offsetof(lc_type, bones)==32, "Check CUTSCENE_PLAYER_STATE_BONES offset"); } }
namespace { namespace check_PAIR_FIRST_18 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const int, Online::CutscenePlayerState>>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_18 offset"); } }
namespace { namespace check_PAIR_SECOND_27 { using lc_type=std::pair<const int, Online::CutscenePlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_27 offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATED { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animated)==5896, "Check RIGGED_OBJECT_ANIMATED offset"); } }
namespace { namespace check_PAIR_SECOND_28 { using lc_type=std::pair<const unsigned int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_28 offset"); } }
namespace { namespace check_PAIR_FIRST_19 { using lc_type=std::pair<const int, Online::CutscenePlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_19 offset"); } }
namespace { namespace check_ONLINE_SPECTATE_TARGET { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, spectate_target)==6120, "Check ONLINE_SPECTATE_TARGET offset"); } }
namespace { namespace check_ONLINE_SPECTATE_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, spectate_name)==6128, "Check ONLINE_SPECTATE_NAME offset"); } }
namespace { namespace check_ONLINE_SPECTATE_PREVIOUS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, spectate_previous)==6161, "Check ONLINE_SPECTATE_PREVIOUS offset"); } }
namespace { namespace check_ONLINE_SPECTATE_NEXT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, spectate_next)==6160, "Check ONLINE_SPECTATE_NEXT offset"); } }
namespace { namespace check_ONLINE_SPECTATE_CENTER { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, spectate_center)==6164, "Check ONLINE_SPECTATE_CENTER offset"); } }
namespace { namespace check_ONLINE_SPECTATE_DISTANCE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, spectate_distance)==6176, "Check ONLINE_SPECTATE_DISTANCE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_PHASE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_phase)==2056, "Check MOVEMENT_OBJECT_NET_RESTORE_PHASE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_revive_grace_ms)==2112, "Check MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS offset"); } }
namespace { namespace check_ONLINE_LAST_UPDATE_WALL_TICKS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_update_wall_ticks)==4108, "Check ONLINE_LAST_UPDATE_WALL_TICKS offset"); } }
namespace { namespace check_ONLINE_LAST_QUARTER_UPDATE_WALL_TICKS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_quarter_update_wall_ticks)==4112, "Check ONLINE_LAST_QUARTER_UPDATE_WALL_TICKS offset"); } }
namespace { namespace check_ONLINE_TRACK_SAMPLES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, track_samples)==2568, "Check ONLINE_TRACK_SAMPLES offset"); } }
namespace { namespace check_PAIR_FIRST_20 { using lc_type=std::pair<const int, std::vector<Online::TrackSample>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_20 offset"); } }
namespace { namespace check_PAIR_SECOND_29 { using lc_type=std::pair<const int, std::vector<Online::TrackSample>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_29 offset"); } }
namespace { namespace check_TRACK_SAMPLE_CLOCK_MS { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, clock_ms)==0, "Check TRACK_SAMPLE_CLOCK_MS offset"); } }
namespace { namespace check_TRACK_SAMPLE_RENDER_SRC_MS { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, render_src_ms)==8, "Check TRACK_SAMPLE_RENDER_SRC_MS offset"); } }
namespace { namespace check_TRACK_SAMPLE_POSITION { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, position)==16, "Check TRACK_SAMPLE_POSITION offset"); } }
namespace { namespace check_TRACK_SAMPLE_BONES { using lc_type=Online::TrackSample; static_assert(__builtin_offsetof(lc_type, bones)==28, "Check TRACK_SAMPLE_BONES offset"); } }
namespace { namespace check_PAIR_FIRST_21 { using lc_type=std::pair<const int, Online::ItemStreamState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_21 offset"); } }
namespace { namespace check_OBJECT_ONLINE_TRANSFORM_DIRTY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, online_transform_dirty)==132, "Check OBJECT_ONLINE_TRANSFORM_DIRTY offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_PAIR_SECOND_30 { using lc_type=std::pair<const int, Online::ItemStreamState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_30 offset"); } }
namespace { namespace check_ITEM_STREAM_STATE_TRANSFORM { using lc_type=Online::ItemStreamState; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check ITEM_STREAM_STATE_TRANSFORM offset"); } }
namespace { namespace check_ITEM_STREAM_STATE_SENT_MS { using lc_type=Online::ItemStreamState; static_assert(__builtin_offsetof(lc_type, sent_ms)==64, "Check ITEM_STREAM_STATE_SENT_MS offset"); } }
namespace { namespace check_ONLINE_ITEM_UPDATES_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_updates_sent)==5632, "Check ONLINE_ITEM_UPDATES_SENT offset"); } }
namespace { namespace check_ONLINE_ITEM_UPDATES_IDLE_SKIPPED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, item_updates_idle_skipped)==5640, "Check ONLINE_ITEM_UPDATES_IDLE_SKIPPED offset"); } }
namespace { namespace check_NET_CONNECTION_INFO_CONNECTION_STATE { using lc_type=NetConnectionInfo; static_assert(__builtin_offsetof(lc_type, connection_state)==4, "Check NET_CONNECTION_INFO_CONNECTION_STATE offset"); } }
namespace { namespace check_NET_CONNECTION_INFO_END_REASON { using lc_type=NetConnectionInfo; static_assert(__builtin_offsetof(lc_type, end_reason)==0, "Check NET_CONNECTION_INFO_END_REASON offset"); } }
namespace { namespace check_ONLINE_SESSION_BINDING_ID_MAP_COUNTER { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, binding_id_map_counter_)==888, "Check ONLINE_SESSION_BINDING_ID_MAP_COUNTER offset"); } }
namespace { namespace check_ONLINE_NET_MSGS_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_msgs_out)==24, "Check ONLINE_NET_MSGS_OUT offset"); } }
namespace { namespace check_PACKAGE_HEADER_PACKAGE_TYPE { using lc_type=PackageHeader; static_assert(__builtin_offsetof(lc_type, package_type)==0, "Check PACKAGE_HEADER_PACKAGE_TYPE offset"); } }
namespace { namespace check_PACKAGE_HEADER_MESSAGE_REF { using lc_type=PackageHeader; static_assert(__builtin_offsetof(lc_type, message_ref)==4, "Check PACKAGE_HEADER_MESSAGE_REF offset"); } }
namespace { namespace check_ONLINE_COMPRESSED_SERIALIZATION_BUFFER { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, compressed_serialization_buffer)==3816, "Check ONLINE_COMPRESSED_SERIALIZATION_BUFFER offset"); } }
namespace { namespace check_ONLINE_MESSAGE_BASE_RELIABLE_DELIVERY { using lc_type=OnlineMessageBase; static_assert(__builtin_offsetof(lc_type, reliable_delivery)==0, "Check ONLINE_MESSAGE_BASE_RELIABLE_DELIVERY offset"); } }
namespace { namespace check_AVATAR_CHARACTER_CHARACTER { using lc_type=OnlineMessages::AvatarCharacter; static_assert(__builtin_offsetof(lc_type, character)==8, "Check AVATAR_CHARACTER_CHARACTER offset"); } }
namespace { namespace check_CAMPAIGN_SCALE_CHARACTER { using lc_type=OnlineMessages::CampaignScale; static_assert(__builtin_offsetof(lc_type, character)==8, "Check CAMPAIGN_SCALE_CHARACTER offset"); } }
namespace { namespace check_ONLINE_NET_SIM_LATENCY_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_latency_ms)==48, "Check ONLINE_NET_SIM_LATENCY_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_CONN_LATENCY_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_conn_latency_ms)==60, "Check ONLINE_NET_SIM_CONN_LATENCY_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_JITTER_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_jitter_ms)==52, "Check ONLINE_NET_SIM_JITTER_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_CONN_JITTER_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_conn_jitter_ms)==1084, "Check ONLINE_NET_SIM_CONN_JITTER_MS offset"); } }
namespace { namespace check_ONLINE_NET_SIM_LOSS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_loss)==56, "Check ONLINE_NET_SIM_LOSS offset"); } }
namespace { namespace check_ONLINE_NET_BYTES_OUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_bytes_out)==8, "Check ONLINE_NET_BYTES_OUT offset"); } }
namespace { namespace check_ONLINE_NET_SIM_DROPPED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_sim_dropped)==40, "Check ONLINE_NET_SIM_DROPPED offset"); } }
namespace { namespace check_DELAYED_SEND_CONN_ID { using lc_type=Online::DelayedSend; static_assert(__builtin_offsetof(lc_type, conn_id)==0, "Check DELAYED_SEND_CONN_ID offset"); } }
namespace { namespace check_DELAYED_SEND_LANE { using lc_type=Online::DelayedSend; static_assert(__builtin_offsetof(lc_type, lane)==48, "Check DELAYED_SEND_LANE offset"); } }
namespace { namespace check_DELAYED_SEND_RELEASE_MS { using lc_type=Online::DelayedSend; static_assert(__builtin_offsetof(lc_type, release_ms)==40, "Check DELAYED_SEND_RELEASE_MS offset"); } }
namespace { namespace check_DELAYED_SEND_DATA { using lc_type=Online::DelayedSend; static_assert(__builtin_offsetof(lc_type, data)==8, "Check DELAYED_SEND_DATA offset"); } }
namespace { namespace check_DELAYED_SEND_RELIABLE { using lc_type=Online::DelayedSend; static_assert(__builtin_offsetof(lc_type, reliable)==32, "Check DELAYED_SEND_RELIABLE offset"); } }
namespace { namespace check_PEER_SHOULD_SEND_STATE_MESSAGES { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, should_send_state_messages)==64, "Check PEER_SHOULD_SEND_STATE_MESSAGES offset"); } }
namespace { namespace check_PAIR_FIRST_22 { using lc_type=std::pair<const int, AngelScriptUpdate>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_22 offset"); } }
namespace { namespace check_PAIR_SECOND_31 { using lc_type=std::pair<const int, AngelScriptUpdate>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_31 offset"); } }
namespace { namespace check_ONLINE_NET_BYTES_IN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_bytes_in)==16, "Check ONLINE_NET_BYTES_IN offset"); } }
namespace { namespace check_ONLINE_NET_MSGS_IN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_msgs_in)==32, "Check ONLINE_NET_MSGS_IN offset"); } }
namespace { namespace check_ONLINE_NET_MALFORMED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, net_malformed)==2136, "Check ONLINE_NET_MALFORMED offset"); } }
static_assert(sizeof(OnlineMessageRef)==4, "Check OnlineMessageRef destruction");
static_assert(
    sizeof(AngelScriptUpdate)==32 &&
    __builtin_offsetof(AngelScriptUpdate,data)==8 &&
    std::is_trivially_destructible<decltype(AngelScriptUpdate::data)::value_type>::value &&
    sizeof(decltype(AngelScriptUpdate::data))==24 &&
    alignof(decltype(AngelScriptUpdate::data)::value_type)<=alignof(long double), "Check AngelScriptUpdate destruction");
static_assert(
    sizeof(Online::LocalLobbyProfile)==40 &&
    __builtin_offsetof(Online::LocalLobbyProfile,name)==0 &&
    std::is_same<decltype(Online::LocalLobbyProfile::name),std::string>::value, "Check Online::LocalLobbyProfile destruction");
static_assert(
    sizeof(Online::LocalLobbyProfile)==40 &&
    __builtin_offsetof(Online::LocalLobbyProfile,name)==0 &&
    sizeof(decltype(Online::LocalLobbyProfile::name))==32 &&
    __builtin_offsetof(Online::LocalLobbyProfile,screen)==32 &&
    sizeof(decltype(Online::LocalLobbyProfile::screen))==4, "Check local_lobby_profile defaults");
static_assert(sizeof(Online::kScriptChannelMax) == 8, "Global layout of Online::kScriptChannelMax");
static_assert(sizeof(Online::kScriptTextMax) == 8, "Global layout of Online::kScriptTextMax");
static_assert(
    sizeof(Online::ScriptApiOutgoing)==72 &&
    __builtin_offsetof(Online::ScriptApiOutgoing,channel)==8 &&
    std::is_same<decltype(Online::ScriptApiOutgoing::channel),std::string>::value &&
    __builtin_offsetof(Online::ScriptApiOutgoing,text)==40 &&
    std::is_same<decltype(Online::ScriptApiOutgoing::text),std::string>::value, "Check Online::ScriptApiOutgoing destruction");
static_assert(
    sizeof(Online::ScriptApiDelivery)==72 &&
    __builtin_offsetof(Online::ScriptApiDelivery,channel)==8 &&
    std::is_same<decltype(Online::ScriptApiDelivery::channel),std::string>::value &&
    __builtin_offsetof(Online::ScriptApiDelivery,text)==40 &&
    std::is_same<decltype(Online::ScriptApiDelivery::text),std::string>::value, "Check Online::ScriptApiDelivery destruction");
static_assert(sizeof(Online::HeldHit)==16 && __builtin_offsetof(Online::HeldHit,ref)==0, "Check Online::HeldHit destruction");
static_assert(
    sizeof(ChatMessage)==40 &&
    __builtin_offsetof(ChatMessage,message)==8 &&
    std::is_same<decltype(ChatMessage::message),std::string>::value, "Check ChatMessage destruction");
static_assert(
    sizeof(OnlineSession::OutgoingMessage)==8 &&
    __builtin_offsetof(OnlineSession::OutgoingMessage,message)==4 &&
    std::is_same<decltype(OnlineSession::OutgoingMessage::message),OnlineMessageRef>::value, "Check OnlineSession::OutgoingMessage destruction");
static_assert(
    sizeof(Online::CutscenePlayerState)==56 &&
    __builtin_offsetof(Online::CutscenePlayerState,bones)==32 &&
    std::is_same<decltype(Online::CutscenePlayerState::bones),std::vector<mat4>>::value, "Check Online::CutscenePlayerState destruction");
static_assert(
    sizeof(Online::CutscenePlayerState)==56 &&
    __builtin_offsetof(Online::CutscenePlayerState,visible)==0 &&
    sizeof(decltype(Online::CutscenePlayerState::visible))==1, "Check cutscene_player_state defaults");
static_assert(
    sizeof(Online::SavedVitals)==16 &&
    __builtin_offsetof(Online::SavedVitals,knocked_out)==0 &&
    sizeof(decltype(Online::SavedVitals::knocked_out))==4 &&
    __builtin_offsetof(Online::SavedVitals,temp_health)==4 &&
    sizeof(decltype(Online::SavedVitals::temp_health))==4 &&
    __builtin_offsetof(Online::SavedVitals,blood_health)==8 &&
    sizeof(decltype(Online::SavedVitals::blood_health))==4 &&
    __builtin_offsetof(Online::SavedVitals,permanent_health)==12 &&
    sizeof(decltype(Online::SavedVitals::permanent_health))==4, "Check saved_vitals defaults");
static_assert(sizeof(Online::ItemStreamState)==72, "Check Online::ItemStreamState destruction");
static_assert(
    sizeof(PackageHeader)==8 &&
    __builtin_offsetof(PackageHeader,message_ref)==4 &&
    std::is_same<decltype(PackageHeader::message_ref),OnlineMessageRef>::value, "Check PackageHeader destruction");
static_assert(
    sizeof(Online::DelayedSend)==56 &&
    __builtin_offsetof(Online::DelayedSend,data)==8 &&
    std::is_trivially_destructible<decltype(Online::DelayedSend::data)::value_type>::value &&
    sizeof(decltype(Online::DelayedSend::data))==24 &&
    alignof(decltype(Online::DelayedSend::data)::value_type)<=alignof(long double), "Check Online::DelayedSend destruction");
static_assert(
    sizeof(OnlineSession::IncomingMessage)==8 &&
    __builtin_offsetof(OnlineSession::IncomingMessage,message)==4 &&
    std::is_same<decltype(OnlineSession::IncomingMessage::message),OnlineMessageRef>::value, "Check OnlineSession::IncomingMessage destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<CharSnapshot::Morph>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<CheckpointBody>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<CheckpointPlacement>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<CheckpointPlayer>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ConnectionToBeClosed>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MovementObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Online::PendingRevive>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<std::pair<float, int>>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<int, double>) == 48, "container ABI");
static_assert(sizeof(std::map<int, std::string>) == 48, "container ABI");
static_assert(sizeof(std::set<unsigned char>) == 48, "container ABI");
static_assert(sizeof(std::vector<CheckpointBody>) == 24, "container ABI");
static_assert(sizeof(std::vector<CheckpointPlayer>) == 24, "container ABI");
static_assert(sizeof(std::vector<ConnectionToBeClosed>) == 24, "container ABI");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<Online::PendingRevive>) == 24, "container ABI");
static_assert(sizeof(std::vector<Online::ScriptApiDelivery>) == 24, "container ABI");
static_assert(sizeof(std::vector<Online::ScriptApiOutgoing>) == 24, "container ABI");
static_assert(sizeof(std::vector<PlayerState>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<float, int>>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(CheckpointBody)==20, "Rust element width");
static_assert(sizeof(CheckpointPlacement)==32, "Rust element width");
static_assert(sizeof(CheckpointPlayer)==36, "Rust element width");
static_assert(sizeof(ConnectionToBeClosed)==8, "Rust element width");
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(EntityDescriptionField) == 32, "Element size for EntityDescriptionField");
static_assert(sizeof(Online::HeldHit)==16, "Rust element width");
static_assert(sizeof(Online::LocalLobbyProfile)==40, "Rust element width");
static_assert(sizeof(Online::PendingRevive)==64, "Rust element width");
static_assert(sizeof(Online::ScriptApiDelivery)==72, "Rust element width");
static_assert(sizeof(Online::ScriptApiOutgoing)==72, "Rust element width");
static_assert(sizeof(char) == 1, "Element size for char");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(std::pair<float, int>)==8, "Rust element width");
static_assert(sizeof(std::string) == 32, "Element size for std::string");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");
static_assert(sizeof(vec3) == 12, "Element size for vec3");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<unsigned int, std::map<std::string, KeyState>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<unsigned int, std::map<std::string, KeyState>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, std::map<std::string, KeyState>>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(Online::Presence)==48 && alignof(Online::Presence)==8,"Session record layout");
static_assert(sizeof(Online::EditTally)==168 && alignof(Online::EditTally)==8,"Session record layout");
static_assert(sizeof(lc::TreeLayout<std::map<unsigned char, std::pair<double, int>>>::Node)==56 && sizeof(lc::TreeLayout<std::map<unsigned char, std::pair<double, int>>>::Value)==24 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned char, std::pair<double, int>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(Online::ItemStreamState)==72 && alignof(Online::ItemStreamState)==8,"Session record layout");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, unsigned char>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, unsigned char>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, unsigned char>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<unsigned char, std::string>>::Node)==72 && sizeof(lc::TreeLayout<std::map<unsigned char, std::string>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned char, std::string>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, double>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, double>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<int, double>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(Online::CutscenePlayerState)==56 && alignof(Online::CutscenePlayerState)==8,"Session record layout");
static_assert(sizeof(lc::TreeLayout<std::set<unsigned char>>::Node)==40 && sizeof(lc::TreeLayout<std::set<unsigned char>>::Value)==1, "Rust Tree node");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, int>>::Node)==16 && sizeof(lc::HashLayout<std::unordered_map<int, int>>::Value)==8 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, int>>::Value,second)==4, "Rust Hash node");
static_assert(sizeof(Online::OwnerOverrideEntry)==32 && alignof(Online::OwnerOverrideEntry)==8,"Session record layout");
static_assert(sizeof(AngelScriptUpdate)==32 && alignof(AngelScriptUpdate)==8,"Session record layout");
static_assert(sizeof(lc::HashLayout<std::unordered_map<std::string, unsigned int>>::Node)==56 && sizeof(lc::HashLayout<std::unordered_map<std::string, unsigned int>>::Value)==40 && __builtin_offsetof(lc::HashLayout<std::unordered_map<std::string, unsigned int>>::Value,second)==32, "Rust Hash entry");
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, double>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<int, double>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, double>>::Value,second)==8, "Rust Hash node");
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, vec3>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<int, vec3>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, vec3>>::Value,second)==4, "Rust Hash node");
static_assert(sizeof(lc::HashLayout<std::unordered_set<unsigned char>>::Node)==16 && sizeof(lc::HashLayout<std::unordered_set<unsigned char>>::Value)==1, "Rust Hash node");

static_assert(sizeof(Online::DelayedSend)==56, "Rust element width");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<CheckpointPlan, void (*)(CheckpointPlan *)>)==2*sizeof(void*),"deleter layout");

static_assert(sizeof(CharSnapshot::Vitals) == 80 && std::is_trivially_copyable<CharSnapshot::Vitals>::value, "Rust value assignment");
static_assert(sizeof(KeyState) == 12 && std::is_trivially_copyable<KeyState>::value, "Rust value assignment");
static_assert(sizeof(NetConnectionInfo) == 8 && std::is_trivially_copyable<NetConnectionInfo>::value, "Rust value assignment");

// Rust player_state.rs owns construction, copy, assignment and destruction.
static_assert(sizeof(PlayerState) == 72 && alignof(PlayerState) == 8 &&
              offsetof(PlayerState, player_id) == 0 && offsetof(PlayerState, peer_id) == 4 &&
              offsetof(PlayerState, local_index) == 8 && offsetof(PlayerState, team) == 12 &&
              offsetof(PlayerState, screen) == 16 && offsetof(PlayerState, connected) == 20 &&
              offsetof(PlayerState, is_bot) == 21 && offsetof(PlayerState, playername) == 24 &&
              offsetof(PlayerState, object_id) == 56 && offsetof(PlayerState, ping) == 60 &&
              offsetof(PlayerState, controller_id) == 64 && offsetof(PlayerState, camera_id) == 68 &&
              std::is_nothrow_move_constructible<PlayerState>::value,
              "shared player record");

namespace {

// The Rust snapshot codec and playback queue also serve SDK callers.
static_assert(sizeof(CharSnapshot::Frame) == 192 && alignof(CharSnapshot::Frame) == 8);
static_assert(sizeof(CharSnapshot::Buffer) == 464 && alignof(CharSnapshot::Buffer) == 8);
static_assert(sizeof(CharSnapshot::Rig) == 48 && sizeof(CharSnapshot::Buffer::RootPose)==28);
static_assert(sizeof(CharSnapshot::Bone) == 36 && sizeof(CharSnapshot::BoneLink) == 28);
static_assert(sizeof(CharSnapshot::Vitals) == 80 && sizeof(std::deque<CharSnapshot::Frame>) == 80);
static_assert(CharSnapshot::Buffer::kMaxFrames == 64 && CharSnapshot::Buffer::kLagWindow == 64);
namespace { namespace check_FRAME_ID { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, id)==0, "Check FRAME_ID offset"); } }
namespace { namespace check_FRAME_SRC_MS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, src_ms)==4, "Check FRAME_SRC_MS offset"); } }
namespace { namespace check_FRAME_SKELETON { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, skeleton)==8, "Check FRAME_SKELETON offset"); } }
namespace { namespace check_FRAME_POSITION { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, position)==12, "Check FRAME_POSITION offset"); } }
namespace { namespace check_FRAME_VELOCITY { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, velocity)==24, "Check FRAME_VELOCITY offset"); } }
namespace { namespace check_FRAME_FACING { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, facing)==36, "Check FRAME_FACING offset"); } }
namespace { namespace check_FRAME_HAS_MORPHS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, has_morphs)==72, "Check FRAME_HAS_MORPHS offset"); } }
namespace { namespace check_FRAME_RESUMED { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, resumed)==104, "Check FRAME_RESUMED offset"); } }
namespace { namespace check_FRAME_VITALS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, vitals)==108, "Check FRAME_VITALS offset"); } }
namespace { namespace check_FRAME_BONES { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, bones)==48, "Check FRAME_BONES offset"); } }
namespace { namespace check_FRAME_MORPHS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, morphs)==80, "Check FRAME_MORPHS offset"); } }
namespace { namespace check_RIG_LINKS { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, links)==0, "Check RIG_LINKS offset"); } }
namespace { namespace check_RIG_ORDER { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, order)==24, "Check RIG_ORDER offset"); } }
namespace { namespace check_BONE_TRANSLATION { using lc_type=CharSnapshot::Bone; static_assert(__builtin_offsetof(lc_type, translation)==16, "Check BONE_TRANSLATION offset"); } }
namespace { namespace check_BONE_DERIVED { using lc_type=CharSnapshot::Bone; static_assert(__builtin_offsetof(lc_type, derived)==33, "Check BONE_DERIVED offset"); } }
namespace { namespace check_BUFFER_GAPS { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, gaps_)==240, "Check BUFFER_GAPS offset"); } }
namespace { namespace check_BUFFER_LAGS { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, lags_)==160, "Check BUFFER_LAGS offset"); } }
namespace { namespace check_BUFFER_BRACKET_OFFSETS { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, bracket_offsets_)==320, "Check BUFFER_BRACKET_OFFSETS offset"); } }
namespace { namespace check_BUFFER_PLAY_OFFSET { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, play_offset_)==440, "Check BUFFER_PLAY_OFFSET offset"); } }
namespace { namespace check_BUFFER_FRAMES { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, frames_)==0, "Check BUFFER_FRAMES offset"); } }
namespace { namespace check_BUFFER_ROOT_HISTORY { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, root_history_)==80, "Check BUFFER_ROOT_HISTORY offset"); } }
namespace { namespace check_VITALS_VALID { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, valid)==0, "Check VITALS_VALID offset"); } }
namespace { namespace check_BUFFER_TARGET_OFFSET { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, target_offset_)==400, "Check BUFFER_TARGET_OFFSET offset"); } }
namespace { namespace check_BUFFER_LAST_NOW { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, last_now_)==448, "Check BUFFER_LAST_NOW offset"); } }
namespace { namespace check_BUFFER_RENDER_SRC { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, render_src_)==456, "Check BUFFER_RENDER_SRC offset"); } }
namespace { namespace check_BUFFER_LAST_POSITION { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, last_position_)==408, "Check BUFFER_LAST_POSITION offset"); } }
namespace { namespace check_BUFFER_RECOVERY_OFFSET { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, recovery_offset_)==420, "Check BUFFER_RECOVERY_OFFSET offset"); } }
namespace { namespace check_BUFFER_LAST_SAMPLED_NEWEST { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, last_sampled_newest_)==432, "Check BUFFER_LAST_SAMPLED_NEWEST offset"); } }
namespace { namespace check_BUFFER_STARTED { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, started_)==436, "Check BUFFER_STARTED offset"); } }
namespace { namespace check_BUFFER_EXTRAPOLATING { using lc_type=CharSnapshot::Buffer; static_assert(__builtin_offsetof(lc_type, extrapolating_)==437, "Check BUFFER_EXTRAPOLATING offset"); } }
}

static_assert(sizeof(Online::StreamRecord)==96 && sizeof(Online::StreamOwned)==320);
static_assert(alignof(Online::StreamRecord)==8 && alignof(Online::StreamOwned)==8);

#include <Online/Message/character_snapshots.h>
static_assert(sizeof(OnlineMessageBase)==8 && offsetof(OnlineMessageBase,cat)==4);
static_assert(static_cast<int>(OnlineMessageCategory::LEVEL_TRANSIENT)==1);
static_assert(sizeof(OnlineMessages::CharacterSnapshots)==32 &&
              __builtin_offsetof(OnlineMessages::CharacterSnapshots,records)==8);

static_assert(ClockSync::kMaxSamples == 16 && sizeof(ClockSync) == 80 &&
              sizeof(ClockSync::Sample) == 16 && offsetof(ClockSync::Sample, offset) == 8 &&
              offsetof(ClockSync, samples_) == 0, "Review online/clock_sync.rs");

static_assert(sizeof(Peer) == 152 && offsetof(Peer, clock) == 72 &&
              offsetof(Peer, current_ping_delta) == 68 && offsetof(Peer, should_send_state_messages) == 64 &&
              offsetof(Peer, last_sent_package_id) == 12 && offsetof(Peer, host_session_flags) == 16 &&
              sizeof(std::pair<const OnlineFlags, bool>) == 8 && sizeof(OnlineFlags) == 4 &&
              sizeof(std::_Rb_tree_node<std::pair<const OnlineFlags, bool>>) == 40 &&
              std::is_trivially_copyable<NetConnectionInfo>::value, "Review online/peer.rs");

// Player sight shares host storage. There is no C++ sight implementation.
#include <Online/weapon_inventory.h>
#include <Objects/riggedobject.h>
#include <imgui.h>
#include <Internal/timer.h>
namespace sight_contract {
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_script_getter)==968, "Check MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_WEAPON_INVENTORY_SLOTS { using lc_type=WeaponInventory; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check WEAPON_INVENTORY_SLOTS offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::array<ItemObject *, 4>) == 32, "Rust array end");
static_assert(sizeof(WeaponInventory) == 32 && std::is_trivially_copyable<WeaponInventory>::value, "Rust value assignment");

static_assert(sizeof(AttachmentSlot)==40 && alignof(AttachmentSlot)==8 &&
    offsetof(AttachmentSlot, pos)==0 && offsetof(AttachmentSlot,type)==12 &&
    offsetof(AttachmentSlot,attachment_ref)==16 && offsetof(AttachmentSlot,mirrored)==32);
}

// Incoming commands and queue storage use a shared Rust representation.
#include <Online/Message/player_input_message.h>
namespace player_input_contract {
static_assert(sizeof(OnlineMessages::PlayerInputMessage)==24 && sizeof(OnlineMessageBase)==8);
static_assert(static_cast<int>(OnlineMessageCategory::LEVEL_TRANSIENT)==1);
namespace { namespace check_PLAYER_INPUT_MESSAGE_DEPTH { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check PLAYER_INPUT_MESSAGE_DEPTH offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_DEPTH_COUNT { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, depth_count)==12, "Check PLAYER_INPUT_MESSAGE_DEPTH_COUNT offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_COUNT { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, count)==14, "Check PLAYER_INPUT_MESSAGE_COUNT offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_ID { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, id)==16, "Check PLAYER_INPUT_MESSAGE_ID offset"); } }
namespace { namespace check_PLAYER_INPUT_MESSAGE_PLAYER_ID { using lc_type=OnlineMessages::PlayerInputMessage; static_assert(__builtin_offsetof(lc_type, player_id)==20, "Check PLAYER_INPUT_MESSAGE_PLAYER_ID offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_ONLINE_SESSION_BINDING_NAME_MAP { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, binding_name_map_)==944, "Check ONLINE_SESSION_BINDING_NAME_MAP offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_INPUTS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_inputs)==504, "Check ONLINE_SESSION_PLAYER_INPUTS offset"); } }
static_assert(std::is_trivially_destructible<OnlineMessages::PlayerInputMessage>::value, "Rust static storage lifetime");
}

#include <Online/Message/camera_transform_message.h>
namespace camera_packet_contract {
static_assert(sizeof(OnlineMessages::CameraTransformMessage)==72);
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_X_ROTATION { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, x_rotation)==56, "Check CAMERA_TRANSFORM_MESSAGE_X_ROTATION offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_Y_ROTATION { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, y_rotation)==60, "Check CAMERA_TRANSFORM_MESSAGE_Y_ROTATION offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_PLAYER_ID { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, player_id)==64, "Check CAMERA_TRANSFORM_MESSAGE_PLAYER_ID offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_COMPACT { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, compact)==68, "Check CAMERA_TRANSFORM_MESSAGE_COMPACT offset"); } }
namespace { namespace check_ONLINE_MESSAGE_BASE_RELIABLE_DELIVERY { using lc_type=OnlineMessageBase; static_assert(__builtin_offsetof(lc_type, reliable_delivery)==0, "Check ONLINE_MESSAGE_BASE_RELIABLE_DELIVERY offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_POSITION { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, position)==8, "Check CAMERA_TRANSFORM_MESSAGE_POSITION offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_FLAT_FACING { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, flat_facing)==20, "Check CAMERA_TRANSFORM_MESSAGE_FLAT_FACING offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_FACING { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, facing)==32, "Check CAMERA_TRANSFORM_MESSAGE_FACING offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_UP { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, up)==44, "Check CAMERA_TRANSFORM_MESSAGE_UP offset"); } }
namespace { namespace check_CAMERA_TRANSFORM_MESSAGE_VALID { using lc_type=OnlineMessages::CameraTransformMessage; static_assert(__builtin_offsetof(lc_type, valid)==69, "Check CAMERA_TRANSFORM_MESSAGE_VALID offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_CAMERA_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, camera_id)==68, "Check PLAYER_STATE_CAMERA_ID offset"); } }
static_assert(std::is_trivially_destructible<OnlineMessages::CameraTransformMessage>::value, "Rust static storage lifetime");
}

static_assert(__builtin_offsetof(CharSnapshot::Buffer, render_src_) == 456 && sizeof(((CharSnapshot::Buffer*)nullptr)->render_src_) == 8, "Check BUFFER_RENDER_SRC view");
static_assert(__builtin_offsetof(OnlineMessages::EditorTransformChange, id) == 8 && sizeof(((OnlineMessages::EditorTransformChange*)nullptr)->id) == 4, "Check EDITOR_TRANSFORM_CHANGE_ID view");

static_assert(sizeof(AngelScriptUpdate) == 32, "Rust construction layout");
static_assert(sizeof(Online::TrackSample) == 40, "Rust construction layout");

static_assert(sizeof(std::tuple<int,int,std::string>)==40 && sizeof(AngelScriptUpdate)==32 &&
    offsetof(AngelScriptUpdate,data)==8 && sizeof(Online::ItemStreamState)==72, "Online update layout");

static_assert(sizeof(Online::TrackSample)==40 && offsetof(Online::Presence,ms)==40 && sizeof(Online::SelectedVariant)==64);

static_assert(sizeof(OnlineMessageRef)==4 &&
    sizeof(OnlineSession::IncomingMessage)==8 && sizeof(OnlineSession::OutgoingMessage)==8 &&
    offsetof(OnlineSession::IncomingMessage,message)==4 && offsetof(OnlineSession::OutgoingMessage,message)==4 &&
    sizeof(ChatMessage)==40 && offsetof(ChatMessage,message)==8);

static_assert(sizeof(OnlineSession)==1008 && alignof(OnlineSession)==8);
static_assert(sizeof(ClientConnectionManager)==56 && sizeof(PackageHeader)==8);
static_assert(__builtin_offsetof(OnlineSession, last_ping_id)==1004);

static_assert(sizeof(Online)==7072 && alignof(Online)==8);
static_assert(sizeof(OnlineFileTransferHandler)==sizeof(std::fstream) && sizeof(std::fstream)==528);
static_assert(Online::kScriptChannelMax==64 && Online::kScriptTextMax==16384);
static_assert(__builtin_offsetof(Online,online_file_transfer_handler)==3288);
static_assert(__builtin_offsetof(Online,client_key_down_map_state)==4168);
static_assert(__builtin_offsetof(Online,campaign_difficulty_state)==5800);
static_assert(__builtin_offsetof(Online,mode_challenge_state)==5816);
static_assert(__builtin_offsetof(Online,mode_settings_)==5832);
static_assert(__builtin_offsetof(Online,lobby_variants_)==5880);
static_assert(__builtin_offsetof(Online,difficulty_hud_state)==5944);
static_assert(__builtin_offsetof(Online,coop_regroup_anchor)==5968);
static_assert(__builtin_offsetof(Online,coop_regroup_waiting)==5976);
static_assert(__builtin_offsetof(Online,campaign_faction_state)==6536);
static_assert(__builtin_offsetof(Online,lobby_host_controls_teams_)==6598);
static_assert(__builtin_offsetof(Online,lobby_authority_)==6600);
static_assert(__builtin_offsetof(Online,migration_saved_players_)==6656);
static_assert(__builtin_offsetof(Online,migration_saved_authority_)==6704);
static_assert(__builtin_offsetof(Online,lobby_map_)==6888);
