#include <algorithm>

// Geometry adapters for Overgrowth (David Rosen, Wolfire Games LLC, Apache-2.0).
// Each vector crosses the boundary as three floats. Use local output buffers
// because a caller can pass one of its input vectors as an output.
using PointIn = const float *;
extern "C" {
int lich_distance_point_line(PointIn, PointIn, PointIn, float *, float *);
int lich_sphere_line(PointIn, PointIn, PointIn, float, float *);
int lich_in_triangle(PointIn, PointIn, PointIn, PointIn, PointIn);
void lich_barycentric(PointIn, PointIn, PointIn, PointIn, PointIn, float *);
int lich_line_facet(PointIn, PointIn, PointIn, PointIn, PointIn, PointIn, bool, float *);
int lich_line_box(PointIn, PointIn, PointIn, PointIn, float *);
int lich_plane_box(PointIn, float, PointIn);
int lich_tri_box(PointIn, PointIn, PointIn, PointIn, PointIn);
int lich_coplanar_triangles(PointIn, PointIn, PointIn, PointIn, PointIn, PointIn, PointIn);
int lich_triangles(PointIn, PointIn, PointIn, PointIn, PointIn, PointIn, bool);
int lich_triangle_segment(PointIn, PointIn, PointIn, PointIn, PointIn, PointIn, int *, float *, float *);
int lich_point_in_triangle_xz(PointIn, PointIn, PointIn, PointIn);
int lich_lines_xz(PointIn, PointIn, PointIn, PointIn);
int lich_line_square_xz(PointIn, PointIn, PointIn, PointIn);
int lich_triangle_square_xz(PointIn, PointIn, PointIn, PointIn, PointIn);
}

bool DistancePointLine(const vec3 &point, const vec3 &start, const vec3 &end, float *distance, vec3 *intersection) {
    vec3 result;
    float dist = 0;
    bool inside = lich_distance_point_line(point.entries, start.entries, end.entries, &dist, result.entries);
    *intersection = result;
    *distance = dist;
    return inside;
}

bool sphere_line_intersection(const vec3 &a, const vec3 &b, const vec3 &center, const float &radius, vec3 *out) {
    vec3 result;
    bool hit = lich_sphere_line(a.entries, b.entries, center.entries, radius, out ? result.entries : nullptr);
    if (hit && out) *out = result;
    return hit;
}

bool inTriangle(const vec3 &p, const vec3 &n, const vec3 &a, const vec3 &b, const vec3 &c) {
    return lich_in_triangle(p.entries, n.entries, a.entries, b.entries, c.entries);
}

vec3 barycentric(const vec3 &p, const vec3 &n, const vec3 &a, const vec3 &b, const vec3 &c) {
    vec3 result;
    lich_barycentric(p.entries, n.entries, a.entries, b.entries, c.entries, result.entries);
    return result;
}

static int facet(const vec3 &start, const vec3 &end, const vec3 &a, const vec3 &b, const vec3 &c,
                 vec3 *out, PointIn normal, bool cull) {
    vec3 result;
    int status = lich_line_facet(start.entries, end.entries, a.entries, b.entries, c.entries, normal, cull, result.entries);
    if (status >= 0) *out = result;
    return status == 1;
}

int LineFacet(const vec3 &s, const vec3 &e, const vec3 &a, const vec3 &b, const vec3 &c, vec3 *p, const vec3 &n) {
    return facet(s, e, a, b, c, p, n.entries, false);
}

int LineFacetNoBackface(const vec3 &s, const vec3 &e, const vec3 &a, const vec3 &b, const vec3 &c, vec3 *p, const vec3 &n) {
    return facet(s, e, a, b, c, p, n.entries, true);
}

int LineFacet(const vec3 &s, const vec3 &e, const vec3 &a, const vec3 &b, const vec3 &c, vec3 *p) {
    return facet(s, e, a, b, c, p, nullptr, false);
}

bool lineBox(const vec3 &start, const vec3 &end, const vec3 &low, const vec3 &high, float *time) {
    float t = 0;
    bool hit = lich_line_box(start.entries, end.entries, low.entries, high.entries, &t);
    if (hit && time) *time = t;
    return hit;
}

int planeBoxOverlap(float normal[3], float d, float half[3]) {
    return lich_plane_box(normal, d, half);
}

bool triBoxOverlap(const vec3 &low, const vec3 &high, const vec3 &a, const vec3 &b, const vec3 &c) {
    return lich_tri_box(low.entries, high.entries, a.entries, b.entries, c.entries);
}

int coplanar_tri_tri_OG(float n[3], float a[3], float b[3], float c[3], float d[3], float e[3], float f[3]) {
    return lich_coplanar_triangles(n, a, b, c, d, e, f);
}

int tri_tri_intersect(float a[3], float b[3], float c[3], float d[3], float e[3], float f[3]) {
    return lich_triangles(a, b, c, d, e, f, false);
}

int NoDivTriTriIsect(float a[3], float b[3], float c[3], float d[3], float e[3], float f[3]) {
    return lich_triangles(a, b, c, d, e, f, true);
}

int tri_tri_intersect_with_isectline(float a[3], float b[3], float c[3], float d[3], float e[3], float f[3],
                                     int *coplanar, float *start, float *end) {
    vec3 first, last;
    int flag = -1;
    bool hit = lich_triangle_segment(a, b, c, d, e, f, &flag, first.entries, last.entries);
    if (flag >= 0) *coplanar = flag;
    if (hit && flag == 0) {
        std::copy_n(first.entries, 3, start);
        std::copy_n(last.entries, 3, end);
    }
    return hit;
}

bool PointInTriangle(vec3 &point, vec3 *tri[3]) {
    return lich_point_in_triangle_xz(point.entries, tri[0]->entries, tri[1]->entries, tri[2]->entries);
}

bool LineIntersection2D(const vec3 &a, const vec3 &b, const vec3 &c, const vec3 &d) {
    return lich_lines_xz(a.entries, b.entries, c.entries, d.entries);
}

bool LineSquareIntersection2D(vec3 &low, vec3 &high, vec3 &start, vec3 &end) {
    return lich_line_square_xz(low.entries, high.entries, start.entries, end.entries);
}

bool TriangleSquareIntersection2D(vec3 &low, vec3 &high, vec3 *tri[3]) {
    return lich_triangle_square_xz(low.entries, high.entries, tri[0]->entries, tri[1]->entries, tri[2]->entries);
}
