// ABI storage, native library calls and class dispatch for Online/edit_sync.
// Game logic lives in ../src/online/edit_sync.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: edit_sync.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: Building a level together (see edit_sync.h)
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include "edit_sync.h"

#include <Online/online.h>
#include <Main/scenegraph.h>
#include <Editors/map_editor.h>
#include <Editors/sky_editor.h>
#include <Editors/actors_editor.h>
#include <Editors/save_state.h>
#include <Game/level.h>
#include <Graphics/sky.h>
#include <Objects/object.h>
#include <Scripting/scriptparams.h>
#include <Logging/logdata.h>

#include <cstring>
#include <functional>
#include <set>

namespace {

// ---- descriptions as bytes: [fields][children], every length checked when read (network input)

// ---- the object ids a description holds: its own, its children's, and its connections

// What each machine works out itself when it draws: a reflection capture's average colours, read
// back from its own render. Never compared or sent, else every render looks like an edit (and the
// copy made from it renders again, on every machine, forever)

}  // namespace

// ---- what this machine has ----------------------------------------------------------------

// The objects the undo history keeps (top-level, not excluded), less the players' characters
// (the online layer runs those); the sky editor's state; the level's parameters

// What changes by itself while the game runs: characters, items, hotspots (their scripts' params).
// An edit to one counts only while a builder holds it

// ---- sending -------------------------------------------------------------------------------

// ---- applying ------------------------------------------------------------------------------

// A builder's batch: checked, applied in order (removals, changes, the sky and the level's
// parameters, new objects), and the result sent to everyone, the builder too. New objects get
// fresh ids, except ids this batch removed (a group taking objects in keeps their ids)

// The host's word: applied unless it is already so (our own change coming back). Ids are the
// host's: an id free here is used as it is, a taken one gets a new id and a translation

// An undo or redo goes as an edit of its own: the host applies it (and refuses what another
// builder holds); everyone gets the result, so do we

namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ID { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ITEM_CONNECTION_DATA_ID offset"); } }
namespace { namespace check_NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID { using lc_type=NavMeshConnectionData; static_assert(__builtin_offsetof(lc_type, other_object_id)==0, "Check NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID offset"); } }
namespace { namespace check_ENTRY_KIND { using lc_type=EditSync::Entry; static_assert(__builtin_offsetof(lc_type, kind)==0, "Check ENTRY_KIND offset"); } }
namespace { namespace check_ENTRY_ID { using lc_type=EditSync::Entry; static_assert(__builtin_offsetof(lc_type, id)==4, "Check ENTRY_ID offset"); } }
namespace { namespace check_ENTRY_BYTES { using lc_type=EditSync::Entry; static_assert(__builtin_offsetof(lc_type, bytes)==8, "Check ENTRY_BYTES offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_SKY_EDITOR { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, sky_editor_)==176, "Check MAP_EDITOR_SKY_EDITOR offset"); } }
namespace { namespace check_SAVED_CHUNK_DESC { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, desc)==16, "Check SAVED_CHUNK_DESC offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_EDIT_SYNC_PENDING { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, pending_)==24, "Check EDIT_SYNC_PENDING offset"); } }
namespace { namespace check_EDIT_SYNC_UNDO { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, undo_)==368, "Check EDIT_SYNC_UNDO offset"); } }
namespace { namespace check_EDIT_SYNC_REDO { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, redo_)==392, "Check EDIT_SYNC_REDO offset"); } }
namespace { namespace check_EDIT_SYNC_EDITED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, edited_)==320, "Check EDIT_SYNC_EDITED offset"); } }
namespace { namespace check_EDIT_SYNC_PARAMS_EDITED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, params_edited_)==417, "Check EDIT_SYNC_PARAMS_EDITED offset"); } }
namespace { namespace check_EDIT_SYNC_SKY_EDITED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, sky_edited_)==416, "Check EDIT_SYNC_SKY_EDITED offset"); } }
namespace { namespace check_EDIT_SYNC_HAVE_KNOWN { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, have_known_)==48, "Check EDIT_SYNC_HAVE_KNOWN offset"); } }
namespace { namespace check_EDIT_SYNC_KNOWN { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, known_)==56, "Check EDIT_SYNC_KNOWN offset"); } }
namespace { namespace check_EDIT_SYNC_KNOWN_SKY { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, known_sky_)==112, "Check EDIT_SYNC_KNOWN_SKY offset"); } }
namespace { namespace check_EDIT_SYNC_KNOWN_PARAMS { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, known_params_)==144, "Check EDIT_SYNC_KNOWN_PARAMS offset"); } }
namespace { namespace check_EDIT_SYNC_SELECTED_BEFORE { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, selected_before_)==176, "Check EDIT_SYNC_SELECTED_BEFORE offset"); } }
namespace { namespace check_EDIT_SYNC_DYNAMIC { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, dynamic_)==224, "Check EDIT_SYNC_DYNAMIC offset"); } }
namespace { namespace check_EDIT_SYNC_PREVIEWED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, previewed_)==272, "Check EDIT_SYNC_PREVIEWED offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const int, unsigned char>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_EDIT_SYNC_SCANS { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, scans)==4, "Check EDIT_SYNC_SCANS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const int, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const int, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_STEP_BACK { using lc_type=EditSync::Step; static_assert(__builtin_offsetof(lc_type, back)==0, "Check STEP_BACK offset"); } }
namespace { namespace check_STEP_FORTH { using lc_type=EditSync::Step; static_assert(__builtin_offsetof(lc_type, forth)==24, "Check STEP_FORTH offset"); } }
namespace { namespace check_STEP_PENDING_NEW { using lc_type=EditSync::Step; static_assert(__builtin_offsetof(lc_type, pending_new)==48, "Check STEP_PENDING_NEW offset"); } }
namespace { namespace check_EDIT_SYNC_APPLYING { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, applying)==0, "Check EDIT_SYNC_APPLYING offset"); } }
namespace { namespace check_EDIT_SYNC_BATCHES_SENT { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, batches_sent)==8, "Check EDIT_SYNC_BATCHES_SENT offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const int, unsigned char>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PENDING_ORIGIN { using lc_type=EditSync::Pending; static_assert(__builtin_offsetof(lc_type, origin)==0, "Check PENDING_ORIGIN offset"); } }
namespace { namespace check_PENDING_FROM_PEER { using lc_type=EditSync::Pending; static_assert(__builtin_offsetof(lc_type, from_peer)==4, "Check PENDING_FROM_PEER offset"); } }
namespace { namespace check_PENDING_BLOB { using lc_type=EditSync::Pending; static_assert(__builtin_offsetof(lc_type, blob)==8, "Check PENDING_BLOB offset"); } }
namespace { namespace check_EDIT_SYNC_BATCHES_APPLIED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, batches_applied)==12, "Check EDIT_SYNC_BATCHES_APPLIED offset"); } }
namespace { namespace check_SAVED_CHUNK_TYPE { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, type)==8, "Check SAVED_CHUNK_TYPE offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SCENE_GRAPH_TERRAIN_OBJECT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, terrain_object_)==264, "Check SCENE_GRAPH_TERRAIN_OBJECT offset"); } }
namespace { namespace check_EDIT_SYNC_REFUSED { using lc_type=EditSync; static_assert(__builtin_offsetof(lc_type, refused)==16, "Check EDIT_SYNC_REFUSED offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_3 offset"); } }
static_assert(
    sizeof(EditSync::Entry)==40 &&
    __builtin_offsetof(EditSync::Entry,bytes)==8 &&
    std::is_same<decltype(EditSync::Entry::bytes),std::string>::value, "Check EditSync::Entry destruction");
static_assert(
    sizeof(EditSync::Entry)==40 &&
    __builtin_offsetof(EditSync::Entry,bytes)==8 &&
    sizeof(decltype(EditSync::Entry::bytes))==32, "Check entry defaults");
static_assert(
    sizeof(EditSync::Step)==56 &&
    __builtin_offsetof(EditSync::Step,back)==0 &&
    std::is_same<decltype(EditSync::Step::back),std::vector<EditSync::Entry>>::value &&
    __builtin_offsetof(EditSync::Step,forth)==24 &&
    std::is_same<decltype(EditSync::Step::forth),std::vector<EditSync::Entry>>::value, "Check EditSync::Step destruction");
static_assert(
    sizeof(EditSync::Pending)==40 &&
    __builtin_offsetof(EditSync::Pending,blob)==8 &&
    std::is_same<decltype(EditSync::Pending::blob),std::string>::value, "Check EditSync::Pending destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<NavMeshConnectionData>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<SavedChunk>) == 24, "container ABI");
static_assert(sizeof(std::map<std::string, ScriptParam>) == 48, "container ABI");
static_assert(sizeof(std::unordered_map<int, std::string>) == 56, "container ABI");
static_assert(sizeof(std::vector<EditSync::Entry>) == 24, "container ABI");
static_assert(sizeof(std::vector<EditSync::Pending>) == 24, "container ABI");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<ItemConnectionData>) == 24, "container ABI");
static_assert(sizeof(std::vector<NavMeshConnectionData>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EditSync::Entry)==40, "Rust element width");
static_assert(sizeof(EditSync::Pending)==40, "Rust element width");
static_assert(sizeof(EditSync::Step)==56, "Rust element width");
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(EntityDescriptionField) == 32, "Element size for EntityDescriptionField");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<int, unsigned char>>::Node)==40 && sizeof(lc::TreeLayout<std::map<int, unsigned char>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<int, unsigned char>>::Value,second)==4, "Rust Tree node");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, std::string>>::Node)==48 && sizeof(lc::HashLayout<std::unordered_map<int, std::string>>::Value)==40 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, std::string>>::Value,second)==8, "Rust Hash node");


static_assert(sizeof(EditSync::Step) == 56, "Rust construction layout");
static_assert(sizeof(EditSync::Step)==56, "Reverse iterator stride");

static_assert(sizeof(EditSync)==424 && alignof(EditSync)==8);
