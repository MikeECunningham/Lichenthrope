// Included by retarget.py after the two implementations under test.
std::mt19937 rng(55653);
float pick() {
    return ((int)(rng() % 10001) - 5000) * 0.00017f;
}
vec3 v() {
    const float x = pick(), y = pick(), z = pick();
    return vec3(x, y, z);
}
quaternion random_rot() {
    const float x = pick(), y = pick(), z = pick(), w = pick();
    return normalize(quaternion(x, y, z, w));
}
BoneTransform random_pose() {
    BoneTransform t;
    t.origin = v();
    t.rotation = random_rot();
    return t;
}
void setup(SkeletonFileData& data, size_t n) {
    data.bone_mats.clear();
    data.hier_parents.clear();
    data.symmetry.clear();
    data.points.clear();
    data.bone_ends.clear();
    for (size_t i = 0; i < n; i++) {
        data.bone_mats.push_back(random_pose().GetMat4());
        data.hier_parents.push_back(i == 0 ? -1 : i <= 2 ? 0 : i - 2);
        data.symmetry.push_back(i == 0 ? -1 : ((i - 1) ^ 1) + 1);
        data.points.push_back(v());
        data.points.push_back(v());
        data.bone_ends.push_back(2 * i);
        data.bone_ends.push_back(2 * i + 1);
    }
    data.bone_parents = data.hier_parents;
    data.simple_ik_bones["left_leg"] = {11, 6};
    data.simple_ik_bones["right_leg"] = {12, 6};
    data.simple_ik_bones["tail"] = {(int)n - 1, 3};
    data.simple_ik_bones["torso"] = {6, 3};
    data.old_model_center = v();
}
int main(int argc, char**) {
    if (argc > 1 && checkClips()) return 1;
    int mismatches = 0, fields = 0;
    for (int iteration = 0; iteration < 512; ++iteration) {
        auto same = iteration % 2 == 0, mirrored = (iteration / 2) % 2 == 1,
             bigger = (iteration / 4) % 2 == 1;
        setup(source, 15);
        setup(target, bigger ? 19 : 15);
        AnimOutput a;
        for (int i = 0; i < 15; ++i) {
            a.matrices.push_back(random_pose());
            a.physics_weights.push_back(pick());
        }
        a.center_offset = v();
        a.delta_rotation = pick();
        a.rotation = pick();
        for (int i = 0; i < 3; ++i) {
            a.weapon_matrices.push_back(random_pose());
            a.weapon_relative_ids.push_back(i == 2 ? -1 : i + 1);
            BlendedBonePath ik;
            ik.ik_bone.label = i == 0 ? "left_leg" : i == 1 ? "right_leg" : "head";
            ik.ik_bone.bone_path = {i + 5, i + 3, i + 1, 0};
            ik.transform = random_pose();
            a.ik_bones.push_back(ik);
        }
        auto parents = same ? source.hier_parents : target.hier_parents;
        if ((iteration / 8) % 2)
            parents[5] = 0;
        if ((iteration / 16) % 2)
            parents[6] = -1;
        BlendMap blends;
        AnimInput in(blends, &parents);
        in.mirrored = mirrored;
        in.retarget_new = same ? "source" : "target";
        auto b = a;
        Original(in, a, "source");
        Retarget(in, b, "source");
        auto check = [&](const void* x, const void* y, size_t n, const char* name) {
            ++fields;
            if (memcmp(x, y, n) == 0)
                return;
            if (mismatches++ > 5)
                return;
            std::cerr << "diff iteration " << iteration << " " << name << " ";
            for (size_t j = 0; j < n / 4; j++) {
                float r, p;
                memcpy(&r, static_cast<const char*>(x) + 4 * j, 4);
                memcpy(&p, static_cast<const char*>(y) + 4 * j, 4);
                if (memcmp(&r, &p, 4))
                    std::cerr << j << " " << std::hexfloat << r << " vs " << p << " ";
            }
            std::cerr << std::endl;
        };
        check(&a.center_offset, &b.center_offset, 12, "center");
        for (size_t i = 0; i < a.matrices.size(); ++i) {
            check(&a.matrices[i], &b.matrices[i], 28, "transform");
            check(&a.physics_weights[i], &b.physics_weights[i], 4, "weight");
        }
        for (size_t i = 0; i < a.ik_bones.size(); ++i) {
            check(&a.ik_bones[i].transform, &b.ik_bones[i].transform, 28, "IK");
            if (a.ik_bones[i].ik_bone.bone_path != b.ik_bones[i].ik_bone.bone_path ||
                a.ik_bones[i].ik_bone.label != b.ik_bones[i].ik_bone.label)
                ++mismatches;
            check(&a.weapon_matrices[i], &b.weapon_matrices[i], 28, "attachment");
            if (a.weapon_relative_ids[i] != b.weapon_relative_ids[i])
                ++mismatches;
        }
    }
    std::cout << mismatches << " mismatches in " << fields << " field comparisons" << std::endl;
    return mismatches ? 1 : 0;
}
