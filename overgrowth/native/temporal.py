"""Native renderer bindings for Rust temporal history, reprojection and upscaling."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/temporal.cpp"
_UPSTREAM = "cc8d8225284460ab2db1f1be96f053a5cf9d9f4a309aac2cee6129632ae94e59"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review temporal render pass before building")
    lines = source.splitlines(keepends=True)

    def replace(first, last, body):
        lines[first-1:last] = [body + "\n"] + [""] * (last-first)

    replace(24, 25, "#include <cstddef>")
    replace(34, 104, Path(__file__).with_suffix(".inc").read_text() + """
void EnsureTargets(const TemporalSetup& setup) {
    const int width = s.width, height = s.height;""")
    replace(106, 106, "    if (setup.resize) {")
    replace(115, 120, """    }
    if (s.output.valid() && setup.release_output) {""")
    replace(123, 124, "")
    replace(141, 181, """bool IsDlss(int mode) { return lich_temporal_resolver(mode) == kResolverDLSS; }
bool IsFsr(int mode) { return lich_temporal_resolver(mode) == kResolverFSR; }
""")
    replace(205, 219, """    if ((IsDlss(mode) && VkNgx::DlssAvailable()) || (IsFsr(mode) && VkFfx::Available())) {
        return lich_temporal_scale(mode, config["dlss_render_scale"].toNumber<float>());
    }
    return 1.0f;""")
    replace(223, 268, """    const int dims[] = {width, height, out_width, out_height};
    const bool enabled = Enabled() && Graphics::Instance()->screen_mv_tex.valid();
    TemporalSetup setup{};
    const float bias = enabled ? config["upscaler_lod_bias"].toNumber<float>() : 0.0f;
    if (!lich_temporal_prepare(s, enabled, s.motion.valid(), dims, bias, setup)) return false;
    EnsureTargets(setup);
    camera->SetJitter(setup.clip_jitter[0], setup.clip_jitter[1]);
    Textures::Instance()->SetSceneLodBias(setup.lod_bias);
    const mat4 view = camera->GetViewMatrix();
    const mat4 proj = camera->GetUnjitteredProjMatrix();
    const float near_plane = camera->GetNearPlane();
    const auto now = std::chrono::steady_clock::now();
    const float elapsed = std::chrono::duration<float, std::milli>(now - s.last_scene).count();
    s.last_scene = now;
    lich_temporal_begin(s, view, proj, near_plane, elapsed);""")
    replace(274, 277, "    if (lich_temporal_end(s)) Textures::Instance()->SetSceneLodBias(0.0f);")
    replace(318, 321, """    if (!s.pending) return false;
    TemporalResolve plan{};
    const int mode = Mode();
    if (!lich_temporal_take(s, mode, UseVulkan(), plan)) return false;""")
    replace(343, 343, '        shaders->SetUniformMat4("reprojection", plan.reprojection);')
    replace(350, 357, """    const int write = plan.write, read = plan.read;
    TextureRef result;
    bool dlss = false;
    if (plan.requested == kResolverDLSS) {""")
    replace(364, 365, "")
    replace(375, 384, """        lich_temporal_vectors(s, config["dlss_jitter_sign"].toNumber<float>(),
                              config["dlss_motion_sign"].toNumber<float>(), f.jitter_x, f.jitter_y,
                              f.motion_scale_x, f.motion_scale_y);
        f.reset = plan.reset;
        f.quality = plan.quality;""")
    replace(393, 398, "            lich_temporal_ray_view(s, f.world_to_view, f.view_to_clip);")
    replace(413, 417, "")
    replace(420, 420, "    if (plan.requested == kResolverFSR) {")
    replace(448, 454, """        lich_temporal_vectors(s, 1.0f, -1.0f, f.jitter_x, f.jitter_y, f.motion_scale_x, f.motion_scale_y);
        f.reset = plan.reset;""")
    replace(460, 468, """    }
    if (dlss || fsr) {
        result = s.output;
    } else {""")
    replace(475, 475, '        shaders->SetUniformFloat("history_valid", plan.taa_history);')
    replace(493, 495, """    const float requested = fsr ? 0.0f : config[dlss ? "dlss_sharpness" : "temporal_aa_sharpness"].toNumber<float>();
    TemporalPost post{};
    lich_temporal_post(s, dlss, fsr, requested, dest_width, dest_height, post);
    const float sharpness = post.sharpness;
    const int result_width = post.source_width, result_height = post.source_height;
    if (post.resize) {""")
    replace(520, 525, "    lich_temporal_commit(s, post);")
    replace(546, 547, "    lich_temporal_reset(s);")
    return "".join(lines)
