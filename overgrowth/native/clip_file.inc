// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// Transfer one decoded .anm frame into the engine's asset cache. Rust owns
// all source buffers until this synchronous copy returns.
namespace {
template <class T> struct ClipSpan {
    const T* data;
    size_t count;
    const T* begin() const { return data; }
    const T* end() const { return count ? data + count : data; }
    void copy(vector<T>& out) const {
        if (count)
            out.assign(begin(), end());
    }
};
struct ClipEvent {
    ClipSpan<char> name;
    int bone;
};
struct ClipKey {
    ClipSpan<char> name;
    float weight;
};
struct ClipIK {
    ClipSpan<char> name;
    ClipSpan<int> path;
};
struct ClipFrame {
    int time;
    float rotation;
    vec3 center;
    const mat4* mobility;
    ClipSpan<BoneTransform> bones, inverse;
    ClipSpan<float> weights;
    ClipSpan<BoneTransform> items;
    ClipSpan<int> ids;
    ClipSpan<float> relative;
    ClipSpan<ClipEvent> events;
    ClipSpan<ClipIK> ik;
    ClipSpan<unsigned char> uses_ik;
    ClipSpan<ClipKey> shapes, status;
};
static_assert(_animation_version == 11 && sizeof(mat4) == 64 && sizeof(BoneTransform) == 28 &&
                  sizeof(vec3) == 12 && sizeof(bool) == 1,
              "Review clip_file.rs layout");
extern "C" int lich_clip_file(const unsigned char*, size_t, void*, void (*)(void*, const ClipFrame&), int&,
                              bool&, size_t&);

void appendClipFrame(void* pending, const ClipFrame& f) {
    auto& frames = *static_cast<vector<Keyframe>*>(pending);
    frames.emplace_back();
    auto& k = frames.back();
    k.time = f.time;
    k.rotation = f.rotation;
    k.center_offset = f.center;
    k.use_mobility = f.mobility != nullptr;
    if (f.mobility)
        k.mobility_mat = *f.mobility;
    f.bones.copy(k.bone_mats);
    f.inverse.copy(k.invert_bone_mats);
    f.weights.copy(k.weights);
    f.items.copy(k.weapon_mats);
    f.ids.copy(k.weapon_relative_id);
    f.relative.copy(k.weapon_relative_weight);
    auto name = [](ClipSpan<char> text) { return text.count ? string(text.data, text.count) : string(); };
    for (const auto& event : f.events)
        k.events.push_back({event.bone, name(event.name)});
    if (f.uses_ik.count)
        k.uses_ik.assign(f.uses_ik.begin(), f.uses_ik.end());
    for (const auto& chain : f.ik) {
        k.ik_bones.emplace_back();
        auto& out = k.ik_bones.back();
        out.label = name(chain.name);
        chain.path.copy(out.bone_path);
    }
    for (const auto& key : f.shapes)
        k.shape_keys.push_back({key.weight, name(key.name)});
    for (const auto& key : f.status)
        k.status_keys.push_back({key.weight, name(key.name)});
}
} // namespace

int Animation::ReadFromFile(FILE* file) {
    PROFILER_ZONE(g_profiler_ctx, "Animation::ReadFromFile");
    const long start = ftell(file);
    if (start < 0 || fseek(file, 0, SEEK_END) != 0)
        return kLoadErrorCorruptFile;
    const long end = ftell(file);
    if (end <= start || fseek(file, start, SEEK_SET) != 0)
        return kLoadErrorCorruptFile;
    vector<unsigned char> bytes(size_t(end - start));
    if (fread(bytes.data(), 1, bytes.size(), file) != bytes.size())
        return kLoadErrorCorruptFile;
    vector<Keyframe> pending;
    size_t consumed = 0;
    int ms = 0;
    bool repeat = false;
    const int error =
        lich_clip_file(bytes.data(), bytes.size(), &pending, appendClipFrame, ms, repeat, consumed);
    if (error == 1)
        return kLoadErrorIncompatibleFileVersion;
    if (error == 2)
        sub_error = 1;
    if (error)
        return kLoadErrorCorruptFile;
    if (consumed < bytes.size() && fseek(file, start + long(consumed), SEEK_SET) != 0)
        return kLoadErrorCorruptFile;
    length = ms;
    looping = repeat;
    keyframes.swap(pending);
    return kLoadOk;
}

namespace {
extern "C" bool lich_clip_write(void*, bool (*)(void*, const unsigned char*, size_t), int, bool, size_t,
                                const ClipFrame*);
bool writeClipBytes(void* ctx, const unsigned char* bytes, size_t length) {
    return fwrite(bytes, 1, length, static_cast<FILE*>(ctx)) == length;
}
template <class T> ClipSpan<T> clipSpan(const vector<T>& data) {
    return {data.data(), data.size()};
}
ClipSpan<char> clipSpan(const string& text) {
    return {text.data(), text.size()};
}
} // namespace

void Animation::WriteToFile(FILE* file) {
    if (!lich_clip_write(file, writeClipBytes, length, looping, keyframes.size(), nullptr))
        return;
    vector<ClipEvent> events;
    vector<ClipKey> shapes, status;
    vector<ClipIK> chains;
    for (const auto& frame : keyframes) {
        events.clear();
        shapes.clear();
        status.clear();
        chains.clear();
        for (const auto& event : frame.events)
            events.push_back({clipSpan(event.event_string), event.which_bone});
        for (const auto& chain : frame.ik_bones)
            chains.push_back({clipSpan(chain.label), clipSpan(chain.bone_path)});
        for (const auto& item : frame.shape_keys)
            shapes.push_back({clipSpan(item.label), item.weight});
        for (const auto& item : frame.status_keys)
            status.push_back({clipSpan(item.label), item.weight});
        const ClipFrame view = {frame.time,
                                frame.rotation,
                                frame.center_offset,
                                frame.use_mobility ? &frame.mobility_mat : nullptr,
                                clipSpan(frame.bone_mats),
                                {},
                                clipSpan(frame.weights),
                                clipSpan(frame.weapon_mats),
                                clipSpan(frame.weapon_relative_id),
                                clipSpan(frame.weapon_relative_weight),
                                clipSpan(events),
                                clipSpan(chains),
                                {},
                                clipSpan(shapes),
                                clipSpan(status)};
        if (!lich_clip_write(file, writeClipBytes, length, looping, keyframes.size(), &view))
            return;
    }
}
