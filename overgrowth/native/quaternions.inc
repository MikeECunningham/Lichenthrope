// Adapted from Source/Math/quaternions.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
#include <type_traits>

namespace {
// C++ class returns may use hidden addresses. Keep those conventions on
// the caller side and use plain float structs across the C boundary.
struct Rotation {
    float x, y, z, w;
};
struct Direction {
    float x, y, z;
};
static_assert(std::is_standard_layout<quaternion>::value && sizeof(quaternion) == 16 &&
              sizeof(vec3) == 12 && sizeof(vec4) == 16 && sizeof(mat3) == 36 && sizeof(mat4) == 64);
inline quaternion native(Rotation q) {
    return quaternion(q.x, q.y, q.z, q.w);
}
inline vec3 native(Direction d) {
    return vec3(d.x, d.y, d.z);
}
extern "C" {
float lich_q_dot(const quaternion&, const quaternion&);
bool lich_q_equal(const quaternion&, const quaternion&);
Rotation lich_q_sum(const quaternion&, const quaternion&);
Rotation lich_q_scale(const quaternion&, float);
Rotation lich_q_normalize(const quaternion&, bool);
Rotation lich_q_inverse(const quaternion&, bool);
Rotation lich_q_product(const quaternion&, const quaternion&, bool);
Rotation lich_q_vector_product(const vec3&, const quaternion&);
Direction lich_q_rotate_point(const quaternion&, const vec3&);
Rotation lich_q_rotate_cached(const quaternion&, const quaternion&, const vec3&);
Direction lich_q_direction(const quaternion&);
Rotation lich_q_axis(const vec3&, float, bool);
Rotation lich_q_rotate(const quaternion&, const vec3&, float);
Rotation lich_q_to_axis(const quaternion&, bool);
Rotation lich_q_euler(const vec3&, bool, bool);
Direction lich_q_to_euler(const quaternion&);
Rotation lich_q_slerp(const quaternion*, const quaternion&, float);
Rotation lich_q_from_matrix(const float*);
void lich_q_to_mat4(const quaternion&, float*);
void lich_q_to_mat3(const quaternion&, float*);
}
} // namespace

quaternion::quaternion() : entries{0, 0, 0, 1} {
}
quaternion::quaternion(float x, float y, float z, float w) : entries{x, y, z, w} {
}
quaternion::quaternion(const quaternion& other) = default;
quaternion::quaternion(vec4 axis) : quaternion(native(lich_q_axis(axis.xyz(), axis[3], false))) {
}
quaternion::quaternion(bool degrees, vec3 angles)
    : quaternion(native(lich_q_euler(angles, degrees, true))) {
}
quaternion& quaternion::operator+=(const quaternion& b) {
    *this = native(lich_q_sum(*this, b));
    return *this;
}

quaternion normalize(const quaternion& q) {
    return native(lich_q_normalize(q, false));
}
quaternion QNormalize(quaternion q) {
    return native(lich_q_normalize(q, true));
}
void QuaternionNormalize(quaternion* q) {
    *q = normalize(*q);
}
quaternion Quat_Mult(const quaternion& a, const quaternion& b) {
    return native(lich_q_product(a, b, true));
}
quaternion QuaternionMultiply(const quaternion* a, const quaternion* b) {
    return native(lich_q_product(*a, *b, false));
}
void QuaternionMultiply(const vec3* a, const quaternion* b, quaternion* out) {
    *out = native(lich_q_vector_product(*a, *b));
}
void QuaternionMultiply(const quaternion* a, const quaternion* b, quaternion* out) {
    *out = QuaternionMultiply(a, b);
}
quaternion QuaternionFromAxisAngle(vec3 axis, float angle) {
    return native(lich_q_axis(axis, angle, true));
}
void QuaternionToAxisAngle(quaternion q, vec3* axis, float* angle) {
    const auto result = lich_q_to_axis(q, false);
    *axis = vec3(result.x, result.y, result.z);
    *angle = result.w;
}
vec4 Quat_2_AA(quaternion q) {
    const auto result = lich_q_to_axis(q, true);
    return vec4(result.x, result.y, result.z, result.w);
}
void QuaternionRotate(quaternion* q, vec3 axis, float angle) {
    *q = native(lich_q_rotate(*q, axis, angle));
}
void QuaternionInvert(quaternion* q) {
    *q = native(lich_q_inverse(*q, false));
}
quaternion invert(const quaternion& q) {
    return native(lich_q_inverse(q, true));
}
quaternion invert_by_val(quaternion q) {
    return invert(q);
}
void QuaternionMultiplyVector(const quaternion* q, vec3* p) {
    *p = native(lich_q_rotate_point(*q, *p));
}
void QuaternionMultiplyVector(quaternion* q, quaternion* inv, vec3* p) {
    const auto result = lich_q_rotate_cached(*q, *inv, *p);
    *p = vec3(result.x, result.y, result.z);
}
void QuaternionMultiplyVector(quaternion* q, quaternion* inv, quaternion* out, vec3* p) {
    const auto result = lich_q_rotate_cached(*q, *inv, *p);
    *out = native(result);
    *p = vec3(result.x, result.y, result.z);
}

float Length2(const quaternion& q) {
    return lich_q_dot(q, q);
}
vec3 Quat2Vector(quaternion q) {
    return native(lich_q_direction(q));
}
quaternion Slerp(quaternion a, quaternion b, float t) {
    return native(lich_q_slerp(&a, b, t));
}
quaternion QuatScale(quaternion q, float t) {
    return native(lich_q_slerp(nullptr, q, t));
}
quaternion QuaternionFromMat4(const mat4& m) {
    return native(lich_q_from_matrix(m.entries));
}
mat4 Mat4FromQuaternion(const quaternion& q) {
    mat4 m;
    lich_q_to_mat4(q, m.entries);
    return m;
}
mat3 Mat3FromQuaternion(const quaternion& q) {
    mat3 m;
    lich_q_to_mat3(q, m.entries);
    return m;
}
const quaternion operator*(const quaternion& a, const quaternion& b) {
    return Quat_Mult(a, b);
}
const vec3 operator*(const quaternion& q, const vec3& p) {
    return native(lich_q_rotate_point(q, p));
}
const quaternion operator*(const quaternion& q, float t) {
    return native(lich_q_scale(q, t));
}
vec3 ASMult(quaternion q, vec3 p) {
    return q * p;
}
const quaternion operator+(const quaternion& a, const quaternion& b) {
    return native(lich_q_sum(a, b));
}
float dot(const quaternion& a, const quaternion& b) {
    return lich_q_dot(a, b);
}
bool operator!=(const quaternion& a, const quaternion& b) {
    return !lich_q_equal(a, b);
}
bool operator==(const quaternion& a, const quaternion& b) {
    return lich_q_equal(a, b);
}
vec3 QuaternionToEuler(const quaternion& q) {
    return native(lich_q_to_euler(q));
}
quaternion EulerToQuaternion(const vec3& angles) {
    return native(lich_q_euler(angles, false, false));
}
