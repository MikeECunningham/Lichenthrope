// ABI fixture only. Neither the game nor its SDK link these registrations.
// Leave the upper bytes undefined in the same way as native bool getters.
// A caller testing a wider integer will turn a released button into "down".
#if defined(__x86_64__) && defined(__linux__)
extern "C" bool input_sample(int pressed);
asm(".text\n"
    ".type input_sample, @function\n"
    "input_sample:\n"
    "  mov $0x5e770000, %eax\n"
    "  test %edi,%edi\n"
    "  setne %al\n"
    "  ret\n"
    ".size input_sample,.-input_sample\n");
#else
static bool input_sample(int pressed) {return pressed != 0;}
#endif

static signed char narrow_signed(int x) { return (signed char)x; }
static unsigned short narrow_unsigned(int x) { return (unsigned short)x; }
static int hidden_type(const void* value,int type) {
    assert(type==asTYPEID_INT32);
    return *static_cast<const int*>(value);
}

struct TracePoint {float x,y,z;};
static TracePoint point(float x, float y, float z) {return {x,y,z};}
static float mix_point(TracePoint a,TracePoint b) {
    return a.x*b.z+a.y*b.y+a.z*b.x;
}
static float first_point(const TracePoint* p, float b) {return p->x + b;}
static int last_point(int a, const TracePoint* p) {return a + (int)p->z;}

struct TraceWide { unsigned long long x,y,z; };
static TraceWide make_wide(unsigned a,unsigned b,unsigned c) {return {a,b,c};}
static unsigned long long unpack_wide(const TraceWide& t) { return (t.x<<41) ^ (t.y<<12) ^ t.z; }

struct TraceObject {
    virtual int get(int id) const {return id+10;}
    virtual int plus(int id) const {return get(id)+3;}
    int sub(int id) const {return id-1;}
};
static TraceObject trace_object;
struct TraceExtension {
    int base = 395;
    int first(const TraceObject* self, int i) const { return base + self->plus(i); }
    virtual int last(int i, const TraceObject* self) const { return base - self->sub(i); }
};
static TraceExtension extension;
static void generic_point(asIScriptGeneric* g) {
    auto* p = static_cast<TracePoint*>(g->GetObject());
    assert(p && g->GetAuxiliary()==&extension);
    auto* result = static_cast<TracePoint*>(g->GetAddressOfReturnLocation());
    *result={p->x*2,p->y-g->GetArgFloat(0),p->z+g->GetArgDWord(1)};
}
static void generic_scalar(asIScriptGeneric* g) {
    assert(g->GetObject()==nullptr);
    assert(g->SetReturnQWord(g->GetArgDWord(0)*23ull+g->GetArgQWord(1))>=0);
}
static void failing_generic(asIScriptGeneric*) { throw 17; }
static int live_values;
struct TraceValue {
    int v;
    explicit TraceValue(int i) : v(i) { ++live_values; }
    TraceValue(const TraceValue& x) : v(x.v) { ++live_values; }
    ~TraceValue(){ assert(live_values>0); --live_values; }
};
static void construct_value(TraceValue* dst,int i){new (dst) TraceValue(i);}
static void copy_value(TraceValue* dst,const TraceValue& src){new (dst) TraceValue(src);}
static void destroy_value(TraceValue* dst){dst->~TraceValue();}
static TraceValue call_value(int x) {
    if (x==-1) throw 42;
    if (x==-2) assert(asGetActiveContext()->SetException("soft failure")>=0);
    return TraceValue(x+3);
}
static int read_value(TraceValue val) {return val.v;}
static void generic_value(asIScriptGeneric* g) {
    auto* val=static_cast<TraceValue*>(g->GetArgObject(0));
    if(val->v==-3) throw 9;
    assert(g->SetReturnDWord(val->v+4)>=0);
}
static double spill(int a, double f0, int b, float f1, int c, double f2, int d, float f3,
                    int e, double f4, int f, float f5, int g, double f6, int h, float f7,
                    double f8, int i, double f9, float f10) {
    return a+b*3+c*5+d*7+e*11+f*13+g*17+h*19+i*23+
            f0+f1*3+f2*5+f3*7+f4*11+f5*13+f6*17+f7*19+f8*23+f9*29+f10*31;
}

static void native_functions(asIScriptEngine *e) {
#define BIND(decl,fn) assert(e->RegisterGlobalFunction(decl,asFUNCTION(fn),asCALL_CDECL)>=0)
    BIND("bool sample(int)",input_sample);
    BIND("int8 narrow(int)",narrow_signed);
    BIND("uint16 shorten(int)",narrow_unsigned);
    BIND("int hidden(const ?&in)",hidden_type);
    int pod=asOBJ_VALUE|asOBJ_POD|asOBJ_APP_CLASS;
    assert(e->RegisterObjectType("Point",sizeof(TracePoint),pod|asOBJ_APP_CLASS_ALLFLOATS)>=0);
    BIND("Point point(float,float,float)",point);
    BIND("float mixPoint(Point,Point)",mix_point);
    assert(e->RegisterObjectMethod("Point","float first(float) const",asFUNCTION(first_point),asCALL_CDECL_OBJFIRST)>=0);
    assert(e->RegisterObjectMethod("Point","int last(int) const",asFUNCTION(last_point),asCALL_CDECL_OBJLAST)>=0);
    assert(e->RegisterObjectType("Wide",sizeof(TraceWide),pod|asOBJ_APP_CLASS_ALLINTS)>=0);
    BIND("Wide makeWide(uint,uint,uint)",make_wide);
    BIND("uint64 unpackWide(const Wide&in)",unpack_wide);
    assert(e->RegisterObjectType("Probe",0,asOBJ_REF|asOBJ_NOCOUNT)>=0);
    assert(e->RegisterObjectMethod("Probe","int plus(int) const",asMETHOD(TraceObject,plus),asCALL_THISCALL)>=0);
    assert(e->RegisterObjectMethod("Probe","int sub(int) const",asMETHOD(TraceObject,sub),asCALL_THISCALL)>=0);
    assert(e->RegisterGlobalProperty("Probe probe",&trace_object)>=0);
    assert(e->RegisterObjectMethod("Probe","int before(int) const",asMETHOD(TraceExtension,first),asCALL_THISCALL_OBJFIRST,&extension)>=0);
    assert(e->RegisterObjectMethod("Probe","int after(int) const",asMETHOD(TraceExtension,last),asCALL_THISCALL_OBJLAST,&extension)>=0);
    assert(e->RegisterObjectMethod("Point","Point combine(float,uint) const",asFUNCTION(generic_point),asCALL_GENERIC,&extension)>=0);
    assert(e->RegisterGlobalFunction("uint64 generic(uint,uint64)",asFUNCTION(generic_scalar),asCALL_GENERIC)>=0);
    assert(e->RegisterGlobalFunction("int failGeneric()",asFUNCTION(failing_generic),asCALL_GENERIC)>=0);
    assert(e->RegisterObjectType("Value",sizeof(TraceValue),asOBJ_VALUE|asOBJ_APP_CLASS_CDK)>=0);
    assert(e->RegisterObjectBehaviour("Value",asBEHAVE_CONSTRUCT,"void f(int)",asFUNCTION(construct_value),asCALL_CDECL_OBJFIRST)>=0);
    assert(e->RegisterObjectBehaviour("Value",asBEHAVE_CONSTRUCT,"void f(const Value&in)",asFUNCTION(copy_value),asCALL_CDECL_OBJFIRST)>=0);
    assert(e->RegisterObjectBehaviour("Value",asBEHAVE_DESTRUCT,"void f()",asFUNCTION(destroy_value),asCALL_CDECL_OBJFIRST)>=0);
    BIND("Value callValue(int)",call_value);
    BIND("int readValue(Value)",read_value);
    assert(e->RegisterGlobalFunction("int genericValue(Value)",asFUNCTION(generic_value),asCALL_GENERIC)>=0);
    BIND("double spill(int,double,int,float,int,double,int,float,int,double,int,float,int,double,int,float,double,int,double,float)", spill);
#undef BIND
}
