// Test both the public allocator ABI and the compiler's two recycling pools.
// Report allocation IDs in place of pointers so ASLR cannot affect the trace.
#include <cstdio>
#include <cstdlib>
#include <vector>
#include <unordered_map>
#include "as_memory.h"
#include "as_bytecode.h"

static unsigned next;
static std::unordered_map<void*, unsigned> live;
static bool trace = true;

static void check(bool ok) { if (!ok) std::abort(); }

static void *acquire(size_t bytes) {
    auto *p = std::malloc(bytes);
    check(p && live.emplace(p, ++next).second);
    if (trace) std::printf("alloc %u %zu\n", next, bytes);
    return p;
}

static void release(void *p) {
    if (p) {
        auto slot = live.find(p);
        check(slot != live.end());
        if (trace) std::printf("free %u\n", slot->second);
        live.erase(slot);
        std::free(p);
    }
}

static void cycle(asCMemoryMgr &manager, unsigned n) {
    std::vector<void *> nodes, instructions;
    for (unsigned i = 0; i < n; ++i) {
        nodes.push_back(manager.AllocScriptNode());
        instructions.push_back(manager.AllocByteInstruction());
    }
    for (unsigned i = 0; i < n; ++i) {
        manager.FreeScriptNode(nodes[i]);
        manager.FreeByteInstruction(instructions[i]);
    }
    for (unsigned i = n; i > 0; --i) {
        check(nodes[i-1] == manager.AllocScriptNode());
        check(instructions[i-1] == manager.AllocByteInstruction());
    }
    for (unsigned i = n; i > 0; --i) {
        manager.FreeByteInstruction(instructions[i-1]);
        manager.FreeScriptNode(nodes[i-1]);
    }
}

int main() {
    check(asSetGlobalMemoryFunctions(acquire, release) == 0);
    asFreeMem(asAllocMem(23));
    {
        asCMemoryMgr manager;
        cycle(manager, 3);
        cycle(manager, 105);
        manager.FreeUnusedMemory();
        check(live.empty());
        cycle(manager, 7);
    }
    check(live.empty());
    trace = false;
    // Go through both compilation and execution. Heap ordering during engine
    // shutdown isn't public, but every block must return to the right hooks.
    auto *engine = asCreateScriptEngine();
    auto *module = engine->GetModule("test", asGM_ALWAYS_CREATE);
    check(module->AddScriptSection("test", "int square() { int k=5; return k*k; }") >= 0);
    check(module->Build() >= 0);
    auto *ctx = engine->CreateContext();
    check(ctx->Prepare(module->GetFunctionByName("square")) >= 0);
    check(ctx->Execute() == asEXECUTION_FINISHED && ctx->GetReturnDWord() == 25);
    ctx->Release();
    engine->ShutDownAndRelease();
    check(asResetGlobalMemoryFunctions() == 0);
    check(live.empty());
    auto before = next;
    asFreeMem(asAllocMem(11));
    check(before == next);
    std::puts("all script blocks released");
}
