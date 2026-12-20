// ABI storage, native library calls and class dispatch for Online/weapon_categories.
// Game logic lives in ../src/online/weapon_categories.rs.
#include "support.h"
#include <Online/weapon_categories.h>

#include <Internal/filesystem.h>
#include <Internal/modloading.h>
#include <Logging/logdata.h>
#include <Online/online_utility.h>
#include <tinyxml.h>
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <limits>
#include <map>
#include <set>

// Read-only views populated by online/weapon_categories/storage.rs.
static_assert(sizeof(WeaponCategories::Category)==136 && sizeof(WeaponCategories::Skin)==136);
static_assert(WeaponCategories::kLegacyCount==36);
static_assert(sizeof(TiXmlDocument)==160 && sizeof(Path)==4108);
namespace { namespace check_CATEGORY_ID { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CATEGORY_ID offset"); } }
namespace { namespace check_CATEGORY_LABEL { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, label)==32, "Check CATEGORY_LABEL offset"); } }
namespace { namespace check_CATEGORY_PRICE_FAMILY { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, price_family)==64, "Check CATEGORY_PRICE_FAMILY offset"); } }
namespace { namespace check_CATEGORY_SHOP { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, shop)==100, "Check CATEGORY_SHOP offset"); } }
namespace { namespace check_CATEGORY_OFFHAND { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, offhand)==101, "Check CATEGORY_OFFHAND offset"); } }
namespace { namespace check_CATEGORY_RARITY { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, rarity)==96, "Check CATEGORY_RARITY offset"); } }
namespace { namespace check_SKIN_ID { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, id)==0, "Check SKIN_ID offset"); } }
namespace { namespace check_SKIN_LABEL { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, label)==32, "Check SKIN_LABEL offset"); } }
namespace { namespace check_SKIN_PATH { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, path)==96, "Check SKIN_PATH offset"); } }
namespace { namespace check_SKIN_ARTWORK { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, artwork)==64, "Check SKIN_ARTWORK offset"); } }
namespace { namespace check_SKIN_RARITY { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, rarity)==128, "Check SKIN_RARITY offset"); } }
namespace { namespace check_CATEGORY_SKINS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, skins)==112, "Check CATEGORY_SKINS offset"); } }
namespace { namespace check_CATEGORY_GRIP_HANDS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, grip_hands)==104, "Check CATEGORY_GRIP_HANDS offset"); } }
namespace { namespace check_CATEGORY_CAN_SHEATHE { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, can_sheathe)==108, "Check CATEGORY_CAN_SHEATHE offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_PATH { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, path)==264, "Check MOD_INSTANCE_PATH offset"); } }
