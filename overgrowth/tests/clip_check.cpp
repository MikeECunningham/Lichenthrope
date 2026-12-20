// Real .anm differential tests. The caller supplies locally installed assets.
// Include the untouched reader from animation.cpp first. Never call that
// reader on fuzzed input, as it trusts all embedded allocation sizes.
struct ReferenceClip {
    int length = 0, sub_error = 0;
    bool looping = false;
    vector<Keyframe> keyframes;
    void clear();
    void CalcInvertBoneMats();
    void Center();
    void RecalcCaches();
    int ReadFromFile(FILE*);
    void WriteToFile(FILE*);
};
struct ConvertedClip : ReferenceClip {
    int ReadFromFile(FILE*);
    void WriteToFile(FILE*);
};

static int checkClips() {
    size_t files = 0, frames = 0, transforms = 0, changed = 0;
    float worst = 0;
    string file;
    std::unique_ptr<FILE, int (*)(FILE*)> scratch(tmpfile(), fclose);
    if (!scratch)
        return 1;
    auto encode = [&](auto& clip) {
        rewind(scratch.get());
        clip.WriteToFile(scratch.get());
        const long bytes = ftell(scratch.get());
        vector<unsigned char> data;
        if (bytes > 0) {
            data.resize(bytes);
            rewind(scratch.get());
            if (fread(data.data(), 1, data.size(), scratch.get()) != data.size())
                data.clear();
        }
        return data;
    };
    while (std::getline(std::cin, file)) {
        FILE* stream = fopen(file.c_str(), "rb");
        if (!stream)
            return 1;
        ReferenceClip original;
        ConvertedClip port;
        const int a = original.ReadFromFile(stream);
        const long consumed = ftell(stream);
        rewind(stream);
        const int b = port.ReadFromFile(stream);
        const long consumed_port = ftell(stream);
        fclose(stream);
        auto failure = [&](const char* field) {
            std::cerr << "Clip difference in " << field << " for " << file << std::endl;
            return 1;
        };
        if (a != kLoadOk || b != a || consumed != consumed_port || original.length != port.length ||
            original.looping != port.looping || original.keyframes.size() != port.keyframes.size())
            return failure("header");
        // Serialize identical sampled input so differences in portable trig
        // never hide a mismatch in the version 11 file encoding itself.
        const auto encoded = encode(port);
        if (encoded.empty() || encode(static_cast<ReferenceClip&>(port)) != encoded)
            return failure("v11 writer");
        ++files;
        for (size_t i = 0; i < original.keyframes.size(); ++i) {
            const auto& x = original.keyframes[i];
            const auto& y = port.keyframes[i];
            ++frames;
            auto numbers = [&](const void* first, const void* second, size_t count) {
                if (memcmp(first, second, count * 4) == 0)
                    return true;
                ++changed;
                for (size_t n = 0; n < count; ++n) {
                    float left, right;
                    memcpy(&left, static_cast<const char*>(first) + 4 * n, 4);
                    memcpy(&right, static_cast<const char*>(second) + 4 * n, 4);
                    const float diff = std::abs(left - right);
                    worst = std::max(worst, diff);
                    if (!(diff <= 0.00001f))
                        return false;
                }
                return true;
            };
            auto bones = [&](const auto& a, const auto& b) {
                if (a.size() != b.size())
                    return false;
                transforms += a.size();
                for (size_t j = 0; j < a.size(); ++j)
                    if (!numbers(&a[j], &b[j], 7))
                        return false;
                return true;
            };
            if (x.time != y.time || x.weights != y.weights || x.use_mobility != y.use_mobility ||
                x.weapon_relative_weight != y.weapon_relative_weight ||
                x.weapon_relative_id != y.weapon_relative_id ||
                (x.use_mobility && memcmp(&x.mobility_mat, &y.mobility_mat, sizeof(mat4)) != 0))
                return failure("metadata");
            if (!numbers(&x.rotation, &y.rotation, 1) || !numbers(&x.center_offset, &y.center_offset, 3))
                return failure("motion");
            if (!bones(x.bone_mats, y.bone_mats) || !bones(x.invert_bone_mats, y.invert_bone_mats) ||
                !bones(x.weapon_mats, y.weapon_mats))
                return failure("pose");
            if (x.events.size() != y.events.size() || x.ik_bones.size() != y.ik_bones.size() ||
                x.uses_ik != y.uses_ik)
                return failure("paths");
            for (size_t j = 0; j < x.events.size(); ++j)
                if (x.events[j].which_bone != y.events[j].which_bone ||
                    x.events[j].event_string != y.events[j].event_string)
                    return failure("events");
            for (size_t j = 0; j < x.ik_bones.size(); ++j)
                if (x.ik_bones[j].bone_path != y.ik_bones[j].bone_path ||
                    x.ik_bones[j].label != y.ik_bones[j].label)
                    return failure("IK");
            auto labels = [](const auto& a, const auto& b) {
                if (a.size() != b.size())
                    return false;
                for (size_t j = 0; j < a.size(); ++j)
                    if (a[j].label != b[j].label || a[j].weight != b[j].weight)
                        return false;
                return true;
            };
            if (!labels(x.shape_keys, y.shape_keys) || !labels(x.status_keys, y.status_keys))
                return failure("tracks");
        }
    }
    std::cout << files << " clips, " << frames << " frames, " << transforms << " transforms, " << changed
              << " motion or pose fields differ in bytes, max absolute error " << worst << std::endl;
    return !files;
}
