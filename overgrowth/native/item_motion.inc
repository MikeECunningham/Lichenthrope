// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
static_assert(sizeof(mat4) == 64 && sizeof(vec3) == 12 && sizeof(quaternion) == 16,
              "Review item geometry ABI");
extern "C" {
void lich_item_transform(const mat4&, const vec3&, bool, mat4&);
bool lich_item_snapshot(float, const mat4&, bool, uint32_t, const vec3&, uint32_t&, vec3&, vec3&,
                        quaternion&);
bool lich_item_tick(float, bool, bool, bool, const vec3&, const vec3&, float&, float&, float&, float&,
                    vec3&);
bool lich_item_align(const mat4&, const vec3&, const vec3&, const vec3&, mat4&);
void lich_item_wind(const vec3&, const vec3&, const vec3&, const mat4&, const mat4&, const vec3&,
                    const vec3&, const vec3&, float, bool, float&, float&, vec3&, vec3&);
bool lich_item_flash(float, bool, const vec3&, const vec3&, float&, float&, bool&, int (*)());
float lich_item_glint(const vec3&, const vec3&, const vec3&, const mat4&, const vec3&, float, vec3&);
void lich_item_sweep(void*, float, bool, float*, const mat4&, const mat4&, size_t (*)(void*, vec3&),
                     void (*)(void*, int, const mat4&, const float*));
void lich_item_space(const mat4&, const vec3&, const vec3&, bool, vec3&);
int lich_item_closest(const float*, size_t, const vec3&);
bool lich_item_embed(float, const vec3&, const vec3&, const vec3&, const vec3&);
void lich_item_anchor(const vec3&, const vec3&, const vec3&, const vec3&, float, vec3&);
int lich_item_hit(float, bool, bool, const vec3&, const vec3&, const vec3&, const vec3&, const vec3&,
                  const mat4&, const mat4&, vec3&, vec3&, mat4&);
void lich_item_rebound(const vec3&, float (*)(float, float), vec3&, float&);
int lich_item_weight(float);
int lich_item_impact(const vec3&, float, float);
float lich_item_spatial(const vec3&, const vec3&, const vec3&, uint32_t&, vec3&);
}
mat4 ItemOffset(const mat4& source, const vec3& offset, bool to_body) {
    mat4 result;
    lich_item_transform(source, offset, to_body, result);
    return result;
}
} // namespace
