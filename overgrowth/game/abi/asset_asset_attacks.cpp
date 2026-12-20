// ABI storage, native library calls and class dispatch for Asset/Asset/attacks.
// Game logic lives in ../src/asset/asset/attacks.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: attacks.cpp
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
#include "attacks.h"

#include <Asset/Asset/animation.h>
#include <Asset/Asset/reactions.h>

#include <XML/xml_helper.h>
#include <Math/vec3math.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <string>

using std::string;


// Wolfire Games LLC, 2022. Apache-2.0. TinyXML borrowed views.
using Element = const TiXmlElement*;
using Attr = const TiXmlAttribute*;
struct LichAttack {
    const char* paths[9];
    int height, direction;
    bool flags[6], has_cut, has_stab;
    int cut_type, stab_type;
    float impact[3], cut[3], stab[3], ranges[4][2];
};
static_assert(sizeof(LichAttack) == 168, "assets.rs attack layout");
extern "C" {
void lich_attack(Element, LichAttack*);
Element lich_xml_child(Element e);
Element lich_xml_next(Element e);
const char* lich_xml_key(Element e);
const char* lich_xml_text(Element e);
const char* lich_xml_get(Element e, const char* k);
int lich_xml_float(Element e, const char* k, float* v);
int lich_xml_int(Element e, const char* k, int* v);
Attr lich_xml_first_attr(Element e);
Attr lich_xml_next_attr(Attr a);
const char* lich_xml_attr_key(Attr a);
const char* lich_xml_attr_val(Attr a);
bool lich_xml_attack_test(const char* text, LichAttack* out);
}


namespace { namespace check_ATTACK_UNBLOCKED_ANIM_PATH { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, unblocked_anim_path)==88, "Check ATTACK_UNBLOCKED_ANIM_PATH offset"); } }
namespace { namespace check_ATTACK_BLOCKED_ANIM_PATH { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, blocked_anim_path)==120, "Check ATTACK_BLOCKED_ANIM_PATH offset"); } }
namespace { namespace check_ATTACK_HEIGHT { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, height)==248, "Check ATTACK_HEIGHT offset"); } }
namespace { namespace check_ATTACK_DIRECTION { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, direction)==252, "Check ATTACK_DIRECTION offset"); } }
namespace { namespace check_ATTACK_SWAP_STANCE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, swap_stance)==256, "Check ATTACK_SWAP_STANCE offset"); } }
namespace { namespace check_ATTACK_SWAP_STANCE_BLOCKED { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, swap_stance_blocked)==257, "Check ATTACK_SWAP_STANCE_BLOCKED offset"); } }
namespace { namespace check_ATTACK_REACTION { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, reaction)==296, "Check ATTACK_REACTION offset"); } }
namespace { namespace check_ATTACK_IMPACT_DIR { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, impact_dir)==328, "Check ATTACK_IMPACT_DIR offset"); } }
namespace { namespace check_ATTACK_HAS_CUT_PLANE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, has_cut_plane)==420, "Check ATTACK_HAS_CUT_PLANE offset"); } }
namespace { namespace check_ATTACK_HAS_STAB_DIR { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, has_stab_dir)==428, "Check ATTACK_HAS_STAB_DIR offset"); } }
namespace { namespace check_ATTACK_CUT_PLANE_TYPE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, cut_plane_type)==424, "Check ATTACK_CUT_PLANE_TYPE offset"); } }
namespace { namespace check_ATTACK_STAB_TYPE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, stab_type)==444, "Check ATTACK_STAB_TYPE offset"); } }
namespace { namespace check_ATTACK_SHARP_DAMAGE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, sharp_damage)==340, "Check ATTACK_SHARP_DAMAGE offset"); } }
namespace { namespace check_ATTACK_BLOCK_DAMAGE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, block_damage)==348, "Check ATTACK_BLOCK_DAMAGE offset"); } }
namespace { namespace check_ATTACK_DAMAGE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, damage)==356, "Check ATTACK_DAMAGE offset"); } }
namespace { namespace check_ATTACK_FORCE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, force)==364, "Check ATTACK_FORCE offset"); } }
namespace { namespace check_ATTACK_UNBLOCKABLE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, unblockable)==258, "Check ATTACK_UNBLOCKABLE offset"); } }
namespace { namespace check_ATTACK_FLESH_UNBLOCKABLE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, flesh_unblockable)==259, "Check ATTACK_FLESH_UNBLOCKABLE offset"); } }
namespace { namespace check_ATTACK_MOBILE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, mobile)==260, "Check ATTACK_MOBILE offset"); } }
namespace { namespace check_ATTACK_MATERIALEVENT { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, materialevent)==376, "Check ATTACK_MATERIALEVENT offset"); } }
namespace { namespace check_LICH_ATTACK_PATHS { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, paths)==0, "Check LICH_ATTACK_PATHS offset"); } }
namespace { namespace check_ATTACK_THROW_ANIM_PATH { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, throw_anim_path)==152, "Check ATTACK_THROW_ANIM_PATH offset"); } }
namespace { namespace check_ATTACK_THROWN_ANIM_PATH { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, thrown_anim_path)==184, "Check ATTACK_THROWN_ANIM_PATH offset"); } }
namespace { namespace check_ATTACK_THROWN_COUNTER_ANIM_PATH { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, thrown_counter_anim_path)==216, "Check ATTACK_THROWN_COUNTER_ANIM_PATH offset"); } }
namespace { namespace check_ATTACK_ALTERNATE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, alternate)==264, "Check ATTACK_ALTERNATE offset"); } }
namespace { namespace check_ATTACK_SPECIAL { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, special)==56, "Check ATTACK_SPECIAL offset"); } }
namespace { namespace check_LICH_ATTACK_HEIGHT { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, height)==72, "Check LICH_ATTACK_HEIGHT offset"); } }
namespace { namespace check_LICH_ATTACK_DIRECTION { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, direction)==76, "Check LICH_ATTACK_DIRECTION offset"); } }
namespace { namespace check_LICH_ATTACK_FLAGS { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, flags)==80, "Check LICH_ATTACK_FLAGS offset"); } }
namespace { namespace check_ATTACK_AS_LAYER { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, as_layer)==261, "Check ATTACK_AS_LAYER offset"); } }
namespace { namespace check_LICH_ATTACK_HAS_CUT { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, has_cut)==86, "Check LICH_ATTACK_HAS_CUT offset"); } }
namespace { namespace check_LICH_ATTACK_HAS_STAB { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, has_stab)==87, "Check LICH_ATTACK_HAS_STAB offset"); } }
namespace { namespace check_LICH_ATTACK_CUT_TYPE { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, cut_type)==88, "Check LICH_ATTACK_CUT_TYPE offset"); } }
namespace { namespace check_LICH_ATTACK_STAB_TYPE { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, stab_type)==92, "Check LICH_ATTACK_STAB_TYPE offset"); } }
namespace { namespace check_LICH_ATTACK_IMPACT { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, impact)==96, "Check LICH_ATTACK_IMPACT offset"); } }
namespace { namespace check_LICH_ATTACK_CUT { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, cut)==108, "Check LICH_ATTACK_CUT offset"); } }
namespace { namespace check_ATTACK_CUT_PLANE { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, cut_plane)==408, "Check ATTACK_CUT_PLANE offset"); } }
namespace { namespace check_LICH_ATTACK_STAB { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, stab)==120, "Check LICH_ATTACK_STAB offset"); } }
namespace { namespace check_ATTACK_STAB_DIR { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, stab_dir)==432, "Check ATTACK_STAB_DIR offset"); } }
namespace { namespace check_LICH_ATTACK_RANGES { using lc_type=LichAttack; static_assert(__builtin_offsetof(lc_type, ranges)==132, "Check LICH_ATTACK_RANGES offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, asset_info_return_paths, AssetInfo, &AssetInfo::ReturnPaths, LichField::none, LichField::address);

static_assert(sizeof(Attack)==448 && alignof(Attack)==8,"asset object storage");
