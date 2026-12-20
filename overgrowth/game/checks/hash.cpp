// Differential fixture only. Native C++ is the reference, never the client.
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <random>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

extern "C" void* probe(const void*,const void*,uint32_t,uint64_t,uint64_t);
static std::mt19937_64 rng(4098);
static size_t lookups;
template<typename T,typename K>
void check(const T& table,const K& k,unsigned tag) {
    auto result=table.find(k);
    assert(probe(&table,&k,tag,table.size(),table.hash_function()(k))==result._M_cur);
    ++lookups;
}
template<typename K,typename Make>
void test(unsigned tag,Make make) {
    std::unordered_map<K,int> m;
    std::unordered_set<K> s;
    std::vector<K> keys;
    for (int i=0;i!=4000;i++) {
        K k=make(i);
        keys.push_back(k);
        check(s,k,tag); check(m,k,tag);
        s.insert(k); m[k]=i;
        check(s,k,tag); check(m,k,tag);
        if (i%3==0) {
            const auto& old=keys[rng()%keys.size()];
            s.erase(old); m.erase(old);
        }
    }
    for (auto n:{250u,4000u,20000u}) {
        s.rehash(n); m.rehash(n);
        for(const auto& k:keys) {
            check(s,k,tag); check(m,k,tag);
        }
    }
}

#include "reference/hash_node.h"
using lc::HashOps;
extern "C" void* access(const HashOps*,void*,void*,unsigned);
extern "C" uint64_t erase(const HashOps*,void*,void*,unsigned);
extern "C" void* erase_at(const HashOps*,void*,void*,unsigned);
extern "C" void clear_table(const HashOps*,void*);
extern "C" void add(const HashOps*,void*,void*,unsigned,void*);
static std::vector<int> removed;
struct Value {
    int tag=0;
    ~Value(){removed.push_back(tag);}
};
template<class K>void compare(const std::unordered_map<K,Value>& a,const std::unordered_map<K,Value>& b) {
    assert(a.size()==b.size());
    assert(a.bucket_count()==b.bucket_count());
    auto bi=b.begin();
    for(auto& row:a){
        assert(bi!=b.end() && row.first==bi->first && row.second.tag==bi->second.tag);
        assert(a.bucket(row.first)==b.bucket(row.first));
        assert(b.find(row.first)==bi);
        ++bi;
    }
}
static size_t updates;
template<class K,class Make>
void change(unsigned tag,Make make) {
    using Table=std::unordered_map<K,Value>;
    using Set=std::unordered_set<K>;
    Table a,b;
    Set seen,actual;
    constexpr auto ops=lc::HashLayout<Table>::template access<const K&>();
    constexpr auto moving=lc::HashLayout<Table>::template access<K&&>();
    constexpr auto sets=lc::HashLayout<Set>::copy();
    std::vector<K> bank;
    for(int i=0;i<1600;i++)bank.push_back(make(i));
    for(float factor:{1.0f,0.5f,3.0f,1.7f}) {
        a.max_load_factor(factor);b.max_load_factor(factor);
        for(int i=0;i!=12000;i++) {
            K k=bank[rng()%bank.size()], ref=k;
            int op=rng()%17;
            removed.clear();
            if(op<11){
                Value& v=(op<8?a[k]:a[std::move(k)]);
                auto* w=static_cast<Value*>(access(op<8?&ops:&moving,&b,&ref,tag));
                assert(k==ref && v.tag==w->tag);
                v.tag=w->tag=i;
            } else if(op<14) {
                assert(a.erase(k)==erase(&ops,&b,&k,tag));
            } else if(op==14 && a.size()) {
                auto i=a.begin(),j=b.begin();
                auto n=rng()%a.size();
                std::advance(i,n);std::advance(j,n);
                auto after=a.erase(i);
                auto* p=erase_at(&ops,&b,&j,tag);
                assert(after==a.end()?p==nullptr:p==b.find(after->first)._M_cur);
            } else {
                auto expected=seen.insert(k);
                std::pair<typename Set::iterator,bool> result;
                add(&sets,&actual,&k,tag,&result);
                assert(expected.second==result.second && *expected.first==*result.first);
                assert(std::equal(actual.begin(),actual.end(),seen.begin(),seen.end()));
            }
            ++updates;
            if(i%80==0)compare(a,b);
            if(removed.size()) assert(removed.size()==2 && removed[0]==removed[1]);
        }
        compare(a,b);
        removed.clear();a.clear();auto expected=removed;removed.clear();
        clear_table(&ops,&b);assert(removed==expected);
        compare(a,b);
    }
}
#include <map>
#include <array>
extern "C" void* allocate_table();
extern "C" void swap_table(void*,void*);
extern "C" void* assign_table(const HashOps*,void*,void*);
extern "C" void copy_range(const HashOps*,void*,void*,void*);
extern "C" void emplace_value(const HashOps*,void*,void*,void*,void*);
using Pipeline=std::array<unsigned char,88>;
struct KeyHash {
    size_t operator()(const Pipeline& key) const {
        uint64_t h=1469598103934665603ULL;
        for(auto b:key)h=(h^b)*1099511628211ULL;
        return h;
    }
};
void pipeline_cache() {
    using Table=std::unordered_map<Pipeline, uint64_t, KeyHash>;
    auto ops=lc::HashLayout<Table,true>::access<const Pipeline&>();
    Table table;
    for (int i=0;i<5000;++i) {
        Pipeline key{};
        for(int j=0;j<84;++j) key[j]=rng();
        check(table,key,5);
        auto* v=static_cast<uint64_t*>(access(&ops,&table,&key,5));
        *v=i;
        check(table,key,5);
        assert(table.at(key)==uint64_t(i));
    }
    clear_table(&ops,&table);
    assert(table.empty());
}
void tables() {
    using Table=std::unordered_map<int, Value>;
    using Layout=lc::HashLayout<Table>;
    auto ops=Layout::copy();
    auto construct=Layout::get(&Layout::emplace<Value>);
    auto& dynamic=*static_cast<Table*>(allocate_table());
    Table a,b,mirror;
    assert(dynamic.bucket_count()==1);
    for (int n:{1,0,3,518,43,3091,8,67}) {
        Table src;
        for(int i=0;i<n;++i)src[(i-77)*13].tag=i;
        mirror=src;
        assert(assign_table(&ops,&a,&src)==&a);
        compare(mirror,a);
        assert(assign_table(&ops,&a,&a)==&a);
        compare(mirror,a);
        swap_table(&dynamic,&a);
        compare(mirror,dynamic);
        swap_table(&a,&dynamic);
        compare(mirror,a);
        swap_table(&a,&a);
        compare(mirror,a);
        swap_table(&a,&b);
        compare(mirror,b);
        for(int i=0;i<60;++i) {
            int key=i%31;
            Value v;v.tag=i;
            auto expected=mirror.emplace(key,v);
            decltype(expected) result;
            emplace_value(&construct,&b,&key,&v,&result);
            assert(expected.second==result.second && result.first->second.tag==expected.first->second.tag);
            compare(mirror,b);
        }
    }
    delete &dynamic;
    std::map<unsigned,Value> players;
    for(unsigned i=0;i<2000;++i)players[(i*3301)%2017].tag=i;
    using Roster=std::unordered_map<unsigned,Value>;
    auto copy=lc::HashLayout<Roster>::copy();
    Roster src,dst;
    for(auto it:{players.begin(),std::next(players.begin(),17),players.end()}) {
        auto end=players.end();
        src.insert(it,end);
        copy_range(&copy,&dst,&it,&end);
        compare(src,dst);
    }
}

int main(){
    tables();
    pipeline_cache();
    change<int>(0,[](int i){return (i%2 ? -1:1)*i*13;});
    change<unsigned>(1,[](int i){return rng();});
    change<unsigned char>(2,[](int i){return i;});
    change<uint64_t>(3,[](int i){return rng();});
    change<std::string>(4,[](int i){
        std::string s(i%91,'\0');
        for(char& c:s)c=char(rng());
        return s;
    });
    printf("Verified %zu hash mutations, traversal and destruction order\n",updates);
    test<int>(0,[](int i){return (i%2 ? -1:1)*i*13;});
    test<unsigned>(1,[](int i){return rng();});
    test<unsigned char>(2,[](int i){return i;});
    test<uint64_t>(3,[](int i){return rng();});
    test<std::string>(4,[](int i){
        std::string s(i%91,'\0');
        for(char& c:s)c=char(rng());
        return s;
    });
    printf("Verified %zu hash and bucket lookups\n",lookups);
}
