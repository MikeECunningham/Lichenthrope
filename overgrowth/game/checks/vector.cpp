// Differential interop test. This driver is not part of the client.
#include "reference/vector_element.h"
#include <algorithm>
#include <cassert>
#include <iostream>
#include <deque>
#include <map>
#include <set>
#include <random>
#include <string>
#include <vector>

extern "C" void exercise(const lc::ElementOps*, unsigned, void*, void*, void*, uint64_t);

struct Event {
    char action;
    int value;
    bool operator==(const Event& other) const {
        return action == other.action && value == other.value;
    }
};
static std::vector<Event> trace;
static void log(char op, int value) { trace.push_back({op, value}); }

// Probe both relocation paths. Move changes the source so aliasing errors
// are apparent even without inspecting the constructor/destructor trace.
template<bool NoThrow>
struct Item {
    int id;
    Item(int value = 0) : id(value) { log('N',id); }
    Item(const Item& x) : id(x.id) { log('C',id); }
    Item(Item&& x) noexcept(NoThrow) : id(x.id) { x.id=-1; log('M',id); }
    Item& operator=(const Item& x) { id=x.id;log('c',id);return *this; }
    Item& operator=(Item&& x) noexcept(NoThrow) { id=x.id;x.id=-1;log('m',id);return *this; }
    ~Item() { log('D',id); }
    bool operator==(const Item& other) const { return id == other.id; }
};
template<class T> T sample(int value) { return T(value); }
template<> std::string sample(int value) {
    return std::string(value%52, char('a'+value%26)) + std::to_string(value);
}

template<class T> bool check(unsigned seed, int count) {
    using V=std::vector<T>;
    constexpr auto ops = lc::ElementLayout<T, lc::Init | lc::Destroy | lc::Copy |
        lc::Take | lc::Assign | lc::Shift | lc::Relocate>::get();
    std::mt19937 rng(seed);
    V old[2], port[2];
    for (int i=0;i<count;++i) {
        unsigned target=rng()%2;
        unsigned op=rng()%22;
        unsigned source=op>=18 || rng()%10 ? 1-target : target;
        V &v=old[target], &w=old[source], &p=port[target], &q=port[source];
        if ((op==8 || op==10 || op==11) && v.empty()) op=0;
        const auto at=v.empty() ? 0 : rng()%v.size();
        const auto n=op==10 || op==11 ? at : op>=18 ? rng()%(v.size()+1) : rng()%48;
        const auto k=op==11 ? n + 1 + rng()%(v.size()-n) : 0;
        T a=sample<T>(rng()%500);
        T b=a;
        const bool alias=(op==0 || op==1 || op==4 || op==7 || op==18) && !v.empty() && rng()%2;
        T* x=alias ? &v[at] : &a;
        T* y=alias ? &p[at] : &b;
        const auto size=v.size(), cap=v.capacity();
        trace.clear();
        switch(op) {
            case 0: v.push_back(*x);break;
            case 1: v.push_back(std::move(*x));break;
            case 2: v.resize(n);break;
            case 3: v.reserve(n);break;
            case 4: v.resize(n,*x);break;
            case 5: v=w;break;
            case 6: v=std::move(w);break;
            case 7: v.assign(n,*x);break;
            case 8: v.pop_back();break;
            case 9: v.clear();break;
            case 10: v.erase(v.begin()+at);break;
            case 11: v.erase(v.begin()+n,v.begin()+k);y=p.data()+k;break;
            case 12: v.swap(w);break;
            case 13: v.emplace_back();break;
            case 14: if (source==target) continue; v.~V();new(&v)V(w);break;
            case 15: v.~V();new(&v)V(n);break;
            case 16: v.~V();new(&v)V(n,*x);break;
            case 17: v.~V();new(&v)V();break;
            case 18: v.insert(v.begin()+n,*x);break;
            case 19: v.insert(v.begin()+n,w.begin(),w.end());break;
            case 20: v.assign(w.begin(),w.end());break;
            case 21: v.~V();new(&v)V(w.begin(),w.end());break;
        }
        auto expected=trace;
        trace.clear();
        exercise(&ops,op,&p,&q,y,n);
        if (v!=p || w!=q || !(a==b) || v.capacity()!=p.capacity() ||
            w.capacity()!=q.capacity() || trace!=expected) {
            std::cerr << "Mismatch " << i << " op " << op << " length " << size
                      << " capacity " << cap << " n " << n << " alias " << alias
                      << " relocation " << ops.relocation << "\n";
            for(auto& events : {expected, trace}) {
                for(auto e: events) std::cerr << e.action << e.value << " ";
                std::cerr << "\n";
            }
            return false;
        }
    }
    return true;
}
extern "C" void from_range(const lc::ElementOps*, unsigned, void*, void*, void*);

template<class T, class Iterator>
void convert(std::vector<T>& out, unsigned op, Iterator first, Iterator last) {
    constexpr auto layout = lc::ElementLayout<T,lc::Destroy|lc::Copy|lc::Assign>::get();
    if (op != 2 && op != 6) out.~vector();
    from_range(&layout,op,&out,&first,&last);
}

extern "C" void compact(const lc::ElementOps*,void*,void*,void*,int);
extern "C" void search(void*,void*,void*,void*);

static void check_ranges() {
    using Value=Item<true>;
    constexpr auto policy=lc::ElementLayout<Value,lc::Shift>::get();
    std::mt19937 seq(87);
    for(int trial=0;trial<2000;++trial){
        std::vector<Value> a;
        std::vector<std::string> names;
        for(int i=trial%135;i;--i){
            a.emplace_back(seq()%1000);
            names.push_back(std::string(seq()%16,'\0')+std::to_string(seq()%24));
        }
        auto b=a;
        const int mode=trial%5;
        trace.clear();
        a.erase(std::remove_if(a.begin(),a.end(),[mode](const Value& item){return item.id%5==mode;}),a.end());
        const auto recorded=trace;
        trace.clear();
        auto first=b.begin(),last=b.end(),removed=last;
        compact(&policy,&first,&last,&removed,mode);
        b.erase(removed,last);
        assert(a==b && recorded==trace);
        auto name=names.empty()||seq()%2?"absent":names[seq()%names.size()];
        auto p=names.begin(),q=names.end(),r=p;
        search(&r,&p,&q,&name);
        assert(r==std::find(p,q,name));
    }
    std::deque<double> history;
    std::map<int,int> scores;
    std::set<int> keys;
    std::vector<int> indices;
    for (int i=0; i<256; ++i) {
        history.push_front(i*0.75);
        history.push_back(-i*1.125);
        scores[(i*61)%256]=i;
        indices.push_back(i%2?-i:i);
        keys.insert((i*43)%256-128);
    }
    std::vector<int> selected;
    std::mt19937 random(73);
    for (int i=0;i<2000;++i) {
        const auto first = random()%257, last = first + random()%(257-first);
        auto start=history.begin()+first, end=history.begin()+last;
        std::vector<double> times;
        convert(times,0,start,end);
        assert(times==std::vector<double>(start,end));
        auto a=std::next(scores.begin(),first), b=std::next(scores.begin(),last);
        std::vector<std::pair<int,int>> pairs;
        convert(pairs,1,a,b);
        assert(pairs==decltype(pairs)(a,b));
        auto k=std::next(keys.begin(),first), l=std::next(keys.begin(),last);
        convert(selected,2,k,l);
        assert(selected==std::vector<int>(k,l));
        std::vector<unsigned> wrapped;
        convert(wrapped,3,indices.begin()+first,indices.begin()+last);
        assert(wrapped==std::vector<unsigned>(indices.begin()+first,indices.begin()+last));
    }
    const std::vector<std::string> names = {"", "main", std::string(300,'*'), std::string("a\\0b",3)};
    struct View { const char* data; size_t len; };
    std::vector<View> views;
    convert(views,4,names.begin(),names.end());
    assert(views.size()==names.size());
    for(size_t i=0;i<views.size();++i) {
        assert(views[i].data==names[i].data() && views[i].len==names[i].size());
    }
    std::initializer_list<std::string> values = {"a", "b", std::string(70,'c')};
    std::vector<std::string> assigned;
    convert(assigned,5,values,values);
    assert(assigned==std::vector<std::string>(values));
    assigned.resize(1);
    convert(assigned,6,values,values);
    assert(assigned==std::vector<std::string>(values));
}

extern "C" bool exercise_bits(unsigned, void*, uint64_t, bool, void*);

static void check_bits() {
    using V = std::vector<bool>;
    static_assert(sizeof(V)==40 && sizeof(V::reference)==16, "packed vector storage");
    std::mt19937 rng(72);
    std::vector<unsigned char> bytes(1024);
    for(auto& b:bytes) b=(rng()%3==0) ? 0 : static_cast<unsigned char>(rng());
    V v,p;
    for (int i=0; i<100000; ++i) {
        unsigned op=rng()%7;
        bool value=rng()%2;
        size_t n=rng()%bytes.size();
        if (i%3==0) n=(rng()%15+1)*64 + rng()%3-1;
        if (op==6 && v.empty()) op=4;
        switch(op) {
            case 0: v.~V();new(&v)V(n,value);break;
            case 1: v.assign(n,value);break;
            case 2: v.resize(n);break;
            case 3: v.clear();break;
            case 4: n=v.size();v.push_back(value);break;
            case 5: v.assign(bytes.data(),bytes.data()+n);break;
            case 6: n=rng()%v.size();v[n]=value;break;
        }
        const bool result=exercise_bits(op,&p,n,value,bytes.data());
        assert(result==(op!=6 || value));
        assert(p==v && p.capacity()==v.capacity());
        if(i%5==0) {
            // Interleave SDK mutations, including its own reallocation.
            v.push_back(!value);p.push_back(!value);
        }
    }
}

int main() {
    check_bits();
    check_ranges();
    constexpr int count=100000;
    if (!check<int>(10,count) || !check<std::string>(11,count) ||
        !check<Item<true>>(12,count) || !check<Item<false>>(13,count)) return 1;
    std::cout << "Matched contents, capacities and lifetime events across " << count*4 + 100000 << " operations plus range conversions.\n";
}
