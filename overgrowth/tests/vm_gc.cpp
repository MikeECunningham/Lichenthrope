// Lichenthrope's collector regression. The same module runs under the SDK
// and Rust with ascending and descending allocation addresses. Standalone,
// never linked into the game.
#include <angelscript.h>
#include <algorithm>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <vector>

namespace {
alignas(64) unsigned char region[16 * 1024 * 1024];
bool recording, descending;
size_t used;

void* allocate(size_t n) {
    if (!recording) return std::malloc(n);
    n = (n + 63) & ~size_t(63);
    if (!n) n = 64;
    used += n;
    assert(used <= sizeof(region));
    return descending ? region + sizeof(region) - used : region + used - n;
}
void release(void* p) {
    uintptr_t byte = reinterpret_cast<uintptr_t>(p);
    uintptr_t base = reinterpret_cast<uintptr_t>(region);
    if (byte < base || byte - base >= sizeof(region)) std::free(p);
}

asIScriptEngine* engine;
std::vector<int> order;
void destroy(int n) {
    // A script destructor can re-enter the VM and ask to collect.
    assert(engine->GarbageCollect(asGC_FULL_CYCLE) == 1);
    order.push_back(n);
}

void invoke(asIScriptModule* module, const char* name, int n) {
    auto* context = engine->CreateContext();
    auto* function = module->GetFunctionByDecl(name);
    assert(function && context);
    assert(context->Prepare(function) == asSUCCESS);
    assert(context->SetArgDWord(0, n) == asSUCCESS);
    assert(context->Execute() == asEXECUTION_FINISHED);
    context->Release();
}

void sample(int phase) {
    asUINT count, destroyed, detected, recent, young;
    engine->GetGCStatistics(&count, &destroyed, &detected, &recent, &young);
    std::printf("stats %d %u %u %u %u %u\n", phase, count, destroyed, detected, recent, young);
    for (asUINT i=0; i<count; ++i) {
        asUINT seq;
        void* obj = nullptr;
        asITypeInfo* type = nullptr;
        assert(engine->GetObjectInGC(i, &seq, &obj, &type) == asSUCCESS);
        assert(obj && type);
        std::printf("%u %s\n", seq, type->GetName());
    }
    asUINT seq = 7;
    void* obj = engine;
    asITypeInfo* type = reinterpret_cast<asITypeInfo*>(engine);
    assert(engine->GetObjectInGC(count, &seq, &obj, &type) == asINVALID_ARG);
    assert(!seq && !obj && !type);
}
}

int main(int argc, char**) {
    descending = argc > 1;
    assert(asSetGlobalMemoryFunctions(allocate, release) == asSUCCESS);
    engine = asCreateScriptEngine();
    assert(engine && engine->SetEngineProperty(asEP_AUTO_GARBAGE_COLLECT, false) == asSUCCESS);
    assert(engine->RegisterGlobalFunction("void destroyed(int)", asFUNCTION(destroy), asCALL_CDECL) >= 0);
    auto* m = engine->GetModule("cycles", asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("objects", R"(
        class Link {
            int label;
            Link@ other;
            ~Link() { destroyed(label); }
        }
        Link@ root;
        void cycle(int n) {
            Link@ a = Link(), b = Link();
            a.label = 2*n;
            b.label = 2*n+1;
            @a.other = b;
            @b.other = a;
            if (n == 24) @root = a;
        }
        void unlink(int n) {
            @root = null;
            Link temp;
            temp.label = n;
        }
    )") >= 0);
    assert(m->Build() == asSUCCESS);
    assert(engine->GarbageCollect(asGC_FULL_CYCLE) == 0);
    sample(0);
    recording = true;
    for (int i=0; i<25; ++i) invoke(m, "void cycle(int)", i);
    recording = false;
    sample(1);
    assert(order.empty());
    assert(engine->GarbageCollect(asGC_FULL_CYCLE) == 0);
    sample(2);
    assert(order.size() == 48);
    std::printf("order");
    for (int label : order) std::printf(" %d", label);
    std::printf("\n");
    std::sort(order.begin(), order.end());
    for (int i=0; i<48; ++i) assert(order[i] == i);
    invoke(m, "void unlink(int)", 50);
    for (int i=0; i<256; ++i) {
        auto flags = i < 11 ? asGC_DESTROY_GARBAGE : i < 70 ? asGC_DETECT_GARBAGE : asGC_ONE_STEP;
        assert(engine->GarbageCollect(flags, i % 4) == 1);
        if (i % 8 == 0) sample(3+i);
    }
    assert(engine->GarbageCollect(asGC_FULL_CYCLE) == 0);
    sample(300);
    assert(order.size() == 51);
    std::sort(order.begin(), order.end());
    for (int i=0; i<51; ++i) assert(order[i] == i);
    engine->ShutDownAndRelease();
    asThreadCleanup();
    return 0;
}
