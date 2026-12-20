// ABI storage, native library calls and class dispatch for XML/lobby_layouts.
// Game logic lives in ../src/xml/lobby_layouts.rs.
#include "support.h"
// Lobby map layouts are derived before scripts start, on every peer. Apache-2.0.
#include <XML/lobby_layouts.h>
#include <AI/navmesh.h>
#include <Asset/Asset/item.h>
#include <Main/engine.h>
#include <Editors/map_editor.h>
#include <Game/levelinfo.h>
#include <Internal/filesystem.h>
#include <Internal/levelxml.h>
#include <Main/scenegraph.h>
#include <Objects/movementobject.h>
// Competitive spawn influences shared by deathmatch and capture the flag. Apache-2.0.

#include <Math/vec3math.h>
#include <algorithm>
#include <cmath>
#include <limits>
#include <vector>

class SceneGraph;
namespace CompetitiveSpawn {
// Walkable perimeter clamped to the authored part of the level. Returns an
// empty list and the original center when there is no connected navmesh.
std::vector<vec3> Perimeter(SceneGraph* graph, const vec3& origin, vec3& center, vec3& half_extent);

// Friendly fields attract a spawn. Any hostile field vetoes the location,
// including places covered by several friendly fields or another team's base.
struct Field { vec3 pos; float radius; bool friendly, base; bool contested = false; };
static_assert(sizeof(vec3)==12 && sizeof(Field)==20 && offsetof(Field, contested)==18);
} // namespace CompetitiveSpawn

#include <Online/weapon_categories.h>
#include <Physics/bulletworld.h>
#include <Scripting/scriptparams.h>
#include <algorithm>
#include <set>

namespace LobbyLayouts {
namespace {

// Disconnect *before* the allocator can reuse any of the removed IDs. Otherwise
// the first new pickup may silently become an authored character's hip item.

}  // namespace

}  // namespace LobbyLayouts

namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ID { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ITEM_CONNECTION_DATA_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_NAV_PATH_SUCCESS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, success)==48, "Check NAV_PATH_SUCCESS offset"); } }
namespace { namespace check_NAV_PATH_WAYPOINTS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, waypoints)==0, "Check NAV_PATH_WAYPOINTS offset"); } }
namespace { namespace check_LEVEL_INFO_TERRAIN_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, terrain_info_)==376, "Check LEVEL_INFO_TERRAIN_INFO offset"); } }
namespace { namespace check_TERRAIN_INFO_COLORMAP { using lc_type=TerrainInfo; static_assert(__builtin_offsetof(lc_type, colormap)==40, "Check TERRAIN_INFO_COLORMAP offset"); } }
namespace { namespace check_LEVEL_INFO_DESC_LIST { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, desc_list_)==656, "Check LEVEL_INFO_DESC_LIST offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_)==128, "Check LEVEL_INFO_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_SCRIPT_PATHS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, script_paths_)==728, "Check LEVEL_INFO_SCRIPT_PATHS offset"); } }
namespace { namespace check_LEVEL_INFO_NPC_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, npc_script_)==192, "Check LEVEL_INFO_NPC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_PC_SCRIPT { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, pc_script_)==160, "Check LEVEL_INFO_PC_SCRIPT offset"); } }
namespace { namespace check_LEVEL_INFO_SPM { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, spm_)==680, "Check LEVEL_INFO_SPM offset"); } }
namespace { namespace check_LEVEL_INFO_AMBIENT_SOUNDS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, ambient_sounds_)==288, "Check LEVEL_INFO_AMBIENT_SOUNDS offset"); } }
namespace { namespace check_LEVEL_INFO_RECENTLY_CREATED_ITEMS { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, recently_created_items_)==752, "Check LEVEL_INFO_RECENTLY_CREATED_ITEMS offset"); } }
namespace { namespace check_LEVEL_INFO_OUT_OF_DATE_INFO { using lc_type=LevelInfo; static_assert(__builtin_offsetof(lc_type, out_of_date_info_)==592, "Check LEVEL_INFO_OUT_OF_DATE_INFO offset"); } }
namespace { namespace check_OUT_OF_DATE_INFO_NAV_MESH { using lc_type=OutOfDateInfo; static_assert(__builtin_offsetof(lc_type, nav_mesh)==2, "Check OUT_OF_DATE_INFO_NAV_MESH offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_CATEGORY_SKINS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, skins)==112, "Check CATEGORY_SKINS offset"); } }
namespace { namespace check_SKIN_PATH { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, path)==96, "Check SKIN_PATH offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::string, ScriptParam>) == 48, "container ABI");
static_assert(sizeof(std::vector<ItemConnectionData>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(std::pair<std::string, std::string>)==64, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
static_assert(sizeof(EntityDescriptionFieldType)==4,"braced range stride");
static_assert(sizeof(EntityType)==4,"braced range stride");
static_assert(sizeof(std::initializer_list<EntityDescriptionFieldType>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::initializer_list<EntityType>)==2*sizeof(void*),"braced range layout");
