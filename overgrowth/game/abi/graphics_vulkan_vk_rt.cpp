// ABI storage, native library calls and class dispatch for Graphics/Vulkan/vk_rt.
// Game logic lives in ../src/graphics/vulkan/vk_rt.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: vk_rt.cpp
//      Developer: Overgrowth Online (crxhvrd)
//    Description: See vk_rt.h
//        License: Apache-2.0, like the rest of the engine (see LICENSE)
//-----------------------------------------------------------------------------
#include <volk.h>
#include <vk_mem_alloc.h>

#include "vk_rt.h"

#include <Graphics/Vulkan/vk_backend.h>
#include <Graphics/Vulkan/vk_compile.h>
#include <Graphics/Vulkan/vk_gl.h>
#include <Graphics/Vulkan/vk_nrd.h>
#include <Graphics/model.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/textfile.h>
#include <Logging/logdata.h>

#include <algorithm>
#include <cmath>
#include <cstring>
#include <map>
#include <string>
#include <unordered_map>
#include <vector>

namespace VkRt {
namespace {

// Meshes not drawn for this many scenes give their BLAS back
const uint64_t kForgetAfterScenes = 600;
// BLAS builds' scratch in one scene at most (a level's first frame builds the rest over
// the next ones; their meshes aren't traced until then)
const VkDeviceSize kScratchPerScene = 256ull << 20;
const int kTlasSets = 4;  // (each scene its own: a frame may draw several, two frames in flight)
// The textures alpha-tested hits read (a descriptor array: each colour texture its slot,
// a new slot when its image is made again; slots are never written twice)
const uint32_t kTextureSlots = 4096;
// Static BLASes waiting for their compacted size at once at most (more: left as built)
const uint32_t kCompactQueries = 1024;
// A skinned BLAS is refitted each scene, built again after this many (refits loosen it)
const int kRefitsBeforeRebuild = 60;
// The models' front faces as the colour pass culls them (GL's counter-clockwise, in a
// right-handed world: cross(v1 - v0, v2 - v0) points out of the front) are already ray
// tracing's by default (a ray going against that cross product hits a front face), so
// no flip: the default facing, culling allowed
const VkGeometryInstanceFlagsKHR kGlFacing = 0;

struct Buffer {
    VkBuffer buffer = VK_NULL_HANDLE;
    VmaAllocation alloc = NULL;
    VkDeviceAddress address = 0;
    void* mapped = NULL;
    VkDeviceSize size = 0;
};

struct Blas {
    std::string path;
    size_t vertices = 0, faces = 0;  // (the model's when it was made: one that changed is made again)
    // the positions (3 floats each), the faces' indices, the uvs (2 floats each), the aux (3
    // floats each): in VRAM (hits read the indices and uvs ray by ray), copied there from
    // `staging` before the build
    Buffer geometry;
    Buffer staging;
    VkDeviceSize index_offset = 0, uv_offset = 0, aux_offset = 0;
    Buffer storage;
    VkAccelerationStructureKHR as = VK_NULL_HANDLE;
    VkDeviceAddress address = 0;
    VkDeviceSize scratch_size = 0;
    bool built = false;
    // Compaction: the compacted size's query slot (-1: none), the commands that wrote it
    int compact_query = -1;
    uint64_t compact_serial = 0;
    bool compacted = false;
    uint64_t last_scene = 0;
};

// An instance's material (rt_shadow.comp's and rt_reflect.glsl's; every instance's
// instanceCustomIndex): where a hit's uvs are, its colour texture, its tint
struct Material {
    VkDeviceAddress indices;  // the faces' indices
    VkDeviceAddress uvs;      // its vertices' uvs (2 floats each; 0: none)
    uint32_t texture;         // the texture slot (kNoTexture: none)
    float scroll;             // how far its texture moves down a second (#SCROLL_*)
    uint32_t flags;           // kMaterial*
    uint32_t tint_mask;       // the slot of what masks its tint by its alpha (kNoTexture: all of it)
    float tint[3];            // its colour tint
    float emission;           // an emitter's light, by its colour (Surface::emission)
};
static_assert(sizeof(Material) == 48, "rt_shadow.comp's and rt_reflect.glsl's Material");
const uint32_t kNoTexture = 0xFFFFFFFFu;
const uint32_t kMaterialAlphaTested = 1u, kMaterialEmitter = 2u, kMaterialWaterfall = 4u, kMaterialGrass = 8u;

// A character's mesh: its bind pose and skinning data (static), its positions skinned
// each scene, its BLAS refitted from them
struct SkinnedBlas {
    std::string path;
    size_t vertices = 0, faces = 0;
    Buffer input;  // the bind pose (3 floats each), bone ids and weights (4 floats each), the faces' indices, the uvs (2 floats each): VRAM
    Buffer staging;  // (input's, till it's copied at the first skinning)
    VkDeviceSize ids_offset = 0, weights_offset = 0, index_offset = 0, uv_offset = 0;
    Buffer positions;  // skinned, world space (3 floats each)
    Buffer storage;
    VkAccelerationStructureKHR as = VK_NULL_HANDLE;
    VkDeviceAddress address = 0;
    VkDeviceSize build_scratch = 0, update_scratch = 0;
    bool built = false;
    int refits = 0;
    int stagger = 0;  // (where in the cycle its first build starts it: not every character rebuilt in the same scene)
    uint64_t last_scene = 0;
};

// This scene's skinning of one: where its bones and morphs went in the upload
struct Skin {
    SkinnedBlas* blas;
    VkDeviceSize bones_offset, morphs_offset;  // (morphs: ~0 none)
};

// rt_skin.comp's push constants
struct SkinPush {
    VkDeviceAddress positions, bone_ids, weights, morphs, bones, out_positions;
    uint32_t vertices, has_morphs;
};

// A plant near the camera: its vertices moved as its draw moves them each scene (bend,
// wind, a push's shake), its own BLAS refitted from them; its model's shared Blas holds
// the rest (the bind pose, aux, indices, uvs)
struct PlantBlas {
    const Model* model = NULL;
    const void* source = NULL;  // (the shared Blas it was made from: one made again is followed)
    size_t vertices = 0, faces = 0;
    Buffer positions;  // world space (3 floats each)
    Buffer storage;
    VkAccelerationStructureKHR as = VK_NULL_HANDLE;
    VkDeviceAddress address = 0;
    VkDeviceSize build_scratch = 0, update_scratch = 0;
    bool built = false;
    int refits = 0;
    int stagger = 0;
    uint64_t last_scene = 0;
};

// rt_plant.comp's push constants
struct PlantPush {
    float scale[4];        // xyz, w the time
    float rotation[4];     // a quaternion
    float translation[4];  // xyz, w the shake
    VkDeviceAddress positions, aux, out_positions;
    uint32_t vertices, waterfall;
};

struct Tlas {
    Buffer instances, storage, scratch;
    Buffer upload;  // the scene's bones and morphs
    VkDeviceSize upload_capacity = 0;
    Buffer skin_scratch;  // the skinned BLASes' builds and refits
    VkDeviceSize skin_scratch_capacity = 0;
    Buffer plant_scratch;  // the moving plants' builds and refits
    VkDeviceSize plant_scratch_capacity = 0;
    Buffer materials;  // the scene's Materials
    uint32_t materials_capacity = 0;
    Buffer lights;  // the scene's point lights (LightingPass::lights)
    uint32_t lights_capacity = 0;
    VkAccelerationStructureKHR as = VK_NULL_HANDLE;
    uint32_t capacity = 0;  // instances
    uint64_t serial = 0;    // the commands that last used it
};

struct State {
    bool tried = false;
    bool available = false;
    VkDescriptorSetLayout set_layout = VK_NULL_HANDLE;
    VkDescriptorSetLayout textures_layout = VK_NULL_HANDLE;  // (set 1: the texture slots)
    VkDescriptorPool textures_pool = VK_NULL_HANDLE;
    VkDescriptorSet textures_set = VK_NULL_HANDLE;
    VkSampler texture_sampler = VK_NULL_HANDLE;
    // A texture's slot: what its image was when it got it (the handles alone can come back
    // for another image once the first is gone: its size and format must match too), and
    // the scene that last used it. Slots not used for a while, or whose texture's image was
    // made again, go back to the free list with the serial of the last commands that could
    // read them, and are written again only once those are done
    struct TextureSlotInfo {
        VkImage image = VK_NULL_HANDLE;
        VkImageView view = VK_NULL_HANDLE;
        VkFormat format = VK_FORMAT_UNDEFINED;
        uint32_t width = 0, height = 0, levels = 0;
        uint32_t slot = 0;
        uint64_t last_scene = 0;
    };
    std::unordered_map<GLuint, TextureSlotInfo> texture_slots;
    struct FreeSlot {
        uint32_t slot;
        uint64_t serial;
    };
    std::vector<FreeSlot> free_slots;
    uint32_t next_slot = 0;
    std::vector<Material> materials;   // the scene's (one an instance)
    int alpha_skipped = 0;             // (the scene's alpha-tested meshes left out: their texture isn't there yet)
    // The scene handed to draws (SceneForDraws), from its trace till EndScene, and its TLAS
    // set (its serial follows the draws: the materials the CPU writes again when the set
    // comes round must wait for them, not just for the build)
    bool draw_scene = false;
    DrawScene drawn;
    struct Tlas* drawn_set = NULL;
    VkPipelineLayout layout = VK_NULL_HANDLE;
    VkPipeline shadow[2] = {};  // the depth single-sampled, multisampled
    VkDescriptorSetLayout denoise_set_layout = VK_NULL_HANDLE;  // (six storage images, pushed)
    VkPipelineLayout denoise_layout = VK_NULL_HANDLE;
    VkPipeline denoise[2] = {};  // temporal, spatial
    VkPipeline gi_denoise = VK_NULL_HANDLE;
    // NRD's (rt_nrd.comp): its inputs made, its outputs into the mask (made the first time
    // NRD is asked for)
    bool nrd_tried = false;
    uint32_t nrd_dispatches = 0;
    VkDescriptorSetLayout nrd_set_layout[2] = {};  // prepare, composite (storage images, pushed)
    VkPipelineLayout nrd_layout[2] = {};
    VkPipeline nrd[2] = {};
    // Global illumination's (rt_gi.comp, rt_cache.comp): made the first time it's asked for
    bool gi_tried = false;
    VkDescriptorSetLayout gi_set_layout = VK_NULL_HANDLE, cache_set_layout = VK_NULL_HANDLE;
    VkPipelineLayout gi_layout = VK_NULL_HANDLE, cache_layout = VK_NULL_HANDLE;
    VkPipeline gi[2] = {};  // the depth single-sampled, multisampled
    VkPipeline cache = VK_NULL_HANDLE;
    VkSampler sky_sampler = VK_NULL_HANDLE;
    Buffer cache_keys, cache_accum, cache_values, cache_ages;  // (the radiance cache: kCacheVoxels each)
    bool cache_fresh = true;  // (made, not cleared yet)
    // The level's light probes as a grid (LightingPass::probe_grid) in VRAM, its version;
    // its staging (kept till the next version: the copy may still be in flight)
    Buffer probes, probes_staging;
    uint64_t probes_version = ~0ull;
    bool gi_drawn = false;    // (this scene's GI is in LightingPass::gi_out)
    VkSampler sampler = VK_NULL_HANDLE;
    VkDeviceSize scratch_align = 256;
    std::unordered_map<const Model*, Blas> blases;
    std::vector<const Model*> pending;  // made, not built yet
    // The static BLASes' compacted sizes, a query each, read back once their builds are done
    VkQueryPool compact_pool = VK_NULL_HANDLE;
    std::vector<int> free_queries;
    std::vector<const Model*> compacting;  // (built, their query written, not compacted yet)
    std::map<std::pair<const void*, const Model*>, SkinnedBlas> skinned;
    std::vector<Skin> skins;  // the scene's
    std::vector<char> upload;  // (the scene's bones and morphs, gathered)
    VkPipelineLayout skin_layout = VK_NULL_HANDLE;
    VkPipeline skin = VK_NULL_HANDLE;
    std::map<const void*, PlantBlas> plants;  // (by the plant's object)
    struct PlantWork {
        PlantBlas* blas;
        const Blas* source;
        PlantPush push;
    };
    std::vector<PlantWork> plant_work;  // the scene's
    VkPipelineLayout plant_layout = VK_NULL_HANDLE;
    VkPipeline plant = VK_NULL_HANDLE;
    std::vector<VkAccelerationStructureInstanceKHR> instances;
    std::vector<const bool*> instance_built;  // (each instance's BLAS built: those not built yet are left out)
    uint64_t scene = 0;
    Tlas tlas[kTlasSets];
    int next_tlas = 0;
};
static_assert(sizeof(State)==2608 && sizeof(Tlas)==384 && kTlasSets==4,"ray tracing scene storage");

// The shadow pass's push constants (rt_shadow.comp's Params)
struct ShadowPush {
    float inv_view_proj[16];
    float sun[4];        // xyz toward the sun, w its angular radius
    uint32_t info[4];    // width, height, frame, sun rays | AO rays << 8 | light rays << 16 | the lights' clearance (cm) << 24
    float camera[4];     // xyz the camera, w the ray's start off the surface per unit of distance
    float ao[4];         // x the AO's range, y the time (the draw's: scrolling textures), z the lights' count, w their radius
};

// rt_gi.comp's push constants
struct GiPush {
    float inv_view_proj[16];
    float camera[4];     // xyz, w the ray's start off the surface per unit of distance
    float sun[4];        // xyz toward the sun, w how much of the point lights' light bounces
    float sun_color[4];  // rgb, w the time
    uint32_t info[4];    // width, height, frame, the point lights' count
    float params[4];     // the cache's smallest voxel, a glow's strength, the sky's lod, the sky's strength
    uint32_t debug[4];   // x LightingPass::gi_debug, y the checkerboard's phase (VkNrd::FrameIndex() & 1), z 1: checkerboard
    float look[4];       // x the strength of the light a pixel receives (rt_gi_strength; not the cache's), y the colour pass's GetAmbientContrib(1)
};

// The radiance cache's voxels (a power of two: rt_gi.comp masks with it)
const uint32_t kCacheVoxels = 1u << 20;

// rt_nrd.comp #PREPARE's push constants
struct NrdPreparePush {
    float inv_view_proj[16];  // as drawn (jittered)
    float cur[16];            // world to this frame's clip, unjittered
    float prev[16];           // to last frame's
    float params[4];          // tan(the sun's angular radius), the sky's view Z
    uint32_t info[4];         // width, height, signals (1 sun, 2 AO, 4 lights, 8 GI), GI's checkerboard phase
};

// rt_denoise.comp's push constants
struct DenoisePush {
    float reprojection[16];
    uint32_t info[4];   // width, height, frame, flags (1 history, 2 denoise)
    float params[4];    // the least share of a new frame, the most frames kept, the near plane, a pixel's angle
    float extra[4];     // the sun's diameter as a slope, the AO's range
};

// Once the GPU is done with it (now: at shutdown)

// rt_shadow.comp with `defines` after its #version line, as a pipeline

// A BLAS's triangles readable by ray queries (a reflection's hit), where the device can

// The model's geometry copied, its BLAS made (built at the next trace)

// Copies into VRAM (the geometry from its staging) done before what reads them: the
// builds, the compute passes (skinning, plants, our traces) and the colour pass's hits

// The pending BLASes built, as many as the scene's scratch allows

// The static BLASes built a while ago made again at their compacted size (often under
// half): the copy recorded now, the old one freed once what reads it is done. `remap`:
// the scene's instances already gathered are pointed at the new one

// The scene's instances (those whose BLAS is built) in the next TLAS, built now; NULL: none

// A colour texture's slot in set 1 (written the first time, or when its image was made
// again); kTextureSlots: none (not a plain 2D texture, or the slots are used up)

// A character's model copied for skinning, its BLAS made (built at its first skinning)

// The scene's characters skinned and their BLASes built or refitted (before the TLAS)

// A plant's own BLAS made over its model's shared geometry (built at its first move)

// The scene's near plants moved and their BLASes built or refitted (before the TLAS)

// Meshes no longer drawn give their BLAS back (now and then)

}  // namespace

// The model's shared BLAS, made the first time (built at the next trace); NULL: none

// A surface's texture slot (kNoTexture: none, or not there yet); false: an alpha-tested
// one whose texture isn't there yet (left out till it is)
bool SurfaceSlot(const Surface& surface, uint32_t* slot);

// An instance's material entry (its instanceCustomIndex)
uint32_t AddMaterial(VkDeviceAddress indices, VkDeviceAddress uvs, uint32_t slot, const Surface& surface);

namespace {

// rt_nrd.comp's passes, made the first time (false: not there)

// The pass's storage images pushed (binding i: views[i]) and dispatched over the scene

}  // namespace

namespace {

// rt_gi.comp's and rt_cache.comp's passes and the radiance cache, made the first time
// (false: not there)

// The cache's pass over its voxels (clear: empty them all)

// GI traced into its raw result (and the cache fed and averaged): false: not traced

// NRD's way: rt_nrd.comp #PREPARE, NRD's passes, #COMPOSITE into the mask (false: not
// there, nothing recorded: our own denoiser then)

}  // namespace

}  // namespace VkRt

namespace { namespace check_VK_BUFFER_CREATE_INFO_S_TYPE { using lc_type=VkBufferCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_BUFFER_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_BUFFER_CREATE_INFO_SIZE { using lc_type=VkBufferCreateInfo; static_assert(__builtin_offsetof(lc_type, size)==24, "Check VK_BUFFER_CREATE_INFO_SIZE offset"); } }
namespace { namespace check_VK_BUFFER_CREATE_INFO_USAGE { using lc_type=VkBufferCreateInfo; static_assert(__builtin_offsetof(lc_type, usage)==32, "Check VK_BUFFER_CREATE_INFO_USAGE offset"); } }
namespace { namespace check_VMA_ALLOCATION_CREATE_INFO_USAGE { using lc_type=VmaAllocationCreateInfo; static_assert(__builtin_offsetof(lc_type, usage)==4, "Check VMA_ALLOCATION_CREATE_INFO_USAGE offset"); } }
namespace { namespace check_VMA_ALLOCATION_CREATE_INFO_FLAGS { using lc_type=VmaAllocationCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==0, "Check VMA_ALLOCATION_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_BUFFER_BUFFER { using lc_type=VkRt::Buffer; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check BUFFER_BUFFER offset"); } }
namespace { namespace check_BUFFER_ALLOC { using lc_type=VkRt::Buffer; static_assert(__builtin_offsetof(lc_type, alloc)==8, "Check BUFFER_ALLOC offset"); } }
namespace { namespace check_VMA_ALLOCATION_INFO_P_MAPPED_DATA { using lc_type=VmaAllocationInfo; static_assert(__builtin_offsetof(lc_type, pMappedData)==32, "Check VMA_ALLOCATION_INFO_P_MAPPED_DATA offset"); } }
namespace { namespace check_BUFFER_MAPPED { using lc_type=VkRt::Buffer; static_assert(__builtin_offsetof(lc_type, mapped)==24, "Check BUFFER_MAPPED offset"); } }
namespace { namespace check_BUFFER_SIZE { using lc_type=VkRt::Buffer; static_assert(__builtin_offsetof(lc_type, size)==32, "Check BUFFER_SIZE offset"); } }
namespace { namespace check_VK_BUFFER_DEVICE_ADDRESS_INFO_S_TYPE { using lc_type=VkBufferDeviceAddressInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_BUFFER_DEVICE_ADDRESS_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_BUFFER_DEVICE_ADDRESS_INFO_BUFFER { using lc_type=VkBufferDeviceAddressInfo; static_assert(__builtin_offsetof(lc_type, buffer)==16, "Check VK_BUFFER_DEVICE_ADDRESS_INFO_BUFFER offset"); } }
namespace { namespace check_BUFFER_ADDRESS { using lc_type=VkRt::Buffer; static_assert(__builtin_offsetof(lc_type, address)==16, "Check BUFFER_ADDRESS offset"); } }
namespace { namespace check_BLAS_AS { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, as)==192, "Check BLAS_AS offset"); } }
namespace { namespace check_BLAS_STORAGE { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, storage)==152, "Check BLAS_STORAGE offset"); } }
namespace { namespace check_BLAS_GEOMETRY { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, geometry)==48, "Check BLAS_GEOMETRY offset"); } }
namespace { namespace check_BLAS_STAGING { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, staging)==88, "Check BLAS_STAGING offset"); } }
namespace { namespace check_BLAS_COMPACT_QUERY { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, compact_query)==220, "Check BLAS_COMPACT_QUERY offset"); } }
namespace { namespace check_STATE_FREE_QUERIES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, free_queries)==760, "Check STATE_FREE_QUERIES offset"); } }
namespace { namespace check_TLAS_AS { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, as)==360, "Check TLAS_AS offset"); } }
namespace { namespace check_TLAS_MATERIALS { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, materials)==264, "Check TLAS_MATERIALS offset"); } }
namespace { namespace check_TLAS_MATERIALS_CAPACITY { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, materials_capacity)==304, "Check TLAS_MATERIALS_CAPACITY offset"); } }
namespace { namespace check_TLAS_LIGHTS { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, lights)==312, "Check TLAS_LIGHTS offset"); } }
namespace { namespace check_TLAS_LIGHTS_CAPACITY { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, lights_capacity)==352, "Check TLAS_LIGHTS_CAPACITY offset"); } }
namespace { namespace check_TLAS_UPLOAD { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, upload)==120, "Check TLAS_UPLOAD offset"); } }
namespace { namespace check_TLAS_UPLOAD_CAPACITY { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, upload_capacity)==160, "Check TLAS_UPLOAD_CAPACITY offset"); } }
namespace { namespace check_TLAS_SKIN_SCRATCH { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, skin_scratch)==168, "Check TLAS_SKIN_SCRATCH offset"); } }
namespace { namespace check_TLAS_SKIN_SCRATCH_CAPACITY { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, skin_scratch_capacity)==208, "Check TLAS_SKIN_SCRATCH_CAPACITY offset"); } }
namespace { namespace check_TLAS_PLANT_SCRATCH { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, plant_scratch)==216, "Check TLAS_PLANT_SCRATCH offset"); } }
namespace { namespace check_TLAS_PLANT_SCRATCH_CAPACITY { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, plant_scratch_capacity)==256, "Check TLAS_PLANT_SCRATCH_CAPACITY offset"); } }
namespace { namespace check_TLAS_INSTANCES { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, instances)==0, "Check TLAS_INSTANCES offset"); } }
namespace { namespace check_TLAS_STORAGE { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, storage)==40, "Check TLAS_STORAGE offset"); } }
namespace { namespace check_TLAS_SCRATCH { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, scratch)==80, "Check TLAS_SCRATCH offset"); } }
namespace { namespace check_TLAS_CAPACITY { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, capacity)==368, "Check TLAS_CAPACITY offset"); } }
namespace { namespace check_SKINNED_BLAS_AS { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, as)==240, "Check SKINNED_BLAS_AS offset"); } }
namespace { namespace check_SKINNED_BLAS_STORAGE { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, storage)==200, "Check SKINNED_BLAS_STORAGE offset"); } }
namespace { namespace check_SKINNED_BLAS_POSITIONS { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, positions)==160, "Check SKINNED_BLAS_POSITIONS offset"); } }
namespace { namespace check_SKINNED_BLAS_INPUT { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, input)==48, "Check SKINNED_BLAS_INPUT offset"); } }
namespace { namespace check_SKINNED_BLAS_STAGING { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, staging)==88, "Check SKINNED_BLAS_STAGING offset"); } }
namespace { namespace check_PLANT_BLAS_AS { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, as)==112, "Check PLANT_BLAS_AS offset"); } }
namespace { namespace check_PLANT_BLAS_STORAGE { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, storage)==72, "Check PLANT_BLAS_STORAGE offset"); } }
namespace { namespace check_PLANT_BLAS_POSITIONS { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, positions)==32, "Check PLANT_BLAS_POSITIONS offset"); } }
namespace { namespace check_STATE_PLANTS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, plants)==920, "Check STATE_PLANTS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const void *const, VkRt::PlantBlas>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_STATE_PLANT_WORK { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, plant_work)==968, "Check STATE_PLANT_WORK offset"); } }
namespace { namespace check_STATE_PLANT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, plant)==1000, "Check STATE_PLANT offset"); } }
namespace { namespace check_STATE_PLANT_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, plant_layout)==992, "Check STATE_PLANT_LAYOUT offset"); } }
namespace { namespace check_STATE_BLASES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, blases)==672, "Check STATE_BLASES offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const Model *const, VkRt::Blas>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_STATE_COMPACTING { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, compacting)==784, "Check STATE_COMPACTING offset"); } }
namespace { namespace check_STATE_COMPACT_POOL { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, compact_pool)==752, "Check STATE_COMPACT_POOL offset"); } }
namespace { namespace check_STATE_SKINNED { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, skinned)==808, "Check STATE_SKINNED offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::pair<const void *, const Model *>, VkRt::SkinnedBlas>; static_assert(__builtin_offsetof(lc_type, second)==16, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_STATE_SKINS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, skins)==856, "Check STATE_SKINS offset"); } }
namespace { namespace check_STATE_SKIN { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, skin)==912, "Check STATE_SKIN offset"); } }
namespace { namespace check_STATE_SKIN_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, skin_layout)==904, "Check STATE_SKIN_LAYOUT offset"); } }
namespace { namespace check_STATE_PENDING { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, pending)==728, "Check STATE_PENDING offset"); } }
namespace { namespace check_STATE_TLAS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, tlas)==1064, "Check STATE_TLAS offset"); } }
namespace { namespace check_TLAS_SERIAL { using lc_type=VkRt::Tlas; static_assert(__builtin_offsetof(lc_type, serial)==376, "Check TLAS_SERIAL offset"); } }
namespace { namespace check_STATE_SHADOW { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, shadow)==208, "Check STATE_SHADOW offset"); } }
namespace { namespace check_STATE_DENOISE { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, denoise)==240, "Check STATE_DENOISE offset"); } }
namespace { namespace check_STATE_DENOISE_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, denoise_layout)==232, "Check STATE_DENOISE_LAYOUT offset"); } }
namespace { namespace check_STATE_DENOISE_SET_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, denoise_set_layout)==224, "Check STATE_DENOISE_SET_LAYOUT offset"); } }
namespace { namespace check_STATE_NRD { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, nrd)==304, "Check STATE_NRD offset"); } }
namespace { namespace check_STATE_NRD_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, nrd_layout)==288, "Check STATE_NRD_LAYOUT offset"); } }
namespace { namespace check_STATE_NRD_SET_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, nrd_set_layout)==272, "Check STATE_NRD_SET_LAYOUT offset"); } }
namespace { namespace check_STATE_NRD_TRIED { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, nrd_tried)==264, "Check STATE_NRD_TRIED offset"); } }
namespace { namespace check_STATE_GI { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, gi)==360, "Check STATE_GI offset"); } }
namespace { namespace check_STATE_CACHE { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache)==376, "Check STATE_CACHE offset"); } }
namespace { namespace check_STATE_GI_DENOISE { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, gi_denoise)==256, "Check STATE_GI_DENOISE offset"); } }
namespace { namespace check_STATE_GI_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, gi_layout)==344, "Check STATE_GI_LAYOUT offset"); } }
namespace { namespace check_STATE_CACHE_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_layout)==352, "Check STATE_CACHE_LAYOUT offset"); } }
namespace { namespace check_STATE_GI_SET_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, gi_set_layout)==328, "Check STATE_GI_SET_LAYOUT offset"); } }
namespace { namespace check_STATE_CACHE_SET_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_set_layout)==336, "Check STATE_CACHE_SET_LAYOUT offset"); } }
namespace { namespace check_STATE_SKY_SAMPLER { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, sky_sampler)==384, "Check STATE_SKY_SAMPLER offset"); } }
namespace { namespace check_STATE_CACHE_KEYS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_keys)==392, "Check STATE_CACHE_KEYS offset"); } }
namespace { namespace check_STATE_CACHE_ACCUM { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_accum)==432, "Check STATE_CACHE_ACCUM offset"); } }
namespace { namespace check_STATE_CACHE_VALUES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_values)==472, "Check STATE_CACHE_VALUES offset"); } }
namespace { namespace check_STATE_CACHE_AGES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_ages)==512, "Check STATE_CACHE_AGES offset"); } }
namespace { namespace check_STATE_PROBES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, probes)==560, "Check STATE_PROBES offset"); } }
namespace { namespace check_STATE_PROBES_STAGING { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, probes_staging)==600, "Check STATE_PROBES_STAGING offset"); } }
namespace { namespace check_STATE_PROBES_VERSION { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, probes_version)==640, "Check STATE_PROBES_VERSION offset"); } }
namespace { namespace check_STATE_CACHE_FRESH { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, cache_fresh)==552, "Check STATE_CACHE_FRESH offset"); } }
namespace { namespace check_STATE_GI_TRIED { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, gi_tried)==320, "Check STATE_GI_TRIED offset"); } }
namespace { namespace check_STATE_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, layout)==200, "Check STATE_LAYOUT offset"); } }
namespace { namespace check_STATE_SET_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, set_layout)==8, "Check STATE_SET_LAYOUT offset"); } }
namespace { namespace check_STATE_SAMPLER { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, sampler)==656, "Check STATE_SAMPLER offset"); } }
namespace { namespace check_STATE_TEXTURE_SAMPLER { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, texture_sampler)==40, "Check STATE_TEXTURE_SAMPLER offset"); } }
namespace { namespace check_STATE_TEXTURES_POOL { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, textures_pool)==24, "Check STATE_TEXTURES_POOL offset"); } }
namespace { namespace check_STATE_TEXTURES_SET { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, textures_set)==32, "Check STATE_TEXTURES_SET offset"); } }
namespace { namespace check_STATE_TEXTURES_LAYOUT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, textures_layout)==16, "Check STATE_TEXTURES_LAYOUT offset"); } }
namespace { namespace check_STATE_TEXTURE_SLOTS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, texture_slots)==48, "Check STATE_TEXTURE_SLOTS offset"); } }
namespace { namespace check_STATE_FREE_SLOTS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, free_slots)==104, "Check STATE_FREE_SLOTS offset"); } }
namespace { namespace check_STATE_NEXT_SLOT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, next_slot)==128, "Check STATE_NEXT_SLOT offset"); } }
namespace { namespace check_STATE_MATERIALS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, materials)==136, "Check STATE_MATERIALS offset"); } }
namespace { namespace check_STATE_DRAW_SCENE { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, draw_scene)==164, "Check STATE_DRAW_SCENE offset"); } }
namespace { namespace check_STATE_DRAWN { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, drawn)==168, "Check STATE_DRAWN offset"); } }
namespace { namespace check_STATE_DRAWN_SET { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, drawn_set)==192, "Check STATE_DRAWN_SET offset"); } }
namespace { namespace check_STATE_AVAILABLE { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, available)==1, "Check STATE_AVAILABLE offset"); } }
namespace { namespace check_STATE_TRIED { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, tried)==0, "Check STATE_TRIED offset"); } }
namespace { namespace check_VK_SHADER_MODULE_CREATE_INFO_S_TYPE { using lc_type=VkShaderModuleCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SHADER_MODULE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SHADER_MODULE_CREATE_INFO_CODE_SIZE { using lc_type=VkShaderModuleCreateInfo; static_assert(__builtin_offsetof(lc_type, codeSize)==24, "Check VK_SHADER_MODULE_CREATE_INFO_CODE_SIZE offset"); } }
namespace { namespace check_VK_SHADER_MODULE_CREATE_INFO_P_CODE { using lc_type=VkShaderModuleCreateInfo; static_assert(__builtin_offsetof(lc_type, pCode)==32, "Check VK_SHADER_MODULE_CREATE_INFO_P_CODE offset"); } }
namespace { namespace check_VK_COMPUTE_PIPELINE_CREATE_INFO_S_TYPE { using lc_type=VkComputePipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_COMPUTE_PIPELINE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_COMPUTE_PIPELINE_CREATE_INFO_STAGE { using lc_type=VkComputePipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, stage)==24, "Check VK_COMPUTE_PIPELINE_CREATE_INFO_STAGE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_S_TYPE { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_STAGE { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, stage)==20, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_STAGE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_MODULE { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, module)==24, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_MODULE offset"); } }
namespace { namespace check_VK_PIPELINE_SHADER_STAGE_CREATE_INFO_P_NAME { using lc_type=VkPipelineShaderStageCreateInfo; static_assert(__builtin_offsetof(lc_type, pName)==32, "Check VK_PIPELINE_SHADER_STAGE_CREATE_INFO_P_NAME offset"); } }
namespace { namespace check_VK_COMPUTE_PIPELINE_CREATE_INFO_LAYOUT { using lc_type=VkComputePipelineCreateInfo; static_assert(__builtin_offsetof(lc_type, layout)==72, "Check VK_COMPUTE_PIPELINE_CREATE_INFO_LAYOUT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR_S_TYPE { using lc_type=VkPhysicalDeviceAccelerationStructurePropertiesKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES2_S_TYPE { using lc_type=VkPhysicalDeviceProperties2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PHYSICAL_DEVICE_PROPERTIES2_S_TYPE offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES2_PROPERTIES { using lc_type=VkPhysicalDeviceProperties2; static_assert(__builtin_offsetof(lc_type, properties)==16, "Check VK_PHYSICAL_DEVICE_PROPERTIES2_PROPERTIES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, limits)==296, "Check VK_PHYSICAL_DEVICE_PROPERTIES_LIMITS offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES_SPARSE_PROPERTIES { using lc_type=VkPhysicalDeviceProperties; static_assert(__builtin_offsetof(lc_type, sparseProperties)==800, "Check VK_PHYSICAL_DEVICE_PROPERTIES_SPARSE_PROPERTIES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_PROPERTIES2_P_NEXT { using lc_type=VkPhysicalDeviceProperties2; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_PHYSICAL_DEVICE_PROPERTIES2_P_NEXT offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR_MIN_ACCELERATION_STRUCTURE_SCRATCH_OFFSET_ALIGNMENT { using lc_type=VkPhysicalDeviceAccelerationStructurePropertiesKHR; static_assert(__builtin_offsetof(lc_type, minAccelerationStructureScratchOffsetAlignment)==56, "Check VK_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR_MIN_ACCELERATION_STRUCTURE_SCRATCH_OFFSET_ALIGNMENT offset"); } }
namespace { namespace check_STATE_SCRATCH_ALIGN { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, scratch_align)==664, "Check STATE_SCRATCH_ALIGN offset"); } }
namespace { namespace check_VK_QUERY_POOL_CREATE_INFO_S_TYPE { using lc_type=VkQueryPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_QUERY_POOL_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_QUERY_POOL_CREATE_INFO_QUERY_TYPE { using lc_type=VkQueryPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, queryType)==20, "Check VK_QUERY_POOL_CREATE_INFO_QUERY_TYPE offset"); } }
namespace { namespace check_VK_QUERY_POOL_CREATE_INFO_QUERY_COUNT { using lc_type=VkQueryPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, queryCount)==24, "Check VK_QUERY_POOL_CREATE_INFO_QUERY_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_BINDING { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, binding)==0, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_BINDING offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_TYPE { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, descriptorType)==4, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_COUNT { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, descriptorCount)==8, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_DESCRIPTOR_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_STAGE_FLAGS { using lc_type=VkDescriptorSetLayoutBinding; static_assert(__builtin_offsetof(lc_type, stageFlags)==12, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_STAGE_FLAGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_S_TYPE { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_FLAGS { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==16, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_BINDING_COUNT { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, bindingCount)==20, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_BINDING_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_P_BINDINGS { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pBindings)==24, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_P_BINDINGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO_S_TYPE { using lc_type=VkDescriptorSetLayoutBindingFlagsCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO_BINDING_COUNT { using lc_type=VkDescriptorSetLayoutBindingFlagsCreateInfo; static_assert(__builtin_offsetof(lc_type, bindingCount)==16, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO_BINDING_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO_P_BINDING_FLAGS { using lc_type=VkDescriptorSetLayoutBindingFlagsCreateInfo; static_assert(__builtin_offsetof(lc_type, pBindingFlags)==24, "Check VK_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO_P_BINDING_FLAGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_P_NEXT { using lc_type=VkDescriptorSetLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_DESCRIPTOR_SET_LAYOUT_CREATE_INFO_P_NEXT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_SIZE_TYPE { using lc_type=VkDescriptorPoolSize; static_assert(__builtin_offsetof(lc_type, type)==0, "Check VK_DESCRIPTOR_POOL_SIZE_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_SIZE_DESCRIPTOR_COUNT { using lc_type=VkDescriptorPoolSize; static_assert(__builtin_offsetof(lc_type, descriptorCount)==4, "Check VK_DESCRIPTOR_POOL_SIZE_DESCRIPTOR_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_CREATE_INFO_S_TYPE { using lc_type=VkDescriptorPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DESCRIPTOR_POOL_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_CREATE_INFO_FLAGS { using lc_type=VkDescriptorPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, flags)==16, "Check VK_DESCRIPTOR_POOL_CREATE_INFO_FLAGS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_CREATE_INFO_MAX_SETS { using lc_type=VkDescriptorPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, maxSets)==20, "Check VK_DESCRIPTOR_POOL_CREATE_INFO_MAX_SETS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_CREATE_INFO_POOL_SIZE_COUNT { using lc_type=VkDescriptorPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, poolSizeCount)==24, "Check VK_DESCRIPTOR_POOL_CREATE_INFO_POOL_SIZE_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_POOL_CREATE_INFO_P_POOL_SIZES { using lc_type=VkDescriptorPoolCreateInfo; static_assert(__builtin_offsetof(lc_type, pPoolSizes)==32, "Check VK_DESCRIPTOR_POOL_CREATE_INFO_P_POOL_SIZES offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_ALLOCATE_INFO_S_TYPE { using lc_type=VkDescriptorSetAllocateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DESCRIPTOR_SET_ALLOCATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_ALLOCATE_INFO_DESCRIPTOR_POOL { using lc_type=VkDescriptorSetAllocateInfo; static_assert(__builtin_offsetof(lc_type, descriptorPool)==16, "Check VK_DESCRIPTOR_SET_ALLOCATE_INFO_DESCRIPTOR_POOL offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_ALLOCATE_INFO_DESCRIPTOR_SET_COUNT { using lc_type=VkDescriptorSetAllocateInfo; static_assert(__builtin_offsetof(lc_type, descriptorSetCount)==24, "Check VK_DESCRIPTOR_SET_ALLOCATE_INFO_DESCRIPTOR_SET_COUNT offset"); } }
namespace { namespace check_VK_DESCRIPTOR_SET_ALLOCATE_INFO_P_SET_LAYOUTS { using lc_type=VkDescriptorSetAllocateInfo; static_assert(__builtin_offsetof(lc_type, pSetLayouts)==32, "Check VK_DESCRIPTOR_SET_ALLOCATE_INFO_P_SET_LAYOUTS offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_S_TYPE { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_SAMPLER_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MAG_FILTER { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, magFilter)==20, "Check VK_SAMPLER_CREATE_INFO_MAG_FILTER offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MIN_FILTER { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, minFilter)==24, "Check VK_SAMPLER_CREATE_INFO_MIN_FILTER offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MIPMAP_MODE { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, mipmapMode)==28, "Check VK_SAMPLER_CREATE_INFO_MIPMAP_MODE offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_W { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, addressModeW)==40, "Check VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_W offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_V { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, addressModeV)==36, "Check VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_V offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_U { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, addressModeU)==32, "Check VK_SAMPLER_CREATE_INFO_ADDRESS_MODE_U offset"); } }
namespace { namespace check_VK_SAMPLER_CREATE_INFO_MAX_LOD { using lc_type=VkSamplerCreateInfo; static_assert(__builtin_offsetof(lc_type, maxLod)==68, "Check VK_SAMPLER_CREATE_INFO_MAX_LOD offset"); } }
namespace { namespace check_VK_PUSH_CONSTANT_RANGE_STAGE_FLAGS { using lc_type=VkPushConstantRange; static_assert(__builtin_offsetof(lc_type, stageFlags)==0, "Check VK_PUSH_CONSTANT_RANGE_STAGE_FLAGS offset"); } }
namespace { namespace check_VK_PUSH_CONSTANT_RANGE_OFFSET { using lc_type=VkPushConstantRange; static_assert(__builtin_offsetof(lc_type, offset)==4, "Check VK_PUSH_CONSTANT_RANGE_OFFSET offset"); } }
namespace { namespace check_VK_PUSH_CONSTANT_RANGE_SIZE { using lc_type=VkPushConstantRange; static_assert(__builtin_offsetof(lc_type, size)==8, "Check VK_PUSH_CONSTANT_RANGE_SIZE offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_S_TYPE { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_SET_LAYOUT_COUNT { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, setLayoutCount)==20, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_SET_LAYOUT_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_PUSH_CONSTANT_RANGE_COUNT { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pushConstantRangeCount)==32, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_PUSH_CONSTANT_RANGE_COUNT offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_P_PUSH_CONSTANT_RANGES { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pPushConstantRanges)==40, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_P_PUSH_CONSTANT_RANGES offset"); } }
namespace { namespace check_VK_PIPELINE_LAYOUT_CREATE_INFO_P_SET_LAYOUTS { using lc_type=VkPipelineLayoutCreateInfo; static_assert(__builtin_offsetof(lc_type, pSetLayouts)==24, "Check VK_PIPELINE_LAYOUT_CREATE_INFO_P_SET_LAYOUTS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_S_TYPE { using lc_type=VkAccelerationStructureGeometryKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_GEOMETRY { using lc_type=VkAccelerationStructureGeometryKHR; static_assert(__builtin_offsetof(lc_type, geometry)==24, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_GEOMETRY offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_DATA_KHR_TRIANGLES { using lc_type=VkAccelerationStructureGeometryDataKHR; static_assert(__builtin_offsetof(lc_type, triangles)==0, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_DATA_KHR_TRIANGLES offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_VERTEX_DATA { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, vertexData)==24, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_VERTEX_DATA offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_INDEX_DATA { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, indexData)==48, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_INDEX_DATA offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_TRANSFORM_DATA { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, transformData)==56, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_TRANSFORM_DATA offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_GEOMETRY_TYPE { using lc_type=VkAccelerationStructureGeometryKHR; static_assert(__builtin_offsetof(lc_type, geometryType)==16, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_GEOMETRY_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_S_TYPE { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_VERTEX_FORMAT { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, vertexFormat)==16, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_VERTEX_FORMAT offset"); } }
namespace { namespace check_VK_DEVICE_OR_HOST_ADDRESS_CONST_KHR_DEVICE_ADDRESS { using lc_type=VkDeviceOrHostAddressConstKHR; static_assert(__builtin_offsetof(lc_type, deviceAddress)==0, "Check VK_DEVICE_OR_HOST_ADDRESS_CONST_KHR_DEVICE_ADDRESS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_VERTEX_STRIDE { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, vertexStride)==32, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_VERTEX_STRIDE offset"); } }
namespace { namespace check_BLAS_VERTICES { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, vertices)==32, "Check BLAS_VERTICES offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_MAX_VERTEX { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, maxVertex)==40, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_MAX_VERTEX offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_INDEX_TYPE { using lc_type=VkAccelerationStructureGeometryTrianglesDataKHR; static_assert(__builtin_offsetof(lc_type, indexType)==44, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR_INDEX_TYPE offset"); } }
namespace { namespace check_BLAS_INDEX_OFFSET { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, index_offset)==128, "Check BLAS_INDEX_OFFSET offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_FLAGS { using lc_type=VkAccelerationStructureGeometryKHR; static_assert(__builtin_offsetof(lc_type, flags)==88, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_KHR_FLAGS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_S_TYPE { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_SCRATCH_DATA { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, scratchData)==72, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_SCRATCH_DATA offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_TYPE { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, type)==16, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_FLAGS { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, flags)==20, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_FLAGS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_MODE { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, mode)==24, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_MODE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_GEOMETRY_COUNT { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, geometryCount)==48, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_GEOMETRY_COUNT offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_P_GEOMETRIES { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, pGeometries)==56, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_P_GEOMETRIES offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_BLAS_FACES { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, faces)==40, "Check BLAS_FACES offset"); } }
namespace { namespace check_BLAS_PATH { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, path)==0, "Check BLAS_PATH offset"); } }
namespace { namespace check_MODEL_PATH { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, path)==664, "Check MODEL_PATH offset"); } }
namespace { namespace check_BLAS_UV_OFFSET { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, uv_offset)==136, "Check BLAS_UV_OFFSET offset"); } }
namespace { namespace check_BLAS_AUX_OFFSET { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, aux_offset)==144, "Check BLAS_AUX_OFFSET offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_AUX { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, aux)==176, "Check MODEL_AUX offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_S_TYPE { using lc_type=VkAccelerationStructureBuildSizesInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_ACCELERATION_STRUCTURE_SIZE { using lc_type=VkAccelerationStructureBuildSizesInfoKHR; static_assert(__builtin_offsetof(lc_type, accelerationStructureSize)==16, "Check VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_ACCELERATION_STRUCTURE_SIZE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_S_TYPE { using lc_type=VkAccelerationStructureCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_BUFFER { using lc_type=VkAccelerationStructureCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, buffer)==24, "Check VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_BUFFER offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_SIZE { using lc_type=VkAccelerationStructureCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, size)==40, "Check VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_SIZE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_TYPE { using lc_type=VkAccelerationStructureCreateInfoKHR; static_assert(__builtin_offsetof(lc_type, type)==48, "Check VK_ACCELERATION_STRUCTURE_CREATE_INFO_KHR_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR_S_TYPE { using lc_type=VkAccelerationStructureDeviceAddressInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR_ACCELERATION_STRUCTURE { using lc_type=VkAccelerationStructureDeviceAddressInfoKHR; static_assert(__builtin_offsetof(lc_type, accelerationStructure)==16, "Check VK_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR_ACCELERATION_STRUCTURE offset"); } }
namespace { namespace check_BLAS_ADDRESS { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, address)==200, "Check BLAS_ADDRESS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_BUILD_SCRATCH_SIZE { using lc_type=VkAccelerationStructureBuildSizesInfoKHR; static_assert(__builtin_offsetof(lc_type, buildScratchSize)==32, "Check VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_BUILD_SCRATCH_SIZE offset"); } }
namespace { namespace check_BLAS_SCRATCH_SIZE { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, scratch_size)==208, "Check BLAS_SCRATCH_SIZE offset"); } }
namespace { namespace check_BLAS_BUILT { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, built)==216, "Check BLAS_BUILT offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_S_TYPE { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_MEMORY_BARRIER2_S_TYPE offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_SRC_STAGE_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcStageMask)==16, "Check VK_MEMORY_BARRIER2_SRC_STAGE_MASK offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_SRC_ACCESS_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, srcAccessMask)==24, "Check VK_MEMORY_BARRIER2_SRC_ACCESS_MASK offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_DST_STAGE_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstStageMask)==32, "Check VK_MEMORY_BARRIER2_DST_STAGE_MASK offset"); } }
namespace { namespace check_VK_MEMORY_BARRIER2_DST_ACCESS_MASK { using lc_type=VkMemoryBarrier2; static_assert(__builtin_offsetof(lc_type, dstAccessMask)==40, "Check VK_MEMORY_BARRIER2_DST_ACCESS_MASK offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_S_TYPE { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_DEPENDENCY_INFO_S_TYPE offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_MEMORY_BARRIER_COUNT { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, memoryBarrierCount)==20, "Check VK_DEPENDENCY_INFO_MEMORY_BARRIER_COUNT offset"); } }
namespace { namespace check_VK_DEPENDENCY_INFO_P_MEMORY_BARRIERS { using lc_type=VkDependencyInfo; static_assert(__builtin_offsetof(lc_type, pMemoryBarriers)==24, "Check VK_DEPENDENCY_INFO_P_MEMORY_BARRIERS offset"); } }
namespace { namespace check_VK_BUFFER_COPY_SRC_OFFSET { using lc_type=VkBufferCopy; static_assert(__builtin_offsetof(lc_type, srcOffset)==0, "Check VK_BUFFER_COPY_SRC_OFFSET offset"); } }
namespace { namespace check_VK_BUFFER_COPY_DST_OFFSET { using lc_type=VkBufferCopy; static_assert(__builtin_offsetof(lc_type, dstOffset)==8, "Check VK_BUFFER_COPY_DST_OFFSET offset"); } }
namespace { namespace check_VK_BUFFER_COPY_SIZE { using lc_type=VkBufferCopy; static_assert(__builtin_offsetof(lc_type, size)==16, "Check VK_BUFFER_COPY_SIZE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_DST_ACCELERATION_STRUCTURE { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, dstAccelerationStructure)==40, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_DST_ACCELERATION_STRUCTURE offset"); } }
namespace { namespace check_VK_DEVICE_OR_HOST_ADDRESS_KHR_DEVICE_ADDRESS { using lc_type=VkDeviceOrHostAddressKHR; static_assert(__builtin_offsetof(lc_type, deviceAddress)==0, "Check VK_DEVICE_OR_HOST_ADDRESS_KHR_DEVICE_ADDRESS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_RANGE_INFO_KHR_PRIMITIVE_COUNT { using lc_type=VkAccelerationStructureBuildRangeInfoKHR; static_assert(__builtin_offsetof(lc_type, primitiveCount)==0, "Check VK_ACCELERATION_STRUCTURE_BUILD_RANGE_INFO_KHR_PRIMITIVE_COUNT offset"); } }
namespace { namespace check_BLAS_COMPACT_SERIAL { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, compact_serial)==224, "Check BLAS_COMPACT_SERIAL offset"); } }
namespace { namespace check_BLAS_COMPACTED { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, compacted)==232, "Check BLAS_COMPACTED offset"); } }
namespace { namespace check_VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_S_TYPE { using lc_type=VkCopyAccelerationStructureInfoKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_SRC { using lc_type=VkCopyAccelerationStructureInfoKHR; static_assert(__builtin_offsetof(lc_type, src)==16, "Check VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_SRC offset"); } }
namespace { namespace check_VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_DST { using lc_type=VkCopyAccelerationStructureInfoKHR; static_assert(__builtin_offsetof(lc_type, dst)==24, "Check VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_DST offset"); } }
namespace { namespace check_VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_MODE { using lc_type=VkCopyAccelerationStructureInfoKHR; static_assert(__builtin_offsetof(lc_type, mode)==32, "Check VK_COPY_ACCELERATION_STRUCTURE_INFO_KHR_MODE offset"); } }
namespace { namespace check_STATE_INSTANCES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, instances)==1008, "Check STATE_INSTANCES offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_INSTANCE_KHR_ACCELERATION_STRUCTURE_REFERENCE { using lc_type=VkAccelerationStructureInstanceKHR; static_assert(__builtin_offsetof(lc_type, accelerationStructureReference)==56, "Check VK_ACCELERATION_STRUCTURE_INSTANCE_KHR_ACCELERATION_STRUCTURE_REFERENCE offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const unsigned long, unsigned long>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_STATE_SCENE { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, scene)==1056, "Check STATE_SCENE offset"); } }
namespace { namespace check_STATE_INSTANCE_BUILT { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, instance_built)==1032, "Check STATE_INSTANCE_BUILT offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_DATA_KHR_INSTANCES { using lc_type=VkAccelerationStructureGeometryDataKHR; static_assert(__builtin_offsetof(lc_type, instances)==0, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_DATA_KHR_INSTANCES offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR_S_TYPE { using lc_type=VkAccelerationStructureGeometryInstancesDataKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR_ARRAY_OF_POINTERS { using lc_type=VkAccelerationStructureGeometryInstancesDataKHR; static_assert(__builtin_offsetof(lc_type, arrayOfPointers)==16, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR_ARRAY_OF_POINTERS offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR_DATA { using lc_type=VkAccelerationStructureGeometryInstancesDataKHR; static_assert(__builtin_offsetof(lc_type, data)==24, "Check VK_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR_DATA offset"); } }
namespace { namespace check_IMAGE_INFO_LAYERS { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, layers)==36, "Check IMAGE_INFO_LAYERS offset"); } }
namespace { namespace check_IMAGE_INFO_SAMPLES { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, samples)==40, "Check IMAGE_INFO_SAMPLES offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const unsigned int, VkRt::State::TextureSlotInfo>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_IMAGE { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, image)==0, "Check TEXTURE_SLOT_INFO_IMAGE offset"); } }
namespace { namespace check_IMAGE_INFO_IMAGE { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, image)==0, "Check IMAGE_INFO_IMAGE offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_VIEW { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, view)==8, "Check TEXTURE_SLOT_INFO_VIEW offset"); } }
namespace { namespace check_IMAGE_INFO_VIEW { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, view)==8, "Check IMAGE_INFO_VIEW offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_FORMAT { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, format)==16, "Check TEXTURE_SLOT_INFO_FORMAT offset"); } }
namespace { namespace check_IMAGE_INFO_FORMAT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, format)==16, "Check IMAGE_INFO_FORMAT offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_WIDTH { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, width)==20, "Check TEXTURE_SLOT_INFO_WIDTH offset"); } }
namespace { namespace check_IMAGE_INFO_WIDTH { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, width)==24, "Check IMAGE_INFO_WIDTH offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_HEIGHT { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, height)==24, "Check TEXTURE_SLOT_INFO_HEIGHT offset"); } }
namespace { namespace check_IMAGE_INFO_HEIGHT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, height)==28, "Check IMAGE_INFO_HEIGHT offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_LEVELS { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, levels)==28, "Check TEXTURE_SLOT_INFO_LEVELS offset"); } }
namespace { namespace check_IMAGE_INFO_LEVELS { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, levels)==32, "Check IMAGE_INFO_LEVELS offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_LAST_SCENE { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, last_scene)==40, "Check TEXTURE_SLOT_INFO_LAST_SCENE offset"); } }
namespace { namespace check_TEXTURE_SLOT_INFO_SLOT { using lc_type=VkRt::State::TextureSlotInfo; static_assert(__builtin_offsetof(lc_type, slot)==32, "Check TEXTURE_SLOT_INFO_SLOT offset"); } }
namespace { namespace check_FREE_SLOT_SLOT { using lc_type=VkRt::State::FreeSlot; static_assert(__builtin_offsetof(lc_type, slot)==0, "Check FREE_SLOT_SLOT offset"); } }
namespace { namespace check_FREE_SLOT_SERIAL { using lc_type=VkRt::State::FreeSlot; static_assert(__builtin_offsetof(lc_type, serial)==8, "Check FREE_SLOT_SERIAL offset"); } }
namespace { namespace check_VK_DESCRIPTOR_IMAGE_INFO_SAMPLER { using lc_type=VkDescriptorImageInfo; static_assert(__builtin_offsetof(lc_type, sampler)==0, "Check VK_DESCRIPTOR_IMAGE_INFO_SAMPLER offset"); } }
namespace { namespace check_VK_DESCRIPTOR_IMAGE_INFO_IMAGE_VIEW { using lc_type=VkDescriptorImageInfo; static_assert(__builtin_offsetof(lc_type, imageView)==8, "Check VK_DESCRIPTOR_IMAGE_INFO_IMAGE_VIEW offset"); } }
namespace { namespace check_VK_DESCRIPTOR_IMAGE_INFO_IMAGE_LAYOUT { using lc_type=VkDescriptorImageInfo; static_assert(__builtin_offsetof(lc_type, imageLayout)==16, "Check VK_DESCRIPTOR_IMAGE_INFO_IMAGE_LAYOUT offset"); } }
namespace { namespace check_IMAGE_INFO_LAYOUT { using lc_type=vkgl::ImageInfo; static_assert(__builtin_offsetof(lc_type, layout)==20, "Check IMAGE_INFO_LAYOUT offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_S_TYPE { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_WRITE_DESCRIPTOR_SET_S_TYPE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DST_SET { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, dstSet)==16, "Check VK_WRITE_DESCRIPTOR_SET_DST_SET offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DST_BINDING { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, dstBinding)==24, "Check VK_WRITE_DESCRIPTOR_SET_DST_BINDING offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DST_ARRAY_ELEMENT { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, dstArrayElement)==28, "Check VK_WRITE_DESCRIPTOR_SET_DST_ARRAY_ELEMENT offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_COUNT { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, descriptorCount)==32, "Check VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_COUNT offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_TYPE { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, descriptorType)==36, "Check VK_WRITE_DESCRIPTOR_SET_DESCRIPTOR_TYPE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_IMAGE_INFO { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pImageInfo)==40, "Check VK_WRITE_DESCRIPTOR_SET_P_IMAGE_INFO offset"); } }
namespace { namespace check_SKINNED_BLAS_VERTICES { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, vertices)==32, "Check SKINNED_BLAS_VERTICES offset"); } }
namespace { namespace check_SKINNED_BLAS_FACES { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, faces)==40, "Check SKINNED_BLAS_FACES offset"); } }
namespace { namespace check_SKINNED_BLAS_PATH { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, path)==0, "Check SKINNED_BLAS_PATH offset"); } }
namespace { namespace check_SKINNED_BLAS_IDS_OFFSET { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, ids_offset)==128, "Check SKINNED_BLAS_IDS_OFFSET offset"); } }
namespace { namespace check_SKINNED_BLAS_WEIGHTS_OFFSET { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, weights_offset)==136, "Check SKINNED_BLAS_WEIGHTS_OFFSET offset"); } }
namespace { namespace check_SKINNED_BLAS_INDEX_OFFSET { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, index_offset)==144, "Check SKINNED_BLAS_INDEX_OFFSET offset"); } }
namespace { namespace check_SKINNED_BLAS_UV_OFFSET { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, uv_offset)==152, "Check SKINNED_BLAS_UV_OFFSET offset"); } }
namespace { namespace check_MODEL_BONE_IDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bone_ids)==248, "Check MODEL_BONE_IDS offset"); } }
namespace { namespace check_MODEL_BONE_WEIGHTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bone_weights)==224, "Check MODEL_BONE_WEIGHTS offset"); } }
namespace { namespace check_SKINNED_BLAS_ADDRESS { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, address)==248, "Check SKINNED_BLAS_ADDRESS offset"); } }
namespace { namespace check_SKINNED_BLAS_BUILD_SCRATCH { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, build_scratch)==256, "Check SKINNED_BLAS_BUILD_SCRATCH offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_UPDATE_SCRATCH_SIZE { using lc_type=VkAccelerationStructureBuildSizesInfoKHR; static_assert(__builtin_offsetof(lc_type, updateScratchSize)==24, "Check VK_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR_UPDATE_SCRATCH_SIZE offset"); } }
namespace { namespace check_SKINNED_BLAS_UPDATE_SCRATCH { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, update_scratch)==264, "Check SKINNED_BLAS_UPDATE_SCRATCH offset"); } }
namespace { namespace check_SKINNED_BLAS_BUILT { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, built)==272, "Check SKINNED_BLAS_BUILT offset"); } }
namespace { namespace check_SKINNED_BLAS_REFITS { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, refits)==276, "Check SKINNED_BLAS_REFITS offset"); } }
namespace { namespace check_STATE_UPLOAD { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, upload)==880, "Check STATE_UPLOAD offset"); } }
namespace { namespace check_SKIN_BLAS { using lc_type=VkRt::Skin; static_assert(__builtin_offsetof(lc_type, blas)==0, "Check SKIN_BLAS offset"); } }
namespace { namespace check_SKIN_PUSH_POSITIONS { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, positions)==0, "Check SKIN_PUSH_POSITIONS offset"); } }
namespace { namespace check_SKIN_PUSH_BONE_IDS { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, bone_ids)==8, "Check SKIN_PUSH_BONE_IDS offset"); } }
namespace { namespace check_SKIN_PUSH_WEIGHTS { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, weights)==16, "Check SKIN_PUSH_WEIGHTS offset"); } }
namespace { namespace check_SKIN_BONES_OFFSET { using lc_type=VkRt::Skin; static_assert(__builtin_offsetof(lc_type, bones_offset)==8, "Check SKIN_BONES_OFFSET offset"); } }
namespace { namespace check_SKIN_PUSH_BONES { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, bones)==32, "Check SKIN_PUSH_BONES offset"); } }
namespace { namespace check_SKIN_MORPHS_OFFSET { using lc_type=VkRt::Skin; static_assert(__builtin_offsetof(lc_type, morphs_offset)==16, "Check SKIN_MORPHS_OFFSET offset"); } }
namespace { namespace check_SKIN_PUSH_HAS_MORPHS { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, has_morphs)==52, "Check SKIN_PUSH_HAS_MORPHS offset"); } }
namespace { namespace check_SKIN_PUSH_MORPHS { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, morphs)==24, "Check SKIN_PUSH_MORPHS offset"); } }
namespace { namespace check_SKIN_PUSH_OUT_POSITIONS { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, out_positions)==40, "Check SKIN_PUSH_OUT_POSITIONS offset"); } }
namespace { namespace check_SKIN_PUSH_VERTICES { using lc_type=VkRt::SkinPush; static_assert(__builtin_offsetof(lc_type, vertices)==48, "Check SKIN_PUSH_VERTICES offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_SRC_ACCELERATION_STRUCTURE { using lc_type=VkAccelerationStructureBuildGeometryInfoKHR; static_assert(__builtin_offsetof(lc_type, srcAccelerationStructure)==32, "Check VK_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR_SRC_ACCELERATION_STRUCTURE offset"); } }
namespace { namespace check_SKINNED_BLAS_STAGGER { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, stagger)==280, "Check SKINNED_BLAS_STAGGER offset"); } }
namespace { namespace check_PLANT_BLAS_MODEL { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, model)==0, "Check PLANT_BLAS_MODEL offset"); } }
namespace { namespace check_PLANT_BLAS_SOURCE { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, source)==8, "Check PLANT_BLAS_SOURCE offset"); } }
namespace { namespace check_PLANT_BLAS_VERTICES { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, vertices)==16, "Check PLANT_BLAS_VERTICES offset"); } }
namespace { namespace check_PLANT_BLAS_FACES { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, faces)==24, "Check PLANT_BLAS_FACES offset"); } }
namespace { namespace check_PLANT_BLAS_ADDRESS { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, address)==120, "Check PLANT_BLAS_ADDRESS offset"); } }
namespace { namespace check_PLANT_BLAS_BUILD_SCRATCH { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, build_scratch)==128, "Check PLANT_BLAS_BUILD_SCRATCH offset"); } }
namespace { namespace check_PLANT_BLAS_UPDATE_SCRATCH { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, update_scratch)==136, "Check PLANT_BLAS_UPDATE_SCRATCH offset"); } }
namespace { namespace check_PLANT_BLAS_BUILT { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, built)==144, "Check PLANT_BLAS_BUILT offset"); } }
namespace { namespace check_PLANT_BLAS_REFITS { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, refits)==148, "Check PLANT_BLAS_REFITS offset"); } }
namespace { namespace check_PLANT_WORK_SOURCE { using lc_type=VkRt::State::PlantWork; static_assert(__builtin_offsetof(lc_type, source)==8, "Check PLANT_WORK_SOURCE offset"); } }
namespace { namespace check_PLANT_WORK_BLAS { using lc_type=VkRt::State::PlantWork; static_assert(__builtin_offsetof(lc_type, blas)==0, "Check PLANT_WORK_BLAS offset"); } }
namespace { namespace check_PLANT_WORK_PUSH { using lc_type=VkRt::State::PlantWork; static_assert(__builtin_offsetof(lc_type, push)==16, "Check PLANT_WORK_PUSH offset"); } }
namespace { namespace check_PLANT_PUSH_VERTICES { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, vertices)==72, "Check PLANT_PUSH_VERTICES offset"); } }
namespace { namespace check_PLANT_BLAS_STAGGER { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, stagger)==152, "Check PLANT_BLAS_STAGGER offset"); } }
namespace { namespace check_BLAS_LAST_SCENE { using lc_type=VkRt::Blas; static_assert(__builtin_offsetof(lc_type, last_scene)==240, "Check BLAS_LAST_SCENE offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const Model *const, VkRt::Blas>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_SKINNED_BLAS_LAST_SCENE { using lc_type=VkRt::SkinnedBlas; static_assert(__builtin_offsetof(lc_type, last_scene)==288, "Check SKINNED_BLAS_LAST_SCENE offset"); } }
namespace { namespace check_PLANT_BLAS_LAST_SCENE { using lc_type=VkRt::PlantBlas; static_assert(__builtin_offsetof(lc_type, last_scene)==160, "Check PLANT_BLAS_LAST_SCENE offset"); } }
namespace { namespace check_STATE_ALPHA_SKIPPED { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, alpha_skipped)==160, "Check STATE_ALPHA_SKIPPED offset"); } }
namespace { namespace check_SURFACE_TEXTURE { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, texture)==0, "Check SURFACE_TEXTURE offset"); } }
namespace { namespace check_SURFACE_ALPHA_TESTED { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, alpha_tested)==4, "Check SURFACE_ALPHA_TESTED offset"); } }
namespace { namespace check_MATERIAL_INDICES { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, indices)==0, "Check MATERIAL_INDICES offset"); } }
namespace { namespace check_MATERIAL_UVS { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, uvs)==8, "Check MATERIAL_UVS offset"); } }
namespace { namespace check_MATERIAL_TEXTURE { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, texture)==16, "Check MATERIAL_TEXTURE offset"); } }
namespace { namespace check_SURFACE_SCROLL { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, scroll)==8, "Check SURFACE_SCROLL offset"); } }
namespace { namespace check_MATERIAL_SCROLL { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, scroll)==20, "Check MATERIAL_SCROLL offset"); } }
namespace { namespace check_SURFACE_EMITTER { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, emitter)==13, "Check SURFACE_EMITTER offset"); } }
namespace { namespace check_SURFACE_WATERFALL { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, waterfall)==20, "Check SURFACE_WATERFALL offset"); } }
namespace { namespace check_SURFACE_GRASS { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, grass)==21, "Check SURFACE_GRASS offset"); } }
namespace { namespace check_MATERIAL_FLAGS { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, flags)==24, "Check MATERIAL_FLAGS offset"); } }
namespace { namespace check_MATERIAL_TINT_MASK { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, tint_mask)==28, "Check MATERIAL_TINT_MASK offset"); } }
namespace { namespace check_SURFACE_TINT_MASK { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, tint_mask)==36, "Check SURFACE_TINT_MASK offset"); } }
namespace { namespace check_SURFACE_EMISSION { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, emission)==16, "Check SURFACE_EMISSION offset"); } }
namespace { namespace check_MATERIAL_EMISSION { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, emission)==44, "Check MATERIAL_EMISSION offset"); } }
namespace { namespace check_SURFACE_TINT { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, tint)==24, "Check SURFACE_TINT offset"); } }
namespace { namespace check_MATERIAL_TINT { using lc_type=VkRt::Material; static_assert(__builtin_offsetof(lc_type, tint)==32, "Check MATERIAL_TINT offset"); } }
namespace { namespace check_SURFACE_DOUBLE_SIDED { using lc_type=VkRt::Surface; static_assert(__builtin_offsetof(lc_type, double_sided)==12, "Check SURFACE_DOUBLE_SIDED offset"); } }
namespace { namespace check_VK_ACCELERATION_STRUCTURE_INSTANCE_KHR_TRANSFORM { using lc_type=VkAccelerationStructureInstanceKHR; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check VK_ACCELERATION_STRUCTURE_INSTANCE_KHR_TRANSFORM offset"); } }
namespace { namespace check_VK_TRANSFORM_MATRIX_KHR_MATRIX { using lc_type=VkTransformMatrixKHR; static_assert(__builtin_offsetof(lc_type, matrix)==0, "Check VK_TRANSFORM_MATRIX_KHR_MATRIX offset"); } }
namespace { namespace check_PLANT_POSE_SCROLL { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, scroll)==112, "Check PLANT_POSE_SCROLL offset"); } }
namespace { namespace check_PLANT_POSE_TRANSFORM { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check PLANT_POSE_TRANSFORM offset"); } }
namespace { namespace check_PLANT_POSE_SCALE { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, scale)==64, "Check PLANT_POSE_SCALE offset"); } }
namespace { namespace check_PLANT_PUSH_SCALE { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, scale)==0, "Check PLANT_PUSH_SCALE offset"); } }
namespace { namespace check_PLANT_POSE_TRANSLATION { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, translation)==92, "Check PLANT_POSE_TRANSLATION offset"); } }
namespace { namespace check_PLANT_PUSH_TRANSLATION { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, translation)==32, "Check PLANT_PUSH_TRANSLATION offset"); } }
namespace { namespace check_PLANT_POSE_ROTATION { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, rotation)==76, "Check PLANT_POSE_ROTATION offset"); } }
namespace { namespace check_PLANT_PUSH_ROTATION { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, rotation)==16, "Check PLANT_PUSH_ROTATION offset"); } }
namespace { namespace check_PLANT_POSE_TIME { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, time)==104, "Check PLANT_POSE_TIME offset"); } }
namespace { namespace check_PLANT_POSE_SHAKE { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, shake)==108, "Check PLANT_POSE_SHAKE offset"); } }
namespace { namespace check_PLANT_PUSH_POSITIONS { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, positions)==48, "Check PLANT_PUSH_POSITIONS offset"); } }
namespace { namespace check_PLANT_PUSH_AUX { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, aux)==56, "Check PLANT_PUSH_AUX offset"); } }
namespace { namespace check_PLANT_PUSH_OUT_POSITIONS { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, out_positions)==64, "Check PLANT_PUSH_OUT_POSITIONS offset"); } }
namespace { namespace check_PLANT_POSE_WATERFALL { using lc_type=VkRt::PlantPose; static_assert(__builtin_offsetof(lc_type, waterfall)==116, "Check PLANT_POSE_WATERFALL offset"); } }
namespace { namespace check_PLANT_PUSH_WATERFALL { using lc_type=VkRt::PlantPush; static_assert(__builtin_offsetof(lc_type, waterfall)==76, "Check PLANT_PUSH_WATERFALL offset"); } }
namespace { namespace check_MODEL_MORPH_TRANSFORM_VEC { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, morph_transform_vec)==296, "Check MODEL_MORPH_TRANSFORM_VEC offset"); } }
namespace { namespace check_STATE_NRD_DISPATCHES { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, nrd_dispatches)==268, "Check STATE_NRD_DISPATCHES offset"); } }
namespace { namespace check_VK_PHYSICAL_DEVICE_LIMITS_MAX_PUSH_CONSTANTS_SIZE { using lc_type=VkPhysicalDeviceLimits; static_assert(__builtin_offsetof(lc_type, maxPushConstantsSize)==32, "Check VK_PHYSICAL_DEVICE_LIMITS_MAX_PUSH_CONSTANTS_SIZE offset"); } }
namespace { namespace check_STATE_GI_DRAWN { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, gi_drawn)==648, "Check STATE_GI_DRAWN offset"); } }
namespace { namespace check_DRAW_SCENE_TLAS { using lc_type=VkRt::DrawScene; static_assert(__builtin_offsetof(lc_type, tlas)==0, "Check DRAW_SCENE_TLAS offset"); } }
namespace { namespace check_VK_DESCRIPTOR_BUFFER_INFO_BUFFER { using lc_type=VkDescriptorBufferInfo; static_assert(__builtin_offsetof(lc_type, buffer)==0, "Check VK_DESCRIPTOR_BUFFER_INFO_BUFFER offset"); } }
namespace { namespace check_VK_DESCRIPTOR_BUFFER_INFO_OFFSET { using lc_type=VkDescriptorBufferInfo; static_assert(__builtin_offsetof(lc_type, offset)==8, "Check VK_DESCRIPTOR_BUFFER_INFO_OFFSET offset"); } }
namespace { namespace check_VK_DESCRIPTOR_BUFFER_INFO_RANGE { using lc_type=VkDescriptorBufferInfo; static_assert(__builtin_offsetof(lc_type, range)==16, "Check VK_DESCRIPTOR_BUFFER_INFO_RANGE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_BUFFER_INFO { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pBufferInfo)==48, "Check VK_WRITE_DESCRIPTOR_SET_P_BUFFER_INFO offset"); } }
namespace { namespace check_LIGHTING_PASS_GI { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi)==258, "Check LIGHTING_PASS_GI offset"); } }
namespace { namespace check_LIGHTING_PASS_SKY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sky)==276, "Check LIGHTING_PASS_SKY offset"); } }
namespace { namespace check_LIGHTING_PASS_PROBE_GRID_VERSION { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, probe_grid_version)==360, "Check LIGHTING_PASS_PROBE_GRID_VERSION offset"); } }
namespace { namespace check_LIGHTING_PASS_PROBE_GRID { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, probe_grid)==344, "Check LIGHTING_PASS_PROBE_GRID offset"); } }
namespace { namespace check_LIGHTING_PASS_PROBE_GRID_WORDS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, probe_grid_words)==352, "Check LIGHTING_PASS_PROBE_GRID_WORDS offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_CACHE_RESET { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_cache_reset)==312, "Check LIGHTING_PASS_GI_CACHE_RESET offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_S_TYPE { using lc_type=VkWriteDescriptorSetAccelerationStructureKHR; static_assert(__builtin_offsetof(lc_type, sType)==0, "Check VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_S_TYPE offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_ACCELERATION_STRUCTURE_COUNT { using lc_type=VkWriteDescriptorSetAccelerationStructureKHR; static_assert(__builtin_offsetof(lc_type, accelerationStructureCount)==16, "Check VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_ACCELERATION_STRUCTURE_COUNT offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_P_ACCELERATION_STRUCTURES { using lc_type=VkWriteDescriptorSetAccelerationStructureKHR; static_assert(__builtin_offsetof(lc_type, pAccelerationStructures)==24, "Check VK_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR_P_ACCELERATION_STRUCTURES offset"); } }
namespace { namespace check_VK_WRITE_DESCRIPTOR_SET_P_NEXT { using lc_type=VkWriteDescriptorSet; static_assert(__builtin_offsetof(lc_type, pNext)==8, "Check VK_WRITE_DESCRIPTOR_SET_P_NEXT offset"); } }
namespace { namespace check_GI_PUSH_INV_VIEW_PROJ { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, inv_view_proj)==0, "Check GI_PUSH_INV_VIEW_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_INV_VIEW_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, inv_view_proj)==36, "Check LIGHTING_PASS_INV_VIEW_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_CAMERA { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, camera)==168, "Check LIGHTING_PASS_CAMERA offset"); } }
namespace { namespace check_GI_PUSH_CAMERA { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, camera)==64, "Check GI_PUSH_CAMERA offset"); } }
namespace { namespace check_LIGHTING_PASS_BIAS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, bias)==220, "Check LIGHTING_PASS_BIAS offset"); } }
namespace { namespace check_LIGHTING_PASS_SUN { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sun)==188, "Check LIGHTING_PASS_SUN offset"); } }
namespace { namespace check_GI_PUSH_SUN { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, sun)==80, "Check GI_PUSH_SUN offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_LIGHTS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_lights)==376, "Check LIGHTING_PASS_GI_LIGHTS offset"); } }
namespace { namespace check_LIGHTING_PASS_SUN_COLOR { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sun_color)==300, "Check LIGHTING_PASS_SUN_COLOR offset"); } }
namespace { namespace check_GI_PUSH_SUN_COLOR { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, sun_color)==96, "Check GI_PUSH_SUN_COLOR offset"); } }
namespace { namespace check_LIGHTING_PASS_TIME { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, time)==224, "Check LIGHTING_PASS_TIME offset"); } }
namespace { namespace check_LIGHTING_PASS_WIDTH { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, width)==28, "Check LIGHTING_PASS_WIDTH offset"); } }
namespace { namespace check_GI_PUSH_INFO { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, info)==112, "Check GI_PUSH_INFO offset"); } }
namespace { namespace check_LIGHTING_PASS_HEIGHT { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, height)==32, "Check LIGHTING_PASS_HEIGHT offset"); } }
namespace { namespace check_LIGHTING_PASS_FRAME { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, frame)==216, "Check LIGHTING_PASS_FRAME offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_VOXEL { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_voxel)==316, "Check LIGHTING_PASS_GI_VOXEL offset"); } }
namespace { namespace check_GI_PUSH_PARAMS { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, params)==128, "Check GI_PUSH_PARAMS offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_EMISSION { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_emission)==320, "Check LIGHTING_PASS_GI_EMISSION offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SKY_LOD { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sky_lod)==324, "Check LIGHTING_PASS_GI_SKY_LOD offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SKY_SCALE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sky_scale)==328, "Check LIGHTING_PASS_GI_SKY_SCALE offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_DEBUG { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_debug)==296, "Check LIGHTING_PASS_GI_DEBUG offset"); } }
namespace { namespace check_GI_PUSH_DEBUG { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, debug)==144, "Check GI_PUSH_DEBUG offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd)==256, "Check LIGHTING_PASS_NRD offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_RR { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_rr)==280, "Check LIGHTING_PASS_GI_RR offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_STRENGTH { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_strength)==332, "Check LIGHTING_PASS_GI_STRENGTH offset"); } }
namespace { namespace check_GI_PUSH_LOOK { using lc_type=VkRt::GiPush; static_assert(__builtin_offsetof(lc_type, look)==160, "Check GI_PUSH_LOOK offset"); } }
namespace { namespace check_LIGHTING_PASS_AMBIENT_CONTRIB { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, ambient_contrib)==368, "Check LIGHTING_PASS_AMBIENT_CONTRIB offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_BOUNCE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_bounce)==336, "Check LIGHTING_PASS_GI_BOUNCE offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_RASTER_AMBIENT { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_raster_ambient)==340, "Check LIGHTING_PASS_GI_RASTER_AMBIENT offset"); } }
namespace { namespace check_LIGHTING_PASS_DENOISE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, denoise)==165, "Check LIGHTING_PASS_DENOISE offset"); } }
namespace { namespace check_LIGHTING_PASS_SUN_RAYS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, sun_rays)==204, "Check LIGHTING_PASS_SUN_RAYS offset"); } }
namespace { namespace check_LIGHTING_PASS_AO_RAYS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, ao_rays)==208, "Check LIGHTING_PASS_AO_RAYS offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_RAYS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_rays)==244, "Check LIGHTING_PASS_LIGHT_RAYS offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_COUNT { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_count)==240, "Check LIGHTING_PASS_LIGHT_COUNT offset"); } }
namespace { namespace check_NRD_PREPARE_PUSH_INV_VIEW_PROJ { using lc_type=VkRt::NrdPreparePush; static_assert(__builtin_offsetof(lc_type, inv_view_proj)==0, "Check NRD_PREPARE_PUSH_INV_VIEW_PROJ offset"); } }
namespace { namespace check_NRD_PREPARE_PUSH_CUR { using lc_type=VkRt::NrdPreparePush; static_assert(__builtin_offsetof(lc_type, cur)==64, "Check NRD_PREPARE_PUSH_CUR offset"); } }
namespace { namespace check_LIGHTING_PASS_VIEW_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, view_proj)==380, "Check LIGHTING_PASS_VIEW_PROJ offset"); } }
namespace { namespace check_NRD_PREPARE_PUSH_PREV { using lc_type=VkRt::NrdPreparePush; static_assert(__builtin_offsetof(lc_type, prev)==128, "Check NRD_PREPARE_PUSH_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_PREV_VIEW_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, prev_view_proj)==444, "Check LIGHTING_PASS_PREV_VIEW_PROJ offset"); } }
namespace { namespace check_FRAME_DENOISING_RANGE { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, denoising_range)==288, "Check FRAME_DENOISING_RANGE offset"); } }
namespace { namespace check_LIGHTING_PASS_CONE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, cone)==200, "Check LIGHTING_PASS_CONE offset"); } }
namespace { namespace check_NRD_PREPARE_PUSH_PARAMS { using lc_type=VkRt::NrdPreparePush; static_assert(__builtin_offsetof(lc_type, params)==192, "Check NRD_PREPARE_PUSH_PARAMS offset"); } }
namespace { namespace check_NRD_PREPARE_PUSH_INFO { using lc_type=VkRt::NrdPreparePush; static_assert(__builtin_offsetof(lc_type, info)==208, "Check NRD_PREPARE_PUSH_INFO offset"); } }
namespace { namespace check_FRAME_WIDTH { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, width)==0, "Check FRAME_WIDTH offset"); } }
namespace { namespace check_FRAME_HEIGHT { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, height)==4, "Check FRAME_HEIGHT offset"); } }
namespace { namespace check_FRAME_VIEW { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, view)==8, "Check FRAME_VIEW offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_VIEW { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_view)==508, "Check LIGHTING_PASS_NRD_VIEW offset"); } }
namespace { namespace check_FRAME_PROJ { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, proj)==72, "Check FRAME_PROJ offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_PROJ { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_proj)==572, "Check LIGHTING_PASS_NRD_PROJ offset"); } }
namespace { namespace check_FRAME_VIEW_PREV { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, view_prev)==136, "Check FRAME_VIEW_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_VIEW_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_view_prev)==636, "Check LIGHTING_PASS_NRD_VIEW_PREV offset"); } }
namespace { namespace check_FRAME_PROJ_PREV { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, proj_prev)==200, "Check FRAME_PROJ_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_PROJ_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_proj_prev)==700, "Check LIGHTING_PASS_NRD_PROJ_PREV offset"); } }
namespace { namespace check_FRAME_SUN { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, sun)==264, "Check FRAME_SUN offset"); } }
namespace { namespace check_LIGHTING_PASS_AO_RANGE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, ao_range)==212, "Check LIGHTING_PASS_AO_RANGE offset"); } }
namespace { namespace check_FRAME_AO_RANGE { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, ao_range)==276, "Check FRAME_AO_RANGE offset"); } }
namespace { namespace check_FRAME_SUN_SHADOW { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, sun_shadow)==280, "Check FRAME_SUN_SHADOW offset"); } }
namespace { namespace check_FRAME_AO { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, ao)==281, "Check FRAME_AO offset"); } }
namespace { namespace check_FRAME_LIGHTS { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, lights)==282, "Check FRAME_LIGHTS offset"); } }
namespace { namespace check_FRAME_GI { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, gi)==283, "Check FRAME_GI offset"); } }
namespace { namespace check_FRAME_GI_SH0_IN { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, gi_sh0_in)==296, "Check FRAME_GI_SH0_IN offset"); } }
namespace { namespace check_FRAME_GI_SH1_IN { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, gi_sh1_in)==304, "Check FRAME_GI_SH1_IN offset"); } }
namespace { namespace check_FRAME_GI_SH0_OUT { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, gi_sh0_out)==312, "Check FRAME_GI_SH0_OUT offset"); } }
namespace { namespace check_FRAME_GI_SH1_OUT { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, gi_sh1_out)==320, "Check FRAME_GI_SH1_OUT offset"); } }
namespace { namespace check_LIGHTING_PASS_NRD_RESET { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, nrd_reset)==257, "Check LIGHTING_PASS_NRD_RESET offset"); } }
namespace { namespace check_FRAME_RESET { using lc_type=VkNrd::Frame; static_assert(__builtin_offsetof(lc_type, reset)==284, "Check FRAME_RESET offset"); } }
namespace { namespace check_LIGHTING_PASS_DEPTH { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, depth)==0, "Check LIGHTING_PASS_DEPTH offset"); } }
namespace { namespace check_LIGHTING_PASS_RAW { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, raw)==4, "Check LIGHTING_PASS_RAW offset"); } }
namespace { namespace check_LIGHTING_PASS_RAW_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, raw_prev)==8, "Check LIGHTING_PASS_RAW_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_HISTORY_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, history_prev)==12, "Check LIGHTING_PASS_HISTORY_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_HISTORY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, history)==16, "Check LIGHTING_PASS_HISTORY offset"); } }
namespace { namespace check_LIGHTING_PASS_MASK { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, mask)==20, "Check LIGHTING_PASS_MASK offset"); } }
namespace { namespace check_LIGHTING_PASS_EXTRA { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, extra)==24, "Check LIGHTING_PASS_EXTRA offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_RAW { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_raw)==260, "Check LIGHTING_PASS_GI_RAW offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_DIR { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_dir)==264, "Check LIGHTING_PASS_GI_DIR offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH0 { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh0)==268, "Check LIGHTING_PASS_GI_SH0 offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH1 { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh1)==272, "Check LIGHTING_PASS_GI_SH1 offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH0_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh0_prev)==284, "Check LIGHTING_PASS_GI_SH0_PREV offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_SH1_PREV { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_sh1_prev)==288, "Check LIGHTING_PASS_GI_SH1_PREV offset"); } }
namespace { namespace check_STATE_NEXT_TLAS { using lc_type=VkRt::State; static_assert(__builtin_offsetof(lc_type, next_tlas)==2600, "Check STATE_NEXT_TLAS offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHTS { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, lights)==232, "Check LIGHTING_PASS_LIGHTS offset"); } }
namespace { namespace check_DRAW_SCENE_MATERIALS { using lc_type=VkRt::DrawScene; static_assert(__builtin_offsetof(lc_type, materials)==8, "Check DRAW_SCENE_MATERIALS offset"); } }
namespace { namespace check_DRAW_SCENE_TEXTURES { using lc_type=VkRt::DrawScene; static_assert(__builtin_offsetof(lc_type, textures)==16, "Check DRAW_SCENE_TEXTURES offset"); } }
namespace { namespace check_SHADOW_PUSH_INV_VIEW_PROJ { using lc_type=VkRt::ShadowPush; static_assert(__builtin_offsetof(lc_type, inv_view_proj)==0, "Check SHADOW_PUSH_INV_VIEW_PROJ offset"); } }
namespace { namespace check_SHADOW_PUSH_SUN { using lc_type=VkRt::ShadowPush; static_assert(__builtin_offsetof(lc_type, sun)==64, "Check SHADOW_PUSH_SUN offset"); } }
namespace { namespace check_SHADOW_PUSH_INFO { using lc_type=VkRt::ShadowPush; static_assert(__builtin_offsetof(lc_type, info)==80, "Check SHADOW_PUSH_INFO offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_CULL { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_cull)==372, "Check LIGHTING_PASS_LIGHT_CULL offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_CLEARANCE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_clearance)==252, "Check LIGHTING_PASS_LIGHT_CLEARANCE offset"); } }
namespace { namespace check_SHADOW_PUSH_CAMERA { using lc_type=VkRt::ShadowPush; static_assert(__builtin_offsetof(lc_type, camera)==96, "Check SHADOW_PUSH_CAMERA offset"); } }
namespace { namespace check_SHADOW_PUSH_AO { using lc_type=VkRt::ShadowPush; static_assert(__builtin_offsetof(lc_type, ao)==112, "Check SHADOW_PUSH_AO offset"); } }
namespace { namespace check_LIGHTING_PASS_LIGHT_SIZE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, light_size)==248, "Check LIGHTING_PASS_LIGHT_SIZE offset"); } }
namespace { namespace check_DENOISE_PUSH_REPROJECTION { using lc_type=VkRt::DenoisePush; static_assert(__builtin_offsetof(lc_type, reprojection)==0, "Check DENOISE_PUSH_REPROJECTION offset"); } }
namespace { namespace check_LIGHTING_PASS_REPROJECTION { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, reprojection)==100, "Check LIGHTING_PASS_REPROJECTION offset"); } }
namespace { namespace check_DENOISE_PUSH_INFO { using lc_type=VkRt::DenoisePush; static_assert(__builtin_offsetof(lc_type, info)==64, "Check DENOISE_PUSH_INFO offset"); } }
namespace { namespace check_LIGHTING_PASS_GI_HISTORY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, gi_history)==292, "Check LIGHTING_PASS_GI_HISTORY offset"); } }
namespace { namespace check_LIGHTING_PASS_HAS_HISTORY { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, has_history)==164, "Check LIGHTING_PASS_HAS_HISTORY offset"); } }
namespace { namespace check_DENOISE_PUSH_PARAMS { using lc_type=VkRt::DenoisePush; static_assert(__builtin_offsetof(lc_type, params)==80, "Check DENOISE_PUSH_PARAMS offset"); } }
namespace { namespace check_LIGHTING_PASS_NEAR_PLANE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, near_plane)==180, "Check LIGHTING_PASS_NEAR_PLANE offset"); } }
namespace { namespace check_LIGHTING_PASS_PIXEL_ANGLE { using lc_type=VkRt::LightingPass; static_assert(__builtin_offsetof(lc_type, pixel_angle)==184, "Check LIGHTING_PASS_PIXEL_ANGLE offset"); } }
namespace { namespace check_DENOISE_PUSH_EXTRA { using lc_type=VkRt::DenoisePush; static_assert(__builtin_offsetof(lc_type, extra)==96, "Check DENOISE_PUSH_EXTRA offset"); } }
static_assert(
    sizeof(VkRt::Blas)==248 &&
    __builtin_offsetof(VkRt::Blas,path)==0 &&
    sizeof(decltype(VkRt::Blas::path))==32 &&
    __builtin_offsetof(VkRt::Blas,compact_query)==220 &&
    sizeof(decltype(VkRt::Blas::compact_query))==4, "Check blas defaults");
static_assert(
    sizeof(VkRt::Blas)==248 &&
    __builtin_offsetof(VkRt::Blas,path)==0 &&
    std::is_same<decltype(VkRt::Blas::path),std::string>::value, "Check VkRt::Blas destruction");
static_assert(
    sizeof(VkRt::SkinnedBlas)==296 &&
    __builtin_offsetof(VkRt::SkinnedBlas,path)==0 &&
    sizeof(decltype(VkRt::SkinnedBlas::path))==32, "Check skinned_blas defaults");
static_assert(
    sizeof(VkRt::SkinnedBlas)==296 &&
    __builtin_offsetof(VkRt::SkinnedBlas,path)==0 &&
    std::is_same<decltype(VkRt::SkinnedBlas::path),std::string>::value, "Check VkRt::SkinnedBlas destruction");
static_assert(sizeof(VkRt::PlantBlas)==168, "Check plant_blas defaults");
static_assert(
    sizeof(vkgl::ImageInfo)==48 &&
    __builtin_offsetof(vkgl::ImageInfo,samples)==40 &&
    sizeof(decltype(vkgl::ImageInfo::samples))==4, "Check image_info defaults");
static_assert(sizeof(VkRt::Surface)==40 && __builtin_offsetof(VkRt::Surface,tint)==24 && sizeof(decltype(VkRt::Surface::tint))==12, "Check surface defaults");
static_assert(
    sizeof(VkNrd::Frame)==328 &&
    __builtin_offsetof(VkNrd::Frame,ao_range)==276 &&
    sizeof(decltype(VkNrd::Frame::ao_range))==4 &&
    __builtin_offsetof(VkNrd::Frame,denoising_range)==288 &&
    sizeof(decltype(VkNrd::Frame::denoising_range))==4, "Check frame defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<VkAccelerationStructureBuildGeometryInfoKHR>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkAccelerationStructureBuildRangeInfoKHR>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkAccelerationStructureGeometryKHR>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkAccelerationStructureInstanceKHR>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkRt::Blas *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkRt::Material>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkRt::Skin>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkRt::State::FreeSlot>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<VkRt::State::PlantWork>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<const Model *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<const VkAccelerationStructureBuildRangeInfoKHR *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<const bool *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::unordered_map<unsigned long, unsigned long>) == 56, "container ABI");
static_assert(sizeof(std::vector<VkAccelerationStructureInstanceKHR>) == 24, "container ABI");
static_assert(sizeof(std::vector<VkRt::Blas *>) == 24, "container ABI");
static_assert(sizeof(std::vector<const Model *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(VkAccelerationStructureBuildGeometryInfoKHR)==80, "Rust element width");
static_assert(sizeof(VkAccelerationStructureBuildRangeInfoKHR)==16, "Rust element width");
static_assert(sizeof(VkAccelerationStructureGeometryKHR)==96, "Rust element width");
static_assert(sizeof(VkAccelerationStructureInstanceKHR)==64, "Rust element width");
static_assert(sizeof(VkRt::Blas *) == 8, "Element size for VkRt::Blas *");
static_assert(sizeof(VkRt::Material)==48, "Rust element width");
static_assert(sizeof(VkRt::Skin)==24, "Rust element width");
static_assert(sizeof(VkRt::State::FreeSlot)==16, "Rust element width");
static_assert(sizeof(VkRt::State::PlantWork)==96, "Rust element width");
static_assert(sizeof(const Model *) == 8, "Element size for const Model *");
static_assert(sizeof(const VkAccelerationStructureBuildRangeInfoKHR *) == 8, "Element size for const VkAccelerationStructureBuildRangeInfoKHR *");
static_assert(sizeof(const bool *) == 8, "Element size for const bool *");
static_assert(sizeof(int) == 4, "Element size for int");

#include "tree_node.h"
static_assert(sizeof(VkRt::PlantBlas)==168 && sizeof(lc::TreeLayout<std::map<const void *, VkRt::PlantBlas>>::Node)==208 && __builtin_offsetof(lc::TreeLayout<std::map<const void *, VkRt::PlantBlas>>::Value, second)==8, "Renderer cache node");
static_assert(sizeof(VkRt::SkinnedBlas)==296 && sizeof(lc::TreeLayout<std::map<std::pair<const void *, const Model *>, VkRt::SkinnedBlas>>::Node)==344 && __builtin_offsetof(lc::TreeLayout<std::map<std::pair<const void *, const Model *>, VkRt::SkinnedBlas>>::Value, second)==16, "Renderer cache node");

#include "hash_node.h"
static_assert(sizeof(VkRt::State::TextureSlotInfo)==48 && sizeof(lc::HashLayout<std::unordered_map<unsigned int, VkRt::State::TextureSlotInfo>>::Node)==64 && __builtin_offsetof(lc::HashLayout<std::unordered_map<unsigned int, VkRt::State::TextureSlotInfo>>::Value, second)==8, "Renderer cache node");
static_assert(sizeof(VkRt::Blas)==248 && sizeof(lc::HashLayout<std::unordered_map<const Model *, VkRt::Blas>>::Node)==264 && __builtin_offsetof(lc::HashLayout<std::unordered_map<const Model *, VkRt::Blas>>::Value, second)==8, "Renderer cache node");
static_assert(sizeof(lc::HashLayout<std::unordered_map<unsigned long, unsigned long>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<unsigned long, unsigned long>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<unsigned long, unsigned long>>::Value,second)==8, "Rust Hash node");
static_assert(sizeof(VkDescriptorSetLayout_T **)==8,"braced range stride");
static_assert(sizeof(VkPipelineLayout_T **)==8,"braced range stride");
static_assert(sizeof(VkPipeline_T **)==8,"braced range stride");
static_assert(sizeof(std::initializer_list<VkDescriptorSetLayout_T **>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::initializer_list<VkPipelineLayout_T **>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::initializer_list<VkPipeline_T **>)==2*sizeof(void*),"braced range layout");

static_assert(std::is_trivially_default_constructible<VkDescriptorImageInfo>::value, "Rust static storage lifetime");

static_assert(sizeof(VkAccelerationStructureBuildGeometryInfoKHR) == 80 && std::is_trivially_copyable<VkAccelerationStructureBuildGeometryInfoKHR>::value, "Rust value assignment");
static_assert(sizeof(VkAccelerationStructureBuildRangeInfoKHR) == 16 && std::is_trivially_copyable<VkAccelerationStructureBuildRangeInfoKHR>::value, "Rust value assignment");
static_assert(sizeof(VkAccelerationStructureGeometryKHR) == 96 && std::is_trivially_copyable<VkAccelerationStructureGeometryKHR>::value, "Rust value assignment");
static_assert(sizeof(VkDescriptorImageInfo) == 24 && std::is_trivially_copyable<VkDescriptorImageInfo>::value, "Rust value assignment");
static_assert(sizeof(VkRt::Buffer) == 40 && std::is_trivially_copyable<VkRt::Buffer>::value, "Rust value assignment");
static_assert(sizeof(VkRt::DrawScene) == 24 && std::is_trivially_copyable<VkRt::DrawScene>::value, "Rust value assignment");
static_assert(sizeof(VkRt::PlantPush) == 80 && std::is_trivially_copyable<VkRt::PlantPush>::value, "Rust value assignment");
static_assert(sizeof(VkRt::State::FreeSlot) == 16 && std::is_trivially_copyable<VkRt::State::FreeSlot>::value, "Rust value assignment");
static_assert(sizeof(VkRt::State::TextureSlotInfo) == 48 && std::is_trivially_copyable<VkRt::State::TextureSlotInfo>::value, "Rust value assignment");

static_assert(sizeof(VkRt::DrawScene) == 24, "Rust construction layout");
static_assert(sizeof(VkRt::Buffer) == 40, "Rust construction layout");
static_assert(sizeof(VkRt::State::TextureSlotInfo) == 48, "Rust construction layout");

static_assert(sizeof(vkgl::ImageInfo)==48, "Rust fixed array layout");
