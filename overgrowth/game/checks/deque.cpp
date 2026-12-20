// Compare native and Rust operations on the same SDK storage. Reference
// iterators also read the Rust-owned data and vice versa on every iteration.
#include "reference/deque_layout.h"
#include <cassert>
#include <cstdio>
#include <random>
#include <string>
#include <vector>

using lc::ElementOps;
extern "C" void change(const ElementOps*,void*,int,void*,void*);
extern "C" void verify(const ElementOps*,void*,uint64_t,void**);
static std::vector<int> events;
template<size_t Width>
struct Value {
    int id;
    std::string text;
    char pad[Width]{};
    explicit Value(int value) : id(value),text(id%95,'a'+id%26) {}
    Value(const Value&)=default;
    Value(Value&&)=default;
    Value& operator=(const Value&)=default;
    Value& operator=(Value&&)=default;
    ~Value(){events.push_back(id);}
    bool operator==(const Value& rhs)const{return id==rhs.id&&text==rhs.text;}
};

template<size_t Width>
void exercise() {
    using T=Value<Width>;
    using Q=std::deque<T>;
    using Iter=typename Q::iterator;
    constexpr auto ops=lc::DequeLayout<T,lc::Copy|lc::Take|lc::Assign|lc::Shift|lc::Destroy>::get();
    auto check=[&](Q& a,Q& b){
        assert(a==b);
        std::vector<void*> values;
        for(auto& item:b)values.push_back(&item);
        verify(&ops,&b,a.size(),values.data());
        auto x=a.begin(),y=b.begin();
        assert(x._M_cur-x._M_first==y._M_cur-y._M_first);
        assert(a.end()._M_node-x._M_node==b.end()._M_node-y._M_node);
    };
    std::mt19937 rng(137);
    Q a,c,d;
    alignas(Q) unsigned char bmem[sizeof(Q)];
    auto& b=*reinterpret_cast<Q*>(bmem);
    change(&ops,&b,0,nullptr,nullptr);
    for(int i=1;i<=25000;++i) {
        const int action=rng()%100;
        int op=action<28?1:action<42?2:action<56?3:action<67?4:action<79?5:
            action<90?6:action<92?7:action<96?8:action==96?9:action==97?10:12;
        if(op>=4&&op<=6&&a.empty())op=3;
        if(i<501)op=i%2?1:3;
        if(i==501)op=8;
        if(i==502)op=7;
        if(i==503)op=12;
        auto idx=a.empty()?0:rng()%a.size();
        auto it=a.begin()+idx;
        typename Q::const_iterator jt=b.begin()+idx;
        Iter expected,actual;
        T x(i),y(i);
        Q* subject=&b;
        void* value=&y;
        auto* saved=b.empty()?nullptr:&b[idx];
        if(op==10) {
            Q ref(std::move(a));
            alignas(Q) unsigned char tmp[sizeof(Q)];
            auto& moved=*reinterpret_cast<Q*>(tmp);
            change(&ops,&moved,op,&b,nullptr);
            check(ref,moved);
            check(a,b);
            moved.~Q();
            continue;
        }
        events.clear();
        switch(op) {
            case 1:a.push_back(x);break;
            case 2:a.push_back(std::move(x));break;
            case 3:a.push_front(x);break;
            case 4:a.pop_front();break;
            case 5:a.pop_back();break;
            case 6:expected=a.erase(it);value=&jt;break;
            case 7:a.clear();break;
            case 8:c=a;subject=&d;value=&b;break;
            case 9:c=std::move(a);subject=&d;value=&b;break;
            case 12:a.swap(c);value=&d;break;
        }
        auto order=events;
        events.clear();
        change(&ops,subject,op,value,&actual);
        assert(x==y&&events==order);
        if(saved&&op<=3)assert(saved==&b[idx+(op==3)]);
        if(op==6)assert(expected-a.begin()==actual-b.begin());
        check(a,b);
        check(c,d);
    }
    change(&ops,&b,11,nullptr,nullptr);
}

int main(){
    exercise<1>();
    exercise<192>();
    exercise<692>();
    printf("Verified 75000 queue operations including iterator and lifetime checks\n");
}
