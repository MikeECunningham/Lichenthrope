// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
#include <cstddef>
namespace {
template <class T> struct RigSpan {
    const T* data;
    size_t count;
    void copy(std::vector<T>& out) const {
        if (count)
            out.assign(data, data + count);
    }
};
struct RigSource {
    RigSpan<float> vertices; // count in triples
    RigSpan<int> collapse, optimize;
    RigSpan<float> mass;
    int original;
};
struct RigChain {
    RigSpan<char> name;
    int bone, length;
};
struct RigView {
    RigSpan<vec3> points;
    RigSpan<int> ends, hierarchy, point_parents, bone_parents;
    RigSpan<float> mass;
    RigSpan<vec3> centers;
    RigSpan<float> matrices; // count in matrices
    RigSpan<JointData> joints;
    RigSpan<RigChain> chains;
    RigSpan<vec4> weights, ids;
    RigSpan<int> symmetry;
    int stage;
};
static_assert(sizeof(vec3) == 12 && sizeof(vec4) == 16 && sizeof(JointData) == 48 &&
                  offsetof(JointData, bone_id) == 4 && offsetof(JointData, stop_angle) == 12 &&
                  offsetof(JointData, axis) == 36 && _control_joints == 1 && _animate == 2 &&
                  _hinge_joint == 0 && _amotor_joint == 1 && _fixed_joint == 2,
              "Review PHXBN skeleton layout");
struct RigDestination {
    SkeletonFileData* data;
    std::string* error;
};
extern "C" int lich_rig_decode(const unsigned char*, size_t, const RigSource&, void*,
                               void (*)(void*, const RigView&, bool));

void CommitRig(void* context, const RigView& view, bool asymmetric) {
    auto& dst = *static_cast<RigDestination*>(context);
    if (asymmetric) {
        std::stringstream message;
        message << " Asymmetrical bones: ";
        for (size_t i = 0; i < view.symmetry.count; ++i)
            if (view.symmetry.data[i] == -1) {
                message << "bone " << i << " at " << view.points.data[view.ends.data[i * 2]] << ", "
                        << view.points.data[view.ends.data[i * 2 + 1]] << ", ";
            }
        *dst.error = message.str();
        dst.error->resize(dst.error->size() - 2);
        return;
    }
    auto& rig = *dst.data;
    rig.rigging_stage = static_cast<RiggingStage>(view.stage);
    view.points.copy(rig.points);
    view.ends.copy(rig.bone_ends);
    view.hierarchy.copy(rig.hier_parents);
    view.point_parents.copy(rig.point_parents);
    view.bone_parents.copy(rig.bone_parents);
    view.mass.copy(rig.bone_mass);
    view.centers.copy(rig.bone_com);
    rig.bone_mats.reserve(view.matrices.count);
    for (size_t i = 0; i < view.matrices.count; ++i)
        rig.bone_mats.emplace_back(view.matrices.data + i * 16);
    view.joints.copy(rig.joints);
    for (size_t i = 0; i < view.chains.count; ++i) {
        auto& chain = view.chains.data[i];
        std::string name(chain.name.data, chain.name.count);
        rig.simple_ik_bones[name] = {chain.bone, chain.length};
    }
    view.weights.copy(rig.model_bone_weights);
    view.ids.copy(rig.model_bone_ids);
    view.symmetry.copy(rig.symmetry);
}

// The virtual filesystem and asset registry stay native. Closing the file
// before decoding also closes the original early-exit vertex mismatch path.
int ReadRig(FILE* file, const Model& model, const std::vector<float>* mass, SkeletonFileData& data,
            std::string& error) {
    const long length = fseek(file, 0, SEEK_END) == 0 ? ftell(file) : -1;
    if (length <= 0 || fseek(file, 0, SEEK_SET) != 0) {
        fclose(file);
        return 5;
    }
    std::vector<unsigned char> bytes(static_cast<size_t>(length));
    size_t read = fread(bytes.data(), 1, bytes.size(), file);
    fclose(file);
    if (read != bytes.size())
        return 5;
    RigSource input{{model.vertices.data(), model.vertices.size() / 3},
                    {model.precollapse_vert_reorder.data(), model.precollapse_vert_reorder.size()},
                    {model.optimize_vert_reorder.data(), model.optimize_vert_reorder.size()},
                    {mass ? mass->data() : nullptr, mass ? mass->size() : 0},
                    model.precollapse_num_vertices};
    SkeletonFileData next;
    RigDestination dst{&next, &error};
    int status = lich_rig_decode(bytes.data(), bytes.size(), input, &dst, CommitRig);
    if (!status) {
        if (next.rigging_stage == _control_joints)
            next.old_model_center = model.old_center;
        data = std::move(next);
    }
    return status;
}
} // namespace
