"""Keep GL, video, assets, scene queries and effects on their native owners."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/particles.cpp"
_UPSTREAM = "3635e1ffc20051b5cfd8cd457f6f5468435a26fe94c4b910bc035ea2ed983592"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review particle port before building")
    lines = source.splitlines(keepends=True)

    def replace(first, last, body):
        lines[first-1:last] = [body + "\n"] + [""] * (last-first)

    replace(78, 85, Path(__file__).with_suffix(".inc").read_text())
    replace(424, 547, """    const auto view = ParticleView(cam, scenegraph);
    if (connected.empty()) {
        GLfloat data[44]{};
        if (!lich_particle_quad(ParticleDisplay(*this), velocity, view, ParticleStyle(*particle_type),
                                draw_type == COLOR, data)) return;""")
    replace(567, 646, """        // Use creation order for reciprocal links. Pointer order changes with
        // the allocator and can even hide a one-way connection altogether.
        if (id < iter->id || std::find(iter->connected.begin(), iter->connected.end(), this) == iter->connected.end()) {
            GLfloat data[44]{};
            if (!lich_particle_ribbon(interp_position, iter->interp_position, interp_size,
                                      view, draw_type == COLOR, data)) return;""")
    replace(678, 758, """    static_assert(kHitNone == 0 && kHitSurface == 1 && kHitCharacter == 2);
    const auto& a = *particle_type;
    const LichDynamics dynamics{a.inertia, a.gravity, a.wind, a.size_decay_rate, a.opacity_decay_rate,
                                a.opacity_ramp_time, a.qe_speed, a.qd_mult, a.quadratic_expansion,
                                a.quadratic_dispersion, a.collision, a.character_collide, a.collision_destroy};
    const auto sample = ParticleNow(*this);
    LichParticleState state{sample, sample, velocity, alive_time, rotate_speed, initial_size, initial_opacity, collided};
    bool ended = false;
    if (ae_reader.valid()) {
        ae_reader.Update(timestep);
        ended = ae_reader.Done();
    }
    auto hit = LichParticleHit();
    lich_particle_step(state, dynamics, Physics::Instance()->gravity, timestep, curr_game_time,
                       ended, hit, scenegraph, ParticleWind, ParticleRay);
    SetParticle(*this, state);
    hit_kind = hit.kind;
    if (hit_kind != kHitNone) {
        hit_first = hit.first;
        if (hit_kind == kHitCharacter) hit_char = hit.character;
        hit_point = hit.point;
        hit_normal = hit.normal;
    }""")
    replace(784, 843, """                    quaternion rot;
                    lich_particle_normal(normal, rot);
                    obj->SetRotation(rot);
                    const auto mult = particle_type->collision_decal_size_mult;
                    if (has_last_connected) {
                        vec3 center, scale;
                        lich_particle_decal(position, last_connected_pos, normal, size, mult, center, scale, rot);
                        obj->SetTranslation(center);
                        obj->SetScale(scale);
                        obj->SetRotation(rot);
                    } else {
                        obj->SetTranslation(point);
                        lich_particle_spin(obj->GetRotation(), RangedRandomFloat(0.0f, PI_f * 2.0f), rot);
                        obj->SetRotation(rot);
                        obj->SetScale(vec3(size * mult));
                    }""")
    for line in (878, 893):
        replace(line, line, """                    sgpi.gain = lich_particle_gain(velocity, size);""")
    replace(947, 962, """        const float interp = game_timer.GetInterpWeight();
        const vec3 camera_position = cam->GetPos();
        // Keep view-dependent sorting out of the next Step/ApplyHits pass.
        std::vector<LichParticleDraw> draw_list;
        draw_list.reserve(particles.size());
        for (auto* particle : particles) {
            auto& p = *particle;
            auto display = LichParticleSample();
            p.cam_dist = lich_particle_interpolate({p.old_position, p.old_size, p.old_color, p.old_rotation},
                                                   ParticleNow(p), interp, camera_position, display);
            p.interp_position = display.pos;
            p.interp_rotation = display.rotation;
            p.interp_size = display.size;
            p.interp_color = display.color;
            draw_list.push_back({p.particle_type->asset_id, p.id, p.cam_dist, particle});
        }
        PROFILER_LEAVE(g_profiler_ctx);
        PROFILER_ENTER(g_profiler_ctx, "Sort particles");
        lich_particle_sort(draw_list.data(), draw_list.size());""")
    replace(1124, 1124, """                        const auto view = ParticleView(cam, scenegraph);
                        const auto style = ParticleStyle(*particle_type);""")
    replace(1130, 1130, """                                Particle* particle = draw_list[index + j].ptr;""")
    replace(1132, 1203, """                                lich_particle_instance(ParticleDisplay(*particle), particle->velocity,
                                                       view, style, transform);""")
    for i in range(964, 1268):
        lines[i-1] = lines[i-1].replace("particles[", "draw_list[").replace("particles.size()", "draw_list.size()")
    replace(1298, 1298, """            if (lich_particle_expired(particles[i]->size, particles[i]->color[3])) deleteParticle(i);""")
    replace(1343, 1370, """    const auto& a = *particle_type_ref;
    const LichEmitter emitter{{a.size_range[0], a.size_range[1]}, {a.rotation_range[0], a.rotation_range[1]},
                              a.color_range[0], a.color_range[1], a.opacity_ramp_time, a.no_rotation};
    auto state = LichParticleState();
    lich_particle_emit(state, emitter, pos, vel, tint, RangedRandomFloat, [](){return rand();});
    SetParticle(*particle, state);
    particle->particle_type = particle_type_ref;""")
    replace(1393, 1393, """    particles.clear();
    particle_map.clear();""")
    replace(1410, 1412, """        lich_particle_tint(particle.color, color);""")
    return "".join(lines)
