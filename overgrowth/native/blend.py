"""Bind animation clips and layer blending to the Rust skeletal sampler."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Asset/Asset/animation.cpp"
_UPSTREAM = "c51b3cf5210ed823dabe4eeba71f1519fd1b0b3e72dd716dbafdbcd77d6d0b60"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the keyframe sampler before building")

    # All ranges refer to the verified unmodified translation unit, inclusive.
    lines = source.splitlines(keepends=True)

    def replace(first, last, code=""):
        lines[first - 1:last] = [code] + [""] * (last - first)

    replace(74, 85)
    replace(129, 129, lines[128] + "    if (end < 2) return;\n")
    replace(138, 150)
    replace(172, 363)
    replace(670, 857, Path(__file__).with_name("clip_file.inc").read_text())
    replace(1594, 1614)
    replace(408, 668)
    replace(859, 887, Path(__file__).with_suffix(".inc").read_text() +
            Path(__file__).with_name("retarget.inc").read_text())
    replace(1623, 1639)
    # The engine owns maps and labelled tracks. Rust fills both skeletal buffers.
    replace(893, 897, "    BlendSkeleton(a, b, alpha, false, result);\n")
    replace(966, 989)
    replace(1103, 1114, """    BlendSkeleton(a, b, alpha, true, result);
    float clamped_alpha = clamp(alpha, 0.0f, 1.0f);

""")
    replace(1213, 1237)

    # Borrow four frame views for one call. No native vector may grow between
    # constructing LichOutput and handing the storage back to C++.
    replace(1311, 1401, """    if (!keyframes.empty()) {
        auto sample = lich_clip_sample(keyframes.data(), keyframes.size(),
            [](const Keyframe* keys, size_t i) { return keys[i].time; },
            local_time, length, looping, animation_config.kDisableInterpolation);
        const float interp = sample.interp;
        float* weights = sample.weights;
        const Keyframe* frames[4];
        for (size_t i = 0; i < 4; ++i) {
            frames[i] = &keyframes[sample.frames[i]];
        }
        {
            PROFILER_ZONE(g_profiler_ctx, "Getting bone transforms");
            anim_output.matrices.resize(keyframes[0].bone_mats.size());
            anim_output.physics_weights.resize(keyframes[0].weights.size());
            if (anim_input.parents && anim_input.parents->size() < anim_output.matrices.size()) {
                LOGW_ONCE("Incompatible animation");
            }
            const LichFrame views[4] = {*frames[0], *frames[1], *frames[2], *frames[3]};
            const LichView<int> parents = anim_input.parents
                ? LichView<int>(*anim_input.parents) : LichView<int>();
            LichOutput out(anim_output);
            // Retarget and mixed samples may see delta_rotation before the reader
            // computes the actual delta. Never mirror an uninitialized value.
            anim_output.delta_rotation = 0.0f;
            anim_output.rotation = lich_clip_pose(sample, views, parents, out, anim_output.center_offset);
        }

""")
    replace(1425, 1437)
    replace(1451, 1456, """            lich_blend_pair(frames[1]->bone_mats[bone], frames[2]->bone_mats[bone],
                            interp, blended_bone_path.transform);
""")
    replace(1535, 1536, "    return lich_clip_frequency(length);\n")
    replace(1540, 1541, "    return lich_clip_period(length);\n")
    replace(1545, 1548, "    return lich_clip_normalized(local_time, length);\n")
    replace(1692, 1692, "    return lich_clip_local(normalized_time, length);\n")
    return "".join(lines)
