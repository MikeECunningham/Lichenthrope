// ABI storage, native library calls and class dispatch for Asset/Asset/material.
// Game logic lives in ../src/asset/asset/material.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: material.cpp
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
#include "material.h"

#include <Asset/Asset/soundgroup.h>

#include <Graphics/shaders.h>
#include <XML/xml_helper.h>
#include <Main/engine.h>

#include <tinyxml.h>


namespace { namespace check_MATERIAL_BASE_REF { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, base_ref)==200, "Check MATERIAL_BASE_REF offset"); } }
namespace { namespace check_MATERIAL_EVENT_MAX_DISTANCE { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, max_distance)==0, "Check MATERIAL_EVENT_MAX_DISTANCE offset"); } }
namespace { namespace check_MATERIAL_EVENT_SOUNDGROUP { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, soundgroup)==8, "Check MATERIAL_EVENT_SOUNDGROUP offset"); } }
namespace { namespace check_MATERIAL_EVENT_ATTACHED { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, attached)==40, "Check MATERIAL_EVENT_ATTACHED offset"); } }
namespace { namespace check_MATERIAL_EVENT_MAP { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, event_map)==56, "Check MATERIAL_EVENT_MAP offset"); } }
namespace { namespace check_MATERIAL_DECAL_COLOR_PATH { using lc_type=MaterialDecal; static_assert(__builtin_offsetof(lc_type, color_path)==0, "Check MATERIAL_DECAL_COLOR_PATH offset"); } }
namespace { namespace check_MATERIAL_DECAL_NORMAL_PATH { using lc_type=MaterialDecal; static_assert(__builtin_offsetof(lc_type, normal_path)==32, "Check MATERIAL_DECAL_NORMAL_PATH offset"); } }
namespace { namespace check_MATERIAL_DECAL_SHADER { using lc_type=MaterialDecal; static_assert(__builtin_offsetof(lc_type, shader)==64, "Check MATERIAL_DECAL_SHADER offset"); } }
namespace { namespace check_MATERIAL_DECAL_MAP { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, decal_map)==104, "Check MATERIAL_DECAL_MAP offset"); } }
namespace { namespace check_MATERIAL_PARTICLE_PARTICLE_PATH { using lc_type=MaterialParticle; static_assert(__builtin_offsetof(lc_type, particle_path)==0, "Check MATERIAL_PARTICLE_PARTICLE_PATH offset"); } }
namespace { namespace check_MATERIAL_PARTICLE_MAP { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, particle_map)==152, "Check MATERIAL_PARTICLE_MAP offset"); } }
namespace { namespace check_MATERIAL_HARDNESS { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, hardness)==216, "Check MATERIAL_HARDNESS offset"); } }
namespace { namespace check_MATERIAL_FRICTION { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, friction)==220, "Check MATERIAL_FRICTION offset"); } }
namespace { namespace check_MATERIAL_SHARP_PENETRATION { using lc_type=Material; static_assert(__builtin_offsetof(lc_type, sharp_penetration)==224, "Check MATERIAL_SHARP_PENETRATION offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::map<std::string, MaterialEvent>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, MaterialEvent>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, MaterialDecal>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_SHADERS_SHADER_DIR_PATH { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, shader_dir_path)==56, "Check SHADERS_SHADER_DIR_PATH offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, MaterialParticle>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
static_assert(
    sizeof(MaterialEvent)==48 &&
    __builtin_offsetof(MaterialEvent,soundgroup)==8 &&
    std::is_same<decltype(MaterialEvent::soundgroup),std::string>::value, "Check MaterialEvent destruction");
static_assert(
    sizeof(MaterialEvent)==48 &&
    __builtin_offsetof(MaterialEvent,soundgroup)==8 &&
    sizeof(decltype(MaterialEvent::soundgroup))==32, "Check material_event defaults");
static_assert(
    sizeof(MaterialDecal)==96 &&
    __builtin_offsetof(MaterialDecal,color_path)==0 &&
    std::is_same<decltype(MaterialDecal::color_path),std::string>::value &&
    __builtin_offsetof(MaterialDecal,normal_path)==32 &&
    std::is_same<decltype(MaterialDecal::normal_path),std::string>::value &&
    __builtin_offsetof(MaterialDecal,shader)==64 &&
    std::is_same<decltype(MaterialDecal::shader),std::string>::value, "Check MaterialDecal destruction");
static_assert(
    sizeof(MaterialDecal)==96 &&
    __builtin_offsetof(MaterialDecal,color_path)==0 &&
    sizeof(decltype(MaterialDecal::color_path))==32 &&
    __builtin_offsetof(MaterialDecal,normal_path)==32 &&
    sizeof(decltype(MaterialDecal::normal_path))==32 &&
    __builtin_offsetof(MaterialDecal,shader)==64 &&
    sizeof(decltype(MaterialDecal::shader))==32, "Check material_decal defaults");
static_assert(
    sizeof(MaterialParticle)==32 &&
    __builtin_offsetof(MaterialParticle,particle_path)==0 &&
    std::is_same<decltype(MaterialParticle::particle_path),std::string>::value, "Check MaterialParticle destruction");
static_assert(
    sizeof(MaterialParticle)==32 &&
    __builtin_offsetof(MaterialParticle,particle_path)==0 &&
    sizeof(decltype(MaterialParticle::particle_path))==32, "Check material_particle defaults");

#include "tree_node.h"

static_assert(sizeof(MaterialParticle)==32, "Assignment for MaterialParticle");

static_assert(sizeof(MaterialEvent)==48, "Assignment for MaterialEvent");

static_assert(sizeof(MaterialDecal)==96, "Assignment for MaterialDecal");

static_assert(sizeof(Material)==232 && alignof(Material)==8,"asset object storage");
