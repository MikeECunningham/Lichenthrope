"""Keep model and GL ownership native, with movement and projection in blood.rs."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/bloodsurface.cpp"
_UPSTREAM = "d4bb8c46af58cf87fa217458b7b1400e5e5145a8260ae1b9e09011bb7d155433"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review surface effects before building")
    lines = source.splitlines(keepends=True)

    def replace(first, last, body):
        lines[first-1:last] = [body + "\n"] + [""] * (last-first)

    replace(53, 53, Path(__file__).with_suffix(".inc").read_text())
    replace(155, 168, """    vec2 result;
    lich_blood_uv(SurfaceMesh(model), tri, weights, result);
    return result;
}""")
    replace(172, 259, """    if (lich_blood_due(drip_update_delay) && !surface_walkers.empty()) {
        PROFILER_ZONE(g_profiler_ctx, "Update drips");
        LichBloodContext context{&model_surface_walker, trace};
        const auto mesh = SurfaceMesh(model, transformed_vertex_getter_);
        for (auto iter = surface_walkers.begin(); iter != surface_walkers.end();) {
            vec3 position;
            const int action = lich_blood_advance(mesh, *iter, timestep, &context, CrossTriangle, position);
            if (action == -2) { LOGE << "Max reps exceeded" << std::endl; }
            if (action == 0 || action == -2) {
                ++iter;
                continue;
            }
            if (action > 0) {
                const bool blood = action == 1;
                scenegraph->particle_system->MakeParticle(scenegraph,
                    blood ? "Data/Particles/blooddrop.xml" : "Data/Particles/waterdrop.xml",
                    position, vec3(0.0f), blood ? Graphics::Instance()->config_.blood_color() : vec3(1.0f));
            }
            iter = surface_walkers.erase(iter);
        }
    }""")
    replace(267, 267, """    const unsigned passes = lich_blood_pass(framebuffer_created, force_update, needs_update,
                                             dry_delay, dry_steps);
    if (passes & 1) {""")
    replace(293, 335, """            static_assert(sizeof(CutLine) == 16 && offsetof(CutLine, end) == 8);
            const size_t cuts = i == 0 ? cut_lines.size() : 0;
            // Preserve earlier channels in the upload, as in the original GL pass.
            const auto base = blood_points.size();
            blood_points.resize(base + (trace[i].size() + cuts) * 40);
            const auto written = lich_blood_lines(SurfaceMesh(model), trace[i].data(), trace[i].size(),
                                                  cut_lines.data(), cuts, ts, RangedRandomFloat,
                                                  blood_points.data() + base);
            blood_points.resize(base + written);
            if (i == 0) cut_lines.clear();""")
    replace(337, 337, """            if (blood_points.empty()) continue;""")
    replace(354, 354, "")
    replace(359, 359, """    if (passes & 2) {""")
    replace(364, 421, "")  # Disabled diagnostic readback, never active in the original.
    replace(455, 458, "    }")
    replace(468, 498, """    const int tri = lich_blood_nearest(SurfaceMesh(model), bone_pos, direction, false);
    if (tri >= 0) CreateDripInTri(tri, vec3(1.0f / 3.0f), blood_amount, 0.f, can_drip, SurfaceWalker::BLOOD);""")
    replace(510, 510, """    if (size_t(tri) >= model->faces.size()/3) return;""")
    replace(528, 554, """    const int tri = lich_blood_nearest(SurfaceMesh(model, transformed_vertex_getter_), bone_pos,
                                        vec3(0.f), true);
    if (tri >= 0) CreateDripInTri(tri, vec3(1.0f / 3.0f), blood_amount, 0.f, can_drip, SurfaceWalker::BLOOD);""")
    replace(634, 637, "")
    replace(645, 688, """    PROFILER_ENTER(g_profiler_ctx, "Project surface decals");
    std::vector<GLfloat> data(hit_list.size() * 12);
    const auto triangles = lich_blood_decal(SurfaceMesh(model, transformed_vertex_getter_),
                                            hit_list.data(), hit_list.size(), pos, dir, size,
                                            RangedRandomFloat, data.data());
    data.resize(triangles * 12);
    PROFILER_LEAVE(g_profiler_ctx);
    if (data.empty()) return;""")
    replace(722, 722, """    graphics->DrawArrays(GL_TRIANGLES, 0, triangles * 3);""")
    return "".join(lines)
