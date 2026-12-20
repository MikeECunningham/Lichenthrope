// Differential checks for the GNU shared and weak control block ABI.
#include <atomic>
#include <cassert>
#include <cstdio>
#include <cstring>
#include <memory>
#include <random>
#include <thread>
#include <vector>

extern "C" {
void blank(void*);
void virtual_owner(void*,void*);
void clear_owner(void*);
void copy_owner(void*, const void*);
void move_owner(void*, void*);
void set_owner(void*, const void*);
void transfer_owner(void*, void*);
void drop_owner(void*);
void make_owner(void*,void*,void*);
void call_moved(void*,void(*)(void*,void*));
}
static std::atomic<int> alive{0};
struct Probe {
    int v=123;
    Probe(){++alive;}
    virtual ~Probe(){--alive;}
};
struct Sub : Probe {};
using Owner=std::shared_ptr<Probe>;
struct Buffer {
    alignas(Owner) unsigned char bytes[sizeof(Owner)];
    Owner& owner(){return *reinterpret_cast<Owner*>(bytes);}
};
static void inspect(void* a,void* b) {
    auto& src=*static_cast<Owner*>(a);
    auto& arg=*static_cast<Owner*>(b);
    assert(!src && src.use_count()==0 && arg && arg->v==123 && arg.use_count()==1);
}
static void custom() {
    int disposed=0;
    Owner p(new Sub,[&](Probe* p){++disposed; delete p;});
    std::weak_ptr<Probe> weak=p;
    std::shared_ptr<int> alias(p,&p->v), none(p,nullptr);
    set_owner(&alias,&none);
    assert(!alias && p.use_count()==3);
    alias.reset();
    p.reset();
    assert(!disposed && !weak.expired());
    clear_owner(&none);
    assert(disposed==1 && weak.expired() && !weak.lock());
    int item=42;
    std::shared_ptr<int> no_owner(std::shared_ptr<int>{},&item);
    set_owner(&alias,&no_owner);
    assert(alias.get()==&item && !alias.use_count());
    clear_owner(&alias);
}
static void lifetime() {
    using Control=std::_Sp_counted_ptr<Probe*, __gnu_cxx::_S_atomic>;
    Control sample(nullptr);
    void* table=nullptr;
    std::memcpy(&table,static_cast<void*>(&sample),sizeof(table));
    for(int i=0;i<4096;++i) {
        Buffer b,c;
        make_owner(&b,new Sub,table);
        assert(b.owner()->v==123 && b.owner().use_count()==1);
        std::weak_ptr<Probe> weak=b.owner();
        copy_owner(&c,&b);
        assert(c.owner().get()==b.owner().get() && weak.use_count()==2);
        if (i&1) {b.owner().reset();call_moved(&c,inspect);}
        else {drop_owner(&b);c.owner().reset();}
        assert(!alive && weak.expired());
    }
    Buffer b;
    make_owner(&b,nullptr,table);
    assert(!b.owner() && b.owner().use_count()==1);
    drop_owner(&b);
}
static void churn() {
    Owner a[16],b[16];
    std::mt19937 r(78);
    for(int i=0;i<131072;++i) {
        auto x=r()%16,y=r()%16;
        switch(r()%6) {
            case 0: a[x]=std::make_shared<Sub>(); b[x]=a[x]; break;
            case 1: a[x]=a[y]; set_owner(&b[x],&b[y]); break;
            case 2: a[x]=std::move(a[y]); transfer_owner(&b[x],&b[y]);break;
            case 3: a[x].reset(); clear_owner(&b[x]); break;
            case 4: {
                Buffer t,u;
                copy_owner(&t,&b[x]);
                move_owner(&u,&t);
                assert(!t.owner() && u.owner()==b[x]);
                drop_owner(&t);
                drop_owner(&u);
                break;
            }
            default:{
                Buffer t;
                blank(&t);
                assert(!t.owner()&&!t.owner().use_count());
                drop_owner(&t);
            }
        }
        for(int j=0;j<16;++j) {
            assert(a[j]==b[j]);
            if(a[j]) {
                int count=0;
                for(auto& p: a) count+=(p==a[j]);
                assert(b[j].use_count()==2*count);
            }
        }
    }
}
static void concurrent() {
    auto p=std::make_shared<Sub>();
    std::weak_ptr<Probe> weak=p;
    std::vector<std::thread> workers;
    for(int i=0;i<6;++i) workers.emplace_back([&] {
        for (int j=0;j<20000;++j) {
            Buffer q;
            copy_owner(&q,&p);
            auto extra=weak.lock();
            assert(q.owner()==extra);
            drop_owner(&q);
        }
    });
    for(auto& t : workers) t.join();
    assert(p.use_count()==1);
    clear_owner(&p);
    assert(weak.expired());
}
static void shared_shape() {
    const int baseline = alive;
    for(int i=0;i<4096;++i) {
        Buffer b;
        auto* p = i%7 ? new Sub : nullptr;
        virtual_owner(&b,p);
        assert(b.owner().get()==p && b.owner().use_count()==1);
        std::weak_ptr<Probe> weak=b.owner();
        auto copy=weak.lock();
        assert(!std::get_deleter<std::default_delete<Probe>>(copy));
        if(i%2) {
            copy.reset();
            drop_owner(&b);
        } else {
            drop_owner(&b);
            assert(alive==baseline+(p!=nullptr));
            copy.reset();
        }
        assert(weak.expired() && alive==baseline);
    }
}
int main() {
    shared_shape();
    custom();
    lifetime();
    churn();
    concurrent();
    assert(!alive);
    std::puts("Matched 4096 shared shapes, 4096 lifetimes, aliases and custom deleters, 131072 transfers and 120000 concurrent copies");
}
