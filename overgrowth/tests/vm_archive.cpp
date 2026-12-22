// Differential check for the AngelScript compiler and bytecode archive.
// This executable is only used by the standalone test harness.
#include <angelscript.h>
#include <cassert>
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <thread>
#include <vector>

struct Stream final : asIBinaryStream {
    size_t pos = 0;
    std::vector<unsigned char> bytes;
    bool yield = false;
    int Read(void *out, asUINT n) override {
        if (n > bytes.size() - pos) return -1;
        if (n) std::memcpy(out, bytes.data() + pos, n);
        pos += n;
        return 0;
    }
    int Write(const void *data, asUINT n) override {
        auto *p = static_cast<const unsigned char*>(data);
        if (n) bytes.insert(bytes.end(), p, p + n);
        if (yield) std::this_thread::yield();
        return 0;
    }
};

static void report(const asSMessageInfo *m, void*) {
    fprintf(stderr,"%s:%d:%d %s\n",m->section,m->row,m->col,m->message);
}

struct Item { int pad, n; };
struct Packet {
    int id;
    Item first;
    Item *other;
    int extra;
};

static const char *source = R"asm(
namespace Rule {
    enum Team { Blue = 1, Green = 4 }
    int number(Team team, int score = 6) {
        switch (team) {
            case Blue: return score + 10;
            case Green: return score - 2;
            default: break;
        }
        return 0;
    }
    class Counter {
        int count;
        Counter(int n) { count = n; }
        void advance(int n) { count += n; }
    }
}
int apply() {
    // QWORD immediates, a global reference, a heap allocation and a
    // handle can all land on odd DWORD boundaries in the bytecode.
    uint64 tag = 0x0123456789ABCDEF;
    double scale = 0.125;
    Rule::Counter@ check = Rule::Counter(packet.id);
    if ((tag >> 32) != 0x01234567 || int(scale * check.count * 8.0) != packet.id)
        return -1;
    Rule::Counter total(packet.first);
    // Access different fields between pairs of composite instructions.
    total.advance(packet.extra);
    total.advance(packet.other);
    total.advance(Rule::number(Rule::Green));
    total.advance(Rule::number(Rule::Blue, packet.first));
    return total.count + packet.id;
}
)asm";

struct Scenario {
    Item indirect = {0, 13};
    Packet packet = {7, {0, 11}, &indirect, 34};
    asIScriptEngine *engine = asCreateScriptEngine();
    asIScriptModule *module = nullptr;

    Scenario() {
        assert(engine);
        assert(engine->SetMessageCallback(asFUNCTION(report),nullptr,asCALL_CDECL) >= 0);
        assert(engine->RegisterObjectType("Packet",0,asOBJ_REF|asOBJ_NOCOUNT) >= 0);
        assert(engine->RegisterObjectProperty("Packet","int id",offsetof(Packet,id)) >= 0);
        assert(engine->RegisterObjectProperty("Packet","int extra",offsetof(Packet,extra)) >= 0);
        assert(engine->RegisterObjectProperty("Packet","int first",offsetof(Item,n),offsetof(Packet,first)) >= 0);
        assert(engine->RegisterObjectProperty("Packet","int other",offsetof(Item,n),offsetof(Packet,other),true) >= 0);
        assert(engine->RegisterGlobalProperty("Packet packet",&packet) >= 0);
        module = engine->GetModule("src",asGM_ALWAYS_CREATE);
        assert(module->AddScriptSection("rules",source) >= 0);
        assert(module->Build() >= 0);
        execute(module);
    }
    void execute(asIScriptModule *m) {
        auto *ctx = engine->CreateContext();
        assert(ctx->Prepare(m->GetFunctionByDecl("int apply()")) >= 0);
        assert(ctx->Execute() == asEXECUTION_FINISHED);
        assert(ctx->GetReturnDWord() == 90);
        ctx->Release();
    }
    Stream save(bool strip, bool yield = false) {
        Stream output;
        output.yield = yield;
        assert(module->SaveByteCode(&output,strip) >= 0);
        assert(!output.bytes.empty());
        return output;
    }
    void restore(Stream &input, bool strip) {
        bool stripped = !strip;
        auto *dest = engine->GetModule("dest",asGM_ALWAYS_CREATE);
        assert(dest->LoadByteCode(&input,&stripped) >= 0);
        assert(input.pos == input.bytes.size() && stripped == strip);
        execute(dest);
    }
    ~Scenario() {engine->ShutDownAndRelease();}
};

int main(int argc, char**) {
    Scenario first, second;
    for (bool strip : {false,true}) {
        auto reference = first.save(strip);
        assert(reference.bytes == second.save(strip).bytes);
        first.restore(reference,strip);
        if (argc > 1) {
            // Invite the other engine to serialize fields between a
            // composite prefix and the matching offset instruction.
            auto repeat = [&](Scenario &s) {
                for (int i=0;i<32;++i) assert(s.save(strip,true).bytes == reference.bytes);
                asThreadCleanup();
            };
            std::thread a(repeat,std::ref(first)), b(repeat,std::ref(second));
            a.join();
            b.join();
        }
        assert(fwrite(reference.bytes.data(),1,reference.bytes.size(),stdout) == reference.bytes.size());
    }
}
