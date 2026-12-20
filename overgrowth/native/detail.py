"""Use Rust to generate and cull terrain details. C++ owns patch vectors and GL."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/detailobjectsurface.cpp"
_UPSTREAM = "bd1aa7f19882313601ed140a20d6d7119cbdf3fea75dcca656966cd3e6fea1c8"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review detail placement before building")
    lines = source.splitlines(keepends=True)

    def replace(first, last, body):
        lines[first-1:last] = [body + "\n"] + [""] * (last-first)

    replace(56, 58, Path(__file__).with_suffix(".inc").read_text())
    replace(76, 94, "    lich_detail_areas(GeometryOf(model), transform, triangle_area.data());")
    replace(97, 203, "")
    replace(206, 272, """    lich_detail_patches(GeometryOf(*base_model_ptr), transform, bounding_box, this,
        [](void* ctx, const int* tile, int i, const LichTriangle& t) {
            auto& patch = static_cast<DetailObjectSurface*>(ctx)->patches[TriInt(tile[0], tile[1], tile[2])];
            patch.tris.push_back(i);
            patch.verts.insert(patch.verts.end(), t.positions, t.positions + 3);
            patch.normals.insert(patch.normals.end(), t.normals, t.normals + 3);
            patch.tex_coords.insert(patch.tex_coords.end(), t.uv, t.uv + 3);
            patch.tex_coords2.insert(patch.tex_coords2.end(), t.uv2, t.uv2 + 3);
        });""")
    replace(288, 318, "")
    replace(329, 337, """    const vec3 cam_pos = cam->GetPos();
    const Model& model = Models::Instance()->GetModel(detail_model_id);
    DetailView view{};
    lich_detail_view(cam_pos, cam->GetFOV(), view_dist, model.bounding_sphere_radius, bounding_box, view);
    const float cull_dist_squared = view.cull;
    TriInt test_ti;""")
    replace(342, 350, "        const int* bounds = view.bounds;")
    replace(366, 371, """                            const int range = lich_detail_range(view, cam_pos, patch.sphere_center, patch.sphere_radius);
                            if (range) {
                                const int in_frustum = std::min(range, int(cam->checkSphereInFrustum(patch.sphere_center, patch.sphere_radius)));""")
    replace(406, 413, "        if (lich_detail_expire(view, coords, (*cpi).last_used_time, cur_time)) {")
    replace(717, 720, """    TriInt result;
    lich_detail_tile(pos, result);
    return result;""")
    replace(725, 738, "")
    replace(745, 851, """    const DetailSettings settings{coords, transform.GetTranslationPart(), model.bounding_sphere_origin,
        density, jitter_degrees, normal_conform, {min_scale, max_scale}, {min_embed, max_embed}, g_detail_objects_reduced};
    const DetailPatch input{{patch.tris.data(), patch.tris.size()}, {triangle_area.data(), triangle_area.size()},
        {patch.verts.data(), patch.verts.size()/3}, {patch.normals.data(), patch.normals.size()/3},
        {patch.tex_coords.data(), patch.tex_coords.size()/3}};
    struct Context { DetailObjectSurface* self; DOPatch* target; } ctx{this, &patch};
    lich_detail_instances(settings, input, &ctx,
        [](void* ptr, float x, float y) -> float {
            return static_cast<Context*>(ptr)->self->weight_map->GetInterpolatedColorUV(x, y)[0];
        },
        [](void* ptr, const DetailInstance& instance, const float* m, const vec3& center) {
            auto& out = *static_cast<Context*>(ptr)->target;
            out.detail_instances.push_back(instance);
            out.detail_instance_transforms.emplace_back(m);
            out.detail_instance_origins_x.push_back(center[0]);
            out.detail_instance_origins_y.push_back(center[1]);
            out.detail_instance_origins_z.push_back(center[2]);
        });
    if (!patch.detail_instances.empty())
        lich_detail_sphere(patch.detail_instance_transforms.data(), patch.detail_instance_transforms.size(),
                           patch.sphere_center, patch.sphere_radius);""")
    replace(946, 1032, """    std::vector<BatchVertex> bvs(detail_model.vertices.size()/3);
    std::vector<GLuint> faces = detail_model.faces;
    height = lich_detail_batch(GeometryOf(detail_model), detail_model.tangents.data(), detail_model.tangents.size()/3,
                               detail_model.bitangents.data(), detail_model.bitangents.size()/3, bvs.data());
    vboc.Fill(kVBOFloat | kVBOStatic, sizeof(BatchVertex) * bvs.size(), bvs.data());
    vboc_el.Fill(kVBOElement | kVBOStatic, sizeof(GLuint) * faces.size(), faces.data());""")
    return "".join(lines)
