namespace {
struct LichBind {
    int ends[2];
    vec3 origin;
    mat4 rotation;
    bool present;
};
static_assert(sizeof(LichBind)==88 && offsetof(LichBind, rotation)==20 &&
              sizeof(NetworkBone)==64 && offsetof(NetworkBone, rotation0)==28 &&
              sizeof(CharSnapshot::BoneLink)==28, "Check network_rig.rs layouts");
extern "C" {
    void lich_rig_links(const LichBind*, size_t, const vec3*, size_t, float, CharSnapshot::BoneLink*, int*);
    void lich_rig_weights(float, float*);
    void lich_rig_four(const NetworkBone*, float, mat4*);
    void lich_rig_two(const NetworkBone*, const NetworkBone*, float, mat4*);
    void lich_rig_display(const mat4*, const vec3*, float, const quaternion*, const vec3*, float, bool, mat4*);
}
}
void RiggedObject::GetCubicSplineWeights(float t, float* weights) { lich_rig_weights(t, weights); }
const mat4 RiggedObject::InterpolateBetweenFourBonesQuadratic(const NetworkBone* poses, float t) {
    mat4 result;
    lich_rig_four(poses,t,&result);
    return result;
}
const mat4 RiggedObject::InterpolateBetweenTwoBones(const NetworkBone& a, const NetworkBone& b, float t) {
    mat4 result;
    lich_rig_two(&a,&b,t,&result);
    return result;
}
const CharSnapshot::Rig& RiggedObject::NetworkRig() {
    const auto count=skeleton_.physics_bones.size();
    if (network_rig.Matches(count) && network_rig_scale==model_char_scale) return network_rig;
    network_rig_scale=model_char_scale;
    std::vector<LichBind> binds(count);
    for (size_t i=0; i<count; ++i) {
        const auto& b=skeleton_.physics_bones[i];
        auto& bind=binds[i];
        bind.ends[0]=bind.ends[1]=-1;
        if (i<skeleton_.bones.size()) {
            bind.ends[0]=skeleton_.bones[i].points[0];
            bind.ends[1]=skeleton_.bones[i].points[1];
        }
        bind.origin=b.initial_position;
        bind.rotation=b.initial_rotation;
        bind.present=b.bullet_object!=nullptr;
    }
    network_rig.links.resize(count);
    network_rig.order.resize(count);
    lich_rig_links(binds.data(),count,skeleton_.points.data(),skeleton_.points.size(),model_char_scale,
                   network_rig.links.data(),network_rig.order.data());
    return network_rig;
}

mat4 RiggedObject::NetworkBoneMatrix(int index, const quaternion& rotation, const vec3& position, float scale) const {
    const auto& bone=skeleton_.physics_bones[index];
    mat4 result;
    lich_rig_display(&bone.initial_rotation,&bone.initial_position,model_char_scale,&rotation,&position,scale,false,&result);
    return result;
}

mat4 RiggedObject::NetworkAttachMatrix(int index, const quaternion& rotation, const vec3& position) const {
    const auto& bone=skeleton_.physics_bones[index];
    mat4 result;
    lich_rig_display(&bone.initial_rotation,&bone.initial_position,model_char_scale,&rotation,&position,1.f,true,&result);
    return result;
}
