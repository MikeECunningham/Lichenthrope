// Lichenthrope standalone host behavior checks. Not linked into the game.
#include "as_config.h"
#include "as_callfunc.h"
#include "as_scriptengine.h"
#include <cassert>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>
#include <string>

namespace {
int destroyed = 0, failed_frees = 0, failed_constructors = 0, errors = 0;
void *unconstructed = nullptr;
bool fail = false;
asIScriptEngine *engine;
asITypeInfo *value_type;
struct Value { int n; };

void release(void *p) {
    if (p && p == unconstructed) {
        unconstructed = nullptr;
        ++failed_frees;
    }
    free(p);
}
void fail_if_requested(void *p) {
    if (!fail) return;
    assert(!unconstructed);
    unconstructed = p;
    ++failed_constructors;
    throw 42;
}
void construct(void *p) {
    fail_if_requested(p);
    new (p) Value{37};
}
void copy(void *p, const Value *v) {
    fail_if_requested(p);
    new (p) Value{v->n + 1};
}
void destroy(Value *p) {
    ++destroyed;
    p->~Value();
}
void *make_handle() {
    if (fail) throw 23;
    return &destroyed;
}
void from_script() {
    auto *p = engine->CreateScriptObject(value_type);
    if (p) engine->ReleaseScriptObject(p, value_type);
}
// Exercise both call paths from an active script. Use enough arguments
// to unwind past the register spill area on the SysV path, then prepare
// the very same context again to catch stale arguments or object state.
int leaves = 0;
struct Cleanup { ~Cleanup() { ++leaves; } };
int native_fault(int a, int b, int c, int d, int e, int f, int g, int h, int i) {
    Cleanup cleanup;
    assert(asGetActiveContext() && g == 7 && h == 8 && i == 9);
    if (fail) throw std::string("native");
    return a+b+c+d+e+f+g+h+i;
}
void generic_fault(asIScriptGeneric *frame) {
    Cleanup cleanup;
    assert(asGetActiveContext() && frame->GetArgDWord(0) == 45);
    assert(frame->SetReturnDWord(46) >= 0);
    if (fail) throw std::string("generic");
}
bool extended = false;
void report(const asSMessageInfo *message, void*) {
    if (message->type == asMSGTYPE_ERROR) ++errors;
    if (!extended)
        printf("report %d %s\n", message->type, message->message);
    else if (errors == 3) {
        const auto expected = "Failed in call to function 'Prepare' with 'void Checks::" +
                              std::string(1234, 'x') + "()' (Code: -2)";
        assert(message->message == expected);
    }
}

struct Receiver {
    int n;
    virtual int read() const { return n; }
    bool odd() const { return n % 2 != 0; }
    virtual Receiver *index(int x) { n += x; return this; }
};
struct Derived final : Receiver { int read() const override { return n + 101; } };
struct Owner { unsigned pad[3]; Receiver *pointer; };
void generic(asIScriptGeneric *frame) {
    auto *owner = static_cast<Owner*>(frame->GetObject());
    assert(owner->pointer);
    frame->SetReturnDWord(owner->pointer->read());
}
Owner *indexed(int n, Owner *owner) {
    owner->pointer->n = n;
    return owner;
}
int success(int result) {
    assert(result >= 0);
    return result;
}
}

// The stock Linux formatter reuses a consumed va_list above the
// inline buffer. Exercise the corrected path only in the Rust build.
static void formatting() {
    for (unsigned size : {0u, 11u, 12u, 1022u, 1023u, 1024u, 1025u, 65536u}) {
        const std::string input(size,'X');
        asCString value;
        assert(value.Format("%s",input.c_str()) == size);
        assert(!strcmp(value.AddressOf(),input.c_str()));
        const auto expected = input + " test 91 -7";
        assert(value.Format("%s %s %u %d",value.AddressOf(),"test",91u,-7) == expected.size());
        assert(!strcmp(value.AddressOf(),expected.c_str()));
    }
}

static void nested_prepare() {
    auto *ctx = asGetActiveContext();
    assert(ctx && ctx->Prepare(ctx->GetFunction()) == asCONTEXT_ACTIVE);
}

// Compare the callback payload, including the current namespace and
// unsupported ABI shapes. The original formatter reuses a consumed va_list
// past its 1024-byte buffer. Exercise that case on the Rust side alone.
static void errors_from_host(bool full = false) {
    auto *e = asCreateScriptEngine();
    success(e->SetMessageCallback(asFUNCTION(report), nullptr, asCALL_CDECL));
    success(e->RegisterGlobalFunction("void reenter()", asFUNCTION(nested_prepare), asCALL_CDECL));
    auto *m = e->GetModule("diagnostic", asGM_ALWAYS_CREATE);
    const std::string long_name(full ? 1234 : 23, 'x');
    const auto source = "namespace Checks { void " + long_name + "() { reenter(); } }";
    success(m->AddScriptSection("diagnostic", source.c_str()));
    success(m->Build());
    auto *ctx = e->CreateContext();
    assert(ctx->Execute() == asCONTEXT_NOT_PREPARED);
    assert(ctx->Prepare(nullptr) == asNO_FUNCTION);
    success(ctx->Prepare(m->GetFunctionByIndex(0)));
    assert(ctx->Execute() == asEXECUTION_FINISHED);
    ctx->Release();
    e->ShutDownAndRelease();
    assert(errors == 3);
    if (full) {
        errors = 0;
        return;
    }
    for (auto flags : {0u, unsigned(asOBJ_APP_CLASS)}) {
        for (bool returns : {true, false}) {
            e = asCreateScriptEngine();
            success(e->SetMessageCallback(asFUNCTION(report), nullptr, asCALL_CDECL));
            success(e->RegisterObjectType("Unknown", 4, asOBJ_VALUE | asOBJ_POD | flags));
            success(e->RegisterGlobalFunction(returns ? "Unknown bad()" : "void bad(Unknown)",
                                              asFUNCTION(nested_prepare), asCALL_CDECL));
            const int before = errors;
            static_cast<asCScriptEngine *>(e)->PrepareEngine();
            assert(errors > before);
            e->ShutDownAndRelease();
        }
    }
    errors = 0;
}

int main(int argc, char**) {
    success(asSetGlobalMemoryFunctions(malloc, release));
    errors_from_host();
    if (argc > 1) {
        extended = true;
        errors_from_host(true);
        extended = false;
    }
    engine = asCreateScriptEngine();
    if (argc > 1) formatting();
    auto *impl = static_cast<asCScriptEngine *>(engine);
    success(engine->SetMessageCallback(asFUNCTION(report), nullptr, asCALL_CDECL));
    success(engine->RegisterObjectType("Value", sizeof(Value), asOBJ_VALUE | asOBJ_APP_CLASS_CDK));
    success(engine->RegisterObjectBehaviour("Value", asBEHAVE_CONSTRUCT, "void f()",
                                            asFUNCTION(construct), asCALL_CDECL_OBJLAST));
    success(engine->RegisterObjectBehaviour("Value", asBEHAVE_CONSTRUCT, "void f(const Value &in)",
                                            asFUNCTION(copy), asCALL_CDECL_OBJFIRST));
    success(engine->RegisterObjectBehaviour("Value", asBEHAVE_DESTRUCT, "void f()",
                                            asFUNCTION(destroy), asCALL_CDECL_OBJLAST));
    success(engine->RegisterObjectType("Handle", 0, asOBJ_REF | asOBJ_NOCOUNT));
    success(engine->RegisterObjectBehaviour("Handle", asBEHAVE_FACTORY, "Handle@ f()",
                                            asFUNCTION(make_handle), asCALL_CDECL));
    success(engine->RegisterObjectType("Owner", 0, asOBJ_REF | asOBJ_NOCOUNT));
    constexpr auto offset = offsetof(Owner, pointer);
    int read_id = success(engine->RegisterObjectMethod("Owner", "int get() const", asMETHOD(Receiver, read),
                                                       asCALL_THISCALL, nullptr, offset, true));
    int odd_id = success(engine->RegisterObjectMethod("Owner", "bool test() const", asMETHOD(Receiver, odd),
                                                      asCALL_THISCALL, nullptr, offset, true));
    int index_id = success(engine->RegisterObjectMethod("Owner", "Owner@ select(int)", asMETHOD(Receiver, index),
                                                        asCALL_THISCALL, nullptr, offset, true));
    int generic_id = success(engine->RegisterObjectMethod("Owner", "int inspect() const", asFUNCTION(generic), asCALL_GENERIC));
    int last_id = success(engine->RegisterObjectMethod("Owner", "Owner@ last(int)", asFUNCTION(indexed), asCALL_CDECL_OBJLAST));
    success(engine->RegisterGlobalFunction("void create()", asFUNCTION(from_script), asCALL_CDECL));
    success(engine->RegisterGlobalFunction("int nativeFault(int,int,int,int,int,int,int,int,int)",
                                            asFUNCTION(native_fault), asCALL_CDECL));
    success(engine->RegisterGlobalFunction("int genericFault(int)", asFUNCTION(generic_fault), asCALL_GENERIC));
    value_type = engine->GetTypeInfoByName("Value");
    auto *handle_type = engine->GetTypeInfoByName("Handle");
    auto *owner_type = engine->GetTypeInfoByName("Owner");
    assert(value_type && handle_type && owner_type);

    Derived target;
    target.n = 51;
    Owner owner{{}, &target};
    auto descriptor = [&](int id) { return static_cast<asCScriptFunction*>(engine->GetFunctionById(id)); };
    assert(impl->CallObjectMethodRetBool(&owner, odd_id));
    assert(impl->CallObjectMethodRetInt(&owner, read_id) == 152);
    assert(impl->CallObjectMethodRetPtr(&owner, -9, descriptor(index_id)) == &target);
    assert(impl->CallObjectMethodRetInt(&owner, generic_id) == 143);
    assert(impl->CallObjectMethodRetPtr(&owner, -6, descriptor(last_id)) == &owner);
    assert(!impl->CallObjectMethodRetBool(&owner, odd_id));
    printf("receiver %d\n", target.read());
    assert(!engine->CreateScriptObject(nullptr));
    assert(!engine->CreateScriptObject(owner_type));
    assert(errors == 1);
    auto *v = static_cast<Value*>(engine->CreateScriptObject(value_type));
    assert(v && v->n == 37);
    auto *w = static_cast<Value*>(engine->CreateScriptObjectCopy(v, value_type));
    assert(w && w->n == 38);
    assert(engine->CreateScriptObject(handle_type) == &destroyed);
    fail = true;
    assert(!engine->CreateScriptObject(value_type));
    assert(!engine->CreateScriptObjectCopy(v, value_type));
    assert(!engine->CreateScriptObject(handle_type));
    assert(!unconstructed && failed_frees == 2 && destroyed == 0);
    engine->ReleaseScriptObject(w, value_type);
    engine->ReleaseScriptObject(v, value_type);
    assert(destroyed == 2);

    auto *module = engine->GetModule("plugin", asGM_ALWAYS_CREATE);
    success(module->AddScriptSection("case",
        "void test() { create(); }\n"
        "int spills() { return nativeFault(1,2,3,4,5,6,7,8,9); }\n"
        "int generic() { return genericFault(45); }\n"));
    success(module->Build());
    auto *context = engine->CreateContext();
    auto *test = module->GetFunctionByName("test");
    success(context->Prepare(test));
    assert(context->Execute() == asEXECUTION_EXCEPTION);
    printf("exception %s\n", context->GetExceptionString());
    assert(failed_frees == 3 && !unconstructed);
    fail = false;
    success(context->Prepare(test));
    assert(context->Execute() == asEXECUTION_FINISHED);
    assert(destroyed == 3);
    int expected = 45;
    for (auto name : {"spills", "generic"}) {
        auto *function = module->GetFunctionByName(name);
        fail = true;
        success(context->Prepare(function));
        assert(context->Execute() == asEXECUTION_EXCEPTION);
        assert(!asGetActiveContext() && context->GetExceptionFunction() == function);
        assert(!strcmp(context->GetExceptionString(), "Caught an exception from the application"));
        printf("%s %d %s\n", name, context->GetExceptionLineNumber(), context->GetExceptionString());
        fail = false;
        success(context->Prepare(function));
        assert(context->Execute() == asEXECUTION_FINISHED);
        assert(context->GetReturnDWord() == unsigned(expected++));
    }
    assert(leaves == 4);
    context->Release();
    engine->ShutDownAndRelease();
    printf("construction %d failed %d freed %d destroyed\n", failed_constructors, failed_frees, destroyed);
}
