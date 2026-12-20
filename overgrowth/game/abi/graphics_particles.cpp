// ABI storage, native library calls and class dispatch for Graphics/particles.
// Game logic lives in ../src/graphics/particles.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: particles.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This class handles particle animation and rendering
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
#include "particles.h"

#include <Graphics/graphics.h>
#include <Graphics/camera.h>
#include <Graphics/textures.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/shaders.h>

#include <Internal/common.h>
#include <Internal/timer.h>
#include <Internal/profiler.h>
#include <Threading/job_system.h>

#include <Objects/movementobject.h>
#include <Objects/decalobject.h>
#include <Objects/lightvolume.h>

#include <Physics/physics.h>
#include <Physics/bulletworld.h>

#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Online/online_datastructures.h>
#include <Main/scenegraph.h>
#include <XML/xml_helper.h>
#include <Sound/sound.h>
#include <Asset/Asset/material.h>
#include <Graphics/sky.h>
#include <Editors/actors_editor.h>
#include <Main/engine.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#include <tinyxml.h>

#include <cassert>

extern std::string script_dir_path;
extern Timer game_timer;
extern bool g_no_reflection_capture;
extern bool g_debug_runtime_disable_gpu_particle_field_draw;
extern bool g_debug_runtime_disable_particle_draw;
extern bool g_debug_runtime_disable_particle_system_draw;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------
// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
struct LichParticleSample {
    vec3 pos;
    float size;
    vec4 color;
    float rotation;
};
struct LichParticleState {
    LichParticleSample current, previous;
    vec3 velocity;
    float age, spin, initial_size, initial_opacity;
    bool collided;
};
struct LichEmitter {
    float size[2], speed[2];
    vec4 low, high;
    float ramp;
    bool no_rotation;
};
struct LichDynamics {
    float inertia, gravity, wind, size_decay, opacity_decay, ramp, expansion, dispersion;
    bool expand, disperse, collision, characters, destroy;
};
struct LichParticleHit {
    vec3 point, normal;
    int character;
    unsigned char kind;
    bool first;
};
struct LichParticleView {
    vec3 pos, facing, up, light;
};
struct LichParticleStyle {
    float speed;
    bool velocity_axis, stretch, squash;
};
static_assert(sizeof(LichParticleSample) == 36 && sizeof(LichParticleState) == 104 &&
                  sizeof(LichEmitter) == 56 && sizeof(LichDynamics) == 40 &&
                  sizeof(LichParticleHit) == 32 && sizeof(LichParticleView) == 48 &&
                  sizeof(LichParticleStyle) == 8 && sizeof(mat4) == 64 && sizeof(quaternion) == 16,
              "Review particle ABI");
struct LichParticleDraw {
    int32_t asset;
    uint32_t id;
    float distance;
    Particle* ptr;
    Particle* operator->() const;
};
extern "C" {
void lich_particle_sort(LichParticleDraw*, size_t);
void lich_particle_emit(LichParticleState&, const LichEmitter&, const vec3&, const vec3&, const vec3&,
                        float (*)(float, float), int (*)());
void lich_particle_tint(vec4&, const vec3&);
void lich_particle_step(LichParticleState&, const LichDynamics&, const vec3&, float, float, bool,
                        LichParticleHit&, void*, void (*)(const vec3&, float, vec3&),
                        int (*)(void*, bool, const vec3&, const vec3&, vec3&, vec3&));
float lich_particle_interpolate(const LichParticleSample&, const LichParticleSample&, float, const vec3&,
                                LichParticleSample&);
bool lich_particle_expired(float, float);
float lich_particle_gain(const vec3&, float);
void lich_particle_normal(const vec3&, quaternion&);
void lich_particle_decal(const vec3&, const vec3&, const vec3&, float, float, vec3&, vec3&, quaternion&);
void lich_particle_spin(const quaternion&, float, quaternion&);
void lich_particle_instance(const LichParticleSample&, const vec3&, const LichParticleView&,
                            const LichParticleStyle&, mat4&);
bool lich_particle_quad(const LichParticleSample&, const vec3&, const LichParticleView&,
                        const LichParticleStyle&, bool, float*);
bool lich_particle_ribbon(const vec3&, const vec3&, float, const LichParticleView&, bool, float*);
}
} // namespace

extern bool g_simple_shadows;
extern bool g_level_shadows;
extern bool g_no_decals;
extern bool g_particle_field_simple;
extern char* global_shader_suffix;

extern TextureAssetRef smoke_texture;

// Draw a particle

// Update particle

// (Overgrowth Online, perf B4: see particles.h. Nothing here may touch another particle, the
// scene's objects, assets or sounds: it runs on the job system's workers)

// (Overgrowth Online, perf B4: the main thread's part. The connected particle's position is read
// here, after every particle has moved: before, it depended on the two's order in the list)

extern UniformRingBuffer particle_uniform_buffer;

// Draw all particles

// Update particles

// Delete particles

// Dispose of particle system


namespace { namespace check_LICH_PARTICLE_DRAW_PTR { using lc_type=LichParticleDraw; static_assert(__builtin_offsetof(lc_type, ptr)==16, "Check LICH_PARTICLE_DRAW_PTR offset"); } }
namespace { namespace check_LICH_PARTICLE_SAMPLE_POS { using lc_type=LichParticleSample; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check LICH_PARTICLE_SAMPLE_POS offset"); } }
namespace { namespace check_PARTICLE_POSITION { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, position)==0, "Check PARTICLE_POSITION offset"); } }
namespace { namespace check_LICH_PARTICLE_SAMPLE_SIZE { using lc_type=LichParticleSample; static_assert(__builtin_offsetof(lc_type, size)==12, "Check LICH_PARTICLE_SAMPLE_SIZE offset"); } }
namespace { namespace check_PARTICLE_SIZE { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, size)==36, "Check PARTICLE_SIZE offset"); } }
namespace { namespace check_LICH_PARTICLE_SAMPLE_COLOR { using lc_type=LichParticleSample; static_assert(__builtin_offsetof(lc_type, color)==16, "Check LICH_PARTICLE_SAMPLE_COLOR offset"); } }
namespace { namespace check_PARTICLE_COLOR { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, color)==60, "Check PARTICLE_COLOR offset"); } }
namespace { namespace check_LICH_PARTICLE_SAMPLE_ROTATION { using lc_type=LichParticleSample; static_assert(__builtin_offsetof(lc_type, rotation)==32, "Check LICH_PARTICLE_SAMPLE_ROTATION offset"); } }
namespace { namespace check_PARTICLE_ROTATION { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, rotation)==108, "Check PARTICLE_ROTATION offset"); } }
namespace { namespace check_PARTICLE_INTERP_POSITION { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, interp_position)==24, "Check PARTICLE_INTERP_POSITION offset"); } }
namespace { namespace check_PARTICLE_INTERP_SIZE { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, interp_size)==44, "Check PARTICLE_INTERP_SIZE offset"); } }
namespace { namespace check_PARTICLE_INTERP_COLOR { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, interp_color)==92, "Check PARTICLE_INTERP_COLOR offset"); } }
namespace { namespace check_PARTICLE_INTERP_ROTATION { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, interp_rotation)==116, "Check PARTICLE_INTERP_ROTATION offset"); } }
namespace { namespace check_LICH_PARTICLE_STYLE_SPEED { using lc_type=LichParticleStyle; static_assert(__builtin_offsetof(lc_type, speed)==0, "Check LICH_PARTICLE_STYLE_SPEED offset"); } }
namespace { namespace check_PARTICLE_TYPE_SPEED_MULT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, speed_mult)==708, "Check PARTICLE_TYPE_SPEED_MULT offset"); } }
namespace { namespace check_LICH_PARTICLE_STYLE_VELOCITY_AXIS { using lc_type=LichParticleStyle; static_assert(__builtin_offsetof(lc_type, velocity_axis)==4, "Check LICH_PARTICLE_STYLE_VELOCITY_AXIS offset"); } }
namespace { namespace check_PARTICLE_TYPE_VELOCITY_AXIS { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, velocity_axis)==704, "Check PARTICLE_TYPE_VELOCITY_AXIS offset"); } }
namespace { namespace check_LICH_PARTICLE_STYLE_STRETCH { using lc_type=LichParticleStyle; static_assert(__builtin_offsetof(lc_type, stretch)==5, "Check LICH_PARTICLE_STYLE_STRETCH offset"); } }
namespace { namespace check_PARTICLE_TYPE_SPEED_STRETCH { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, speed_stretch)==705, "Check PARTICLE_TYPE_SPEED_STRETCH offset"); } }
namespace { namespace check_LICH_PARTICLE_STYLE_SQUASH { using lc_type=LichParticleStyle; static_assert(__builtin_offsetof(lc_type, squash)==6, "Check LICH_PARTICLE_STYLE_SQUASH offset"); } }
namespace { namespace check_PARTICLE_TYPE_MIN_SQUASH { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, min_squash)==712, "Check PARTICLE_TYPE_MIN_SQUASH offset"); } }
namespace { namespace check_LICH_PARTICLE_VIEW_POS { using lc_type=LichParticleView; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check LICH_PARTICLE_VIEW_POS offset"); } }
namespace { namespace check_LICH_PARTICLE_VIEW_FACING { using lc_type=LichParticleView; static_assert(__builtin_offsetof(lc_type, facing)==12, "Check LICH_PARTICLE_VIEW_FACING offset"); } }
namespace { namespace check_LICH_PARTICLE_VIEW_UP { using lc_type=LichParticleView; static_assert(__builtin_offsetof(lc_type, up)==24, "Check LICH_PARTICLE_VIEW_UP offset"); } }
namespace { namespace check_LICH_PARTICLE_VIEW_LIGHT { using lc_type=LichParticleView; static_assert(__builtin_offsetof(lc_type, light)==36, "Check LICH_PARTICLE_VIEW_LIGHT offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_CURRENT { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, current)==0, "Check LICH_PARTICLE_STATE_CURRENT offset"); } }
namespace { namespace check_PARTICLE_OLD_POSITION { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, old_position)==12, "Check PARTICLE_OLD_POSITION offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_PREVIOUS { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, previous)==36, "Check LICH_PARTICLE_STATE_PREVIOUS offset"); } }
namespace { namespace check_PARTICLE_OLD_COLOR { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, old_color)==76, "Check PARTICLE_OLD_COLOR offset"); } }
namespace { namespace check_PARTICLE_OLD_SIZE { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, old_size)==40, "Check PARTICLE_OLD_SIZE offset"); } }
namespace { namespace check_PARTICLE_OLD_ROTATION { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, old_rotation)==112, "Check PARTICLE_OLD_ROTATION offset"); } }
namespace { namespace check_PARTICLE_VELOCITY { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, velocity)==48, "Check PARTICLE_VELOCITY offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_VELOCITY { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, velocity)==72, "Check LICH_PARTICLE_STATE_VELOCITY offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_AGE { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, age)==84, "Check LICH_PARTICLE_STATE_AGE offset"); } }
namespace { namespace check_PARTICLE_ALIVE_TIME { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, alive_time)==156, "Check PARTICLE_ALIVE_TIME offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_SPIN { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, spin)==88, "Check LICH_PARTICLE_STATE_SPIN offset"); } }
namespace { namespace check_PARTICLE_ROTATE_SPEED { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, rotate_speed)==160, "Check PARTICLE_ROTATE_SPEED offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_INITIAL_SIZE { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, initial_size)==92, "Check LICH_PARTICLE_STATE_INITIAL_SIZE offset"); } }
namespace { namespace check_PARTICLE_INITIAL_SIZE { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, initial_size)==168, "Check PARTICLE_INITIAL_SIZE offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_INITIAL_OPACITY { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, initial_opacity)==96, "Check LICH_PARTICLE_STATE_INITIAL_OPACITY offset"); } }
namespace { namespace check_PARTICLE_INITIAL_OPACITY { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, initial_opacity)==172, "Check PARTICLE_INITIAL_OPACITY offset"); } }
namespace { namespace check_LICH_PARTICLE_STATE_COLLIDED { using lc_type=LichParticleState; static_assert(__builtin_offsetof(lc_type, collided)==100, "Check LICH_PARTICLE_STATE_COLLIDED offset"); } }
namespace { namespace check_PARTICLE_COLLIDED { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, collided)==253, "Check PARTICLE_COLLIDED offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_TIMER_TIME_SCALE { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, time_scale)==4, "Check TIMER_TIME_SCALE offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_GRID_LOOKUP_SUBDIVISIONS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, subdivisions)==24, "Check GRID_LOOKUP_SUBDIVISIONS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_PARTICLE_PARTICLE_TYPE { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, particle_type)==176, "Check PARTICLE_PARTICLE_TYPE offset"); } }
namespace { namespace check_PARTICLE_TYPE_SHADER_NAME { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, shader_name)==56, "Check PARTICLE_TYPE_SHADER_NAME offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLOR_MAP { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, color_map)==568, "Check PARTICLE_TYPE_COLOR_MAP offset"); } }
namespace { namespace check_PARTICLE_AE_READER { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, ae_reader)==120, "Check PARTICLE_AE_READER offset"); } }
namespace { namespace check_PARTICLE_TYPE_NORMAL_MAP { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, normal_map)==584, "Check PARTICLE_TYPE_NORMAL_MAP offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_PARTICLE_CONNECTED { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, connected)==192, "Check PARTICLE_CONNECTED offset"); } }
namespace { namespace check_PARTICLE_ID { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, id)==152, "Check PARTICLE_ID offset"); } }
namespace { namespace check_LICH_DYNAMICS_INERTIA { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, inertia)==0, "Check LICH_DYNAMICS_INERTIA offset"); } }
namespace { namespace check_PARTICLE_TYPE_INERTIA { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, inertia)==664, "Check PARTICLE_TYPE_INERTIA offset"); } }
namespace { namespace check_LICH_DYNAMICS_GRAVITY { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, gravity)==4, "Check LICH_DYNAMICS_GRAVITY offset"); } }
namespace { namespace check_PARTICLE_TYPE_GRAVITY { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, gravity)==668, "Check PARTICLE_TYPE_GRAVITY offset"); } }
namespace { namespace check_LICH_DYNAMICS_WIND { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, wind)==8, "Check LICH_DYNAMICS_WIND offset"); } }
namespace { namespace check_PARTICLE_TYPE_WIND { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, wind)==672, "Check PARTICLE_TYPE_WIND offset"); } }
namespace { namespace check_LICH_DYNAMICS_SIZE_DECAY { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, size_decay)==12, "Check LICH_DYNAMICS_SIZE_DECAY offset"); } }
namespace { namespace check_PARTICLE_TYPE_SIZE_DECAY_RATE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, size_decay_rate)==676, "Check PARTICLE_TYPE_SIZE_DECAY_RATE offset"); } }
namespace { namespace check_LICH_DYNAMICS_OPACITY_DECAY { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, opacity_decay)==16, "Check LICH_DYNAMICS_OPACITY_DECAY offset"); } }
namespace { namespace check_PARTICLE_TYPE_OPACITY_DECAY_RATE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, opacity_decay_rate)==680, "Check PARTICLE_TYPE_OPACITY_DECAY_RATE offset"); } }
namespace { namespace check_LICH_DYNAMICS_RAMP { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, ramp)==20, "Check LICH_DYNAMICS_RAMP offset"); } }
namespace { namespace check_PARTICLE_TYPE_OPACITY_RAMP_TIME { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, opacity_ramp_time)==684, "Check PARTICLE_TYPE_OPACITY_RAMP_TIME offset"); } }
namespace { namespace check_LICH_DYNAMICS_EXPANSION { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, expansion)==24, "Check LICH_DYNAMICS_EXPANSION offset"); } }
namespace { namespace check_PARTICLE_TYPE_QE_SPEED { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, qe_speed)==692, "Check PARTICLE_TYPE_QE_SPEED offset"); } }
namespace { namespace check_LICH_DYNAMICS_DISPERSION { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, dispersion)==28, "Check LICH_DYNAMICS_DISPERSION offset"); } }
namespace { namespace check_PARTICLE_TYPE_QD_MULT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, qd_mult)==700, "Check PARTICLE_TYPE_QD_MULT offset"); } }
namespace { namespace check_LICH_DYNAMICS_EXPAND { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, expand)==32, "Check LICH_DYNAMICS_EXPAND offset"); } }
namespace { namespace check_PARTICLE_TYPE_QUADRATIC_EXPANSION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, quadratic_expansion)==688, "Check PARTICLE_TYPE_QUADRATIC_EXPANSION offset"); } }
namespace { namespace check_LICH_DYNAMICS_DISPERSE { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, disperse)==33, "Check LICH_DYNAMICS_DISPERSE offset"); } }
namespace { namespace check_PARTICLE_TYPE_QUADRATIC_DISPERSION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, quadratic_dispersion)==696, "Check PARTICLE_TYPE_QUADRATIC_DISPERSION offset"); } }
namespace { namespace check_LICH_DYNAMICS_COLLISION { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, collision)==34, "Check LICH_DYNAMICS_COLLISION offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision)==714, "Check PARTICLE_TYPE_COLLISION offset"); } }
namespace { namespace check_LICH_DYNAMICS_CHARACTERS { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, characters)==35, "Check LICH_DYNAMICS_CHARACTERS offset"); } }
namespace { namespace check_PARTICLE_TYPE_CHARACTER_COLLIDE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, character_collide)==716, "Check PARTICLE_TYPE_CHARACTER_COLLIDE offset"); } }
namespace { namespace check_LICH_DYNAMICS_DESTROY { using lc_type=LichDynamics; static_assert(__builtin_offsetof(lc_type, destroy)==36, "Check LICH_DYNAMICS_DESTROY offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_DESTROY { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_destroy)==715, "Check PARTICLE_TYPE_COLLISION_DESTROY offset"); } }
namespace { namespace check_PHYSICS_GRAVITY { using lc_type=Physics; static_assert(__builtin_offsetof(lc_type, gravity)==0, "Check PHYSICS_GRAVITY offset"); } }
namespace { namespace check_LICH_PARTICLE_HIT_KIND { using lc_type=LichParticleHit; static_assert(__builtin_offsetof(lc_type, kind)==28, "Check LICH_PARTICLE_HIT_KIND offset"); } }
namespace { namespace check_PARTICLE_HIT_KIND { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, hit_kind)==254, "Check PARTICLE_HIT_KIND offset"); } }
namespace { namespace check_LICH_PARTICLE_HIT_FIRST { using lc_type=LichParticleHit; static_assert(__builtin_offsetof(lc_type, first)==29, "Check LICH_PARTICLE_HIT_FIRST offset"); } }
namespace { namespace check_PARTICLE_HIT_FIRST { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, hit_first)==255, "Check PARTICLE_HIT_FIRST offset"); } }
namespace { namespace check_LICH_PARTICLE_HIT_CHARACTER { using lc_type=LichParticleHit; static_assert(__builtin_offsetof(lc_type, character)==24, "Check LICH_PARTICLE_HIT_CHARACTER offset"); } }
namespace { namespace check_PARTICLE_HIT_CHAR { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, hit_char)==256, "Check PARTICLE_HIT_CHAR offset"); } }
namespace { namespace check_PARTICLE_HIT_POINT { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, hit_point)==260, "Check PARTICLE_HIT_POINT offset"); } }
namespace { namespace check_LICH_PARTICLE_HIT_POINT { using lc_type=LichParticleHit; static_assert(__builtin_offsetof(lc_type, point)==0, "Check LICH_PARTICLE_HIT_POINT offset"); } }
namespace { namespace check_PARTICLE_HIT_NORMAL { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, hit_normal)==272, "Check PARTICLE_HIT_NORMAL offset"); } }
namespace { namespace check_LICH_PARTICLE_HIT_NORMAL { using lc_type=LichParticleHit; static_assert(__builtin_offsetof(lc_type, normal)==12, "Check LICH_PARTICLE_HIT_NORMAL offset"); } }
namespace { namespace check_PARTICLE_HAS_LAST_CONNECTED { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, has_last_connected)==252, "Check PARTICLE_HAS_LAST_CONNECTED offset"); } }
namespace { namespace check_PARTICLE_LAST_CONNECTED_POS { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, last_connected_pos)==240, "Check PARTICLE_LAST_CONNECTED_POS offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_DECAL { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_decal)==720, "Check PARTICLE_TYPE_COLLISION_DECAL offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_decal_size_mult)==752, "Check PARTICLE_TYPE_COLLISION_DECAL_SIZE_MULT offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_DECAL_OBJECT_DECAL_FILE_REF { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, decal_file_ref)==704, "Check DECAL_OBJECT_DECAL_FILE_REF offset"); } }
namespace { namespace check_DECAL_FILE_SPECIAL_TYPE { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, special_type)==152, "Check DECAL_FILE_SPECIAL_TYPE offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_DECAL_OBJECT_COLOR_TINT_COMPONENT { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==648, "Check DECAL_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLLISION_EVENT { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, collision_event)==760, "Check PARTICLE_TYPE_COLLISION_EVENT offset"); } }
namespace { namespace check_MATERIAL_EVENT_SOUNDGROUP { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, soundgroup)==8, "Check MATERIAL_EVENT_SOUNDGROUP offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, gain)==24, "Check SOUND_GROUP_PLAY_INFO_GAIN offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PRIORITY { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, priority)==149, "Check SOUND_GROUP_PLAY_INFO_PRIORITY offset"); } }
namespace { namespace check_PARTICLE_TYPE_CHARACTER_ADD_BLOOD { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, character_add_blood)==717, "Check PARTICLE_TYPE_CHARACTER_ADD_BLOOD offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_PARTICLES { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, particles)==16248, "Check PARTICLE_SYSTEM_PARTICLES offset"); } }
namespace { namespace check_GRAPHICS_DRAWING_SHADOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, drawing_shadow)==1004, "Check GRAPHICS_DRAWING_SHADOW offset"); } }
namespace { namespace check_PARTICLE_CAM_DIST { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, cam_dist)==164, "Check PARTICLE_CAM_DIST offset"); } }
namespace { namespace check_LICH_PARTICLE_DRAW_ASSET { using lc_type=LichParticleDraw; static_assert(__builtin_offsetof(lc_type, asset)==0, "Check LICH_PARTICLE_DRAW_ASSET offset"); } }
namespace { namespace check_ASSET_ASSET_ID { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, asset_id)==8, "Check ASSET_ASSET_ID offset"); } }
namespace { namespace check_LICH_PARTICLE_DRAW_ID { using lc_type=LichParticleDraw; static_assert(__builtin_offsetof(lc_type, id)==4, "Check LICH_PARTICLE_DRAW_ID offset"); } }
namespace { namespace check_LICH_PARTICLE_DRAW_DISTANCE { using lc_type=LichParticleDraw; static_assert(__builtin_offsetof(lc_type, distance)==8, "Check LICH_PARTICLE_DRAW_DISTANCE offset"); } }
namespace { namespace check_UNIFORM_RING_BUFFER_GL_ID { using lc_type=UniformRingBuffer; static_assert(__builtin_offsetof(lc_type, gl_id)==4, "Check UNIFORM_RING_BUFFER_GL_ID offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_SCRIPT_CONTEXT { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, script_context_)==8, "Check PARTICLE_SYSTEM_SCRIPT_CONTEXT offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_AS_FUNCS { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, as_funcs)==16240, "Check PARTICLE_SYSTEM_AS_FUNCS offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_LAST_ID_CREATED { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, last_id_created)==16244, "Check PARTICLE_SYSTEM_LAST_ID_CREATED offset"); } }
namespace { namespace check_PARTICLE_SYSTEM_PARTICLE_MAP { using lc_type=ParticleSystem; static_assert(__builtin_offsetof(lc_type, particle_map)==16272, "Check PARTICLE_SYSTEM_PARTICLE_MAP offset"); } }
namespace { namespace check_PARTICLE_CONNECTED_FROM { using lc_type=Particle; static_assert(__builtin_offsetof(lc_type, connected_from)==216, "Check PARTICLE_CONNECTED_FROM offset"); } }
namespace { namespace check_PARTICLE_TYPE_AE_REF { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, ae_ref)==600, "Check PARTICLE_TYPE_AE_REF offset"); } }
namespace { namespace check_LICH_EMITTER_SIZE { using lc_type=LichEmitter; static_assert(__builtin_offsetof(lc_type, size)==0, "Check LICH_EMITTER_SIZE offset"); } }
namespace { namespace check_PARTICLE_TYPE_SIZE_RANGE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, size_range)==616, "Check PARTICLE_TYPE_SIZE_RANGE offset"); } }
namespace { namespace check_LICH_EMITTER_SPEED { using lc_type=LichEmitter; static_assert(__builtin_offsetof(lc_type, speed)==8, "Check LICH_EMITTER_SPEED offset"); } }
namespace { namespace check_PARTICLE_TYPE_ROTATION_RANGE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, rotation_range)==624, "Check PARTICLE_TYPE_ROTATION_RANGE offset"); } }
namespace { namespace check_LICH_EMITTER_LOW { using lc_type=LichEmitter; static_assert(__builtin_offsetof(lc_type, low)==16, "Check LICH_EMITTER_LOW offset"); } }
namespace { namespace check_PARTICLE_TYPE_COLOR_RANGE { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, color_range)==632, "Check PARTICLE_TYPE_COLOR_RANGE offset"); } }
namespace { namespace check_LICH_EMITTER_HIGH { using lc_type=LichEmitter; static_assert(__builtin_offsetof(lc_type, high)==32, "Check LICH_EMITTER_HIGH offset"); } }
namespace { namespace check_LICH_EMITTER_RAMP { using lc_type=LichEmitter; static_assert(__builtin_offsetof(lc_type, ramp)==48, "Check LICH_EMITTER_RAMP offset"); } }
namespace { namespace check_LICH_EMITTER_NO_ROTATION { using lc_type=LichEmitter; static_assert(__builtin_offsetof(lc_type, no_rotation)==52, "Check LICH_EMITTER_NO_ROTATION offset"); } }
namespace { namespace check_PARTICLE_TYPE_NO_ROTATION { using lc_type=ParticleType; static_assert(__builtin_offsetof(lc_type, no_rotation)==713, "Check PARTICLE_TYPE_NO_ROTATION offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, Particle *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
static_assert(sizeof(g_debug_runtime_disable_gpu_particle_field_draw) == 1, "Global layout of g_debug_runtime_disable_gpu_particle_field_draw");
static_assert(sizeof(smoke_texture) == 16, "Global layout of smoke_texture");
static_assert(sizeof(g_debug_runtime_disable_particle_draw) == 1, "Global layout of g_debug_runtime_disable_particle_draw");
static_assert(std::has_virtual_destructor<DecalObject>::value, "Check decal_object delete");
static_assert(sizeof(g_debug_runtime_disable_particle_system_draw) == 1, "Global layout of g_debug_runtime_disable_particle_system_draw");
static_assert(
    sizeof(LichParticleSample)==36 &&
    __builtin_offsetof(LichParticleSample,color)==16 &&
    sizeof(decltype(LichParticleSample::color))==16, "Check lich_particle_sample defaults");
static_assert(sizeof(particle_uniform_buffer) == 24, "Global layout of particle_uniform_buffer");
static_assert(
    sizeof(LichParticleState)==104 &&
    __builtin_offsetof(LichParticleState,current)==0 &&
    sizeof(decltype(LichParticleState::current))==36 &&
    __builtin_offsetof(LichParticleState,previous)==36 &&
    sizeof(decltype(LichParticleState::previous))==36, "Check lich_particle_state defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<LichParticleDraw>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Particle *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<unsigned int, Particle *>) == 48, "container ABI");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<LichParticleDraw>) == 24, "container ABI");
static_assert(sizeof(std::vector<Particle *>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(LichParticleDraw)==24, "Rust element width");
static_assert(sizeof(Particle *) == 8, "Element size for Particle *");
static_assert(sizeof(mat4) == 64, "Element size for mat4");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<unsigned int, Particle *>>::Node)==48 && sizeof(lc::TreeLayout<std::map<unsigned int, Particle *>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, Particle *>>::Value,second)==8, "Rust Tree node");

static_assert(sizeof(Particle *)==8, "Rust element width");

static_assert(sizeof(LichParticleHit) == 32, "Rust construction layout");

static_assert(sizeof(Particle)==288 && sizeof(ParticleSystem)==16320 &&
             sizeof(AnimationEffectReader)==32 && __builtin_offsetof(Particle,hit_char)==256 &&
             sizeof(Particle::ParticleList)==24,"particle storage");
