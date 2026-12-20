namespace {
template <class T> struct DetailSpan {
    const T* data;
    size_t count;
};
struct DetailGeometry {
    DetailSpan<float> positions, normals, uv, uv2;
    DetailSpan<unsigned> faces;
};
DetailGeometry GeometryOf(const Model& m) {
    return {{m.vertices.data(), m.vertices.size() / 3},
            {m.normals.data(), m.normals.size() / 3},
            {m.tex_coords.data(), m.tex_coords.size() / 2},
            {m.tex_coords2.data(), m.tex_coords2.size() / 2},
            {m.faces.data(), m.faces.size() / 3}};
}
struct LichTriangle {
    vec3 positions[3], normals[3];
    vec2 uv[3], uv2[3];
};
struct DetailSettings {
    TriInt cell;
    vec3 origin, center;
    float density, jitter, conform, scale[2], embed[2];
    bool reduced;
};
struct DetailPatch {
    DetailSpan<int> indices;
    DetailSpan<float> area;
    DetailSpan<vec3> positions, normals;
    DetailSpan<vec2> uv;
};
struct DetailView {
    TriInt cell;
    int bounds[6], radius;
    float distance, cull;
};
static_assert(sizeof(TriInt) == 12 && sizeof(mat4) == 64 && sizeof(DetailInstance) == 16);
static_assert(sizeof(LichTriangle) == 120 && sizeof(DetailSettings) == 68 && sizeof(DetailView) == 48);
static_assert(sizeof(BatchVertex) == 64 && offsetof(BatchVertex, tu) == 48);
extern "C" {
float lich_detail_batch(const DetailGeometry&, const float*, size_t, const float*, size_t, BatchVertex*);
void lich_detail_tile(const vec3&, TriInt&);
void lich_detail_areas(const DetailGeometry&, const mat4&, float*);
void lich_detail_patches(const DetailGeometry&, const mat4&, int*, void*,
                         void (*)(void*, const int*, int, const LichTriangle&));
void lich_detail_instances(const DetailSettings&, const DetailPatch&, void*, float (*)(void*, float, float),
                           void (*)(void*, const DetailInstance&, const float*, const vec3&));
void lich_detail_sphere(const mat4*, size_t, vec3&, float&);
void lich_detail_view(const vec3&, float, float, float, const int*, DetailView&);
bool lich_detail_expire(const DetailView&, const TriInt&, float, float);
int lich_detail_range(const DetailView&, const vec3&, const vec3&, float);
}
} // namespace
