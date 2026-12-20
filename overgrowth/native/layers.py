"""Bind animation layers and transitions to Rust while retaining AngelScript callbacks."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/animationclient.cpp"
_UPSTREAM = "1eb4e89586679ca96704460c0d2e043b98b06c525ea9fa55211f038ab05aa75e"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the layer port before building")

    # Ranges use the original file's line numbers, inclusive.
    lines = source.splitlines(keepends=True)

    def replace(first, last, code=""):
        lines[first - 1:last] = [code] + [""] * (last - first)

    replace(44, 44, "\n" + Path(__file__).with_suffix(".inc").read_text() + "\n")
    replace(53, 86, """    const auto mode = lich_layer_flags(flags, reader.GetMobile(), reader.GetSuperMobile(), reader.GetMirrored());
    const float old_time = mode.swap ? reader.GetAbsoluteTime() : 0.0f;
    const float last_rotation = mode.swap ? reader.GetLastRotation() : 0.0f;
    reader.AttachTo(new_ref);
    if (mode.swap) {
        reader.SetAbsoluteTime(old_time);
        reader.SetLastRotation(last_rotation);
    } else {
        reader.SetSpeedMult(1.0f);
    }
    reader.SetMobile(mode.mobile);
    reader.SetSuperMobile(mode.super_mobile);
    reader.SetMirrored(mode.mirrored);
""")
    replace(93, 118, """    static const LichSelection hooks{
        [](AnimationClient* c) { c->current_anim.clear(); },
        [](AnimationClient* c, const std::string* name) { return c->current_anim == *name; },
        [](const std::string* name) { return FileExistsCached(*name, kAnyPath); },
        [](const std::string* name, AnimationAssetRef* asset, bool idle) {
            *asset = idle ? ReturnAnimationAssetRef("Data/Animations/r_actionidle.xml")
                          : ReturnAnimationAssetRef(*name);
            return asset->valid();
        },
        [](AnimationClient* c, float speed) {
            if (c->reader.valid()) c->fade_out.AddFadingAnimation(c->reader, c->blendmap, speed);
        },
        [](AnimationClient* c, const std::string* name, AnimationAssetRef* asset, unsigned char mode) {
            c->ApplyAnimationFlags(c->reader, *asset, static_cast<char>(mode));
            c->current_anim = *name;
        },
    };
    AnimationAssetRef next;
    lich_client_select(this, &path, &next, fade_speed, flags, animation_config.kForceIdleAnim, hooks);
""")
    replace(147, 161, """    static const LichPlayback hooks{
        [](AnimationClient* c, float dt) { return c->reader.IncrementTime(c->blendmap, dt); },
        [](AnimationClient* c) {
            const std::string& name = c->reader.GetCallbackString();
            if (!name.empty()) {
                c->as_context->CallScriptFunction(name, nullptr, nullptr, true);
                c->reader.SetCallbackString("");
            }
        },
        [](AnimationClient* c, float dt) {
            c->fade_out.Update(c->blendmap, c->as_context, dt);
            return c->layers.size();
        },
        [](AnimationClient* c, size_t index, float dt) {
            if (index < c->layers.size())
                c->layers[index].fade_out.Update(c->blendmap, c->as_context, dt);
        },
        [](AnimationClient* c, float dt) { c->UpdateLayers(dt); },
    };
    lich_client_update(this, timestep, reader.valid(), hooks);
""")
    replace(164, 167)
    replace(179, 222, """    const auto motion = lich_layer_extract(ang_anim_output.delta_offset, ang_anim_output.delta_rotation,
        delta_offset_overflow, delta_rotation_overflow, special_rotation, rotation_matrix, fade_out.GetOpac());
    LichPose pose{this, ang_anim_input, parents};
    lich_client_blend(&pose, layers.size(), !animation_config.kDisableAnimationTransition,
        !animation_config.kDisableAnimationLayers,
        [](LichPose* p) {
            auto& c = *p->owner;
            c.fade_out.ApplyAngular(p->input, c.ang_anim_output, c.temp_ang_anim_output,
                                    c.retarget_new, p->parents);
        },
        [](LichPose* p, size_t index) {
            auto& c = *p->owner;
            auto& layer = c.layers[index];
            AnimInput input(c.blendmap, p->parents);
            input.retarget_new = c.retarget_new;
            layer.reader.GetMatrices(c.temp_ang_anim_output, input);
            if (!layer.fade_out.fade_out.empty()) {
                layer.fade_out.ApplyAngular(input, c.temp_ang_anim_output, c.temp_ang_anim_output2,
                                            c.retarget_new, p->parents);
            }
            c.ang_anim_output = add_mix(c.ang_anim_output, c.temp_ang_anim_output, layer.opac);
        });
    lich_layer_restore(ang_anim_output.delta_offset, ang_anim_output.delta_rotation, motion);
""")
    replace(227, 234, """        if (parents) {
            LOG_ASSERT(parents->size() >= matrices.size());
            lich_layer_world_pose(ang_anim_output.matrices.data(), parents->data(),
                                  std::min(matrices.size(), parents->size()), matrices.data());
        }
""")
    replace(259, 260, """    lich_layer_world_motion(rotation_matrix, ang_anim_output.center_offset,
        ang_anim_output.delta_offset, anim_output.center_offset, anim_output.delta_offset);
""")
    replace(266, 273, """    vec3 center;
    LOG_ASSERT(bone_masses.size() >= matrices.size());
    const float total_mass = lich_layer_center(matrices.data(), bone_masses.data(),
        std::min(matrices.size(), bone_masses.size()), center);
    LOG_ASSERT(total_mass != 0.0f);
""")

    # Native erasure must follow the callback immediately. A script sees the
    # old reader and the newly updated opacity while it handles removal.
    replace(287, 290, """        if (lich_fade_tick(the_fade_out.opac, the_fade_out.fade_speed, timestep)) {
""")
    replace(308, 322, """    LichCrossfade pass{fade_out.data(), ang_anim_output, temp_ang_anim_output, retarget_new, parents};
    lich_client_crossfade(&pass, fade_out.size(),
        [](LichCrossfade* p, size_t index) {
            auto& old = p->fading[index];
            AnimInput input(old.blendmap, p->parents);
            input.retarget_new = p->retarget;
            old.reader.GetMatrices(p->scratch, input);
            return LichFade{old.opac, old.fade_speed, old.overshoot};
        },
        [](LichCrossfade* p, float weight) { p->base = mix(p->base, p->scratch, weight); });
""")
    replace(327, 336, """    const auto start = lich_fade_start(fade_speed);
    auto& fade = fade_out.back();
    fade.reader = reader;
    fade.blendmap = blendmap;
    fade.opac = start.opacity;
    fade.fade_speed = start.speed;
    fade.overshoot = start.overshoot;
""")
    replace(344, 348, """    return lich_fade_remaining(fade_out.data(), fade_out.size(),
        [](const AnimationFadeOut* fades, size_t i) { return fades[i].opac; });
""")
    replace(352, 366, """    for (auto iter = layers.begin(); iter != layers.end();) {
        auto& the_layer = *iter;
        the_layer.reader.IncrementTime(blendmap, timestep);
        LichLayer state{the_layer.fade_opac, the_layer.opac, the_layer.opac_mult,
                        the_layer.fade_speed, the_layer.id, the_layer.fading};
        const bool remove = lich_layer_tick(state, timestep, the_layer.reader.Finished());
        state.apply(the_layer);
        if (remove) {
""")
    replace(371, 371)
    replace(376, 381)
    replace(429, 446, """        const auto state = lich_layer_new(layers, fade_speed, game_timer.timestep);
        layers.emplace_back();
        state.apply(layers.back());
""")
    replace(454, 459, "    const int which_layer = lich_layer_index(layers, which);\n")
    replace(467, 482, """    const int which_layer = lich_layer_index(layers, which);
    if (which_layer != -1) {
        layers[which_layer].opac_mult = lich_layer_multiplier(opac);
""")
    # SetBlendAnimation's unused skeleton copy did not feed the reader.
    replace(491, 495)
    replace(500, 500, "    lich_layer_add_offset(delta_offset_overflow, offset);\n")
    replace(504, 505, "    lich_layer_add_rotation(delta_rotation_overflow, special_rotation, offset);\n")
    replace(521, 531, """    return lich_layer_event(layers, reader.GetTimeUntilEvent(event), &event);
""")
    replace(539, 544, "    const int which_layer = lich_layer_index(layers, layer_id);\n")
    return "".join(lines)
