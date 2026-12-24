"""Adapt the CPU methods extracted by tests/detail_check.py to the Rust kernels."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/detailobjectsurface.cpp"
_REVIEWED = {
    "7db9bbd04313cce9127a68c91404df869e83bd617d0fb9282581682687f82e34",  # Overdone 0.42
    "06a08f42e2b42e6b2711c838116c844182db1cbf6d29febf4a9f21a0c101cba7",  # sparse patch windows
}


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() not in _REVIEWED:
        raise ValueError(f"{SOURCE} changed, review detail placement before building")
    def replace(first, last, body):
        nonlocal source
        begin = source.index(first)
        end = source.index(last, begin)
        source = source[:begin] + body + "\n" + source[end:]

    # Anchor to methods. The renderer between these methods is excluded
    # from the comparison and its size varies between builds.
    replace("#define USE_SSE", "extern char* global_shader_suffix", Path(__file__).with_suffix(".inc").read_text())
    replace("    vec3 verts[3];", "void DetailObjectSurface::GetTrisInPatches(",
            "    lich_detail_areas(GeometryOf(model), transform, triangle_area.data());\n}")
    replace('    PROFILER_ZONE(g_profiler_ctx, "DetailObjectSurface::GetTrisInPatches")',
            "void DetailObjectSurface::LoadDetailModel(",
            """    lich_detail_patches(GeometryOf(*base_model_ptr), transform, bounding_box, this,
        [](void* ctx, const int* tile, int i, const LichTriangle& t) {
            auto& patch = static_cast<DetailObjectSurface*>(ctx)->patches[TriInt(tile[0], tile[1], tile[2])];
            patch.tris.push_back(i);
            patch.verts.insert(patch.verts.end(), t.positions, t.positions + 3);
            patch.normals.insert(patch.normals.end(), t.normals, t.normals + 3);
            patch.tex_coords.insert(patch.tex_coords.end(), t.uv, t.uv + 3);
            patch.tex_coords2.insert(patch.tex_coords2.end(), t.uv2, t.uv2 + 3);
        });
}""")
    replace("    TriInt ti((int)ceil(pos", "void DetailObjectSurface::CalcPatchInstances(", """    TriInt result;
    lich_detail_tile(pos, result);
    return result;
}""")
    replace('    PROFILER_ZONE(g_profiler_ctx, "CalcPatchInstances")', "    patch.detail_instances.clear();", "")
    replace("    const vec4 modelBoundingSphereOrigin =", "    patch.calculated = true;", """    const DetailSettings settings{coords, transform.GetTranslationPart(), model.bounding_sphere_origin,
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
    replace("    vec3 vec;\n    int bvi =", "    instance_num_faces = detail_model.faces.size();", """    std::vector<BatchVertex> bvs(detail_model.vertices.size()/3);
    std::vector<GLuint> faces = detail_model.faces;
    height = lich_detail_batch(GeometryOf(detail_model), detail_model.tangents.data(), detail_model.tangents.size()/3,
                               detail_model.bitangents.data(), detail_model.bitangents.size()/3, bvs.data());
    vboc.Fill(kVBOFloat | kVBOStatic, sizeof(BatchVertex) * bvs.size(), bvs.data());
    vboc_el.Fill(kVBOElement | kVBOStatic, sizeof(GLuint) * faces.size(), faces.data());""")
    return source
