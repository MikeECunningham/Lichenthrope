// SPDX-License-Identifier: Apache-2.0
// Copy back only on success. Native callers may omit or alias output vectors.
static_assert(Box::NUM_FACES == 6 && Box::NUM_POINTS == 8, "geometry index table changed");
using GeometryInput = const float*;
extern "C" {
void lich_geometry_axis(int, int, float*);
void lich_geometry_point(GeometryInput, GeometryInput, int, bool, float*);
int lich_geometry_nearest(GeometryInput, GeometryInput, GeometryInput, float*);
int lich_geometry_hit_face(GeometryInput);
int lich_geometry_in_face(GeometryInput, GeometryInput, GeometryInput, int, float);
int lich_geometry_box_line(GeometryInput, GeometryInput, GeometryInput, GeometryInput, float*, float*);
float lich_geometry_box_face(GeometryInput, GeometryInput, GeometryInput, GeometryInput, int, float*, float*);
int lich_geometry_equal(GeometryInput, GeometryInput, GeometryInput, GeometryInput);
int lich_geometry_lines(GeometryInput, GeometryInput, GeometryInput, GeometryInput, float*, float*);
float lich_geometry_ray_plane(GeometryInput, GeometryInput, GeometryInput, GeometryInput);
int lich_geometry_ray_line(GeometryInput, GeometryInput, GeometryInput, GeometryInput, float*);
float lich_geometry_angle(GeometryInput, GeometryInput);
}

static vec3 FaceAxis(int index, int axis) {
    LOG_ASSERT(index >= 0 && index < Box::NUM_FACES);
    vec3 out;
    lich_geometry_axis(index, axis, out.entries);
    return out;
}
vec3 Box::GetPlaneNormal(int index) { return FaceAxis(index, 0); }
vec3 Box::GetPlaneTangent(int index) { return FaceAxis(index, 1); }
vec3 Box::GetPlaneBitangent(int index) { return FaceAxis(index, 2); }
vec3 Box::GetPlanePoint(int index) const {
    LOG_ASSERT(index >= 0 && index < NUM_FACES);
    vec3 out;
    lich_geometry_point(center.entries, dims.entries, index, true, out.entries);
    return out;
}
vec3 Box::GetPoint(int index) const {
    LOG_ASSERT(index >= 0 && index < NUM_POINTS);
    vec3 out;
    lich_geometry_point(center.entries, dims.entries, index, false, out.entries);
    return out;
}
int Box::lineCheck(const vec3& start, const vec3& end, vec3* point, vec3* normal) {
    vec3 p, n;
    const int hit = lich_geometry_box_line(center.entries, dims.entries, start.entries, end.entries, p.entries, n.entries);
    if (hit == 1) {
        if (point) *point = p;
        if (normal) *normal = n;
    }
    return hit;
}
int Box::GetNearestPointIndex(const vec3& point, float& dist) const {
    float d;
    const int index = lich_geometry_nearest(center.entries, dims.entries, point.entries, &d);
    dist = d;
    return index;
}
int Box::GetHitFaceIndex(const vec3& normal, const vec3&) const {
    return lich_geometry_hit_face(normal.entries);
}
bool Box::IsInFace(const vec3& point, int face, float shrink) const {
    LOG_ASSERT(face >= 0 && face < NUM_FACES);
    return lich_geometry_in_face(center.entries, dims.entries, point.entries, face, shrink) != 0;
}
float Box::lineCheckFace(const vec3& start, const vec3& end, vec3* point, vec3* normal, int face) {
    LOG_ASSERT(face >= 0 && face < NUM_FACES);
    vec3 p, n;
    const float distance = lich_geometry_box_face(center.entries, dims.entries, start.entries, end.entries, face, p.entries, n.entries);
    if (distance != -1.f) {
        if (point) *point = p;
        if (normal) *normal = n;
    }
    return distance;
}
bool Box::operator==(const Box& b) {
    return lich_geometry_equal(center.entries, dims.entries, b.center.entries, b.dims.entries) != 0;
}
bool LineLineIntersect(vec3 a, vec3 b, vec3 c, vec3 d, vec3* pa, vec3* pb) {
    vec3 p, q;
    if (!lich_geometry_lines(a.entries, b.entries, c.entries, d.entries, pa ? p.entries : nullptr, pb ? q.entries : nullptr))
        return false;
    if (pa) *pa = p;
    if (pb) *pb = q;
    return true;
}
float RayPlaneIntersection(const vec3& start, const vec3& dir, const vec3& point, const vec3& normal) {
    return lich_geometry_ray_plane(start.entries, dir.entries, point.entries, normal.entries);
}
bool RayLineClosestPoint(vec3 start, vec3 dir, vec3 point, vec3 normal, vec3* closest) {
    vec3 p;
    if (!lich_geometry_ray_line(start.entries, dir.entries, point.entries, normal.entries, closest ? p.entries : nullptr))
        return false;
    if (closest) *closest = p;
    return true;
}
float GetAngleBetween(const vec3& a, const vec3& b) { return lich_geometry_angle(a.entries, b.entries); }
