"""Bind the live loose-item update to the Rust simulation kernels."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Objects/itemobject.cpp"
_UPSTREAM = "b3c76a245c9d98b8ad99c9c42263c2a7bfccbef8e34c3b3f612c1b66fc917a3e"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the loose-item port before building")
    lines = source.splitlines(keepends=True)

    def replace(first, last, body):
        lines[first-1:last] = [body + "\n"] + [""] * (last-first)

    replace(86, 108, Path(__file__).with_suffix(".inc").read_text())
    replace(126, 134, """        if (vert >= 0 && lich_item_embed(GetVertSharpness(vert), ModelToWorldPos(GetVertPos(vert)),
                                         bullet_object_->GetPosition(), old_lin_vel_, collide_info.normal)) {""")
    replace(143, 146, """    const int effect = lich_item_impact(object->GetLinearVelocity(), impact_sound_delay_, impulse);
    if (effect == 0) return;
    if (effect == 2) {""")
    replace(177, 182, """        vec3 occlusion;
        uint32_t play_delay = 0;
        const float dist_filter = lich_item_spatial(event_pos, normal, ActiveCameras::Get()->GetPos(),
                                                    play_delay, occlusion);""")
    replace(188, 189, """        sgpi.play_past_tick = SDL_TS_GetTicks() + play_delay;
        sgpi.occlusion_position = occlusion;""")
    replace(286, 286, """                           flashing_(false),
                           flash_progress_(0.0f),""")
    replace(373, 432, """    if (!flare_) return;
    if (!enabled_ || !lich_item_flash(timestep, IsHeld(), bullet_object_->GetPosition(),
                                       ActiveCameras::Get()->GetPos(), flash_delay_, flash_progress_,
                                       flashing_, []() {return rand();})) {
        flare_->visible_mult = 0.0f;
        return;
    }
    const Model& model = Models::Instance()->GetModel(model_id_);
    flare_->visible_mult = lich_item_glint(model.min_coords, model.max_coords, display_phys_offset_,
                                          bullet_object_->GetTransform(), ActiveCameras::Get()->GetPos(),
                                          flash_progress_, flare_->position);
    flare_->size_mult = 0.1f;
    flare_->distant = false;
    flare_->color = vec3(0.8f, 0.8f, 1.0f);""")
    replace(442, 455, """    quaternion rotation;
    if (!lich_item_snapshot(host_walltime, model_transform, have_network_item_frame_,
                            network_item_last_src_, network_item_last_position_, frame.src_ms,
                            frame.position, frame.velocity, rotation)) return;
    frame.bones.resize(1);
    frame.bones[0].translation = frame.position;
    frame.bones[0].rotation = rotation;""")
    replace(488, 489, """                mat4 body = ItemOffset(transform, display_phys_offset_, true);""")
    replace(503, 634, """    const bool active = bullet_object_->IsActive();
    const vec3 velocity = bullet_object_->GetLinearVelocity();
    vec3 spin;
    float margin = 0.0f;
    const bool limited = lich_item_tick(timestep, active, active && StuckInWhom() != -1,
                                        thrown_ == kThrown || thrown_ == kThrownStraight, velocity,
                                        bullet_object_->GetAngularVelocity(), impact_sound_delay_,
                                        whoosh_sound_delay_, active_time_, margin, spin);
    auto* sound = Engine::Instance()->GetSound();
    if (active) {
        bullet_object_->SetMargin(margin);
        if (limited) bullet_object_->SetAngularVelocity(spin);
        if (thrown_ == kThrownStraight && item_ref_->GetNumLines()) {
            mat4 orientation;
            if (lich_item_align(bullet_object_->GetRotation(), velocity, item_ref_->GetLineStart(0),
                                item_ref_->GetLineEnd(0), orientation)) {
                bullet_object_->SetRotation(orientation);
                bullet_object_->SetAngularVelocity(vec3(0.0f));
            }
        }
    } else if (sound->IsHandleValid(whoosh_sound_handle_)) {
        sound->Stop(whoosh_sound_handle_);
    }
    const Model& model = Models::Instance()->GetModel(model_id_);
    vec3 tip_pos, tip_vel;
    lich_item_wind(model.min_coords, model.max_coords, display_phys_offset_, bullet_object_->GetRotation(),
                   bullet_object_->GetTransform(), bullet_object_->GetLinearVelocity(),
                   bullet_object_->GetAngularVelocity(), ActiveCameras::Get()->GetVelocity(),
                   bullet_object_->GetMass(), bullet_object_->IsActive(), whoosh_pitch_, whoosh_volume_,
                   tip_pos, tip_vel);
    sound->SetPosition(whoosh_sound_handle_, tip_pos);
    sound->SetOcclusionPosition(whoosh_sound_handle_, tip_pos);
    sound->SetVelocity(whoosh_sound_handle_, tip_vel);
    sound->SetPitch(whoosh_sound_handle_, whoosh_pitch_);
    sound->SetVolume(whoosh_sound_handle_, whoosh_volume_);""")
    replace(649, 666, """    const mat4 previous = old_transform_;
    lich_item_sweep(this, timestep, bullet_object_->IsActive(), &char_impact_delay_, previous, cur_transform,
        [](void* context, vec3& velocity) -> size_t {
            auto& item = *static_cast<ItemObject*>(context);
            if (item.char_impact_delay_ != 0.0f || !item.bullet_object_) return 0;
            velocity = item.bullet_object_->GetLinearVelocity();
            return item.item_ref_->GetNumLines();
        },
        [](void* context, int line, const mat4& current, const float* sample) {
            static_cast<ItemObject*>(context)->CheckThrownCollisionLine(line, current, mat4(sample));
        });""")
    replace(802, 803, """        const vec3 new_pos = ItemOffset(transform, phys_offset_, true).GetTranslationPart();""")
    replace(862, 863, """    vec3 anchor;
    lich_item_anchor(pos, ModelToWorldPos(GetVertPos(vert)), bullet_object_->GetPosition(),
                     collide_info.normal, item_ref_->GetMass(), anchor);
    bullet_object_->SetPosition(anchor);""")
    for line, local in ((872, "true"), (876, "false")):
        replace(line, line, f"""    vec3 result;
    lich_item_space(bullet_object_->GetTransform(), display_phys_offset_, pos, {local}, result);
    return result;""")
    replace(881, 896, """    return lich_item_closest(model.vertices.data(), model.vertices.size(), WorldToModelPos(pos));""")
    replace(908, 908, """    if (vert < 0 || size_t(vert) >= model.aux.size()/3) {""")
    replace(915, 922, """    static_assert(kLightWeight == 0 && kMediumWeight == 1 && kHeavyWeight == 2);
    return static_cast<WeightClass>(lich_item_weight(bullet_object_->GetMass()));""")
    replace(971, 973, """    return ItemOffset(bullet_object_->GetTransform(), phys_offset_, false);""")
    replace(1146, 1168, """                int vert = GetClosestVert(point + normalize(GetLinearVelocity()));
                vec3 direction, decal;
                mat4 stick_transform;
                const int type = lich_item_hit(GetVertSharpness(vert), item_ref_->GetLineMaterial(line_id) == "metal",
                                               item_ref_->GetLabel() == "spear", start, end, point, normal,
                                               phys_offset_, cur_transform, transform, direction, decal, stick_transform);
                if (type != 0) {
                    mo->rigged_object()->Stab(point, direction, _heavy, 0);
                    AddBloodDecal(decal, direction, 0.2f);
                    if (type == 2) {""")
    replace(1224, 1232, """                }""")
    replace(1243, 1265, """        vec3 velocity;
        lich_item_rebound(bullet_object_->GetLinearVelocity(), RangedRandomFloat,
                          velocity, char_impact_delay_);
        bullet_object_->SetLinearVelocity(velocity);""")
    replace(1466, 1468, """    return ItemOffset(bullet_object_->GetTransform(), display_phys_offset_, false);""")
    return "".join(lines)
