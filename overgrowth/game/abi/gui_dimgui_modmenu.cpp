// ABI storage, native library calls and class dispatch for GUI/dimgui/modmenu.
// Game logic lives in ../src/gui/dimgui/modmenu.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: modmenu.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#include "modmenu.h"

#include <Internal/modloading.h>
#include <Internal/common.h>
#include <Internal/modid.h>
#include <Internal/config.h>

#include <Steam/steamworks.h>
#include <Steam/ugc_item.h>

#include <Main/engine.h>
#include <Graphics/textures.h>
#include <Utility/flat_hash_map.hpp>

#include <imgui.h>
#include <imgui_internal.h>

extern bool show_mod_menu;


static int update_to_currently_selected_visbility = 2;

typedef std::vector<std::pair<const char*, std::vector<ModInstance*> > > CategorizedModsList;

const int kIterationsPerModListCheck = 30;

typedef ska::flat_hash_map<ModInstance*, bool> ModCanActivateCheckCacheMap;

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const char *, std::vector<ModInstance *>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MOD_INSTANCE_MODSOURCE { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, modsource)==256, "Check MOD_INSTANCE_MODSOURCE offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<ModInstance *, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const char *, std::vector<ModInstance *>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_MOD_ID_ID { using lc_type=ModID; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MOD_ID_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_NAME { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, name)==361, "Check MOD_INSTANCE_NAME offset"); } }
namespace { namespace check_IM_GUI_STYLE_COLORS { using lc_type=ImGuiStyle; static_assert(__builtin_offsetof(lc_type, Colors)==200, "Check IM_GUI_STYLE_COLORS offset"); } }
namespace { namespace check_MOD_INSTANCE_VERSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, version)==555, "Check MOD_INSTANCE_VERSION offset"); } }
namespace { namespace check_PARAMETER_NAME { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, name)==0, "Check PARAMETER_NAME offset"); } }
namespace { namespace check_PARAMETER_TYPE { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, type)==33, "Check PARAMETER_TYPE offset"); } }
namespace { namespace check_PARAMETER_VALUE { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, value)==50, "Check PARAMETER_VALUE offset"); } }
namespace { namespace check_PARAMETER_PARAMETERS { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, parameters)==184, "Check PARAMETER_PARAMETERS offset"); } }
namespace { namespace check_MOD_INSTANCE_PATH { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, path)==264, "Check MOD_INSTANCE_PATH offset"); } }
namespace { namespace check_MOD_INSTANCE_THUMBNAIL { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, thumbnail)==8717, "Check MOD_INSTANCE_THUMBNAIL offset"); } }
namespace { namespace check_ENGINE_SPAWNER_THUMBNAIL { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, spawner_thumbnail)==128, "Check ENGINE_SPAWNER_THUMBNAIL offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_CATEGORY { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, category)==490, "Check MOD_INSTANCE_CATEGORY offset"); } }
namespace { namespace check_MOD_INSTANCE_AUTHOR { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, author)==588, "Check MOD_INSTANCE_AUTHOR offset"); } }
namespace { namespace check_MOD_INSTANCE_MOD_DEPENDENCIES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, mod_dependencies)==8968, "Check MOD_INSTANCE_MOD_DEPENDENCIES offset"); } }
namespace { namespace check_MOD_DEPENDENCY_ID { using lc_type=ModInstance::ModDependency; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MOD_DEPENDENCY_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_SUPPORTED_VERSIONS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, supported_versions)==8920, "Check MOD_INSTANCE_SUPPORTED_VERSIONS offset"); } }
namespace { namespace check_MOD_INSTANCE_LEVELS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, levels)==9040, "Check MOD_INSTANCE_LEVELS offset"); } }
namespace { namespace check_MOD_INSTANCE_CAMPAIGNS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, campaigns)==9064, "Check MOD_INSTANCE_CAMPAIGNS offset"); } }
namespace { namespace check_MOD_INSTANCE_ITEMS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, items)==9016, "Check MOD_INSTANCE_ITEMS offset"); } }
namespace { namespace check_ITEM_TITLE { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, title)==0, "Check ITEM_TITLE offset"); } }
namespace { namespace check_LEVEL_TITLE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, title)==33, "Check LEVEL_TITLE offset"); } }
namespace { namespace check_CAMPAIGN_TITLE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, title)==65, "Check CAMPAIGN_TITLE offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_LEVEL_PARAMETER { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, parameter)==616, "Check LEVEL_PARAMETER offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_PARAMETER { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, parameter)==952, "Check CAMPAIGN_PARAMETER offset"); } }
namespace { namespace check_MOD_INSTANCE_MANIFEST { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, manifest)==9136, "Check MOD_INSTANCE_MANIFEST offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<ModInstance *>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<const char *, std::vector<ModInstance *>>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ModInstance *) == 8, "Element size for ModInstance *");
static_assert(sizeof(std::pair<const char *, std::vector<ModInstance *>>)==32, "Rust element width");

static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");

static_assert(sizeof(CategorizedModsList)==24 && sizeof(ModCanActivateCheckCacheMap)==32,"static storage layout");
