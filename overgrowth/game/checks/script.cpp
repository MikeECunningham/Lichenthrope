// Compile with the headers and VM used by the client. Compare the entire
// sequence twice in isolated engines, once per caller ABI.
#include "../abi/script_member.h"
#include <cassert>
#include <cstdio>
#include <cstring>
#include <vector>

struct Buffer final : asIBinaryStream {
    std::vector<unsigned char> data;
    size_t offset = 0;
    int Read(void* dst, asUINT size) override {
        assert(size <= data.size() - offset);
        std::memcpy(dst, data.data() + offset, size);
        offset += size;
        return 0;
    }
    int Write(const void* src, asUINT size) override {
        auto bytes = static_cast<const unsigned char*>(src);
        data.insert(data.end(), bytes, bytes + size);
        return 0;
    }
};

static asUINT rotate(asUINT n) { return (n << 7) | (n >> 25); }
static void visit(asIScriptContext* ctx, asUINT* count) {
    assert(ctx == asGetActiveContext());
    assert(ctx->GetUserData() == count);
    assert(ctx->GetFunction());
    ++*count;
}
extern "C" asUINT run_script(asIScriptEngine*, asSFuncPtr*, asSFuncPtr*, asUINT*,
                              asIBinaryStream*, const char*, const char*);

static asUINT reference(asIScriptEngine* engine, asSFuncPtr* func, asSFuncPtr* hook,
                        asUINT* count, asIBinaryStream* stream, const char* module, const char* source) {
    assert(engine->RegisterGlobalFunction("uint rotate(uint)", *func, asCALL_CDECL) >= 0);
    auto code = engine->GetModule(module, asGM_ALWAYS_CREATE);
    assert(code->AddScriptSection("logic", source, std::strlen(source)) == 0);
    assert(code->Build() == 0);
    assert(code->SaveByteCode(stream) == 0);
    code->Discard();
    code = engine->GetModule(module, asGM_ALWAYS_CREATE);
    assert(code->LoadByteCode(stream) == 0);
    auto tick = code->GetFunctionByDecl("uint tick(uint)");
    auto ctx = engine->CreateContext();
    assert(ctx->SetUserData(count) == nullptr);
    assert(ctx->SetLineCallback(*hook, count, asCALL_CDECL) == 0);
    asUINT state = 0;
    for (asUINT i = 0; i < 8192; ++i) {
        assert(ctx->Prepare(tick) == 0);
        assert(ctx->SetArgDWord(0, i) == 0);
        assert(ctx->Execute() == asEXECUTION_FINISHED);
        state ^= ctx->GetReturnDWord();
        if (i == 4095) ctx->ClearLineCallback();
    }
    assert(ctx->Release() == 0);
    return state;
}

int main() {
    static_assert(asGM_ALWAYS_CREATE == 2 && asCALL_CDECL == 0 && asEXECUTION_FINISHED == 0);
    const char* source = "uint x = 42;\nuint tick(uint a) {\n x = rotate(x) + a;\n return x;\n}";
    asUINT seen[2] = {}, result[2] = {};
    Buffer stream[2];
    auto func = asFUNCTION(rotate);
    auto hook = asFUNCTION(visit);
    for (int i = 0; i < 2; ++i) {
        auto engine = asCreateScriptEngine();
        assert(engine);
        result[i] = (i ? run_script : reference)(engine, &func, &hook, &seen[i], &stream[i], "test", source);
        assert(engine->ShutDownAndRelease() == 0);
    }
    assert(result[0] == result[1] && seen[0] > 0 && seen[0] == seen[1]);
    assert(stream[0].data == stream[1].data && stream[0].offset == stream[1].offset);
    std::printf("Matched 8192 VM calls, %u line callbacks and %zu saved bytecode bytes\n",
                seen[0], stream[0].data.size());
}
