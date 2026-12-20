#include <Scripting/angelscript/add_on/scriptdictionary/scriptdictionary.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Scripting/angelscript/add_on/scriptstdstring/scriptstdstring.h>
#include <cstdio>
#include <cassert>
#include <map>
#include <set>
#include <string>
#include <cstring>

static void messages(const asSMessageInfo* m,void*){fprintf(stderr,"%d: %s\n",m->row,m->message);}
extern "C" int __wrap_main(int,char**) {
    auto* e=asCreateScriptEngine();
    e->SetMessageCallback(asFUNCTION(messages),nullptr,asCALL_CDECL);
    RegisterStdString(e);
    RegisterScriptArray(e,true);
    RegisterScriptDictionary(e);
    puts("\nBEGIN TRACE");
    auto* d=CScriptDictionary::Create(e);
    auto* copy=CScriptDictionary::Create(e);
    const int str=e->GetTypeIdByDecl("string");
    std::map<std::string,asINT64> numbers;
    for(int i=0;i<600;++i){
        const std::string key="item "+std::to_string((i*39)%307);
        const auto n=asINT64(i)*-6523;
        d->Set(key,n);
        numbers[key]=n;
        if(i%7==0){
            std::string title=key+" is here";
            d->Set(key+" name",&title,str);
        }
        if(i%8==0){d->Delete(key);numbers.erase(key);}
        printf("%d %u %d %d\n",i,d->GetSize(),d->GetTypeId(key),d->Exists(key));
    }
    *copy=*d;
    d->DeleteAll();
    for(auto& kv:numbers){
        auto it=copy->find(kv.first);
        assert(it!=copy->end());
        asINT64 n=0;
        double f=0.0;
        assert(copy->Get(kv.first,n) && it.GetValue(f));
        assert(n==kv.second && double(n)==f);
        printf("%s %ld %f %d\n",it.GetKey().c_str(),long(n),f,it.GetTypeId());
    }
    std::set<std::string> keys;
    for(auto& kv:*copy){
        assert(keys.insert(kv.GetKey()).second);
        if(kv.GetTypeId()==str){
            std::string title;
            assert(kv.GetValue(&title,str) && title==kv.GetKey().substr(0,kv.GetKey().size()-5)+" is here");
        }
    }
    auto* names=copy->GetKeys();
    assert(names->GetSize()==keys.size());
    for(unsigned j=0;j<names->GetSize();++j)assert(keys.erase(*static_cast<std::string*>(names->At(j)))==1);
    names->Release();
    copy->Release();
    d->Release();

    const char* code=R"AS(
    int check() {
        dictionary d={{"a",int8(-3)},{"f",float(4.5)},{"name","ok"},{"b",true}};
        int64 n=0;
        double f=0.0;
        string s;
        bool b=false;
        if(!d.get("a",n) || !d.get("f",f) || !d.get("b",b) || !d.get("name",s))return -1;
        if(n!=-3 || f!=4.5 || !b || s!="ok")return -2;
        dictionary@ child=dictionary();
        @d["child"]=@child;
        @child["parent"]=@d;
        child["score"]=int64(304);
        dictionary@ other;
        if(!d.get("child",@other) || other !is child)return -3;
        return int(int64(other["score"]));
    }
    )AS";
    auto* m=e->GetModule("dictionary",asGM_ALWAYS_CREATE);
    assert(m->AddScriptSection("test",code,strlen(code))>=0);
    assert(m->Build()>=0);
    auto* ctx=e->CreateContext();
    for(int j=0;j<60;++j){
        assert(ctx->Prepare(m->GetFunctionByName("check"))==0);
        assert(ctx->Execute()==asEXECUTION_FINISHED);
        const auto n=int(ctx->GetReturnDWord());
        assert(n==304);
        printf("script %d\n",n);
        ctx->Unprepare();
        e->GarbageCollect();
    }
    ctx->Release();
    e->ShutDownAndRelease();
    puts("\nEND TRACE");
    return 0;
}
