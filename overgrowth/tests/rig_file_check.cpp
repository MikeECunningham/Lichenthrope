// Headless PHXBN comparison. Only use trusted assets in the original reader.
#include <Asset/Asset/skeletonasset.h>
#include <Math/vec3math.h>
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <numeric>
#include <random>
#include <sstream>

struct Model {
    std::vector<float> vertices;
    std::vector<int> precollapse_vert_reorder, optimize_vert_reorder;
    vec3 old_center;
    int precollapse_num_vertices;
};
struct SharedMass {
    SkeletonFileData shared;
    bool valid() const { return !shared.bone_mass.empty(); }
    const SharedMass* operator->() const { return this; }
    const SkeletonFileData& GetData() const { return shared; }
};
#include "stock_frame.inc"
#include "stock_distance.inc"
#include "../native/rig_file.inc"
static int reference(FILE* file, const Model& model, const SharedMass& mass_path_ref,
                     SkeletonFileData& data, std::string& error_string) {
    int sub_error = 0;
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-result"
#include "stock_decoder.inc"
#pragma GCC diagnostic pop
    return 0;
}
static void check(bool equal, const char* member) {
    if (!equal) {
        fprintf(stderr, "Different rig field %s\n", member);
        exit(2);
    }
}
template <class T> static bool same(const std::vector<T>& a, const std::vector<T>& b) {
    return a.size() == b.size() && (a.empty() || !std::memcmp(a.data(), b.data(), sizeof(T) * a.size()));
}
static void compare(const SkeletonFileData& a, const SkeletonFileData& b) {
#define CHECK_VECTOR(field) check(same(a.field, b.field), #field)
    CHECK_VECTOR(points);
    CHECK_VECTOR(point_parents);
    CHECK_VECTOR(bone_ends);
    CHECK_VECTOR(bone_parents);
    CHECK_VECTOR(bone_mats);
    CHECK_VECTOR(bone_com);
    CHECK_VECTOR(bone_mass);
    CHECK_VECTOR(model_bone_ids);
    CHECK_VECTOR(model_bone_weights);
    CHECK_VECTOR(hier_parents);
    CHECK_VECTOR(symmetry);
#undef CHECK_VECTOR
    check(a.rigging_stage == b.rigging_stage, "stage");
    check(!memcmp(&a.old_model_center, &b.old_model_center, sizeof(vec3)), "center");
    check(a.joints.size() == b.joints.size(), "joint count");
    for (size_t i = 0; i < a.joints.size(); ++i) {
        auto& l = a.joints[i];
        auto& r = b.joints[i];
        check(l.type == r.type && !memcmp(l.bone_id, r.bone_id, 8), "joint binding");
        // The original leaves unused stop fields uninitialized.
        int n = l.type == _amotor_joint ? 6 : (l.type == _hinge_joint ? 2 : 0);
        check(!memcmp(l.stop_angle, r.stop_angle, n * 4), "joint limits");
        if (l.type == _hinge_joint)
            check(!memcmp(&l.axis, &r.axis, sizeof(vec3)), "joint axis");
    }
    check(a.simple_ik_bones.size() == b.simple_ik_bones.size(), "chain count");
    for (auto& pair : a.simple_ik_bones) {
        auto it = b.simple_ik_bones.find(pair.first);
        check(it != b.simple_ik_bones.end() && it->second.bone_id == pair.second.bone_id &&
                  it->second.chain_length == pair.second.chain_length,
              "IK chain");
    }
}
int main(int argc, char** argv) {
    int files = 0, vertices = 0, bones = 0, asymmetric = 0;
    std::mt19937 gen(724);
    for (int i = 1; i + 1 < argc; i += 2) {
        Model model;
        int n = std::atoi(argv[i + 1]);
        model.precollapse_num_vertices = n;
        model.old_center = vec3(.4f, -.1f, .3f);
        model.precollapse_vert_reorder.resize(n);
        std::iota(model.precollapse_vert_reorder.begin(), model.precollapse_vert_reorder.end(), 0);
        std::shuffle(model.precollapse_vert_reorder.begin(), model.precollapse_vert_reorder.end(), gen);
        model.optimize_vert_reorder = model.precollapse_vert_reorder;
        std::shuffle(model.optimize_vert_reorder.begin(), model.optimize_vert_reorder.end(), gen);
        for (int k = 0; k < 3 * n; ++k)
            model.vertices.push_back((int(gen() % 1001) - 500) * 0.002f);
        for (int shared : {0, 7, 100}) {
            SharedMass mass;
            for (int j = 0; j < shared; ++j)
                mass.shared.bone_mass.push_back(0.5f + j * 0.125f);
            SkeletonFileData orig, converted;
            std::string expected, error;
            FILE* f = fopen(argv[i], "rb");
            check(f, "open");
            int status = reference(f, model, mass, orig, expected);
            int result = ReadRig(fopen(argv[i], "rb"), model, shared ? &mass.shared.bone_mass : nullptr,
                                 converted, error);
            if (result != 0 && result != 3)
                fprintf(stderr, "%s failed to decode, code %d\n", argv[i], result);
            check(status == 0 ? result == 0 : result == 3, "status");
            check(error == expected, "symmetry message");
            if (status == 0) {
                compare(orig, converted);
                vertices += orig.model_bone_weights.size();
                bones += orig.bone_mats.size();
            } else {
                ++asymmetric;
                if (!shared)
                    fprintf(stderr, "Both readers report asymmetric bones in %s\n", argv[i]);
            }
        }
        ++files;
    }
    printf("%d PHXBN fixtures with 3 mass overlays, %d skin bindings, %d bones, %d matching asymmetry "
           "errors\n",
           files, vertices, bones, asymmetric);
    return !files;
}
