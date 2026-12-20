"""Expose an immutable Detour tile view to the Rust navigation port."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/AI/navmesh.cpp"
_EXPECTED = "fa7550edfe083733d20e2952a270f83b47f61ff1fb618de587ca44f9d805ffe4"

_BRIDGE = """\
#include <DetourNode.h>
#include <cstddef>
namespace {
static_assert(sizeof(dtPolyRef) == 4 && sizeof(dtStatus) == 4 &&
              DT_SUCCESS == (1u << 30) && DT_PARTIAL_RESULT == (1u << 6) &&
              DT_VERTS_PER_POLYGON == 6 && DT_NULL_LINK == 0xffffffffu,
              "Detour ABI changed");
constexpr int kLichMaxPolys = 256;
struct LichPath {
    float points[kLichMaxPolys][3];
    unsigned char flags[kLichMaxPolys];
    int count, flag_count;
};
struct LichPerimeter {
    float center[3], half_extent[3], points[64][3];
    int count;
};

struct NavContext {
    dtNavMeshQuery *query;
    const dtNavMesh *mesh;
    dtQueryFilter filter;
    NavContext(TileMesh &tiles, unsigned short include_flags = SAMPLE_POLYFLAGS_ALL,
               unsigned short exclude_flags = 0)
        : query(tiles.getNavMeshQuery()), mesh(tiles.getNavMesh()) {
        filter.setIncludeFlags(include_flags);
        filter.setExcludeFlags(exclude_flags);
    }
};

""" + Path(__file__).with_name("navigation_detour.inc").read_text() + """\

extern "C" {
int lich_nav_path(const LichGraph *, const float *, const float *, LichPath *);
void lich_nav_cast(const LichGraph *, const float *, const float *, int, float *);
int lich_nav_point(const LichGraph *, const float *, float *);
void lich_nav_perimeter(const LichGraph *, const float *, const float *, const float *, LichPerimeter *);
}

vec3 NavVector(const float *p) { return vec3(p[0], p[1], p[2]); }
}

NavPath NavMesh::FindPath(const vec3& start, const vec3& end, uint16_t include_filter, uint16_t exclude_filter) {
    NavContext context(sample_tile_mesh_, include_filter, exclude_filter);
    auto api=LichGraphView(&context);
    LichPath result{};
    NavPath path;
    path.success = lich_nav_path(loaded_ ? &api : nullptr, start.entries, end.entries, &result);
    path.waypoints.reserve(result.count);
    for (int i = 0; i < result.count; ++i) path.waypoints.push_back(NavVector(result.points[i]));
    path.flags.assign(result.flags, result.flags + result.flag_count);
    return path;
}

vec3 NavMesh::RayCast(const vec3& start, const vec3& end) {
    return RayCastSlide(start, end, 0);
}

vec3 NavMesh::RayCastSlide(const vec3& start, const vec3& end, int depth) {
    NavContext context(sample_tile_mesh_);
    auto api=LichGraphView(&context);
    vec3 result;
    lich_nav_cast(loaded_ ? &api : nullptr, start.entries, end.entries, depth, result.entries);
    return result;
}

NavPoint NavMesh::GetNavPoint(const vec3& point) {
    NavContext context(sample_tile_mesh_);
    auto api=LichGraphView(&context);
    vec3 result;
    bool valid = lich_nav_point(loaded_ ? &api : nullptr, point.entries, result.entries);
    return NavPoint(result, valid);
}

"""

_PERIMETER = """\
std::vector<vec3> NavMesh::ReachablePerimeter(const vec3& origin, const vec3& area_min, const vec3& area_max,
                                              vec3& center, vec3& half_extent) {
    NavContext context(sample_tile_mesh_, 0xffff);
    auto api=LichGraphView(&context);
    LichPerimeter result{};
    lich_nav_perimeter(loaded_ && context.mesh ? &api : nullptr, origin.entries, area_min.entries,
                       area_max.entries, &result);
    center = NavVector(result.center);
    half_extent = NavVector(result.half_extent);
    std::vector<vec3> points;
    points.reserve(result.count);
    for (int i = 0; i < result.count; ++i) points.push_back(NavVector(result.points[i]));
    return points;
}

"""


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust navigation port before updating its digest.")
    queries = source.index("NavPath NavMesh::FindPath(")
    accessors = source.index("const rcMeshLoaderObj* NavMesh::getCollisionMesh()", queries)
    perimeter = source.index("std::vector<vec3> NavMesh::ReachablePerimeter(", accessors)
    rest = source.index("const rcPolyMesh* NavMesh::getPolyMesh()", perimeter)
    return source[:queries] + _BRIDGE + source[accessors:perimeter] + _PERIMETER + source[rest:]
