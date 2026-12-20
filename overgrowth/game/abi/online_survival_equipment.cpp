// ABI storage, native library calls and class dispatch for Online/survival_equipment.
// Game logic lives in ../src/online/survival_equipment.rs.
#include "support.h"

// Physical weapons of defeated Survival fighters. Apache-2.0.
#include <Online/survival_equipment.h>
#include <Online/weapon_inventory.h>
#include <Online/online.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>

namespace SurvivalEquipment {


}  // namespace SurvivalEquipment

namespace { namespace check_WEAPON_INVENTORY_SLOTS { using lc_type=WeaponInventory; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check WEAPON_INVENTORY_SLOTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, movement_object_disconnect, MovementObject, &MovementObject::Disconnect, LichField::flag, LichField::address, LichField::flag, LichField::flag);

static_assert(sizeof(std::array<ItemObject *, 4>) == 32, "Rust array end");
