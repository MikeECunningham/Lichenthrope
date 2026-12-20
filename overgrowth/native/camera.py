"""Pass camera ticks and graphics buffers to the Rust camera implementation."""
from hashlib import sha256

SOURCE = "Source/Graphics/camera.cpp"
_EXPECTED = "0f00c38279ef6309f2ad20e8f3502bdae999a084dffe553d4c32a22a8e2c0b54"

_DECLARATIONS = """\
using CameraInput = const float *;
using CameraPlanes = const float (*)[4];
struct LichCameraSample {
    float center[3];
    float pitch, yaw, roll, chase;
};
static_assert(sizeof(LichCameraSample) == 7 * sizeof(float), "Unexpected camera sample ABI");
extern "C" {
int lich_camera_advance(int, int);
float lich_camera_mix(float, float, float);
float lich_camera_previous_yaw(float, float);
void lich_camera_angles(CameraInput, CameraInput, float *, float *);
void lich_camera_facing(float, float, float *, float *);
void lich_camera_up(float, float, float, float *);
void lich_camera_relative(CameraInput, CameraInput, float, float, float, float *);
void lich_camera_position(CameraInput, CameraInput, float, float *);
void lich_camera_velocity(CameraInput, CameraInput, float, float, float *);
void lich_camera_frame(const LichCameraSample *, float, float *, float *, float *,
                       float *, float *, float *, float *);
void lich_camera_shadow(CameraInput, CameraInput, float, float, float *, float *, float *);
float lich_camera_min_fov(float);
float lich_camera_vertical_fov(float, float);
void lich_camera_perspective(float, float, float, bool, float *);
void lich_camera_jitter(float *, float, float);
void lich_camera_safe_zone(float, float, float, float (*)[3]);
void lich_camera_project(CameraInput, CameraInput, const int *, CameraInput, float *);
void lich_camera_unproject(CameraInput, CameraInput, const int *, float, float, float *);
void lich_camera_ray(CameraInput, CameraInput, float *);
void lich_camera_mouse(CameraInput, CameraInput, const int *, float, float, CameraInput, CameraInput, float *);
void lich_camera_frustum(CameraInput, CameraInput, float (*)[4]);
int lich_camera_sphere(CameraPlanes, CameraInput, float);
int lich_camera_box(CameraPlanes, CameraInput, CameraInput);
void lich_camera_spheres(CameraPlanes, CameraInput, int, CameraInput, CameraInput, CameraInput,
                         float, float, uint32_t *);
}
"""

_PROJECT = """
    vec3 result;
    lich_camera_project(modelview_matrix, projection_matrix, viewport, point.entries, result.entries);
    return result;"""

_BODIES = {
    "void Camera::IncrementProgress(": """
    interp_progress = lich_camera_advance(interp_progress, interp_steps);""",
    "void Camera::SetYRotation(": """
    if (view_locked_) return;
    old_y_rotation = lich_camera_previous_yaw(y_rotation, new_val);
    y_rotation = new_val;""",
    "void Camera::LookAt(": """
    float yaw = 0, pitch = 0;
    lich_camera_angles(pos.entries, new_val.entries, &yaw, &pitch);
    SetYRotation(yaw);
    SetXRotation(pitch);""",
    "vec3 Camera::GetPos(": """
    vec3 eye;
    lich_camera_position(interp_pos.entries, facing.entries, interp_chase_distance, eye.entries);
    return eye;""",
    "vec3 Camera::getRelative(": """
    vec3 result;
    lich_camera_relative(absolute.entries, GetPos().entries, x_rotation, y_rotation, z_rotation, result.entries);
    return result;""",
    "void Camera::applyShadowViewpoint(": """
    if (!proj_matrix) proj_matrix = &lightProjectionMatrix;
    if (!view_matrix) view_matrix = &lightViewMatrix;
    lich_camera_shadow(direction.entries, center.entries, scale, far_back, facing.entries,
                       proj_matrix->entries, view_matrix->entries);
    calcFrustumPlanes(*proj_matrix, *view_matrix);
    interp_pos = mix(old_pos, pos, GetInterpWeight());""",
    "void Camera::applyViewpoint(": """
    Online::Instance();
    Graphics* gi = Graphics::Instance();
    mat4 projection = GetPerspectiveMatrix();
    const LichCameraSample samples[] = {
        {{old_pos[0], old_pos[1], old_pos[2]}, old_x_rotation, old_y_rotation, old_z_rotation, old_chase_distance},
        {{pos[0], pos[1], pos[2]}, x_rotation, y_rotation, z_rotation, chase_distance},
    };
    lich_camera_frame(samples, GetInterpWeight(), facing.entries, flat_facing.entries, up.entries,
                      interp_pos.entries, &interp_chase_distance, cameraViewMatrix.entries,
                      inverseCameraViewMatrix.entries);
    calcFrustumPlanes(projection, cameraViewMatrix);

    Input* input = Input::Instance();
    std::copy_n(cameraViewMatrix.entries, 16, modelview_matrix);
    std::copy_n(projection.entries, 16, projection_matrix);
    viewport[0] = viewport[1] = 0;
    viewport[2] = gi->window_dims[0];
    viewport[3] = gi->window_dims[1];
    lich_camera_mouse(modelview_matrix, projection_matrix, viewport, input->getMouse().pos_[0],
                      input->getMouse().pos_[1] * -1 + gi->window_dims[1],
                      interp_pos.entries, GetPos().entries, mouseray.entries);""",
    "vec3 Camera::GetRayThroughPixel(": """
    vec3 ray;
    lich_camera_ray(UnProjectPixel(x, y).entries, GetPos().entries, ray.entries);
    return ray;""",
    "vec3 Camera::UnProjectPixel(": """
    vec3 point;
    lich_camera_unproject(modelview_matrix, projection_matrix, viewport, x, y, point.entries);
    return point;""",
    "vec3 Camera::ProjectPoint(const vec3&": _PROJECT,
    "vec3 Camera::worldToScreen(": _PROJECT,
    "float TargetVertFovFromHorz(": """
    return lich_camera_min_fov(target_horz_fov);""",
    "float VertFOVFromHorz(": """
    return lich_camera_vertical_fov(target_horz_fov, aspect_ratio);""",
    "mat4 Camera::GetPerspectiveMatrix(": """
    mat4 result;
    lich_camera_perspective(target_horz_fov, GetAspectRatio(), near_plane, flexible_fov, result.entries);
    return result;""",
    "void Camera::CalcFacing(": """
    lich_camera_facing(GetXRotation(), GetYRotation(), facing.entries, flat_facing.entries);""",
    "void Camera::calcUp(": """
    lich_camera_up(GetXRotation(), GetYRotation(), GetZRotation(), up.entries);""",
    "void Camera::calcFrustumPlanes(": """
    float planes[6][4] = {};
    lich_camera_frustum(_p.entries, _mv.entries, planes);
    std::memcpy(frustumPlanes, planes, sizeof(planes));
    // Keep Camera's public replicated planes valid for native consumers.
    for (int i = 0; i < 6; ++i) {
        simdFrustumPlanes[i].normal_x = _mm_set1_ps(planes[i][0]);
        simdFrustumPlanes[i].normal_y = _mm_set1_ps(planes[i][1]);
        simdFrustumPlanes[i].normal_z = _mm_set1_ps(planes[i][2]);
        simdFrustumPlanes[i].d = _mm_set1_ps(planes[i][3]);
    }""",
    "int Camera::checkSphereInFrustum(": """
    return lich_camera_sphere(frustumPlanes, where.entries, radius);""",
    "void Camera::checkSpheresInFrustum(": """
    lich_camera_spheres(frustumPlanes, GetPos().entries, count, where_x, where_y, where_z,
                        radius, cull_distance_squared, is_visible_result);""",
    "int Camera::checkBoxInFrustum(": """
    return lich_camera_box(frustumPlanes, start.entries, end.entries);""",
    "mat4 Camera::GetProjMatrix(": """
    mat4 projection = GetUnjitteredProjMatrix();
    lich_camera_jitter(projection.entries, jitter_[0], jitter_[1]);
    return projection;""",
    "vec3 Camera::GetCenterVel(": """
    vec3 velocity;
    lich_camera_velocity(old_pos.entries, pos.entries, game_timer.simulations_per_second, interp_steps, velocity.entries);
    return velocity;""",
}
for getter, field in (("XRotation", "x_rotation"), ("YRotation", "y_rotation"),
                      ("ZRotation", "z_rotation"), ("ChaseDistance", "chase_distance")):
    _BODIES[f"float Camera::Get{getter}("] = f"""
    return lich_camera_mix(old_{field}, {field}, GetInterpWeight());"""


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust camera port before updating its digest.")
    # The vectorized dot and distance helpers were used only by the batch query.
    begin = source.index("#if defined(USE_SSE)")
    end = source.index("void Camera::checkSpheresInFrustum(", begin)
    source = source[:begin] + source[end:]
    source = source.replace("#define USE_SSE", _DECLARATIONS)
    # Retain GL state, shaders and draw calls. Rust computes the safe-zone
    # projection and the complete 18-vertex line buffer.
    begin = source.index("    float aspect_ratio", source.index("void Camera::DrawSafeZone("))
    end = source.index("    glm::mat4 proj", begin)
    source = source[:begin] + source[end:]
    begin = source.index("    float data[]", begin)
    end = source.index("    static VBOContainer safe_zone_vbo", begin)
    source = source[:begin] + """    float data[18][3] = {};
    lich_camera_safe_zone(target_horz_fov, GetAspectRatio(), near_plane, data);

""" + source[end:]
    for signature, body in _BODIES.items():
        if source.count(signature) != 1:
            raise RuntimeError(f"{SOURCE} requires exactly one {signature}")
        begin = source.index("{", source.index(signature)) + 1
        end = source.index("\n}", begin)
        source = source[:begin] + body + source[end:]
    return source
