// Standalone differential test. Does not ship in the game.
#include "as_config.h"
#include <angelscript.h>
#include <scriptarray.h>
#include "as_callfunc.h"
#include "as_scriptengine.h"
#include <cassert>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <thread>
#include "vm_native.hpp"
#include "vm_objects.hpp"

static void generic_mixed(asIScriptGeneric* g) {
    assert(g->GetArgCount()==9 && g->GetFunction() && g->GetEngine());
    asDWORD flags=0;
    int type=g->GetReturnTypeId(&flags);
    printf("generic result %d %u %d\n",type,flags,g->GetObjectTypeId());
    for(int i=0;i<g->GetArgCount();++i) {
        flags=0;
        type=g->GetArgTypeId(i,&flags);
        printf("g %d %u %d %d %d\n",type,flags,g->GetArgObject(i)!=nullptr,
               g->GetArgAddress(i)!=nullptr,g->GetAddressOfArg(i)!=nullptr);
    }
    assert(!g->GetAddressOfArg(9) && !g->GetArgTypeId(9));
    assert(g->GetArgByte(0)==0x82 && g->GetArgWord(1)==0x9784);
    assert(g->GetArgDWord(2)==77 && g->GetArgQWord(3)==0xfedcba9876543210ULL);
    assert(g->GetArgFloat(4)==-0.125f && g->GetArgDouble(5)==0.5);
    assert(!g->GetArgWord(0) && !g->GetArgQWord(2) && !g->GetArgAddress(3));
    assert(*static_cast<int*>(g->GetArgAddress(6))==612);
    assert(g->GetArgObject(7)==&trace_object);
    assert(g->GetArgObject(8)==g->GetAddressOfArg(8));
    assert(g->SetReturnDWord(42)==asINVALID_TYPE && g->SetReturnAddress(nullptr)==asINVALID_TYPE);
    assert(g->SetReturnObject(g->GetArgObject(8))==0);
}
static void generic_handle(asIScriptGeneric* g) {
    assert(g->SetReturnObject(g->GetArgAddress(0))==0);
}
static asIScriptFunction* child;
static int lines, stop, abortAt;
static void trace(asIScriptContext* ctx, void*) {
    ++lines;
    if (lines == 1 || lines == stop || lines == abortAt) {
        auto depth = ctx->GetCallstackSize();
        assert(ctx->GetFunction(depth)==nullptr && ctx->GetLineNumber(depth)==asINVALID_ARG);
        assert(ctx->GetVarCount(depth)==asINVALID_ARG && !ctx->GetAddressOfVar(0,depth));
        assert(ctx->GetThisTypeId(depth)==asINVALID_ARG && !ctx->GetThisPointer(depth));
        for (asUINT i=0; i<depth; ++i) {
            auto* f=ctx->GetFunction(i);
            if (!f) continue; // nested invocation boundary
            const char* file=nullptr;
            int column=0;
            int row=ctx->GetLineNumber(i,&column,&file);
            int vars=ctx->GetVarCount(i);
            printf("receiver %d %d %d\n",ctx->GetThisTypeId(i),ctx->GetThisPointer(i)!=nullptr,vars);
            assert(!ctx->GetVarName(vars,i) && !ctx->IsVarInScope(vars,i) && !ctx->GetAddressOfVar(vars,i));
            for (int v=0;v<vars;++v) {
                bool visible=ctx->IsVarInScope(v,i);
                printf("local %s %d %d %d %s\n",ctx->GetVarName(v,i),ctx->GetVarTypeId(v,i),
                       visible,visible && ctx->GetAddressOfVar(v,i)!=nullptr,
                       ctx->GetVarDeclaration(v,i,true));
            }
            printf("stack %u %s %s %d %d\n",i,f->GetName(),file ? file : "-",row,column);
        }
    }
    if (lines == stop) ctx->Suspend();
    if (lines == abortAt) ctx->Abort();
}
static void exception_site(asIScriptContext* ctx, void*) {
    assert(ctx->GetState()==asEXECUTION_EXCEPTION);
    const char* file=nullptr;
    int column=0;
    int line=ctx->GetExceptionLineNumber(&column,&file);
    auto* f=ctx->GetExceptionFunction();
    printf("fault site %s %s %d %d %s\n", f ? f->GetName() : "-",
           file ? file : "-",line,column,ctx->GetExceptionString());
}
static void message(const asSMessageInfo* msg, void*) {
    fprintf(stderr,"%s:%d:%d %s\n",msg->section,msg->row,msg->col,msg->message);
}
static void emit(asINT64 a,asQWORD b,float x,double y) {
    unsigned i;
    uint64_t j;
    memcpy(&i,&x,4);
    memcpy(&j,&y,8);
    printf("%llx %llx %x %llx\n",(unsigned long long)a,(unsigned long long)b,i,(unsigned long long)j);
}
static int nested(int x) {
    auto ctx=asGetActiveContext();
    assert(ctx);
    assert(ctx->PushState()==0);
    assert(ctx->Prepare(child)==0);
    asUINT nested = 0;
    assert(ctx->IsNested(&nested) && nested && ctx->IsNested());
    assert(ctx->SetArgDWord(0,x)==0);
    int status;
    do { status=ctx->Execute(); } while (status==asEXECUTION_SUSPENDED);
    assert(status==asEXECUTION_FINISHED);
    int result=ctx->GetReturnDWord();
    assert(ctx->PopState()==0);
    return result;
}
// Compare the public result ABI as well as the instruction trace.
// A value result has hidden storage after the optional receiver.
// Holding the callback open keeps the interrupt at the same bytecode
// boundary in every VM. The requester never touches the script's stack.
static void interrupt_from_thread(int abort) {
    auto* ctx = asGetActiveContext();
    std::thread requester([=] {
        assert(ctx->GetState()==asEXECUTION_ACTIVE);
        assert((abort ? ctx->Abort() : ctx->Suspend())==0);
    });
    requester.join();
}
static void test_interrupts(asIScriptEngine* engine, asIScriptModule* module) {
    auto* ctx = engine->CreateContext();
    for (int i=0;i<3;++i) {
        assert(ctx->Prepare(module->GetFunctionByName("interrupted"))==0);
        assert(ctx->SetArgDWord(0,i==1)==0);
        int result=ctx->Execute();
        printf("interrupt %d %d %d\n", i,result,ctx->GetLineNumber());
        if (i==1) { assert(result==asEXECUTION_ABORTED); continue; }
        assert(result==asEXECUTION_SUSPENDED);
        if (i==2) {
            assert(ctx->Abort()==0 && ctx->GetState()==asEXECUTION_ABORTED);
        } else {
            assert(ctx->Execute()==asEXECUTION_FINISHED && ctx->GetReturnDWord()==177);
        }
    }
    ctx->Release();
}
struct Watch {
    int visits = 0;
    virtual void visit(asIScriptContext* c) {
        assert(c && c==asGetActiveContext());
        ++visits;
    }
    void direct(asIScriptContext* c) { visit(c); }
};
static void first(Watch* w, asIScriptContext* c) { w->visit(c); }
static void last(asIScriptContext* c, Watch* w) { w->visit(c); }
// Inspect results rather than code addresses. Both the virtual slot
// and the receiver adjustment matter on multiple-inheritance classes.
static void compare_signatures(asIScriptEngine* e) {
    auto* engine=static_cast<asCScriptEngine*>(e);
    auto& functions=engine->scriptFunctions;
    int count=0;
    for(asUINT i=0;i<functions.GetLength();++i) {
        auto* func=functions[i];
        if(!func || func->GetFuncType()!=asFUNC_SYSTEM || !func->sysFuncIntf) continue;
        auto& sig=*func->sysFuncIntf;
        ++count;
        printf("signature %u %s %d %d %d %d %d %d %d %d %u\n",i,func->GetName(),
               int(sig.callConv),sig.scriptReturnSize,int(sig.hostReturnInMemory),
               int(sig.hostReturnFloat),sig.hostReturnSize,sig.paramSize,int(sig.takesObjByVal),
               int(sig.returnAutoHandle),sig.cleanArgs.GetLength());
        for(asUINT j=0;j<sig.cleanArgs.GetLength();++j) {
            auto entry=sig.cleanArgs[j];
            printf("cleanup %u %d %d %d\n",i,int(entry.op),int(entry.off),
                   entry.ot==&engine->functionBehaviours);
        }
    }
    assert(count>40);
}
static void test_conventions() {
    Watch object;
    asSFuncPtr candidates[]={asSFuncPtr(),asFUNCTION(first),asMETHOD(Watch,visit),
                            asMETHOD(Watch,direct),asFUNCTION(generic_value)};
    for (const auto& ptr:candidates) {
        for (int method=0;method<2;++method) for (int auxiliary=0;auxiliary<2;++auxiliary) {
            for (int cc=-1;cc<10;++cc) {
                asSSystemFunctionInterface result;
                int r=DetectCallingConvention(method,ptr,cc,auxiliary?&object:nullptr,&result);
                printf("conv %d %d %d %d %d %d %d %d\n",ptr.flag,method,auxiliary,cc,r,
                       int(result.callConv),result.baseOffset,result.auxiliary==&object);
            }
        }
    }
}
static void test_callbacks(asIScriptEngine* engine, asIScriptModule* module) {
    Watch w;
    auto* ctx = engine->CreateContext();
    auto run=[&] {
        w.visits=0;
        assert(ctx->Prepare(module->GetFunctionByName("resultBits"))==0);
        assert(ctx->Execute()==asEXECUTION_FINISHED);
        printf("callback visits %d\n",w.visits);
        assert(w.visits>0);
        ctx->ClearLineCallback();
        ctx->ClearExceptionCallback();
    };
    assert(ctx->SetLineCallback(asMETHOD(Watch,visit),nullptr,asCALL_THISCALL)==asINVALID_ARG);
    assert(ctx->SetLineCallback(asFUNCTION(trace),nullptr,asCALL_GENERIC)==asNOT_SUPPORTED);
    assert(ctx->SetLineCallback(asMETHOD(Watch,visit),&w,asCALL_THISCALL)==0);
    run();
    assert(ctx->SetLineCallback(asMETHOD(Watch,direct),&w,asCALL_THISCALL)==0);
    run();
    assert(ctx->SetLineCallback(asFUNCTION(first),&w,asCALL_CDECL_OBJFIRST)==0);
    run();
    assert(ctx->SetLineCallback(asFUNCTION(last),&w,asCALL_CDECL_OBJLAST)==0);
    run();
    ctx->Release();
}
static int extensions_destroyed;
static void on_detach(asIScriptContext* c) {
    assert(c->GetUserData(37)==&extensions_destroyed);
    ++extensions_destroyed;
}
static void test_extensions(asIScriptEngine* engine) {
    engine->SetContextUserDataCleanupCallback(on_detach,37);
    extensions_destroyed=0;
    auto* c=engine->CreateContext();
    assert(c->GetEngine()==engine && !c->GetSystemFunction() && !asGetActiveContext());
    assert(c->AddRef()==2 && c->Release()==1);
    for (asPWORD i=0;i<64;++i) {
        assert(c->GetUserData(i)==nullptr);
        assert(!c->SetUserData(c,i));
    }
    for (asPWORD i=0;i<64;++i) assert(c->GetUserData(i)==c);
    assert(c->SetUserData(&extensions_destroyed,37)==c);
    assert(c->Release()==0 && extensions_destroyed==1);
}
static void test_cleanup(asIScriptEngine* engine, asIScriptModule* module) {
    auto* unbound = engine->GetModule("unbound",asGM_ALWAYS_CREATE);
    unbound->AddScriptSection("unbound",
        "import void missing(Value v) from 'absent'; "
        "void noImport() { missing(Value(1)); }");
    assert(unbound->Build()==0);
    auto* ctx = engine->CreateContext();
    for (const char* name: {"acceptedFault","parameterNull","localNull","noImport"}) {
        auto* f = module->GetFunctionByName(name);
        if (!f) f = unbound->GetFunctionByName(name);
        assert(f && ctx->Prepare(f)==0);
        assert(ctx->Execute()==asEXECUTION_EXCEPTION);
        printf("unwind %s %s %d\n",name,ctx->GetExceptionString(),live_values);
        assert(live_values);
        assert(ctx->Unprepare()==0);
        assert(live_values==0);
    }
    ctx->Release();
}
static void result_slots(asIScriptEngine* engine, asIScriptModule* module) {
    auto* c = engine->CreateContext();
    auto run = [&](const char* name) {
        auto* f = module->GetFunctionByName(name);
        assert(f && c->Prepare(f) == 0);
        assert(c->GetAddressOfReturnValue() == nullptr && c->GetReturnQWord() == 0);
        assert(c->GetReturnObject() == nullptr && c->GetReturnAddress() == nullptr);
        assert(c->Execute() == asEXECUTION_FINISHED);
    };
    run("genericResult");
    assert(c->GetReturnDWord()==79 && live_values==0);
    run("resultBits");
    assert(c->GetReturnByte() == 0x87 && c->GetReturnWord() == 0x9687);
    assert(c->GetReturnDWord() == 0xb4a59687 && c->GetReturnQWord() == 0xf0e1d2c3b4a59687ULL);
    assert(c->GetReturnAddress() == nullptr && c->GetReturnObject() == nullptr);
    assert(*static_cast<asQWORD*>(c->GetAddressOfReturnValue()) == c->GetReturnQWord());
    run("resultFraction");
    assert(c->GetReturnFloat() == -0.125f);
    run("resultDouble");
    printf("double result %a %llx\n", c->GetReturnDouble(), (unsigned long long)c->GetReturnQWord());
    // The compiler's decimal parser can round one ulp away from a C++ literal.
    // Compare the actual representation handed to the interpreter.
    double fraction = c->GetReturnDouble();
    asQWORD bits = 0;
    memcpy(&bits, &fraction, sizeof bits);
    assert(bits == c->GetReturnQWord() && fraction < 0);
    run("resultReference");
    assert(c->GetReturnAddress() == module->GetAddressOfGlobalVar(module->GetGlobalVarIndexByName("resultCell")));
    assert(*static_cast<void**>(c->GetAddressOfReturnValue()) == c->GetReturnAddress());
    assert(c->GetReturnObject() == nullptr && c->GetReturnDWord() == 0);
    run("resultHandle");
    assert(c->GetReturnObject() == &trace_object && c->GetReturnAddress() == &trace_object);
    assert(*static_cast<void**>(c->GetAddressOfReturnValue()) == &trace_object);
    assert(c->GetReturnQWord() == 0);
    run("resultValue");
    assert(c->GetReturnObject() == c->GetAddressOfReturnValue());
    assert(c->GetReturnAddress() == c->GetReturnObject());
    assert(static_cast<TracePoint*>(c->GetReturnObject())->z == 4.0f);
    auto* type = module->GetTypeInfoByName("ResultFactory");
    auto* instance = static_cast<asIScriptObject*>(engine->CreateScriptObject(type));
    assert(instance && c->Prepare(type->GetMethodByName("offset")) == 0);
    assert(c->SetObject(instance) == 0);
    assert(c->SetArgFloat(1, 15.5f) == 0 && c->SetArgFloat(2, -3.75f) == 0);
    assert(c->SetArgFloat(0, 0.25f) == 0 && c->Execute() == asEXECUTION_FINISHED);
    auto* v = static_cast<TracePoint*>(c->GetReturnAddress());
    assert(v == c->GetReturnObject() && v == c->GetAddressOfReturnValue());
    assert(v && v->x == 0.25f && v->y == 15.5f && v->z == -3.75f);
    printf("results scalar, reference, handle, global and method value %g %g %g\n", v->x, v->y, v->z);
    c->Release();
    instance->Release();
}
static void argument_slots(asIScriptEngine* engine, asIScriptModule* module) {
    auto* ctx = engine->CreateContext();
    auto* f = module->GetFunctionByName("parameterLayout");
    assert(ctx->SetArgByte(0, 1) == asCONTEXT_NOT_PREPARED);
    assert(ctx->GetAddressOfArg(0) == nullptr);
    assert(ctx->Prepare(f) == 0);
    assert(ctx->GetAddressOfArg(9) == nullptr && ctx->GetState() == asEXECUTION_PREPARED);
    assert(ctx->SetArgWord(9, 4) == asINVALID_ARG && ctx->GetState() == asEXECUTION_ERROR);
    assert(ctx->SetArgDWord(2, 0) == asCONTEXT_NOT_PREPARED);
    assert(ctx->Prepare(f) == 0);
    assert(ctx->SetArgDWord(0, 4) == asINVALID_TYPE && ctx->GetState() == asEXECUTION_ERROR);
    assert(ctx->Prepare(f) == 0);
    assert(ctx->SetObject(nullptr) == asERROR && ctx->GetState() == asEXECUTION_ERROR);
    assert(ctx->Prepare(f) == 0);
    assert(ctx->SetArgAddress(5, nullptr) == asINVALID_TYPE);
    assert(ctx->Prepare(f) == 0);
    assert(ctx->SetArgObject(2, nullptr) == asINVALID_TYPE);
    assert(ctx->Prepare(f) == 0);
    assert(ctx->SetArgVarType(1, nullptr, asTYPEID_INT32) == asINVALID_TYPE);
    assert(ctx->Prepare(f) == 0);
    const int offsets[] = {0, 1, 2, 3, 5, 6, 8, 10, 12};
    for(unsigned i = 0; i < 9; i++)
        assert(static_cast<asDWORD*>(ctx->GetAddressOfArg(0)) + offsets[i] == ctx->GetAddressOfArg(i));
    int cell = 2345;
    TracePoint point {5, 6, 7};
    assert(ctx->SetArgObject(8, &trace_object) == 0);
    assert(ctx->SetArgObject(7, &point) == 0);
    point.x = -500; // the script received a copy
    assert(ctx->SetArgAddress(6, &cell) == 0);
    assert(ctx->SetArgDouble(5, 123.25) == 0);
    assert(ctx->SetArgFloat(4, 23.5f) == 0);
    assert(ctx->SetArgQWord(3, 0x1000000000000002ULL) == 0);
    assert(ctx->SetArgDWord(2, 0x890abcde) == 0);
    assert(ctx->SetArgWord(1, 0xfedc) == 0);
    assert(ctx->SetArgByte(0, 0xb7) == 0);
    assert(ctx->Execute() == asEXECUTION_FINISHED);
    auto value = ctx->GetReturnQWord();
    assert(value == (0x1000000000000002ULL ^ 0xb7fedc00890abcdeULL ^
                    (47 + 493 + 6 + 2345) ^ asQWORD(trace_object.plus(17))));
    assert(ctx->SetArgFloat(1, 0) == asCONTEXT_NOT_PREPARED);
    assert(ctx->Prepare(engine->GetGlobalFunctionByDecl("int hidden(const ?&in)")) == 0);
    assert(ctx->SetArgVarType(0, &cell, asTYPEID_INT32) == 0);
    assert(ctx->Execute() == asEXECUTION_FINISHED && ctx->GetReturnDWord() == 2345);
    assert(ctx->Prepare(module->GetFunctionByName("callParameter")) == 0);
    assert(ctx->SetArgObject(0, module->GetFunctionByName("squareParameter")) == 0);
    assert(ctx->SetArgDWord(1, 30) == 0);
    assert(ctx->Execute() == asEXECUTION_FINISHED && ctx->GetReturnDWord() == 900);
    printf("parameters %llx %u\n", (unsigned long long)value, ctx->GetReturnDWord());
    ctx->Release();
}
int main(int argc,char** argv){
    assert(argc == 2 || argc == 3);
    const bool debugger = argc == 2;
    std::ifstream file(argv[1]);
    assert(file);
    std::string source((std::istreambuf_iterator<char>(file)),{});
    for (int optimize: {0,1}) {
        auto engine=asCreateScriptEngine();
        assert(engine);
        engine->SetMessageCallback(asFUNCTION(message),0,asCALL_CDECL);
        engine->SetEngineProperty(asEP_OPTIMIZE_BYTECODE,optimize);
        engine->SetEngineProperty(asEP_INCLUDE_JIT_INSTRUCTIONS,debugger);
        engine->SetEngineProperty(asEP_MAX_STACK_SIZE,65536);
        RegisterScriptArray(engine,true);
        native_functions(engine);
        assert(engine->RegisterGlobalFunction(
            "Value mixed(uint8,uint16,uint,uint64,float,double,const ?&in,Probe@,Value)",
            asFUNCTION(generic_mixed),asCALL_GENERIC)>=0);
        assert(engine->RegisterGlobalFunction("Probe@ copyHandle(Probe@)",
            asFUNCTION(generic_handle),asCALL_GENERIC)>=0);
        assert(engine->RegisterGlobalFunction("void requestInterrupt(int)",asFUNCTION(interrupt_from_thread),asCALL_CDECL)>=0);
        assert(engine->RegisterGlobalFunction("void emit(int64,uint64,float,double)",asFUNCTION(emit),asCALL_CDECL)>=0);
        assert(engine->RegisterGlobalFunction("int nested(int)",asFUNCTION(nested),asCALL_CDECL)>=0);
        auto dependency=engine->GetModule("dependency",asGM_ALWAYS_CREATE);
        dependency->AddScriptSection("dependency","int imported(int seed) { return seed+125; }");
        assert(dependency->Build()==0);
        auto module=engine->GetModule("fixture",asGM_ALWAYS_CREATE);
        module->AddScriptSection("fixture",source.c_str());
        assert(module->Build()==0);
        assert(module->BindAllImportedFunctions()==0);
        compare_signatures(engine);
        test_conventions();
        test_extensions(engine);
        test_cleanup(engine, module);
        test_callbacks(engine, module);
        test_interrupts(engine, module);
        result_slots(engine, module);
        argument_slots(engine, module);
        child=module->GetFunctionByName("child");
        auto ctx=engine->CreateContext();
        if (debugger) assert(ctx->SetLineCallback(asFUNCTION(trace),0,asCALL_CDECL)==0);
        assert(ctx->SetExceptionCallback(asFUNCTION(exception_site),0,asCALL_CDECL)==0);
        for(int test=debugger ? -16 : -15;test<=255;test++) {
            lines=0;
            stop=test>=0?1+(test*7)%101:0;
            abortAt=test==-16?5:0;
            auto fn=module->GetFunctionByName(test<0 && test!=-16?"fault":"main");
            assert(ctx->Prepare(fn)==0);
            assert(ctx->GetState()==asEXECUTION_PREPARED && ctx->SetException("outside call")==asERROR);
            assert(!ctx->GetExceptionString() && !ctx->GetExceptionFunction());
            assert(ctx->GetExceptionLineNumber()==asERROR);
            assert(ctx->SetArgDWord(0,test<0?-1-test:test*2039)==0);
            int status;
            do {
                status=ctx->Execute();
                if(status==asEXECUTION_SUSPENDED) printf("suspend %d %d %u\n",lines,ctx->GetLineNumber(),ctx->GetCallstackSize());
            } while(status==asEXECUTION_SUSPENDED);
            if(status==asEXECUTION_EXCEPTION)
                printf("exception %d %d %u %s\n",lines,ctx->GetExceptionLineNumber(),ctx->GetCallstackSize(),ctx->GetExceptionString());
            else if(status==asEXECUTION_FINISHED)
                printf("done %d %llx\n",lines,(unsigned long long)ctx->GetReturnQWord());
            else printf("state %d %d\n",lines,status);
            assert(status==(test==-16?asEXECUTION_ABORTED:test<0?asEXECUTION_EXCEPTION:asEXECUTION_FINISHED));
            assert(!asGetActiveContext());
        }
        ctx->Release();
        object_fixture::compare(engine);
        engine->ShutDownAndRelease();
        assert(live_values==0);
    }
}
