// Temporal render state. The C++ texture handles and clock never cross the ABI.
enum Resolver { kResolverNone, kResolverTAA, kResolverDLSS, kResolverFSR };
static_assert(kOff == 0 && kTAA == 1 && kDLAA == 2 && kDLSSUltraPerformance == 6 && kFSRNative == 7 &&
              kFSRUltraPerformance == 11);

struct TemporalHistory {
    uint64_t frame = 0;
    int width = 0, height = 0, out_width = 0, out_height = 0;
    int phases = 8, current = 0, resolver = kResolverNone;
    bool in_scene = false, pending = false, have_prev = false, history_valid = false, opaque_drawn = false;
    vec2 jitter;
    mat4 view_proj, prev_view_proj, view, proj;
    vec3 prev_cam_pos, prev_cam_dir;
    float camera_near = 0.1f, fov_vertical = 1.0f, frame_ms = 16.7f;
};

struct State : TemporalHistory {
    TextureRef history[2], motion, output, opaque, reactive;
    std::chrono::steady_clock::time_point last_scene;
};
State s;

struct TemporalSetup {
    float clip_jitter[2], lod_bias;
    bool resize, release_output;
};
struct TemporalResolve {
    mat4 reprojection;
    int write, read, requested, quality;
    float taa_history;
    bool reset;
};
struct TemporalPost {
    int source_width, source_height, resolver;
    float sharpness;
    bool resize;
};
static_assert(sizeof(TemporalHistory) == 344 && offsetof(TemporalHistory, view_proj) == 52 &&
              offsetof(TemporalHistory, frame_ms) == 340);
static_assert(sizeof(TemporalSetup) == 16 && sizeof(TemporalResolve) == 88 && sizeof(TemporalPost) == 20);
extern "C" {
int lich_temporal_resolver(int);
float lich_temporal_scale(int, float);
void lich_temporal_reset(TemporalHistory&);
bool lich_temporal_prepare(TemporalHistory&, bool, bool, const int*, float, TemporalSetup&);
void lich_temporal_begin(TemporalHistory&, const mat4&, const mat4&, float, float);
bool lich_temporal_end(TemporalHistory&);
bool lich_temporal_take(TemporalHistory&, int, bool, TemporalResolve&);
void lich_temporal_vectors(const TemporalHistory&, float, float, float&, float&, float&, float&);
void lich_temporal_ray_view(const TemporalHistory&, float*, float*);
void lich_temporal_post(const TemporalHistory&, bool, bool, float, int, int, TemporalPost&);
void lich_temporal_commit(TemporalHistory&, const TemporalPost&);
}
