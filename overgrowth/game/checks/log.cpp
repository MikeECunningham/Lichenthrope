#include <cassert>
#include <cmath>
#include <cstdint>
#include <Logging/logdata.h>
#include <Math/ivec2.h>
#include <Math/quaternions.h>
#include <XML/Parsers/musicxmlparser.h>
MusicXMLParser::Segment::Segment() = default;
MusicXMLParser::Song::Song() = default;
static_assert(sizeof(MusicXMLParser::Segment) == 288);
static_assert(offsetof(MusicXMLParser::Segment, path) == 32);
static_assert(offsetof(MusicXMLParser::Song, segments) == 352);
namespace LogSystem {
LogTypeMask enabledLogTypes = 0;
LogData::LogData(LogType type, const char*, const char*, int) : m_message_pos(0), m_type(type) {}
LogData::~LogData() = default;
}
quaternion::quaternion(float x, float y, float z, float w): entries{x,y,z,w} {}
struct Name {
    char name[24];
    operator const char*() const {return name;}
};
extern "C" size_t render(size_t tag, size_t pos, bool enabled, const void* object, void* dest);

int main() {
    using namespace LogSystem;
    LogData a(info, "", "", 0);
    char output[MESSAGE_LENGTH];
    MusicXMLParser::Song song;
    std::strcpy(song.name, "The road");
    MusicXMLParser::Segment segment;
    std::strcpy(segment.name, "Gathering");
    std::strcpy(segment.path, "Data/Music/Overgrowth/one.ogg");
    unsigned cases = 0;
    auto compare = [&](size_t tag, const auto& v, size_t pos) {
        std::memset(a.m_message, '!', MESSAGE_LENGTH);
        if (pos < MESSAGE_LENGTH) a.m_message[pos] = '\0';
        a.m_message_pos = pos;
        a << v;
        // Same finalization as LogData's destructor, before any handler runs.
        a.m_message[MESSAGE_LENGTH-2] = '\n';
        a.m_message[MESSAGE_LENGTH-1] = '\0';
        const size_t size = render(tag, pos, (enabledLogTypes & info) != 0, &v, output);
        if (size != std::strlen(a.m_message) || std::memcmp(a.m_message, output, size)) {
            std::fprintf(stderr, "log tag %zu position %zu expected %zu got %zu\n",
                         tag, pos, std::strlen(a.m_message), size);
            std::abort();
        }
        ++cases;
    };
    uint32_t v = 42;
    char text[] = "change of level";
    for (size_t i = 0; i < 8192; ++i) {
        v = v * 1664525 + 1013904223;
        float x;
        std::memcpy(&x, &v, 4);
        const size_t pos = i % 2 ? MESSAGE_LENGTH + 2 - i % 40 : i;
        enabledLogTypes = (i % 7) ? info : error;
        compare(0, int(v), pos);
        compare(1, v, pos);
        compare(2, long(v) * -2147483647L, pos);
        compare(3, uint64_t(v) << 32, pos);
        compare(4, uint16_t(v), pos);
        compare(5, i % 4 > 1, pos);
        compare(6, x, pos);
        compare(7, uint8_t(v), pos);
        compare(8, i % 3 ? text : static_cast<char*>(nullptr), pos);
        compare(9, i % 5 ? &a : nullptr, pos);
        compare(10, ivec2(int(v), int(i)), pos);
        compare(11, vec3(x, 0.f, -x), pos);
        compare(12, vec4(0.f, x, -x, 100.f), pos);
        compare(13, quaternion(1.f, x, -0.f, -x), pos);
        compare(14, Name{"Script/level.as"}, pos);
        song.segments.resize(i % 19, segment);
        compare(16, segment, pos);
        compare(17, song, pos);
    }
    std::printf("Matched %u log insertions and truncation boundaries\n", cases);
}
