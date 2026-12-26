// Standalone AngelScript embedding tests for arguments and temporary lifetimes.
#include <angelscript.h>
#include <cassert>
#include <cstring>
#include <new>
#include <string>
#include <vector>

extern "C" void borrow_literals(const void *);
extern "C" void mark_copy(asIScriptEngine *, int, size_t);

namespace {
struct Factory final : asIStringFactory {
    const std::string literal = "a long shared string to test";
    int refs = 0;
    const void *GetStringConstant(const char *s, asUINT n) override {
        assert(std::string(s, n) == literal);
        ++refs;
        return &literal;
    }
    int ReleaseStringConstant(const void *s) override {
        assert(s == &literal);
        --refs;
        return 0;
    }
    int GetRawStringData(const void *s, char *out, asUINT *length) const override {
        assert(s == &literal);
        if (length) *length = static_cast<asUINT>(literal.size());
        if (out) std::memcpy(out, literal.data(), literal.size());
        return 0;
    }
};
Factory shared, ordinary;
int copies = 0;
void init(void *out) { new (out) std::string(); }
void copy(const std::string &v, void *out) {
    new (out) std::string(v);
    ++copies;
}
void destroy(std::string *v) { v->~basic_string(); }
int read_only(const std::string &v) {
    assert(v == shared.literal && &v != &ordinary.literal);
    return &v == &shared.literal ? 1 : 0;
}
void change(std::string &v) {
    assert(&v != &shared.literal && &v != &ordinary.literal);
    v = "altered";
}
int check(Factory &factory) {
    auto *e = asCreateScriptEngine();
    assert(e->RegisterObjectType("string", sizeof(std::string), asOBJ_VALUE | asOBJ_APP_CLASS_CDK) >= 0);
    assert(e->RegisterStringFactory("string", &factory) >= 0);
    assert(e->RegisterObjectBehaviour("string", asBEHAVE_CONSTRUCT, "void f()",
                                       asFUNCTION(init), asCALL_CDECL_OBJLAST) >= 0);
    assert(e->RegisterObjectBehaviour("string", asBEHAVE_CONSTRUCT, "void f(const string &in)",
                                       asFUNCTION(copy), asCALL_CDECL_OBJLAST) >= 0);
    assert(e->RegisterObjectBehaviour("string", asBEHAVE_DESTRUCT, "void f()",
                                       asFUNCTION(destroy), asCALL_CDECL_OBJLAST) >= 0);
    assert(e->RegisterGlobalFunction("int inspect(const string &in)", asFUNCTION(read_only), asCALL_CDECL) >= 0);
    assert(e->RegisterGlobalFunction("void change(string &in)", asFUNCTION(change), asCALL_CDECL) >= 0);
    auto *m = e->GetModule("literals", asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("test", R"(
        int forward(const string &in value) { return inspect(value); }
        int probe() {
            int n = inspect("a long shared string to test");
            change("a long shared string to test");
            forward("a long shared string to test");
            return n;
        }
    )") >= 0 && m->Build() >= 0);
    auto *ctx = e->CreateContext();
    assert(ctx->Prepare(m->GetFunctionByName("probe")) >= 0);
    copies = 0;
    assert(ctx->Execute() == asEXECUTION_FINISHED);
    assert(ctx->GetReturnDWord() == (&factory == &shared ? 1u : 0u));
    ctx->Release();
    e->ShutDownAndRelease();
    assert(factory.refs == 0);
    return copies;
}

struct Stream final : asIBinaryStream {
    size_t cursor = 0;
    std::vector<unsigned char> data;
    int Write(const void *src, asUINT size) override {
        const auto *p = static_cast<const unsigned char *>(src);
        data.insert(data.end(), p, p + size);
        return 0;
    }
    int Read(void *dst, asUINT size) override {
        if (size > data.size() - cursor) return -1;
        std::memcpy(dst, data.data() + cursor, size);
        cursor += size;
        return 0;
    }
};

// GetPath(a,b).success is a field of an owning temporary. Count releases
// without touching skipped/uninitialized storage, even on a broken VM.
struct Path {
    int data[8]{};
    bool success;
    ~Path() {}
};
int paths, releases;
void init_path(Path *out) { new (out) Path{}; ++paths; }
void copy_path(const Path &src, Path *out) { new (out) Path(src); ++paths; }
void release_path(Path *) { ++releases; }
Path get_path(int ok) { ++paths; return Path{{}, ok != 0}; }

void short_circuit(bool optimize) {
    auto *e = asCreateScriptEngine();
    assert(e->SetEngineProperty(asEP_OPTIMIZE_BYTECODE, optimize) >= 0);
    assert(e->RegisterObjectType("Path", sizeof(Path), asOBJ_VALUE | asOBJ_APP_CLASS_CDAK) >= 0);
    assert(e->RegisterObjectProperty("Path", "bool success", offsetof(Path, success)) >= 0);
    assert(e->RegisterObjectBehaviour("Path", asBEHAVE_CONSTRUCT, "void f()",
                                      asFUNCTION(init_path), asCALL_CDECL_OBJLAST) >= 0);
    assert(e->RegisterObjectBehaviour("Path", asBEHAVE_CONSTRUCT, "void f(const Path &in)",
                                      asFUNCTION(copy_path), asCALL_CDECL_OBJLAST) >= 0);
    assert(e->RegisterObjectBehaviour("Path", asBEHAVE_DESTRUCT, "void f()",
                                      asFUNCTION(release_path), asCALL_CDECL_OBJLAST) >= 0);
    assert(e->RegisterGlobalFunction("Path path(int)", asFUNCTION(get_path), asCALL_CDECL) >= 0);
    auto *m = e->GetModule("paths", asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("test", R"(
        int probe() {
            int count = 0;
            for (int i = 0; i < 16; ++i) {
                int a = i % 2;
                if (!path(a).success || !path(1).success) count += 1;
                if (path(a).success && path(1).success) count += 2;
                if (a == 1 && (a == 0 || path(1).success)) count += 4;
            }
            return count;
        }
    )") >= 0 && m->Build() >= 0);
    Stream stream;
    assert(m->SaveByteCode(&stream) >= 0);
    for (int i = 0; i < 2; ++i) {
        if (i == 1) {
            m = e->GetModule("paths", asGM_ALWAYS_CREATE);
            assert(m->LoadByteCode(&stream) >= 0);
        }
        auto *ctx = e->CreateContext();
        assert(ctx->Prepare(m->GetFunctionByName("probe")) >= 0);
        paths = releases = 0;
        assert(ctx->Execute() == asEXECUTION_FINISHED && ctx->GetReturnDWord() == 56);
        ctx->Release();
        assert(paths == 56 && releases == paths);
    }
    e->ShutDownAndRelease();
}

struct Triple { int a, b, c; };
void init_triple(Triple *out) { *out = {9, 1, 3}; }
void copy_triple(const Triple &value, Triple *out) { *out = value; ++copies; }
void vectors(bool plain) {
    auto *e = asCreateScriptEngine();
    assert(e->RegisterObjectType("V", sizeof(Triple), asOBJ_VALUE | asOBJ_POD | asOBJ_APP_CLASS_CA) >= 0);
    assert(e->RegisterObjectProperty("V", "int value", offsetof(Triple, c)) >= 0);
    assert(e->RegisterObjectBehaviour("V", asBEHAVE_CONSTRUCT, "void f()",
                                      asFUNCTION(init_triple), asCALL_CDECL_OBJLAST) >= 0);
    int id = e->RegisterObjectBehaviour("V", asBEHAVE_CONSTRUCT, "void f(const V &in)",
                                        asFUNCTION(copy_triple), asCALL_CDECL_OBJLAST);
    assert(id >= 0);
    if (plain) mark_copy(e, id, sizeof(Triple));
    auto *m = e->GetModule("vectors", asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("test", R"(
        int probe() {
            V src;
            src.value = 21;
            V dst(src);
            src.value = 4;
            V other = src;
            return dst.value + other.value;
        }
    )") >= 0 && m->Build() >= 0);
    Stream stream;
    assert(m->SaveByteCode(&stream) >= 0);
    for (int i = 0; i < 2; ++i) {
        auto *ctx = e->CreateContext();
        assert(ctx->Prepare(m->GetFunctionByName("probe")) >= 0);
        copies = 0;
        assert(ctx->Execute() == asEXECUTION_FINISHED && ctx->GetReturnDWord() == 25);
        assert(plain ? copies == 0 : copies > 0);
        ctx->Release();
        if (i == 0) {
            m = e->GetModule("vectors", asGM_ALWAYS_CREATE);
            assert(m->LoadByteCode(&stream) >= 0);
        }
    }
    e->ShutDownAndRelease();
}
}

int main() {
    short_circuit(false);
    short_circuit(true);
    vectors(false);
    vectors(true);
    borrow_literals(&shared);
    const int borrowed = check(shared);
    assert(check(ordinary) == borrowed + 2);
}
