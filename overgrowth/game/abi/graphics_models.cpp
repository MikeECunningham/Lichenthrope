// ABI storage, native library calls and class dispatch for Graphics/models.
// Game logic lives in ../src/graphics/models.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: models.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The models class keeps track of all loaded models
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
#include "models.h"

#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Graphics/simplify.hpp>
#include <Compat/compat.h>
#include <Logging/logdata.h>
#include <Utility/waveform_obj_serializer.h>

#ifdef _MSC_VER
#pragma warning(push)
#pragma warning(disable : 4244)
#pragma warning(disable : 4291)
#endif

#ifdef __GNU_LIBRARY__
#define HAVE_RINT
#endif

#ifdef _MSC_VER
#pragma warning(pop)
#endif

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------


// Load a model and return its ID


// Return the radius of a model


// (Overgrowth Online: find, not operator[], which inserts: a lookup that only reads,
// safe from several threads while nothing loads or frees models)


namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODELS_NAME_MAP { using lc_type=Models; static_assert(__builtin_offsetof(lc_type, name_map)==32, "Check MODELS_NAME_MAP offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MODEL_DATA_MODEL { using lc_type=ModelData; static_assert(__builtin_offsetof(lc_type, model)==0, "Check MODEL_DATA_MODEL offset"); } }
namespace { namespace check_MODEL_DATA_NAME { using lc_type=ModelData; static_assert(__builtin_offsetof(lc_type, name)==704, "Check MODEL_DATA_NAME offset"); } }
namespace { namespace check_MODEL_BOUNDING_SPHERE_RADIUS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bounding_sphere_radius)==648, "Check MODEL_BOUNDING_SPHERE_RADIUS offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_MODELS_MORPH_MAP { using lc_type=Models; static_assert(__builtin_offsetof(lc_type, morph_map_)==128, "Check MODELS_MORPH_MAP offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::pair<std::string, int>, int>; static_assert(__builtin_offsetof(lc_type, second)==40, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_MODELS_MODELS { using lc_type=Models; static_assert(__builtin_offsetof(lc_type, models)==8, "Check MODELS_MODELS offset"); } }
namespace { namespace check_MODELS_ID_MAP { using lc_type=Models; static_assert(__builtin_offsetof(lc_type, id_map)==80, "Check MODELS_ID_MAP offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const int, ModelData *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_MODELS_NEXT_ID { using lc_type=Models; static_assert(__builtin_offsetof(lc_type, next_id)==0, "Check MODELS_NEXT_ID offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"

// Native value semantics used by view/vector.rs.

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<int, ModelData *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<int, ModelData *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<int, ModelData *>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, int>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, int>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, int>>::Value,second)==32, "Rust Tree node");

static_assert(sizeof(ModelData)==736, "Rust element width");
