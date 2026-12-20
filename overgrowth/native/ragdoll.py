"""Bind the Rust ragdoll to this fork's RiggedObject and Bullet bodies."""
from hashlib import sha256
from pathlib import Path
import rig_draw

SOURCE = "Source/Objects/riggedobject.cpp"
_UPSTREAM = "5dc1b251014db2e7bad1fdf1fea28f02b36cf1ad080bd40765811672d8d5cd89"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the ragdoll port before building")

    source = rig_draw.patch(source)

    def replace(begin, end, code=""):
        nonlocal source
        start = source.index(begin)
        stop = source.index(end, start)
        source = source[:start] + code + source[stop:]

    replace("void RiggedObject::GetCubicSplineWeights(", "void RiggedObject::PreDrawFrame(",
            Path(__file__).with_name("network_rig.inc").read_text() + "\n")
    replace("void RiggedObject::ApplyForceToRagdoll(", "void RiggedObject::ApplyForceToBone(")
    replace("void RiggedObject::ApplyForceLineToRagdoll(", "vec3 RiggedObject::GetDisplayBonePosition(")
    replace("static vec3 GetFrameCenterOfMass(", "vec3 GetTransformedBonePoint(")
    replace("void RiggedObject::RefreshRagdoll()", "vec3 RiggedObject::GetIKTargetPosition(")
    replace("                               total_rotation(0.0f),","                               character_script_getter(",
            "                               first_ragdoll_frame(false),\n                               total_rotation(0.0f),\n")
    replace('    if (!animated) {\n        PROFILER_ZONE(g_profiler_ctx, "Update ragdoll");',
            "        first_ragdoll_frame = false;", """
    const auto plan=lich_pose_prepare({time_until_next_anim_update,curr_anim_update_time,prev_anim_update_time,
        max_time_until_next_anim_update},animated,first_ragdoll_frame,twist_done_,static_char,
        !cached_animation_frame_bone_matrices.empty(),game_timer.game_time,lich_fixed_simulation()?game_timer.game_time:last_draw_time);
    if (!animated) {
        PROFILER_ZONE(g_profiler_ctx, "Update ragdoll");
        if (plan.twist) skeleton_.UpdateTwistBones(true);
""")
    replace("    --time_until_next_anim_update;", "        // (the skeletons retargeting reads,", """    setPoseClock(this,plan.clock);
    pose_step_ = plan.step;
    pose_compute_ = plan.sample;
    pose_drawn_recently_ = plan.recent;
    if (pose_step_ != kPoseNone) {
        for (auto& morph_target : morph_targets) morph_target.UpdateForInterpolation();
        if (pose_step_ == kPoseAnimated) HandleLipSyncMorphTargets(timestep);
""")
    replace("        for (auto& matrice : anim_output.matrices)", "        blended_bone_paths = anim_output.ik_bones;", """        weap_anim_info_map = anim_output.weap_anim_info_map;
        unmodified_transforms = anim_output.unmodified_matrices;
        const auto world = applyPose(this,model_char_scale,true);
        for (auto &ik : anim_output.ik_bones) {
            lich_pose_attachment(world,ik.transform,model_char_scale,nullptr);
        }
        for (auto &entry : weap_anim_info_map) {
            auto &info=entry.second;
            lich_pose_attachment(world,info.bone_transform,1.0f,info.relative_id==-1?nullptr:&info.matrix);
        }
        applyMorphs(this,false,1.0f);
        status_keys.clear();
        for (const auto &key : anim_output.status_keys)
            lich_pose_key(status_keys[key.label],key.weight,key.weight_weight,false,1.0f);
""")
    replace("        if (pose_step_ == kPoseRagdoll && !animated)", '            PROFILER_ZONE(g_profiler_ctx, "Update animation");',
            """        const auto commit=lich_pose_commit(pose_step_,animated);
        if (commit == kPoseRagdoll) {
            PROFILER_ZONE(g_profiler_ctx, "Update ragdoll animation");
            if (!pose_output_.matrices.empty()) {
                applyPose(this,model_char_scale,false);
                UpdateRagdollJoints(this,ragdoll_strength);
                skeleton_.RefreshFixedJoints(animation_frame_bone_matrices);
                applyMorphs(this,true,ragdoll_strength);
            }
        } else if (commit == kPoseAnimated) {
""")
    replace("            // Apply transform to physics objects", "            UpdateAttachedItems();", """            lich_pose_drive(this,drive,animation_frame_bone_matrices.data(),
                std::min(animation_frame_bone_matrices.size(),skeleton_.physics_bones.size()),
                curr_anim_update_time,animation_config.kDisablePhysicsInterpolation);
""")
    replace("        max_time_until_next_anim_update = anim_update_period;", "        UpdateCollisionObjects();",
            "        setPoseClock(this,lich_pose_finish(curr_anim_update_time,anim_update_period));\n")
    start = source.index("float RiggedObject::GetRootBoneVelocity()")
    glue = Path(__file__).with_suffix(".inc").read_text() + Path(__file__).with_name("rig_pose.inc").read_text()
    return source[:start] + 'extern "C" bool lich_fixed_simulation();\n' + glue + "\n" + source[start:]
