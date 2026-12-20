// Application ABI comparison. Only the reference executable links JsonCpp.
#include <JSON/json.h>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cmath>
#include <string>
#include <vector>
#include <limits>
#include <new>
#include <sstream>
#include <cstdlib>
void* og_malloc(size_t size,unsigned char){return std::malloc(size);}
void og_free(void* p){std::free(p);}

using Json::Value;
#ifndef REFERENCE
extern "C" bool decode(const std::string*,Value*,bool,std::string*);
extern "C" void encode(void*,const Value*,bool);
extern "C" void json_first(void*,const Value*);
extern "C" const Value* json_step(void*);
#endif

static uint64_t seed=0x75303;
static uint64_t draw() {
    seed ^= seed<<13;
    seed ^= seed>>7;
    seed ^= seed<<17;
    return seed;
}

static std::string write(const Value& v,bool pretty) {
#ifdef REFERENCE
    return pretty?Json::StyledWriter().write(v):Json::FastWriter().write(v);
#else
    alignas(std::string) unsigned char out[sizeof(std::string)];
    encode(out,&v,pretty);
    auto* text = reinterpret_cast<std::string*>(out);
    std::string copy=*text;
    text->~basic_string();
    return copy;
#endif
}

static void show(const std::string& s) {
    for(unsigned char c:s)printf("%02x",c);
    putchar(' ');
}

static void inspect(const Value& v){
    printf("%d %u %d%d%d%d%d%d%d%d%d%d%d%d%d ",int(v.type()),v.size(),v.empty(),v.isNull(),v.isBool(),
           v.isInt(),v.isUInt(),v.isInt64(),v.isUInt64(),v.isIntegral(),v.isDouble(),
           v.isNumeric(),v.isString(),v.isArray(),v.isObject());
    for(int t=0;t<8;++t)printf("%d",v.isConvertibleTo(Json::ValueType(t)));
    if(v.isInt())printf(" i%d",v.asInt());
    if(v.isUInt())printf(" u%u",v.asUInt());
    if(v.isInt64())printf(" l%lld",static_cast<long long>(v.asInt64()));
    if(v.isUInt64())printf(" h%llu",static_cast<unsigned long long>(v.asUInt64()));
    if(v.isNumeric()||v.isNull()||v.isBool())printf(" d%a f%a b%d",v.asDouble(),double(v.asFloat()),v.asBool());
    putchar(' ');
    if(!v.isArray()&&!v.isObject())show(v.asString());
    show(write(v,false));show(write(v,true));
    putchar('\n');
}

static void walk(const Value& v) {
#ifdef REFERENCE
    for(auto& child:v)show(write(child,false));
#else
    alignas(8) unsigned char cursor[16];
    json_first(cursor,&v);
    while(auto* child=json_step(cursor))show(write(*child,false));
#endif
    putchar('\n');
}

static void parse(const std::string& data){
    for(bool collect: {true,false}){
        Value root;
        std::string errors;
#ifdef REFERENCE
        std::istringstream input(data);
        Json::CharReaderBuilder builder;
        builder["collectComments"]=collect;
        bool ok=Json::parseFromStream(builder,input,&root,&errors);
#else
        bool ok=decode(&data,&root,collect,&errors);
#endif
        printf("parse %d %d ",int(collect),int(ok));
        show(data);show(errors);putchar('\n');
        inspect(root);walk(root);
        if(root.isArray())for(unsigned i=0;i<root.size();++i)inspect(static_cast<const Value&>(root)[i]);
        if(root.isObject())for(auto& key:root.getMemberNames())inspect(static_cast<const Value&>(root)[key]);
    }
}

int main(){
    static_assert(sizeof(Value)==24 && alignof(Value)==8);
    for(auto* c: {
        "","{}","[]","null","-","true","false","-0","-0.0","[1.0,-1e-6,-5.25e+16,12.0e2,1.]",
        "[2147483647,2147483648,4294967295,4294967296,9223372036854775807,9223372036854775808]",
        "[-9223372036854775808,18446744073709551615,18446744073709551616,-9223372036854775809]",
        "{\"b\":1,\"a\":3,\"b\":2}ignored",
        "[\"a\\u0000b\", \"\\uD83E\\uDD8A\",\"so\\u2728ft\", \"\\t\\\\\\n\\r\", \"街\"]",
        "{\"a\\u0000b\":1,\"a\":true, \"x\": [null,false,12,{\"key\":5}]}",
        "//first\n/* next */\n[1, 2,\n // test\n 3]\n// tail\n",
        "{\"a\": [ 1, 2 ], // first\n \"b\":/*test*/ 4.25,\n// end\n \"c\":\"hey\"} // ok\r\n",
        "//header\r\n{\n  /*yes*/\"a\": /*line\n comment*/ 8,\n \"b\": [ 7,8,9 ]\n}\n",
        "[1,]","[1","[1 2]","{,}","{\"a\":}","{\"a\" 1}","{\"b\":1,}","{\"b\":1", "er", "1e",
        "\"\\q\"","\"\\u0\"","\"\\u0x45\"","\"\\uD800\"","\"\\uDC00\"","\"\\uD800010203\"",
        "[1,2,3 /* abc */ ]","[ /* empty */ ]","{/*empty*/}","\"unterminated",
        "/*comment*/ {\"x\": 15} /*after*/", "[0.0,1234.5e-25,1.7976931348623157e308,2.2250738585072014e-308]"
    })parse(c);
    for(unsigned i=0;i<1000;++i){
        Value v;
        v["a"]=Json::UInt64(draw());
        v["n"]=Json::Int64(draw());
        auto n=draw();double d;std::memcpy(&d,&n,sizeof(d));
        if(std::isfinite(d))v["d"]=d;
        v["b"]=bool(draw()&1);
        v["list"][i%6]=std::to_string(draw());
        parse(write(v,(i&1)!=0));
    }
    std::string binary;
    for(int i=0;i<256;++i)binary.push_back(char(i));
    for(int i=0;i<=7;++i)inspect(Value(Json::ValueType(i)));
    for(const auto& v:{Value(false),Value(true),Value(""),Value(binary),Value(-0.0),Value(0.5),Value(-9e-7),
                      Value(100000.0),Value(1.0e-4),Value(1.0e17),Value(-1.01e-4),Value(1e-310),
                      Value(std::numeric_limits<Json::Int64>::min()),Value(std::numeric_limits<Json::UInt64>::max())})
        inspect(v);
    for(unsigned i=0;i<66000;++i){
        auto n=draw();
        double d;
        std::memcpy(&d,&n,sizeof(d));
        if(std::isfinite(d))inspect(Value(d));
        if(i<4096){inspect(Value(Json::Int64(n)));inspect(Value(Json::UInt64(n)));}
    }
    Value root,empty,other(Json::arrayValue);
    auto& stable=root["stable"];
    stable=101;
    for(unsigned i=0;i<128;++i)root[std::to_string(i)+" key"]=i;
    assert(&root["stable"]==&stable&&stable.asInt()==101);
    for(auto& name:root.getMemberNames())show(name);
    putchar('\n');
    inspect(root);walk(root);
    auto& a=root["array"];
    a[3]=123;
    a[7]=Value();
    a.resize(12);
    assert(a.isValidIndex(1)&&!a.isValidIndex(12));
    assert(!a.removeIndex(1,&other));
    inspect(a);walk(a);
    assert(a.removeIndex(3,&other) && other.asInt()==123);
    a.resize(6);
    a.append(binary);
    a.append(a[6]);
    inspect(a);walk(a);
    std::string key("one\0two",7);
    root[key]="quoted\"value";
    const auto& read=root;
    assert(read.isMember(key)&&!read.isMember("one")&&read[key].asString()=="quoted\"value");
    assert(root.get(key,17)==read[key]&&root.get("missing",18).asInt()==18);
    inspect(root.removeMember("1 key"));
    inspect(root);
    assert(root.removeMember(key,&other));
    inspect(other);
    auto copy=root;
    assert(copy==root);
    copy["stable"]=false;
    assert(copy!=root);
    root=root["array"];
    inspect(root);
    copy.clear();inspect(copy);
    for(unsigned i=0;i<256;++i){
        Value arr(Json::arrayValue);
        for(unsigned j=0;j<i%32;++j){
            if(j%6==0)arr.append(Value(Json::objectValue));
            else if(j%5==0)arr.append(Value(std::string((i+j)%65,'x')));
            else arr.append(Value(int(draw()&4095)));
        }
        inspect(arr);
    }
}
