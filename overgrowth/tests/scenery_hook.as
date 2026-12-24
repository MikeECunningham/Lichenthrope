// Exercise separate placement pages, reinserted colliders and physics ordering.
int frame = 0;
int first = -1;
int middle = -1;
int transient = -1;
int last = -1;
vec3 origin;
vec3 moving_origin;
vec3 transient_origin;
void Init(string level_name) {}
void Update(int paused) {
    if (paused != 0) return;
    ++frame;
    if (frame == 80) {
        array<int>@ ids = GetObjectIDs();
        int count = 0;
        for (uint i = 0; i < ids.length(); ++i) {
            Object@ prop = ReadObjectFromID(ids[i]);
            if (prop.GetType() != _env_object || !prop.GetEnabled()) continue;
            ++count;
            if (first == -1) {
                first = ids[i];
                origin = prop.GetTranslation();
            }
            if (middle == -1 && i >= ids.length() / 2) {
                middle = ids[i];
                moving_origin = prop.GetTranslation();
            }
            if (transient == -1 && i >= ids.length() / 4) {
                transient = ids[i];
                transient_origin = prop.GetTranslation();
            }
            last = ids[i];
        }
        Log(info, "Scenery checkpoint initialized " + count + " props");
    }
    if (first < 0 || last == first) return;
    // Neither checkpoint sees a different transform. The motion itself
    // withdraws the declaration for this page for the rest of the chapter.
    if (transient >= 0 && frame == 154) {
        ReadObjectFromID(transient).SetTranslation(transient_origin + vec3(0.0f, 0.25f, 0.0f));
    }
    if (transient >= 0 && frame == 169) {
        ReadObjectFromID(transient).SetTranslation(transient_origin);
        Log(info, "Scenery checkpoint transient edit");
    }
    if (frame == 311) {
        ReadObjectFromID(first).SetTranslation(origin + vec3(1.25f, 0.5f, -0.625f));
        Log(info, "Scenery checkpoint moved");
    }
    // Change a row well inside the cached checksum, including tick 600
    // and the correction starting at tick 539. The endpoints alone can
    // share a block with the always-changing actor or rule stream.
    if (middle >= 0 && frame >= 480 && frame <= 672) {
        float rise = float(672 - frame) / 256.0f;
        ReadObjectFromID(middle).SetTranslation(moving_origin + vec3(0.0f, rise, 0.0f));
        if (frame == 600) Log(info, "Scenery checkpoint animated");
    }
    if (frame == 542) {
        ReadObjectFromID(last).SetEnabled(false);
        Log(info, "Scenery checkpoint disabled");
    }
    if (frame == 806) {
        ReadObjectFromID(first).SetCollisionEnabled(false);
        ReadObjectFromID(last).SetEnabled(true);
        Log(info, "Scenery checkpoint reinserted");
    }
    if (frame == 1129) {
        ReadObjectFromID(first).SetCollisionEnabled(true);
        ReadObjectFromID(first).SetTranslation(origin);
        Log(info, "Scenery checkpoint restored");
    }
}
