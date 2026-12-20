// Compare the live list operations with libstdc++ using non-trivial
// values. A moved string, object lifetime and traversal order are observable.
#include "reference/list_node.h"
#include <cassert>
#include <cstdio>
#include <random>
#include <string>
#include <unordered_map>
#include <vector>

extern "C" void* make_list();
extern "C" void change(const lc::ElementOps*,void*,int,void*,void*,uint64_t);
extern "C" void verify(void*,uint64_t,void*,void*);

static std::vector<int> events;
struct Record {
    int value=0;
    std::string name;
    Record()=default;
    explicit Record(int id): value(id),name(id%90,'a'+id%26) {}
    Record(const Record&)=default;
    Record(Record&&)=default;
    Record& operator=(const Record&)=default;
    ~Record() { events.push_back(value); }
    bool operator==(const Record& b)const{return value==b.value && name==b.name;}
};
using List=std::list<Record>;
static constexpr auto desc=lc::ListLayout<Record,lc::Destroy|lc::Init|lc::Copy|lc::Take|lc::Assign>::get();
static bool cmp(const Record& a,const Record& b){return a.value%7>b.value%7;}
static void check(List& a,List& b) {
    assert(a==b);
    verify(&b,a.size(),a.empty()?nullptr:&b.front(),a.empty()?nullptr:&b.back());
    auto rev=b.rbegin();
    for(auto it=a.rbegin();it!=a.rend();++it,++rev)assert(*it==*rev);
    assert(rev==b.rend());
}
int main() {
    std::mt19937 rng(9268);
    List a,c,d;
    auto& b=*static_cast<List*>(make_list());
    int count=0;
    for(int i=1;i<=50000;++i) {
        int op=rng()%11;
        if((op==4||op==5)&&a.empty())op=0;
        const size_t n=op==3?rng()%90:rng()%(a.size()+(op==5?0:1));
        auto it=std::next(a.begin(),n*(op!=3)), jt=std::next(b.begin(),n*(op!=3));
        Record x(i), y(i);
        std::vector<const Record*> addresses;
        List::iterator expected,actual;
        void* data=&y;
        void* other=nullptr;
        List* subject=&b;
        events.clear();
        switch(op) {
            case 0:a.push_back(x);break;
            case 1:a.push_back(std::move(x));break;
            case 2:a.push_front(x);break;
            case 3:a.resize(n);break;
            case 4:a.pop_front();break;
            case 5:expected=a.erase(it);data=&jt;other=&actual;break;
            case 6:a.clear();break;
            case 7:c=a;other=&b;subject=&d;break;
            case 8:
                for(auto& ref:b)addresses.push_back(&ref);
                a.sort(cmp);data=reinterpret_cast<void*>(cmp);break;
            case 9:a.splice(it,c);other=&d;data=&jt;break;
            case 10:{
                List ref(a);
                alignas(List) unsigned char buf[sizeof(List)];
                auto& obj=*reinterpret_cast<List*>(buf);
                change(&desc,&obj,op,nullptr,&b,0);
                check(ref,obj);
                obj.~List();
                ++count;
                continue;
            }
        }
        auto order=events;
        events.clear();
        change(&desc,subject,op,data,other,n);
        assert(x==y && events==order);
        if(op==5)assert(std::distance(a.begin(),expected)==std::distance(b.begin(),actual));
        if(op==8)for(auto ptr:addresses) {
            bool found=false;
            for(auto& item:b)found|=ptr==&item;
            assert(found);
        }
        check(a,b);
        check(c,d);
        ++count;
    }
    change(&desc,&b,11,nullptr,nullptr,0);
    constexpr auto pointers=lc::ListLayout<int*,lc::Destroy>::get();
    int x,y;
    std::list<int*> addresses{&x,&y,&x,&x};
    change(&pointers,&addresses,12,&addresses.front(),nullptr,0);
    assert(addresses.size()==1&&addresses.front()==&y);
    printf("Verified %d list operations, node stability and destruction order\n",count);
}
