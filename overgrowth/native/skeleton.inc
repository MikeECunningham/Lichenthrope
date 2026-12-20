// Adapted from Source/Graphics/bonetransform.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
#include <algorithm>
#include <cstddef>
#include <type_traits>

static_assert(std::is_standard_layout<BoneTransform>::value &&
              sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16 &&
              sizeof(vec3) == 12 && sizeof(quaternion) == 16 && sizeof(mat4) == 64,
              "Update the Rust bone transform layout");

extern "C" {
    void lich_bone_from_matrix(const float*, BoneTransform&);
    void lich_bone_matrix(const BoneTransform&, float*);
    void lich_bone_inverse(const BoneTransform&, BoneTransform&);
    void lich_bone_compose(const BoneTransform&, const BoneTransform&, BoneTransform&);
    void lich_bone_rotate(const quaternion&, const BoneTransform&, BoneTransform&);
    void lich_bone_point(const BoneTransform&, const vec3&, vec3&);
    void lich_blend_pair(const BoneTransform&, const BoneTransform&, float, BoneTransform&);
    void lich_bone_parent(const BoneTransform*, const int*, size_t, int, BoneTransform&);
    bool lich_bone_equal(const BoneTransform&, const BoneTransform&);
    void lich_bone_identity(BoneTransform&);
}

BoneTransform::BoneTransform() = default;

BoneTransform::BoneTransform(const mat4& matrix) {
    lich_bone_from_matrix(matrix.entries, *this);
}

const BoneTransform& BoneTransform::operator=(const mat4& matrix) {
    lich_bone_from_matrix(matrix.entries, *this);
    return *this;
}

mat4 BoneTransform::GetMat4() const {
    mat4 result;
    lich_bone_matrix(*this, result.entries);
    return result;
}

BoneTransform invert(const BoneTransform& transform) {
    BoneTransform result;
    lich_bone_inverse(transform, result);
    return result;
}

BoneTransform operator*(const BoneTransform& a, const BoneTransform& b) {
    BoneTransform result;
    lich_bone_compose(a, b, result);
    return result;
}

BoneTransform operator*(const quaternion& rotation, const BoneTransform& bone) {
    BoneTransform result;
    lich_bone_rotate(rotation, bone, result);
    return result;
}

vec3 operator*(const BoneTransform& bone, const vec3& point) {
    vec3 result;
    lich_bone_point(bone, point, result);
    return result;
}

BoneTransform mix(const BoneTransform& a, const BoneTransform& b, float alpha) {
    BoneTransform result;
    lich_blend_pair(a, b, alpha, result);
    return result;
}

BoneTransform ApplyParentRotations(const std::vector<BoneTransform>& local,
                                   int id, const std::vector<int>& parents) {
    BoneTransform result;
    lich_bone_parent(local.data(), parents.data(), std::min(local.size(), parents.size()), id, result);
    return result;
}

bool operator==(const BoneTransform& a, const BoneTransform& b) {
    return lich_bone_equal(a, b);
}

void BoneTransform::LoadIdentity() {
    lich_bone_identity(*this);
}
