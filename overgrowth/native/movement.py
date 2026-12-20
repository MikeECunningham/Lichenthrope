"""Bind the Rust character update and IK to Overgrowth's existing script API.

Copyright 2022 Wolfire Games LLC, modified by Overgrowth Online (crxhvrd).
Rust port for Lichenthrope. SPDX-License-Identifier: Apache-2.0
"""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Objects/movementobject.cpp"

# All nontrivial engine classes cross this boundary by address only. In
# particular, no Rust code retains pointers into a resizable AngelScript array.
ABI = r"""
#include <cstddef>
struct LichControlTick {
    int counter;
    float clock_step;
    bool advance_camera, run_script, advance_clock;
};
struct LichMassSegment {
    BoneTransform base, tip;
    vec3 base_point, tip_point;
    float mass;
};
struct LichHipInput {
    BoneTransform hip, feet[2];
    vec3 hip_points[2], foot_points[2], root, velocity;
    float lengths[2];
    vec3 old_offset;
};
static_assert(sizeof(vec3) == 12 && sizeof(quaternion) == 16 &&
              sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16 &&
              sizeof(LichMassSegment) == 84 && sizeof(LichHipInput) == 176 &&
              sizeof(LichControlTick) == 12 && offsetof(LichControlTick, advance_camera) == 8,
              "Update movement.rs for this engine's data layout");
extern "C" {
    bool lich_rig_proxy_facing(const vec3*, vec3*);
    float lich_rig_proxy_bone(const CharSnapshot::Bone*, bool, float, const vec3*, mat4*);
    void lich_rig_capture(const mat4*, float, CharSnapshot::Bone*);
    LichControlTick lich_movement_tick(bool, bool, bool, int, int, int, float);
    void lich_movement_before_pose(vec3*, const vec3*, bool, float, float, float, vec3*);
    bool lich_movement_after_pose(vec3*, const vec3*, float, const float*, float*);
    bool lich_movement_rotation(const vec3*, float*);
    void lich_movement_facing(const float*, vec3*);
    void lich_movement_editor_facing(const float*, vec3*);
    void lich_movement_center_of_mass(const LichMassSegment*, vec3*);
    void lich_movement_hip_ik(const LichHipInput*, int, vec3*, quaternion*);
}
"""


def patch(source: str) -> str:
    # Check each original region before replacing it, so a future change to
    # the C++ algorithm cannot be accidentally discarded by a permissive match.
    lines = source.splitlines(keepends=True)

    def replace(first, last, expected, code):
        block = "".join(lines[first - 1:last])
        if sha256(block.encode()).hexdigest() != expected or source.count(block) != 1:
            raise ValueError(f"{SOURCE}:{first}-{last} changed. Review the Rust movement port.")
        lines[first - 1] = code
        for i in range(first, last):
            lines[i] = ""

    replace(487, 493, "a0c9fcbde332fcd9c9abc038b670b6696b2ea6faeff951777e6d4b34a73fef97", """\
    if (lich_rig_proxy_facing(&pose.facing,&facing)) SetRotationFromFacing(facing);
""")
    replace(501, 517, "72d06d397150bbaafc8baa21e260cfebaf1eb2301d1b8907b56f457f46085d2c", """\
            auto* body=bones[i].bullet_object;
            mat4 world;
            const float scale=lich_rig_proxy_bone(&b,controlled,bones[i].display_scale,
                                                  body ? &body->com_offset : nullptr,&world);
            rigged_object_->network_display_bone_matrices[i]=rigged_object_->NetworkBoneMatrix(i,b.rotation,b.translation,scale);
            if (i < rigged_object_->display_bone_transforms.size())
                rigged_object_->display_bone_transforms[i]=rigged_object_->NetworkAttachMatrix(i,b.rotation,b.translation);
            if (body) {
                body->SetTransform(world);
                body->UpdateTransform();
            }
""")
    replace(864, 870, "59b8973549188940193fb1c6142e10d85efe77f7b8ebf03918552832ce042bd4", """\
        lich_rig_capture(b_o ? &b_o->transform : nullptr,physics[i].display_scale,&out.bones[i]);
""")
    # Each simulation owner timestamps records with its own clock.
    replace(537, 540, "b3d49b3d5b5347a15982e4acabab7d15a106dd8d5de77572520329074a993b9a", """\
    network_proxy = proxy;
    rigged_object_->network_proxy = proxy;
    net_buffer.Clear();
    net_slots_src_ms = 0;
    if (!proxy) {
""")
    replace(631, 633, "a82c2a6338265c7db361eb922179b6f6c60748a4dee9a9442e1740097ac7a6dd", """\
    const float missing = lich_missing_health(ASGetFloatVar("permanent_health"), ASGetFloatVar("temp_health"),
                                              ASGetFloatVar("blood_health"), ASGetFloatVar("block_health"));
    return {true, missing,
""")
    replace(724, 773, "d81bcc4b3787f97dfc3c0f6e4847f8b3932d05b8a7d4f4dd9f93b93981be6cfe",
            Path(__file__).with_name("vitals.inc").read_text())

    # Scripts and the rig remain engine objects. The caller must re-read
    # update_script_period *after* CallScriptFunction, as in the original.
    replace(1398, 1408, "52bbf48e0b540ebd3f66a7cc6a5ed35a6fd04f3e8ef1ee19824381201234606b", """\
    const LichControlTick tick = lich_movement_tick(
        controlled, network_proxy, controlled && !network_proxy && Engine::Instance()->GetSplitScreen(),
        controller_id, update_script_counter, update_script_period, timestep);
    if (tick.advance_camera) {
        ActiveCameras::Set(camera_id);
        ActiveCameras::Get()->IncrementProgress();
    }
    update_script_counter = tick.counter;
    if (tick.run_script || tick.advance_clock) {
""")
    replace(1420, 1425, "5027b5d4d044993bc26ccfdc33dced391ab9b36e5fd10aed91d4aa52e8f67978", """\
        if (tick.advance_clock) {
            if (ASHasVar("time")) {
                ASSetFloatVar("time", ASGetFloatVar("time") + tick.clock_step);
            }
""")
    replace(1497, 1507, "d12a3982519b47158e72720aa8e6ef4abaeee7f3fcc948df45bdc882c37763a3", """\
        if (!rigged_object_->animated) {
            position = rigged_object_->GetAvgPosition();
            velocity = rigged_object_->GetAvgVelocity();
        }
        vec3 ground_pos;
        lich_movement_before_pose(&position, &velocity, rigged_object_->animated, timestep,
                                  _leg_sphere_size, rigged_object_->floor_height, &ground_pos);
""")
    replace(1528, 1535, "87f9a31034674e5c8d14b3913ecb1f9f83e05a12775d4b398693b05cf5df016d", """\
        const vec3 offset = rigged_object_->FetchCenterOffset();
        const float yaw = rigged_object_->FetchRotation();
        auto& anim = rigged_object_->anim_client;
        mat4 rotation;
        if (lich_movement_after_pose(&position, &offset, yaw,
                                     anim.GetRotationMatrix().entries, rotation.entries)) {
            anim.SetRotationMatrix(rotation);
        }
""")
    replace(1618, 1631, "88f89d21af026df2a9679e678654613f946e0acc7df0a471876559365a0f2a67", """\
void MovementObject::SetRotationFromFacing(vec3 facing) {
    mat4 rotation;
    if (lich_movement_rotation(&facing, rotation.entries) && rigged_object_) {
        rigged_object_->anim_client.SetRotationMatrix(rotation);
    }
}
""")
    replace(1651, 1653, "8c61cdbef4e9fe4c32d303c2bef8e11a9ca30857e52ce1fd9ec1123cd0bd44c1", """\
vec3 MovementObject::GetFacing() {
    vec3 dir;
    lich_movement_facing(rigged_object_->anim_client.GetRotationMatrix().entries, &dir);
    return dir;
}
""")
    replace(2660, 2701, "4d55cc6234958546c4e8308833e05055c3316e64bb5ce824a05fc228b90da9d6", """\
    Skeleton& skeleton = mo->rigged_object()->skeleton();
    auto segment = [&](int chain, int key, int parent, int end) {
        const int tip = ik_chain_elements[ik_chain_start_index[chain]];
        const int base = root_bone[key];
        return LichMassSegment{
            key_transforms[parent], key_transforms[key],
            skeleton.points[skeleton.bones[base].points[0]],
            skeleton.points[skeleton.bones[tip].points[end]], key_masses[key]};
    };
    const LichMassSegment parts[6] = {
        segment(kLeftLegIK, kLeftLegKey, kHipKey, 0),
        segment(kRightLegIK, kRightLegKey, kHipKey, 0),
        segment(kLeftArmIK, kLeftArmKey, kChestKey, 0),
        segment(kRightArmIK, kRightArmKey, kChestKey, 0),
        segment(kTorsoIK, kChestKey, kHipKey, 1),
        segment(kHeadIK, kHeadKey, kChestKey, 1)};
    vec3 center;
    lich_movement_center_of_mass(parts, &center);
    return center;
}
""")
    replace(3303, 3369, "0de17e229546690ee544d94bd923024aa5923e8c20b5573229cfff43d4f54be5", """\
    Skeleton& skeleton = mo->rigged_object()->skeleton();
    LichHipInput input;
    input.hip = key_transforms[kHipKey];
    for (int j = 0; j < 2; ++j) {
        const int first = ik_chain_start_index[kLeftLegIK + j];
        const int last = first + ik_chain_length[kLeftLegIK + j] - 1;
        input.feet[j] = key_transforms[kLeftLegKey + j];
        input.foot_points[j] = skeleton.points[skeleton.bones[ik_chain_elements[first]].points[0]];
        input.hip_points[j] = skeleton.points[skeleton.bones[ik_chain_elements[last]].points[0]];
        input.lengths[j] = target_leg_length[j];
    }
    int torso = ASIKBoneStart(&skeleton, "torso");
    const int count = ASIKBoneLength(&skeleton, "torso");
    for (int i = 1; i < count; ++i) torso = skeleton_GetParent(torso);
    input.root = skeleton.points[skeleton.bones[torso].points[1]];
    input.velocity = mo->velocity;
    input.old_offset = old_hip_offset;
    lich_movement_hip_ik(&input, num_frames, &hip_offset.origin, &hip_rotate);
    old_hip_offset = hip_offset.origin;
}
""")
    replace(5156, 5164, "5768e46dff4b09575777e22aff712fe3ca77af65de9fad681f77d666ab245f64", """\
void MovementObject::SetRotationFromEditorTransform() {
    vec3 dir;
    lich_movement_editor_facing(transform_.entries, &dir);
    SetRotationFromFacing(dir);
}
""")
    replace(5455,5574,"f81b3e791b113317b77d5627ee22eda04f08792e86e0109b469291bf0480ef84",
            Path(__file__).with_name("attack_history.inc").read_text())
    lines[5445] += "    attack_history.Clear();\n"
    marker = 'extern AnimationConfig animation_config;'
    if source.count(marker) != 1:
        raise ValueError(f"Missing unique declaration insertion point in {SOURCE}")
    attach = '    DefineMovementObjectTypePublic(ctx);'
    if source.count(attach) != 1:
        raise ValueError("Movement script interface changed")
    tactics = Path(__file__).with_name("ai.inc").read_text()
    combat = Path(__file__).with_name("combat.inc").read_text()
    traversal = Path(__file__).with_name("traversal.inc").read_text()
    rng = 'extern "C" int lich_pose_rand();\nextern "C" float lich_pose_range(float, float);\n'
    code = "".join(lines).replace("RangedRandomFloat(", "lich_pose_range(").replace("rand() % update_script_period","lich_pose_rand() % update_script_period")
    return code.replace(marker, rng + ABI + Path(__file__).with_name("awareness.inc").read_text() + Path(__file__).with_name("defense.inc").read_text() + Path(__file__).with_name("player.inc").read_text() + tactics + combat + traversal + Path(__file__).with_name("ledge.inc").read_text() + "\n" + marker).replace(
        attach, attach + "\n    AttachTraversal(ctx);\n    AttachPlayerDecisions(ctx);\n    AttachDefense(ctx);\n    AttachAwareness(ctx);\n    AttachLedge(ctx);\n    AttachCombat(ctx);\n    AttachTactics(ctx);")
