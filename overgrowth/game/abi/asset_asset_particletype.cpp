// ABI storage, native library calls and class dispatch for Asset/Asset/particletype.
// Game logic lives in ../src/asset/asset/particletype.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: particletype.cpp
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
#include "particletype.h"

#include <Graphics/particles.h>
#include <Graphics/graphics.h>
#include <Graphics/camera.h>
#include <Graphics/textures.h>
#include <Graphics/camera.h>
#include <Graphics/shaders.h>

#include <Internal/common.h>
#include <Internal/timer.h>

#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Physics/physics.h>
#include <Physics/bulletworld.h>

#include <Objects/movementobject.h>
#include <Objects/decalobject.h>

#include <Asset/Asset/material.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Online/online_datastructures.h>
#include <XML/xml_helper.h>
#include <Sound/sound.h>
#include <Logging/logdata.h>

#include "tinyxml.h"

#include <assert.h>


TextureAssetRef LoadXMLTex(TiXmlElement* el, const char* label);

AnimationEffectRef LoadXMLAERef(TiXmlElement* el, const char* label);


namespace { namespace check_PARTICLE_TYPE_SUB_ERROR { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, sub_error)==792, "Check PARTICLE_TYPE_SUB_ERROR offset"); } }
namespace { namespace check_PARTICLE_TYPE_AE_REF { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, ae_ref)==600, "Check PARTICLE_TYPE_AE_REF offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLOR_MAP { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, color_map)==568, "Check PARTICLE_TYPE_COLOR_MAP offset"); } }
namespace { namespace check_PARTICLE_TYPE_NORMAL_MAP { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, normal_map)==584, "Check PARTICLE_TYPE_NORMAL_MAP offset"); } }
namespace { namespace check_PARTICLE_TYPE_SHADER_NAME { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, shader_name)==56, "Check PARTICLE_TYPE_SHADER_NAME offset"); } }
namespace { namespace check_PARTICLE_TYPE_SIZE_RANGE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, size_range)==616, "Check PARTICLE_TYPE_SIZE_RANGE offset"); } }
namespace { namespace check_PARTICLE_TYPE_ROTATION_RANGE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, rotation_range)==624, "Check PARTICLE_TYPE_ROTATION_RANGE offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLOR_RANGE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, color_range)==632, "Check PARTICLE_TYPE_COLOR_RANGE offset"); } }
namespace { namespace check_PARTICLE_TYPE_INERTIA { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, inertia)==664, "Check PARTICLE_TYPE_INERTIA offset"); } }
namespace { namespace check_PARTICLE_TYPE_GRAVITY { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, gravity)==668, "Check PARTICLE_TYPE_GRAVITY offset"); } }
namespace { namespace check_PARTICLE_TYPE_WIND { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, wind)==672, "Check PARTICLE_TYPE_WIND offset"); } }
namespace { namespace check_PARTICLE_TYPE_SIZE_DECAY_RATE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, size_decay_rate)==676, "Check PARTICLE_TYPE_SIZE_DECAY_RATE offset"); } }
namespace { namespace check_PARTICLE_TYPE_OPACITY_DECAY_RATE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, opacity_decay_rate)==680, "Check PARTICLE_TYPE_OPACITY_DECAY_RATE offset"); } }
namespace { namespace check_PARTICLE_TYPE_OPACITY_RAMP_TIME { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, opacity_ramp_time)==684, "Check PARTICLE_TYPE_OPACITY_RAMP_TIME offset"); } }
namespace { namespace check_PARTICLE_TYPE_QUADRATIC_EXPANSION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, quadratic_expansion)==688, "Check PARTICLE_TYPE_QUADRATIC_EXPANSION offset"); } }
namespace { namespace check_PARTICLE_TYPE_QE_SPEED { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, qe_speed)==692, "Check PARTICLE_TYPE_QE_SPEED offset"); } }
namespace { namespace check_PARTICLE_TYPE_QUADRATIC_DISPERSION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, quadratic_dispersion)==696, "Check PARTICLE_TYPE_QUADRATIC_DISPERSION offset"); } }
namespace { namespace check_PARTICLE_TYPE_QD_MULT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, qd_mult)==700, "Check PARTICLE_TYPE_QD_MULT offset"); } }
namespace { namespace check_PARTICLE_TYPE_VELOCITY_AXIS { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, velocity_axis)==704, "Check PARTICLE_TYPE_VELOCITY_AXIS offset"); } }
namespace { namespace check_PARTICLE_TYPE_SPEED_STRETCH { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, speed_stretch)==705, "Check PARTICLE_TYPE_SPEED_STRETCH offset"); } }
namespace { namespace check_PARTICLE_TYPE_MIN_SQUASH { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, min_squash)==712, "Check PARTICLE_TYPE_MIN_SQUASH offset"); } }
namespace { namespace check_PARTICLE_TYPE_SPEED_MULT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, speed_mult)==708, "Check PARTICLE_TYPE_SPEED_MULT offset"); } }
namespace { namespace check_PARTICLE_TYPE_NO_ROTATION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, no_rotation)==713, "Check PARTICLE_TYPE_NO_ROTATION offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision)==714, "Check PARTICLE_TYPE_COLLISION offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_DESTROY { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_destroy)==715, "Check PARTICLE_TYPE_COLLISION_DESTROY offset"); } }
namespace { namespace check_PARTICLE_TYPE_CHARACTER_COLLIDE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, character_collide)==716, "Check PARTICLE_TYPE_CHARACTER_COLLIDE offset"); } }
namespace { namespace check_PARTICLE_TYPE_CHARACTER_ADD_BLOOD { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, character_add_blood)==717, "Check PARTICLE_TYPE_CHARACTER_ADD_BLOOD offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_DECAL { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_decal)==720, "Check PARTICLE_TYPE_COLLISION_DECAL offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_EVENT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_event)==760, "Check PARTICLE_TYPE_COLLISION_EVENT offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_decal_size_mult)==752, "Check PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }

static_assert(sizeof(ParticleType)==800 && alignof(ParticleType)==8,"asset object storage");
