// Source/Game/savefile.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0

namespace {
template<class T> struct SaveSpan {
    const T* data;
    size_t size;
};
using SaveBytes = SaveSpan<uint8_t>;
template<class T> struct SaveEntry {
    SaveBytes key;
    T value;
};
struct SaveLevelView {
    SaveBytes key[3];
    uint128_holder digest;
    SaveSpan<SaveEntry<SaveBytes>> strings;
    SaveSpan<SaveEntry<SaveSpan<SaveBytes>>> arrays;
    SaveSpan<SaveEntry<int32_t>> integers;
};
extern "C" {
    bool lich_save_header(size_t, void*, bool (*)(void*, SaveBytes));
    bool lich_save_level(const SaveLevelView*, bool, void*, bool (*)(void*, SaveBytes));
    bool lich_save_read(SaveBytes, void*, bool (*)(void*, const SaveLevelView*), uint16_t*);
}

SaveBytes SaveStringView(const std::string& text) {
    return {reinterpret_cast<const uint8_t*>(text.data()), text.size()};
}
std::string SaveString(SaveBytes text) {
    return std::string(reinterpret_cast<const char*>(text.data), text.size);
}
bool AppendSave(void* target, SaveBytes data) {
    return data.size <= INT_MAX &&
           static_cast<MemWriteFileDescriptor*>(target)->WriteBytes(data.data, int(data.size));
}

// SavedLevel owns the private 16-byte field, which scripts cannot access.
// Its archive transfers that field too, without changing savefile.h or its ABI.
struct LevelArchive final : MemWriteFileDescriptor {
    const SaveLevelView* input;
    LevelArchive(std::vector<uint8_t>& storage, const SaveLevelView* level = nullptr)
        : MemWriteFileDescriptor(storage), input(level) {}
};

bool ImportLevel(void* target, const SaveLevelView* input) {
    auto& levels = *static_cast<std::vector<SavedLevel>*>(target);
    levels.emplace_back();
    std::vector<uint8_t> unused;
    LevelArchive archive(unused, input);
    return levels.back().SerializeToRAM(&archive);
}

bool ReadSaveBytes(const std::string& path, std::vector<uint8_t>& bytes) {
    DiskFileDescriptor file;
    if (!file.Open(path, "rb")) return false;
    const int size = file.GetSize();
    if (size <= 0) return false;
    bytes.resize(size);
    return file.ReadBytes(bytes.data(), size);
}
std::string GetTemporaryPath(const std::string& path) { return path + "_temp"; }
}  // namespace

bool SavedLevel::SerializeToRAM(MemWriteFileDescriptor* file) {
    auto* archive = dynamic_cast<LevelArchive*>(file);
    if (archive && archive->input) {
        const auto& level = *archive->input;
        SetKey(SaveString(level.key[0]), SaveString(level.key[1]), SaveString(level.key[2]));
        md5_ = level.digest;
        for (size_t i = 0; i < level.strings.size; ++i) {
            const auto& item = level.strings.data[i];
            SetValue(SaveString(item.key), SaveString(item.value));
        }
        for (size_t i = 0; i < level.arrays.size; ++i) {
            const auto& item = level.arrays.data[i];
            auto& values = array_data_[SaveString(item.key)];
            for (size_t j = 0; j < item.value.size; ++j)
                values.emplace_back(SaveString(item.value.data[j]));
        }
        for (size_t i = 0; i < level.integers.size; ++i) {
            const auto& item = level.integers.data[i];
            SetInt32Value(SaveString(item.key), item.value);
        }
        return true;
    }

    // Iterate the native std::maps in their existing byte ordering. String
    // payloads are borrowed for this call only, including any embedded NUL.
    std::vector<SaveEntry<SaveBytes>> strings;
    std::vector<std::vector<SaveBytes>> items(array_data_.size());
    std::vector<SaveEntry<SaveSpan<SaveBytes>>> arrays;
    std::vector<SaveEntry<int32_t>> integers;
    for (const auto& pair : data_)
        strings.push_back({SaveStringView(pair.first), SaveStringView(pair.second)});
    for (const auto& pair : array_data_) {
        auto& values = items[arrays.size()];
        for (const auto& value : pair.second) values.push_back(SaveStringView(value));
        arrays.push_back({SaveStringView(pair.first), {values.data(), values.size()}});
    }
    for (const auto& pair : data_int32_)
        integers.push_back({SaveStringView(pair.first), static_cast<int32_t>(pair.second)});
    const SaveLevelView view{
        {SaveStringView(campaign_id_), SaveStringView(save_category_), SaveStringView(save_name_)},
        md5_, {strings.data(), strings.size()}, {arrays.data(), arrays.size()},
        {integers.data(), integers.size()}};
    return lich_save_level(&view, archive != nullptr, file, AppendSave);
}

bool SaveFile::SerializeToRAM(std::vector<uint8_t>* output) {
    std::vector<uint8_t> bytes;
    LevelArchive file(bytes);
    if (!lich_save_header(levels_.size(), static_cast<MemWriteFileDescriptor*>(&file), AppendSave))
        return false;
    for (auto& level : levels_) {
        if (!level.SerializeToRAM(&file)) return false;
    }
    output->insert(output->end(), bytes.begin(), bytes.end());
    return true;
}

bool SaveFile::ReadFromFile(const std::string& path) {
    filepath_ = path;
    std::vector<uint8_t> bytes;
    if (!ReadSaveBytes(path, bytes) && !ReadSaveBytes(GetTemporaryPath(path), bytes)) return false;
    // The original LoadFromRAM(void*) discarded the buffer length. Its
    // only caller now passes the length and commits a complete parse.
    std::vector<SavedLevel> pending;
    uint16_t version;
    if (!lich_save_read({bytes.data(), bytes.size()}, &pending, ImportLevel, &version)) {
        LOGE << "Invalid, truncated or unsupported save: " << path << std::endl;
        return false;
    }
    levels_.swap(pending);
    loaded_version = version;
    return true;
}

bool SaveFile::WriteToFile(const std::string& path) {
    std::vector<uint8_t> bytes;
    if (!SerializeToRAM(&bytes) || bytes.size() > INT_MAX) return false;
    DiskFileDescriptor file;
    if (!file.Open(path, "wb")) return false;
    const bool written = file.WriteBytes(bytes.data(), int(bytes.size()));
    return file.Close() && written;
}
