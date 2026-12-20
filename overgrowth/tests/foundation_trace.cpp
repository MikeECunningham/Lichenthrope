// SPDX-License-Identifier: Apache-2.0
#include <Asset/assetloaderrors.h>
#include <Asset/assettypes.h>
#include <Compat/time.h>
#include <Editors/entity_type.h>
#include <Editors/mem_read_entity_description.h>
#include <Internal/modid.h>
#include <Internal/spawneritem.h>
#include <Internal/casecorrectpath.h>
#include <Internal/path.h>
#include <Internal/datemodified.h>
#include <Internal/textfile.h>
#include <Internal/memwrite.h>
#include <Internal/varstring.h>
#include <Internal/stopwatch.h>
#include <Threading/thread_sanity.h>
#include <Threading/thread_name.h>
#include <Threading/sdl_wrapper.h>
#include <Steam/ugc_id.h>
#include <Utility/strings.h>
#include <Utility/commonregex.h>
#include <cassert>
#include <sstream>
#include <string>
#include <vector>
#include <iostream>
#include <memory>
#include <thread>
#include <random>
#include <cstring>
#include <cstdlib>
#include <cstdint>
#include <cstdio>
#include <algorithm>

int GetDepth(int,const std::vector<int>&);
int GetTotalNumChildren(int,const std::vector<int>&);
int GetNumChildren(int,const std::vector<int>&);
int GetNumConnections(int,const std::vector<int>&);
std::vector<int> GetChildren(int,const std::vector<int>&);
std::vector<int> GetChildrenRecursive(int,const std::vector<int>&);
std::vector<int> GetConnections(int,const std::vector<int>&);
std::vector<int> FindTreePath(int,int,const std::vector<int>&);
void GetBalancedTree(std::vector<int>&);
static void emit(int x){fwrite(&x,sizeof(x),1,stdout);}
static void put(const std::vector<int>& v){emit(v.size());for(int x:v)emit(x);}
static void put(const std::string& s){emit(s.size());fwrite(s.data(),1,s.size(),stdout);}
static void trees(std::mt19937& rng){
    for(int i=2;i<66;i++){
        for(int k=0;k<8;k++){
            std::vector<int> p{-1};
            for(int j=1;j<i;j++)p.push_back(k?int(rng()%j):j-1);
            if(k&1)GetBalancedTree(p);
            put(p);
            for(int n=0;n<i;++n){
                emit(GetDepth(n,p));emit(GetTotalNumChildren(n,p));emit(GetNumChildren(n,p));
                emit(GetNumConnections(n,p));put(GetChildren(n,p));put(GetChildrenRecursive(n,p));
                put(GetConnections(n,p));put(FindTreePath(n,rng()%i,p));
            }
        }
    }
}
static void strings(std::mt19937& r){
    CommonRegex matcher;
    std::vector<std::string> names={"true","false","True","TRUE","TrueX","No","Yes","no","yes","nO","False","xxNo","",
      "a","b","\xc3\xa9","\xe7\x8c\xab","\xf0\x9f\xaa\xb5","a.b.C","./abc.one.def","/abc/.file","foo","fooXYZ","a/b","some\tFile",
      std::string("yes\0abc",7),std::string(300,'z')};
    std::vector<const char*> labels;
    std::vector<std::pair<const char*,const char*>> pairs;
    for(auto& n:names){labels.push_back(n.c_str());pairs.emplace_back(n.c_str(),"value");}
    for(auto& n:names){
        const char* p=n.c_str();
        put(UTF8ToLower(n));put(RemoveFileEnding(n));
        emit(saysTrue(p));emit(matcher.saysTrue(n));emit(matcher.saysFalse(n));emit(matcher.saysTrue(p));emit(matcher.saysFalse(p));
        emit(FindStringInArray(labels.data(),labels.size(),p));emit(FindStringInArray(labels,p));emit(FindStringInArray(pairs,p));
        emit(GetCodepointCount(n));
        for(unsigned i=0;i<=n.size()+2;i++)emit(GetLengthInBytesForNCodepoints(n,i));
        for(char q:{'a','/','.'}){emit(CountCharsInString(p,q));for(int i=0;i<5;i++)emit(FindNthCharFromBack(p,q,i));}
        for(const auto& x:names){
            emit(beginswith(p,x.c_str()));emit(endswith(p,x.c_str()));emit(strcont(p,x.c_str()));
            emit(pstrmtch(p,x.c_str(),r()%8));emit(hasEnding(n,x));emit(hasBeginning(n,x));
            emit(hasAnyOfEndings(n,{x,".png",".xml"}));
        }
        std::vector<char> temp(p,p+strlen(p)+1);
        UTF8InPlaceLower(temp.data());put(temp.data());
        for(unsigned size=1;size<16;size++){
            char data[16];
            emit(UTF8ToLower(data,size,p));put(std::string(data,size));
            emit(UTF8ToUpper(data,size,p));put(std::string(data,size));
        }
    }
    emit(matcher.saysFalse(nullptr));emit(matcher.saysTrue(nullptr));emit(saysTrue(nullptr));put(nullAsEmpty(nullptr));
}
static void mods(std::mt19937& r){
    for(int i=0;i<128;i++){
        // Native bit construction expects zeroed storage.
        alignas(ModValidity) char data[sizeof(ModValidity)]={};
        const auto& a=*new(data)ModValidity(uint16_t(i));
        auto b=ModValidity((uint64_t(r())<<32)|r(),(uint64_t(r())<<32)|r());
        auto c=a; c|=b; c.Append(c);
        std::ostringstream s;
        s<<a<<b<<(a&b)<<(a|b)<<~a<<c<<a.Intersection(b)<<a.Union(b);
        emit(a.Intersects(b));emit(a.NotEmpty());emit(ModValidity().Empty());emit(a!=b);
        auto id=ModID(i-2);auto u=UGCID(i-2);
        s<<CoreGameModID<<id<<u;
        emit(id.Valid());emit(u.Valid());emit(id==ModID());emit(id!=CoreGameModID);emit(u!=UGCID());emit(u==UGCID(i));
        put(s.str());
        SpawnerItem obj("mod","test",std::string(i,'x'),"thumb");
        put(obj.path);put(obj.mod_source_title);emit(obj==SpawnerItem("2","test",obj.path,"thumb"));
        emit(obj==SpawnerItem());
    }
}
static void records(std::mt19937& r){
    std::vector<char> storage;
    for(int i=0;i<2048;++i){
        int cur=storage.size();
        ItemConnectionData a{int(r()),int(r()),std::string(size_t(r()%50),char(r())),int(r()%2)};
        NavMeshConnectionData n{int(r()),int(r()),SamplePolyAreas(1+r()%11)};
        MemWriteItemConnectionData(a,storage);
        MemWriteNavMeshConnectionData(n,storage);
        ItemConnectionData b;NavMeshConnectionData m;
        MemReadItemConnectionData(b,storage,cur);MemReadNavMeshConnectionData(m,storage,cur);
        emit(b.id);emit(b.attachment_type);emit(b.mirrored);put(b.attachment_str);emit(m.other_object_id);emit(m.offmesh_connection_id);emit(m.poly_area);emit(cur);
    }
    fwrite(storage.data(),1,storage.size(),stdout);
    int first=0; memread(&first,4,1,storage); emit(first);
    int offset=12;
    memread(&first,4,1,storage,offset);emit(first);emit(offset);
    memwrite(&first,4,1,storage);emit(storage.size());
}
static void files(bool translated){
    std::string name="a/b/f.txt";
    char body[]="text\n";
    emit(textFileWrite(&name[0],body));
    std::string result;
    textFileRead(name,&result);put(result);
    Path p;strcpy(p.original,"resource/alias");strcpy(p.resolved,name.c_str());p.source=kDataPaths;p.valid=true;p.mod_source=ModID(7);
    Path q;
    put(p.GetFullPathStr());put(p.GetOriginalPathStr());put(p.GetOriginalPath());put(p.GetFullPath());
    put(p.GetAbsPathStr());emit(p.GetModsource().id);emit(p.isValid());emit(q.isValid());emit(p==q);emit(p==p);emit(p<q);emit(q<p);
    std::ostringstream s;s<<p<<q;put(s.str());
    std::string corrected;
    // The original fortified build aborts in __realpath_chk because its
    // buffer is smaller than PATH_MAX. Check the replacement independently.
    if (translated) {
        assert(IsPathCaseCorrect(name,&corrected));
        assert(corrected==name);
    }
    char date[50];
    emit(GetDateModifiedString(name.c_str(),date,50));emit(std::stoll(date)==GetDateModifiedInt64(p));
    emit(GetDateModifiedInt64("does/not/exist")==-1);
    for(int n:{0,1,2,4,12})for(float v:{0.f,-0.f,1.234567f,-2.f,1.e10f})put(FloatString(v,n));
}
extern "C" int __wrap_main(int,char** argv){
    std::mt19937 r(18291);
    std::cout<<"\nBEGIN TRACE\n"<<std::flush;
    RegisterMainThreadID();assert(AssertMainThread());
    emit(IsMainThread());std::thread worker([]{NameCurrentThread("trace");emit(IsMainThread());});worker.join();
    for(unsigned n:{0u,17u,1000u,10001u}) emit(ToNanoseconds(n));
    Stopwatch sw;PrecisionStopwatch ps;
    BusyWaitMilliseconds(0);emit(sw.ReportMilliseconds()<1000);emit(sw.StopAndReport()<1000);
    emit(ps.StopAndReportNanoseconds()<1000000000);emit(GetPrecisionTime()!=0);
    for(int i=0;i<60;i++){
        auto name=GetAssetTypeString(AssetType(i));put(name);emit(GetAssetTypeValue(name));put(CStringFromEntityType(EntityType(i)));
        int j=i;put(GetLoadErrorString(j));
    }
    emit(GetAssetTypeValue("UNKNOWN_TYPE"));
    trees(r);mods(r);records(r);files(std::string(argv[0]).find("/rust")!=std::string::npos);strings(r);
    std::cout<<"\nEND TRACE\n"<<std::flush;
    return 0;
}
