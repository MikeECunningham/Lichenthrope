// Retargeting adapter. Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
namespace {
struct LichRigSource {
    LichView<mat4> bind;
    LichView<vec3> points;
    LichView<int> ends, hierarchy, bone_parents, symmetry;
    vec3 center;
    int left_leg, right_leg, leg_depth, torso, tail, tail_depth;

    explicit LichRigSource(const SkeletonFileData& d)
        : bind(d.bone_mats), points(d.points), ends(d.bone_ends), hierarchy(d.hier_parents),
          bone_parents(d.bone_parents), symmetry(d.symmetry), center(d.old_model_center) {
        ends.count /= 2; // Rust borrows [start, end] pairs.
        auto chain = [&](const char* name) {
            auto it = d.simple_ik_bones.find(name);
            return it == d.simple_ik_bones.end() ? SimpleIKBone{-1, 0} : it->second;
        };
        auto leg = chain("left_leg");
        auto t = chain("tail");
        left_leg = leg.bone_id;
        right_leg = chain("right_leg").bone_id;
        leg_depth = leg.chain_length;
        torso = chain("torso").bone_id;
        tail = t.bone_id;
        tail_depth = t.chain_length;
    }
};
struct LichRigPath {
    BoneTransform* transform;
    int* path;
    size_t count;
    bool left, right;
};
struct LichRigTracks {
    BoneTransform* items;
    size_t item_count;
    int* relative;
    size_t relative_count;
    BlendedBonePath* ik;
    size_t ik_count;
    LichRigPath (*path)(BlendedBonePath*, size_t);
};
extern "C" void lich_retarget(const LichRigSource&, const LichRigSource&, const LichRigSource*, bool,
                              const LichView<int>&, LichOutput&, vec3&, const LichRigTracks&);
extern "C" void lich_rig_mirror(BoneTransform&, bool);
} // namespace

void Retarget(const AnimInput& in, AnimOutput& out, const string& old_path) {
    PROFILER_ZONE(g_profiler_ctx, "Retargeting");
    const LichRigSource source(RetargetSkeleton(old_path));
    const LichRigSource target(RetargetSkeleton(in.retarget_new));
    if (source.left_leg < 0 || target.left_leg < 0)
        FatalError("Error", "\"left_leg\" not found in simple ik bones");
    out.matrices.resize(target.bind.count);
    out.physics_weights.resize(target.bind.count);
    LichOutput result(out);
    const LichRigTracks tracks{out.weapon_matrices.data(),
                               out.weapon_matrices.size(),
                               out.weapon_relative_ids.data(),
                               out.weapon_relative_ids.size(),
                               out.ik_bones.data(),
                               out.ik_bones.size(),
                               [](BlendedBonePath* entries, size_t i) {
                                   auto& path = entries[i].ik_bone.bone_path;
                                   const auto& name = entries[i].ik_bone.label;
                                   return LichRigPath{&entries[i].transform, path.data(), path.size(),
                                                      name == "left_leg", name == "right_leg"};
                               }};
    const LichView<int> parents = in.parents ? LichView<int>(*in.parents) : LichView<int>();
    if (in.mirrored) {
        const LichRigSource mirror(
            RetargetSkeleton(AnimationRetargeter::Instance()->GetSkeletonFile(in.retarget_new)));
        for (auto& sk : out.status_keys)
            SwitchStringRightLeft(sk.label);
        for (auto& sk : out.shape_keys)
            SwitchStringRL(sk.label);
        for (auto& ik : out.ik_bones)
            SwitchStringRightLeft(ik.ik_bone.label);
        out.delta_rotation *= -1.0f;
        out.rotation *= -1.0f;
        lich_retarget(source, target, &mirror, in.retarget_new == old_path, parents, result,
                      out.center_offset, tracks);
    } else {
        lich_retarget(source, target, nullptr, in.retarget_new == old_path, parents, result,
                      out.center_offset, tracks);
    }
}

void MirrorBT(BoneTransform& bt, bool xy_flip) {
    lich_rig_mirror(bt, xy_flip);
    for (int i = 0; i < 4; ++i)
        LOG_ASSERT(bt.rotation[i] == bt.rotation[i]);
}
