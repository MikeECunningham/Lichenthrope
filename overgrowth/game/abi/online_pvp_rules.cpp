// ABI storage, native library calls and class dispatch for Online/pvp_rules.
// Game logic lives in ../src/online/pvp_rules.rs.
#include "support.h"
// Runtime trait layers are owned by the host. Only transitions and late-join
// refreshes cross the wire. Every peer resolves the same validated rules.
#include <Online/pvp_settings.h>
#include <Online/online.h>
#include <Online/match_score.h>
#include <Online/weapon_categories.h>
#include <Editors/map_editor.h>
#include <Main/scenegraph.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Internal/timer.h>
#include <JSON/json.h>
#include <limits>
#include <map>
#include <random>
#include <sstream>
extern Timer game_timer;

namespace PvPRules {
namespace {
using std::string;
}  // namespace

} // namespace PvPRules

namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_LOBBY_SLOT_UID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, uid)==8, "Check LOBBY_SLOT_UID offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_CATEGORY_SHOP { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, shop)==100, "Check CATEGORY_SHOP offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ItemObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<ItemObject *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ItemObject *) == 8, "Element size for ItemObject *");
