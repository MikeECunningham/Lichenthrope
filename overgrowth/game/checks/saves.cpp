// Compare the public serialization paths with a caller that keeps the
// original savefile.h layout. Only the fixture accesses the private digest.
#include <Game/savefile.h>
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <string>
#include <vector>

namespace {
using Bytes = std::vector<uint8_t>;
uint32_t state = 29;
uint32_t step() { return state = state * 1664525u + 1013904223u; }
std::string bytes() {
    std::string s;
    for (unsigned n = step() % 41; n; --n) s.push_back(char(step() >> 24));
    return s;
}
void emit(const Bytes& v) {
    uint32_t count = v.size();
    if (fwrite(&count, sizeof(count), 1, stdout) != 1 ||
        (!v.empty() && fwrite(v.data(), 1, count, stdout) != count)) std::abort();
}
}

#ifndef ORIGINAL
extern "C" SaveFile* lich_game_savefile_script_save_file_assign(SaveFile*, const SaveFile*);
#endif
static void assign(SaveFile& dst, const SaveFile& src) {
#ifdef ORIGINAL
    dst = src;
#else
    if (lich_game_savefile_script_save_file_assign(&dst, &src) != &dst) std::abort();
#endif
}

int main() {
    // Reuse one destination across growth, shrinkage and empty archives.
    SaveFile snapshot{};
    for (int round = 0; round < 128; ++round) {
        SaveFile file{};
        file.levels_.resize(round % 17);
        for (auto& level : file.levels_) {
            level.campaign_id_ = bytes();
            level.save_category_ = bytes();
            level.save_name_ = bytes();
            for (auto& b : level.md5_.val) b = step() >> 24;
            level.data_[std::string("a\0b",3)] = std::string("z\0q",3);
            level.data_int32_["low"] = 0x80000000u;
            level.data_int32_["high"] = 0x7fffffffu;
            for (int j = 0; j < round % 13; ++j) {
                auto key = bytes();
                level.data_[key] = bytes();
                auto& items = level.array_data_[key];
                for (int k = 0; k < j % 7; ++k) items.push_back(bytes());
                level.data_int32_[key] = step();
            }
            if (round == 1) level.data_["long"] = std::string(65535, 'x');
            Bytes payload{2, 4, 6};
            MemWriteFileDescriptor stream(payload);
            if (!level.SerializeToRAM(&stream)) return 2;
            emit(payload);
        }
        Bytes output{1, 3, 5};
        if (!file.SerializeToRAM(&output)) return 3;
        emit(output);
        file.filepath_ = std::string((round * 37) % 100, 'a' + round % 26);
        file.loaded_version = static_cast<uint16_t>(round * 913);
        file.queue_write_in_place_ = (round & 1) != 0;
        assign(snapshot, file);
        assign(snapshot, snapshot);
        if (snapshot.filepath_ != file.filepath_ || snapshot.loaded_version != file.loaded_version ||
            snapshot.queue_write_in_place_ != file.queue_write_in_place_) return 5;
        Bytes replay{1, 3, 5};
        if (!snapshot.SerializeToRAM(&replay) || replay != output) return 6;
        snapshot.filepath_.push_back('!');
        for (auto& level : snapshot.levels_) {
            level.campaign_id_ += "copy";
            level.data_.clear();
            level.data_int32_["high"] = 0;
            for (auto& entry : level.array_data_) entry.second.emplace_back("copy");
            level.md5_.val[0] ^= 255;
        }
        replay = {1, 3, 5};
        if (!file.SerializeToRAM(&replay) || replay != output) return 7;
#ifndef ORIGINAL
        // Reject the whole write if a late level would corrupt a count.
        file.levels_.emplace_back();
        file.levels_.back().data_["key"] = std::string(65536, 'x');
        Bytes previous = output;
        if (file.SerializeToRAM(&output) || output != previous) return 4;
#endif
    }
}
