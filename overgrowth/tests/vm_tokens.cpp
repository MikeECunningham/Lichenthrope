// Standalone compiler comparison. No scripts are executed here.
#include "as_scriptengine.h"
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <fstream>
#include <iterator>
#include <string>

static void scan(asCScriptEngine *engine, unsigned index, const std::string &source) {
    size_t offset = 0;
    while (offset < source.size()) {
        size_t length = 0;
        asETokenClass category;
        const char *p = source.data() + offset;
        auto kind = engine->tok.GetToken(p, source.size()-offset, &length, &category);
        asUINT public_length = 0;
        auto public_category = engine->ParseToken(p, source.size()-offset, &public_length);
        if (!length || length > source.size()-offset ||
            public_category != category || public_length != length)
            std::abort();
        std::uint32_t record[] = {index, (unsigned)offset, (unsigned)length,
                                 unsigned(kind) << 8 | unsigned(category)};
        if (std::fwrite(record, sizeof record, 1, stdout) != 1) std::abort();
        offset += length;
    }
}

int main(int argc, char **argv) {
    auto *engine = static_cast<asCScriptEngine*>(asCreateScriptEngine());
    std::string sample = "\xef\xbb\xbf \t\n";
    for (auto &word : tokenWords) {
        std::string key(word.word);
        sample += key + " " + key + "_x " + key + "2 " + key + "\xc3\xa8\n";
    }
    sample += "/* a */ // abc\n .5F 0E-3 0x0B 0o7 0D18 0B101 1.2e-3F 1..2\n";
    sample += "'a' 'b\\'c' \"s\\\\\" \"\"\"hello\nworld\"\"\" &inout !is_ !is \n";
    sample += "default: string test = \"unterminated";
    for (int unicode = 0; unicode <= 1; ++unicode) {
        if (engine->SetEngineProperty(asEP_ALLOW_UNICODE_IDENTIFIERS, unicode) < 0) return 2;
        scan(engine, 0, sample);
    }
    engine->SetEngineProperty(asEP_ALLOW_UNICODE_IDENTIFIERS, 0);
    for (int i=1; i<argc; ++i) {
        std::ifstream file(argv[i], std::ios::binary);
        if (!file) return 3;
        std::string text((std::istreambuf_iterator<char>(file)), {});
        scan(engine, i, text);
    }
    engine->ShutDownAndRelease();
}
