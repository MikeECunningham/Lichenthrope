"""Adapt read-only skeleton data and sparse morph vectors for rig_draw.rs."""
from pathlib import Path


def patch(source):
    # The calling adapter checks the entire unmodified unit first.
    lines = source.splitlines(keepends=True)

    def replace(first, last, text):
        lines[first - 1:last] = [text + "\n"] + [""] * (last - first)

    replace(143, 143, Path(__file__).with_suffix(".inc").read_text())
    replace(1038, 1075, """            static std::vector<vec3> vel;
            vel.resize(model_num_verts);
            if (graphics->config_.motion_blur_amount_ > 0.01f &&
                    model->bone_ids.size()>=vel.size() && model->bone_weights.size()>=vel.size()) {
                PROFILER_ZONE(g_profiler_ctx, "Calculate vertex velocities");
                std::vector<LichBlurBone> bones(skeleton_.physics_bones.size());
                for (size_t j=0; j<bones.size(); ++j) {
                    const auto* body=skeleton_.physics_bones[j].bullet_object;
                    bones[j].velocity=body?body->GetLinearVelocity():vec3(0.0f);
                    bones[j].parent=!animated && skeleton_.fixed_obj[j]?skeleton_.parents[j]:-1;
                }
                lich_skin_velocities(bones.data(),bones.size(), model->bone_ids.data(),
                                      model->bone_weights.data(),vel.size(),vel.data());
            } else {
                std::fill(vel.begin(),vel.end(),vec3(0.0f));
            }
            vel_vbo.SetHint(vel.size()*sizeof(vec3), kVBODynamic);
            vel_vbo.Fill(vel.size()*sizeof(vec3), vel.data());""")
    replace(511, 516, """                lich_pose_bind(p_bone.initial_rotation, p_bone.initial_position, model_char_scale,
                    b_o->GetInterpWeightRotation(interp_weight), b_o->GetInterpWeightPosition(interp_weight),
                    display_bone_matrices[j]);""")
    replace(531, 547, """                lich_pose_inflate(display_bone_matrices[j], display_bone_transforms[j],
                    model_char_scale, p_bone.display_scale, b_o->GetInterpWeightRotation(interp_weight),
                    b_o->GetInterpWeightPosition(interp_weight));""")
    replace(565, 576, """                    BoneConnect mounts[kMaxBoneConnects]{};
                    for (size_t j = 0; j < kMaxBoneConnects; ++j) {
                        const auto& link = attached_env_object.bone_connects[j];
                        if (link.num_connections) mounts[j] = link;
                    }
                    mat4 total_mat;
                    lich_pose_mount(display_bone_transforms.data(), display_bone_transforms.size(),
                                    mounts, total_mat);""")
    replace(677, 695, """    lod_level = lich_pose_lod(GetAvgPosition(), ActiveCameras::Get()->GetPos(),
                             ActiveCameras::Get()->GetFOV(), char_scale, online->IsActive(), model_id);""")
    replace(1299, 1304, """    lich_pose_skin(display_bone_matrices.data(), display_bone_matrices.size(), vert,
                   model->bone_ids[vert_id], model->bone_weights[vert_id], transformed);""")
    replace(1348, 1364, """    const int id = stuck_item.bone_id;
    if (unsigned(id) >= skeleton.physics_bones.size() || !skeleton.physics_bones[id].bullet_object) return;
    auto offset = weapon_offset.find(item->GetID());
    if (offset == weapon_offset.end()) return;
    mat4 result;
    lich_pose_item(skeleton.physics_bones[id].bullet_object->GetTransform(), offset->second,
                   1.0f, true, nullptr, nullptr, nullptr, 0.0f, result);
    placeItem(item, result, true);""")
    replace(2385, 2387, """            if (lich_morph_active(m_t.weight, m_t.anim_weight, m_t.script_weight, m_t.script_weight_weight)) {""")
    replace(2395, 2435, """        std::vector<MorphSource> sources;
        sources.reserve(active_morph_targets.size());
        auto channel = [](const auto& values, const auto& ids) {
            return MorphChannel{values.data(), values.size(), ids.data(), ids.size()};
        };
        for (auto* morph : active_morph_targets) {
            const Model& source = Models::Instance()->GetModel(morph->model_id[lod_level]);
            sources.push_back({channel(source.tex_coords, morph->modified_tc[lod_level]),
                               channel(source.vertices, morph->modified_verts[lod_level]), morph->disp_weight});
        }
        const size_t count = std::min({model->vertices.size()/3, model->tex_transform_vec.size(),
                                      model->morph_transform_vec.size()});
        const size_t fur_count = lod_level == 0 && !fur_model.faces.empty() ?
            std::min({fur_model.vertices.size()/3, fur_model.morph_transform_vec.size(),
                      fur_base_vertex_ids.size()}) : 0;
        lich_morph_accumulate(model->tex_transform_vec.data(), model->morph_transform_vec.data(), count,
                              sources.data(), sources.size(), fur_model.morph_transform_vec.data(),
                              fur_base_vertex_ids.data(), fur_count);
        if (online->IsHosting()) StoreNetworkMorphTargets();
    }""")
    replace(2950, 3007, """    MorphTargetStateStorage state;
    const bool remote = !morph_targets.empty() && rigged_object && rigged_object->network_proxy &&
                        rigged_object->GetOnlineIncomingMorphTargetState(state, name.c_str());
    const auto pose = lich_morph_pose(old_weight, weight, game_timer.GetInterpWeightX(num, progress),
                                      int(morph_targets.size()), remote ? &state.mod_weight : nullptr);
    disp_weight = pose.display;
    if (morph_targets.empty()) return;
    mod_weight = pose.weight;
    Model& model = Models::Instance()->GetModel(model_id[lod_level]);
    auto& first = Models::Instance()->GetModel(morph_targets[pose.start].model_id[lod_level]);
    auto& last = Models::Instance()->GetModel(morph_targets[pose.end].model_id[lod_level]);
    auto morph = [&](auto& dst, const auto& a, const auto& b, const auto& modified, size_t width) {
        // The output is a copy of the base model. Skip malformed aliased channels.
        if (dst.data() == a.data() || dst.data() == b.data()) return;
        lich_morph_blend(dst.data(), a.data(), b.data(), std::min({dst.size(), a.size(), b.size()}),
                         modified.data(), modified.size(), width, pose.alpha);
    };
    morph(model.vertices, first.vertices, last.vertices, modified_verts[lod_level], 3);
    morph(model.tex_coords, first.tex_coords, last.tex_coords, modified_tc[lod_level], 2);""")
    replace(3015, 3015, """    return lich_morph_weight(anim_weight, script_weight, script_weight_weight, false);""")
    replace(3020, 3021, """    weight = lich_morph_weight(anim_weight, script_weight, script_weight_weight, true);""")
    replace(3425, 3450, """    auto offset = weapon_offset.find(item->GetID());
    if (offset == weapon_offset.end()) return;
    const mat4* clip = nullptr;
    const mat4* relative = nullptr;
    const mat4* target = nullptr;
    mat4 parent, result;
    float weight = 0;
    if (item->state() == ItemObject::kWielded) {
        auto track = weap_anim_info_map.find(item->GetID());
        auto frame = weapon_offset_retarget.find(item->GetID());
        if (track != weap_anim_info_map.end() && frame != weapon_offset_retarget.end()) {
            const auto& info = track->second;
            const int id = info.relative_id;
            if (id != -1 && unsigned(id) < skeleton.physics_bones.size() && skeleton.physics_bones[id].bullet_object) {
                parent = skeleton.physics_bones[id].bullet_object->GetTransform();
                relative = &parent;
            }
            if (id == -1 || relative) {
                clip = &info.matrix;
                target = &frame->second;
                weight = info.weight;
            }
        }
    }
    lich_pose_item(bone_mat, offset->second, char_scale, true, clip, relative, target, weight, result);
    placeItem(item, result, false);""")
    replace(3457, 3467, """    mat4 result;
    lich_pose_item(bone_mat, stuck_item.rel_mat, 1.0f, false, nullptr, nullptr, nullptr, 0.0f, result);
    placeItem(stuck_item.item, result, !animated);""")
    replace(1315, 1344, Path(__file__).with_name("rig_ik.inc").read_text())
    replace(3122, 3123, "    return GetIKChainTransform(target_name, 0);")
    replace(3144, 3198, "")
    replace(3861, 3890, "")
    return "".join(lines)
