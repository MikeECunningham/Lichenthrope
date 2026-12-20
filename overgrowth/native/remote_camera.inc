struct LichCamera {
    vec3 position, flat, facing, up;
    float x, y;
    PlayerID player;
};
static_assert(sizeof(LichCamera)==60 && offsetof(LichCamera, player)==56, "Check remote camera layout");
extern "C" {
    binn* lich_view_write(const LichCamera*, bool);
    bool lich_view_read(binn*, LichCamera*);
}
binn* CameraTransformMessage::Serialize(void* object) {
    const auto& m = *static_cast<CameraTransformMessage*>(object);
    const LichCamera view{m.position, m.flat_facing, m.facing, m.up, m.x_rotation, m.y_rotation, m.player_id};
    return lich_view_write(&view, m.compact);
}
void CameraTransformMessage::Deserialize(void* object, binn* l) {
    auto& m = *static_cast<CameraTransformMessage*>(object);
    LichCamera view{vec3(),vec3(),vec3(),vec3(),0,0,PlayerID()};
    m.valid = lich_view_read(l, &view);
    if (!m.valid) return;
    m.position=view.position;
    m.flat_facing=view.flat;
    m.facing=view.facing;
    m.up=view.up;
    m.x_rotation=view.x;
    m.y_rotation=view.y;
    m.player_id=view.player;
}
