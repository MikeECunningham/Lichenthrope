// Standalone oracle and mixed-language test for the array add-on.
#include <cassert>
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <cstring>
#include <vector>
#include <algorithm>
#include "scriptstdstring.h"
#include "scripthelper.h"
#include "debugger.h"
#include <sstream>
#include <iterator>
#ifdef REFERENCE
#include "scriptarray.cpp"
#include "scriptstdstring.cpp"
static bool generic_utils;
#define asGetLibraryOptions() (generic_utils?"AS_MAX_PORTABILITY":"")
#include "scriptstdstring_utils.cpp"
#undef asGetLibraryOptions
#include "scripthelper.cpp"
#include "debugger.cpp"
static void string_utils(asIScriptEngine* p, bool generic) {
    generic_utils=generic;
    RegisterStdStringUtils(p);
}
static void register_generic(asIScriptEngine* engine) {
    RegisterScriptArray_Generic(engine);
    assert(engine->RegisterDefaultArrayType("array<T>") >= 0);
}
#else
#include "scriptarray.h"
#include "script_member.h"
extern "C" void register_generic(asIScriptEngine*);
extern "C" void string_utils(asIScriptEngine*,bool);
void RegisterStdString_Generic(asIScriptEngine*);
extern "C" void export_declarations(asIScriptEngine*, void*, void (*)(void*, const char*, size_t));
extern "C" int import_declarations(asIScriptEngine*, const char*, size_t, const char*, asIStringFactory*);
int WriteConfigToStream(asIScriptEngine* engine, std::ostream& out) {
    export_declarations(engine, &out, [](void* stream, const char* data, size_t size) {
        static_cast<std::ostream*>(stream)->write(data, size);
    });
    return out ? 0 : -1;
}
int ConfigEngineFromStream(asIScriptEngine* engine, std::istream& src, const char* name, asIStringFactory* factory) {
    const std::string bytes{std::istreambuf_iterator<char>(src), std::istreambuf_iterator<char>()};
    return import_declarations(engine, bytes.data(), bytes.size(), name, factory);
}
#endif
static void message(const asSMessageInfo* info, void*) {
    fprintf(stderr, "%s:%d:%d %s\n",info->section,info->row,info->col,info->message);
}
static int live = 0;
static size_t allocations = 0, bytes = 0;
static void *allocate(size_t n) {
    ++live;
    ++allocations;
    bytes+=n;
    return std::malloc(n);
}
static void dispose(void *p) {
    if (p) --live;
    std::free(p);
}
static uint32_t seed;
static unsigned draw() {
    seed=seed*1664525u+1013904223u;
    return seed;
}

static void exercise(asITypeInfo* type) {
    assert(type);
    const auto element = type->GetSubTypeId();
    printf("T%d %s\n",element,type->GetName());
    const auto width = type->GetEngine()->GetSizeOfPrimitiveType(element);
    assert(width > 0 && width <= 8);
    CScriptArray *a = CScriptArray::Create(type);
    assert(a && a->GetRefCount()==1 && a->IsEmpty() && a->GetArrayObjectType()==type);
    assert(a->GetElementTypeId()==element && a->GetArrayTypeId()==type->GetTypeId());
    a->SetFlag();
    assert(a->GetFlag());
    a->AddRef();
    assert(a->GetRefCount()==2 && !a->GetFlag());
    a->Release();
    for (unsigned i=0;i<type->GetMethodCount();++i) {
        auto *m=type->GetMethodByIndex(i);
        printf("M%d %s\n",m->GetId(),m->GetDeclaration());
    }
    for (int i=0; i<4096; ++i) {
        auto size = a->GetSize();
        auto index = draw()%(size+1);
        uint64_t v = (uint64_t(draw()) << 32);
        v |= draw();
        if (element==asTYPEID_BOOL) v &= 1;
        switch (size>64 ? 0 : draw()%15) {
        case 0: a->Resize(draw()%24); break;
        case 1: a->InsertAt(index,&v); break;
        case 2: a->InsertLast(&v); break;
        case 3: a->Reserve(draw()%128); break;
        case 4: if(index<size)a->RemoveAt(index); break;
        case 5: if(size)a->RemoveLast();break;
        case 6: a->RemoveRange(index,draw()%10);break;
        case 7: if(index<size)a->SetValue(index,&v);break;
        case 8: a->InsertAt(index,*a);break;
        case 9: a->Reverse();break;
        case 10: a->SortAsc();break;
        case 11: a->SortDesc(index,size-index);break;
        case 12: {
            auto b=CScriptArray::Create(type,draw()%7,&v);
            a->InsertAt(index,*b);
            b->Release();break;
        }
        case 13: {
            CScriptArray b(*a);
            *a=b;
            printf("copy %d\n",int(*a==b));
            break;
        }
        default: a->SortAsc(index,size-index);break;
        }
        unsigned checksum=2166136261u;
        auto *p=static_cast<unsigned char*>(a->GetBuffer());
        for (unsigned j=0; j<width*a->GetSize();++j) checksum=(checksum^p[j])*16777619u;
        printf("%d %d %u %u %d %d %d %zu %zu\n",element,i,a->GetSize(),checksum,
                a->Find(&v),a->Find(index,&v),live,allocations,bytes);
        if (a->GetSize()) {
            int pos=int(draw()%a->GetSize());
            assert(a->FindByRef(a->At(pos))==pos);
            assert(a->FindByRef(pos+1,a->At(pos))==-1);
        }
    }
    a->Resize(1);
    uint64_t one=1, also_one=0x100000001ull;
    a->SetValue(0,&one);
    printf("low word %d\n", a->Find(&also_one));
    // The SDK invalidates an aliased input on reallocation. Assert the
    // Rust-specific protection separately, without running that UB.
    auto* alias=CScriptArray::Create(type,1,&one);
#ifdef REFERENCE
    void* old=&one;
#else
    auto* old=alias->At(0);
#endif
    alias->InsertAt(0,old);
    assert(alias->GetSize()==2 && !std::memcmp(alias->At(0),alias->At(1),width));
    alias->Release();

    a->Release();
}

static const char* source=R"AS(
string text(int n) {
    int64 v = int64(n)*1000000007-72201;
    uint64 u = uint64(v);
    float x = (float(n)-15.0f)*101.25f;
    double d = double(v)/7.0;
    bool yes = (n & 1) != 0;
    string z = "alpha|be|ta||last|";
    string[] a = z.split("|");
    a.sortDesc();
    string result = join(a,"...");
    string field = "b";
    field.insert(0, "a");
    field += "ca";
    field[3] = 122;
    result += field.substr(1,2)+field.substr(11);
    result += field.findFirst("bc");
    result += field.findFirstOf("cra",1);
    result += field.findFirstNotOf("ab");
    result += field.findLast("c");
    result += field.findLastOf("ab",-1);
    result += field.findLastNotOf("bc",0);
    field.erase(1,2);
    field.resize(10);
    result += field;
    result += (field=="az");
    result += (field<"b");
    result += field.isEmpty();
    field = v;result += field;
    field = u;result += field;
    field = d;result += field;
    field = x;result += field;
    field = yes;result += field;
    result += d; result += x; result += v; result += u; result += yes;
    result += ("d"+d)+(d+"d")+("x"+x)+(x+"x")+("v"+v)+(v+"v")+("u"+u)+(u+"u");
    result += ("bool"+yes)+(yes+"bool");
    result += formatInt(v,"+0",12)+formatInt(v,"H",8)+formatUInt(u,"h",4);
    result += formatFloat(d,"0e",12,4)+formatFloat(x,"l",8,0);
    result += formatUInt(77,"l",150);
    uint consumed=0;
    result += parseFloat(" -11.125e2tail",consumed);result+=consumed;
    result += parseInt("-af.10",16,consumed);result+=consumed;
    result += parseUInt("42949672970yy",10,consumed);result+=consumed;
    result += parseInt("+120") + int64(parseUInt("AB",11));
    result += parseFloat("2.5");
    return result;
}
int calls;
bool inverse(const int &in a, const int &in b) {
    calls++;
    return a>b;
}
class Item {
    int k;
    Item() {}
    Item(int v) {k=v;}
    int opCmp(const Item &in v) const {calls++; return k-v.k;}
    bool opEquals(const Item &in v) const {calls++; return k==v.k;}
}
class Link { array<Link@> fields; }
class NoOrder { int i; }
int run() {
    int[] x={7,4,9,6,1,8,5};
    x.insertLast(4);
    x.insertAt(1,0);
    x.removeLast();
    x.removeAt(0);
    x.reserve(50);
    x.insertAt(3,x);
    x.removeRange(6,1);
    x.sortAsc(0,4);
    x.sortDesc(1,4);
    x.sort(inverse);
    x.reverse();
    x.sortAsc();
    x.sortDesc();
    int[] y(1,9);
    y=x;
    if (!(y==x) || y.isEmpty()) return -1;
    int total=x.find(5)+x.find(1,4)+x.findByRef(x[3])+x.findByRef(0,x[2]);
    Item[] a={Item(3),Item(9),Item(2)};
    Item[] b=a;
    a[0].k=1;
    if (b[0].k!=3 || a==b) return -2;
    b.sortAsc();
    a.sortDesc();
    total+=b.find(Item(9))+a[0].k;
    Item@[] hands={Item(1),Item(2),null,Item(3)};
    Item@[] copy=hands;
    if (hands!=copy) return -3;
    hands.sortAsc();
    total+=hands.findByRef(copy[1])+hands[3].k;
    int[][] grids={{1,2},{3,4}};
    grids.insertLast(y);
    total+=grids[2].length();
    Link@ link=Link();
    link.fields.insertLast(link);
    return 1000+100*total+calls;
}
void badIndex() { int[] a; a[11]=12; }
void badSize() { double[] a; a.resize(uint(-1)); }
void badComparison() { NoOrder[] a(3); a.sortAsc(); }
void badFind() { NoOrder[] a(1); a.find(NoOrder()); }
)AS";

static void scripts(asIScriptEngine* e) {
    auto* m=e->GetModule("array-check", asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("checks",source)>=0);
    assert(m->Build()>=0);
    auto* context=e->CreateContext();
    for (int i=-256;i<256;++i) {
        assert(context->Prepare(m->GetFunctionByName("text"))>=0);
        context->SetArgDWord(0,i);
        auto result=context->Execute();
        if(result==asEXECUTION_EXCEPTION) fprintf(stderr,"%s\\n",context->GetExceptionString());
        assert(result==asEXECUTION_FINISHED);
        auto& str=*static_cast<std::string*>(context->GetReturnObject());
        assert(str.size()>150);
        printf("text %d ",i);
        for(unsigned char b:str)printf("%02x",b);
        puts("");
    }
    context->Release();
    for (auto name: {"run","badIndex","badSize","badComparison","badFind"}) {
        auto *ctx=e->CreateContext();
        auto *f=m->GetFunctionByName(name);
        assert(f && ctx->Prepare(f)>=0);
        auto status=ctx->Execute();
        if(!strcmp(name,"run")) {
            if (status==asEXECUTION_EXCEPTION) fprintf(stderr,"%s\n",ctx->GetExceptionString());
            assert(status==asEXECUTION_FINISHED);
            assert(int(ctx->GetReturnDWord())>1000);
            printf("%s %d %u\n",name,f->GetId(),ctx->GetReturnDWord());
        } else {
            assert(status==asEXECUTION_EXCEPTION);
            printf("%s %d %s\n", name,f->GetId(),ctx->GetExceptionString());
        }
        for (bool stack : {false,true}) {
            auto detail = GetExceptionInfo(ctx,stack);
            assert(detail.empty()==(status==asEXECUTION_FINISHED));
            printf("exception %s\n",detail.c_str());
        }
        ctx->Release();
    }
    e->GarbageCollect();
    asUINT current,destroyed,detected;
    e->GetGCStatistics(&current,&destroyed,&detected);
    printf("GC %u %u %u\n",current,destroyed,detected);
    assert(detected>0);
}
static std::string formatText(void *object,int depth,CDebugger* debugger) {
    assert(debugger->GetEngine());
    return "["+std::to_string(depth)+"] "+*static_cast<std::string*>(object);
}
static std::string failText(void*,int,CDebugger*) {std::abort();}
struct Probe final : CDebugger {
    int pauses=0;
    void Output(const std::string& s) override {
        // The VM intentionally shows each live object's process address.
        std::string result=s;
        size_t p;
        while ((p=result.find("{0x"))!=std::string::npos) {
            auto end=result.find('}',p+1);
            assert(end!=std::string::npos);
            result.replace(p,end+1-p,"{object}");
        }
        printf("dbg %s",result.c_str());
    }
    void TakeCommands(asIScriptContext *ctx) override {
        ++pauses;
        assert(pauses < 32);
        for(auto cmd: {"l b","l v","l g","l m","l s","w","p local","p amount","p total",
                       "p ::total","p Thing::rate","p bad","p ?","p title","p saved"})
            assert(!InterpretCommand(cmd,ctx));
        assert(InterpretCommand(pauses==1?"s":pauses==2?"n":pauses==3?"o":"c",ctx));
    }
};
static void debugScript(asIScriptEngine* e) {
    auto* m=e->GetModule("debug-check",asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("level/fight.as",R"(
        namespace Thing { double rate = 0.123456789; }
        enum Mode { Running, Finished }
        Mode saved = Running;
        int total=4;
        string title="level";
        class Actor {
            int amount=12;
            int change(int x) {
                int local = x+amount;
                total=local+1;
                return local;
            }
        }
        int runDebug(){
            Actor actor;
            int n = actor.change(3);

            saved=Finished;
            return n+total;
        }
    )")>=0);
    assert(m->Build()>=0);
    auto *ctx=e->CreateContext();
    Probe probe;
    assert(!probe.GetEngine());
    probe.SetEngine(e);
    probe.SetEngine(e);
    probe.RegisterToStringCallback(e->GetTypeInfoByDecl("string"),formatText);
    probe.RegisterToStringCallback(e->GetTypeInfoByDecl("string"),failText);
    assert(probe.ToString(nullptr,asTYPEID_INT32,0,nullptr)=="<null>");
    for(auto cmd: {"h","l","l z","n","o","p","a","b","b :","r","q","b misc:18","r 0","b another","r all",
                   "b  dir\\fight.as  :18","b   change   ","l b"})
        assert(!probe.InterpretCommand(cmd,nullptr));
    assert(probe.InterpretCommand("",nullptr));
    assert(ctx->SetLineCallback(asMETHOD(CDebugger,LineCallback),static_cast<CDebugger*>(&probe),asCALL_THISCALL)>=0);
    assert(ctx->Prepare(m->GetFunctionByName("runDebug"))>=0);
    assert(ctx->Execute()==asEXECUTION_FINISHED && ctx->GetReturnDWord()==31);
    assert(probe.pauses>=4);
    assert(!probe.InterpretCommand("r all",nullptr));
    ctx->Release();
}
static void helpers(asIScriptEngine* e) {
    auto *ctx = e->CreateContext();
    for(int i=0;i<2;++i) {
        auto *module = i ? e->GetModule("array-check") : nullptr;
        auto *context = i ? ctx : nullptr;
        int n = -1;
        assert(ExecuteString(e,"return (4*10+2)",&n,asTYPEID_INT32,module,context)==0);
        assert(n==42);
        std::string result;
        int id = e->GetTypeIdByDecl("string");
        assert(ExecuteString(e,"return 'hello '+uint(10)",&result,id,module,context)==0);
        assert(result=="hello 10");
        assert(ExecuteString(e,"array<int> a={1,2}; a.reverse();",module,context)==0);
        void* object = nullptr;
        int arrayId = e->GetTypeIdByDecl("array<int>@");
        assert(ExecuteString(e,"array<int> a = {7,23}; return @a;",&object,arrayId,module,context)==0);
        assert(object && static_cast<CScriptArray*>(object)->GetSize()==2);
        e->ReleaseScriptObject(object,e->GetTypeInfoById(arrayId));
        for (std::string other: {"aaa","hello 10","z"}) {
            int r=-9; bool equal=false;
            assert(!CompareRelation(e,&result,&other,id,r));
            assert(!CompareEquality(e,&result,&other,id,equal));
            assert(equal==(result==other) && (r<0)==(result<other));
            printf("compare %d %s %s %d %d\n",n,result.c_str(),other.c_str(),r,int(equal));
        }
    }
    ctx->Release();

    // Exercise the offline registration file format, including category
    // ordering, non-default namespaces, masks and escaped default values.
    int count=42;
    e->SetDefaultNamespace("World");
    e->SetDefaultAccessMask(0xaa);
    assert(e->RegisterEnum("Color")>=0);
    assert(e->RegisterEnumValue("Color","Blue",15)>=0);
    assert(e->RegisterTypedef("Tick","uint64")>=0);
    assert(e->RegisterInterface("Worker")>=0);
    assert(e->RegisterInterfaceMethod("Worker","void tick(uint64)")>=0);
    assert(e->RegisterGlobalProperty("const int count",&count)>=0);
    e->SetDefaultNamespace("");
    assert(e->RegisterFuncdef("float Rate(float)")>=0);
    assert(e->RegisterGlobalFunction("void Test(const string &in arg = \"abc\")",asFUNCTION(0),asCALL_GENERIC)>=0);
    std::ostringstream out;
    assert(!WriteConfigToStream(e,out));
    printf("out %s\n",out.str().c_str());
    std::istringstream input(out.str());
    auto *copy = asCreateScriptEngine();
    copy->SetMessageCallback(asFUNCTION(message),nullptr,asCALL_CDECL);
    struct ImportFactory final: asIStringFactory {
        const void* GetStringConstant(const char*,asUINT) override {std::abort();}
        int ReleaseStringConstant(const void*) override {std::abort();}
        int GetRawStringData(const void*,char*,asUINT*) const override {std::abort();}
    } factory;
    assert(!ConfigEngineFromStream(copy,input,"config",&factory));
    assert(copy->GetTypeIdByDecl("World::Worker")>=0);
    assert(copy->GetGlobalFunctionCount()==e->GetGlobalFunctionCount());
    std::ostringstream roundtrip;
    assert(!WriteConfigToStream(copy,roundtrip));
    printf("in %s\n",roundtrip.str().c_str());
    copy->ShutDownAndRelease();
    auto *missing=asCreateScriptEngine();
    std::istringstream bad("strfactory \"string\"\n");
    assert(ConfigEngineFromStream(missing,bad)==-1);
    missing->ShutDownAndRelease();
}
int main(){
    CScriptArray::SetMemoryFunctions(allocate,dispose);
    for (bool generic:{false,true}) {
        // Compare allocation sequences for the primitive array pass.
        // The separate split test may preallocate all result slots.
        allocations=bytes=0;
        seed=0x12345;
        auto* e=asCreateScriptEngine();
        assert(e);
        e->SetMessageCallback(asFUNCTION(message),nullptr,asCALL_CDECL);
        if (generic) RegisterStdString_Generic(e); else RegisterStdString(e);
        if (generic) register_generic(e);
        else RegisterScriptArray(e,true);
        string_utils(e,generic);
        auto* st=e->GetTypeInfoByDecl("string");
        for (unsigned i=0;i<st->GetMethodCount();++i) {
            auto* m=st->GetMethodByIndex(i);
            printf("S%d %s\n",m->GetId(),m->GetDeclaration());
        }
        for (auto type: {"bool[]","int8[]","int16[]","int[]","int64[]","uint8[]","uint16[]",
                         "uint[]","uint64[]","float[]","double[]"}) {
            exercise(e->GetTypeInfoByDecl(type));
        }
        scripts(e);
        debugScript(e);
        helpers(e);
        e->ShutDownAndRelease();
        assert(live==0);
    }
}
