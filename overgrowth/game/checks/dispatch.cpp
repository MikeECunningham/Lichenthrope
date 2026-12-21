// Exercise base adjustments and secondary vtable thunks in both directions.
#include <cassert>
#include <cstdint>
#include <cstdio>
struct Prefix {
    virtual ~Prefix() = default;
    int guard = 13;
};
using Position = float[3];
struct Interface {
    virtual ~Interface() = default;
    uint32_t state = 11;
    void record(uint32_t k) { state = state * 31 + k; }
    virtual uint32_t kind() const = 0;
    virtual void advance(float x) { record(uint32_t(x)); }
    virtual uint32_t selected() { return state; }
    virtual void select(bool pick) { record(pick ? 2 : 9); }
    virtual bool connect(Interface& other, bool checking = false) {
        record(other.state);
        return !checking;
    }
    virtual bool disconnect(Interface& other, bool remote = false, bool checking = false) {
        record(other.state + remote * 3 + checking);
        return remote == checking;
    }
    virtual void contact(const Position& p, float x, const Interface& other, void* root) = 0;
    virtual Interface& event(Interface& other, const Position& p, int* triangle = nullptr) {
        assert(!triangle && p[1] == 7.f);
        return other;
    }
};
struct Object : Prefix, Interface {
    uint32_t kind() const override { return 101; }
    void advance(float x) override { record(uint32_t(x) * 4); }
    void contact(const Position& p, float x, const Interface& other, void* root) override {
        assert(p[2] == -x && p[0] == x && root == this && &other != this);
        record(other.state ^ kind());
    }
};
struct Subclass final : Object {
    uint32_t kind() const override { return 153; }
    void select(bool pick) override { record(pick ? 15 : 66); }
};
// Adjust the member pointers that originally came from Interface. Calls
// through those entries also exercise compiler-generated adjustment thunks.
#define MEMBER(name, declaring, field) \
    extern "C" constexpr auto lich_vmethod_object_##name = \
        static_cast<decltype(&declaring::field)>(&declaring::field)
#define INHERITED(name, type, field) \
    extern "C" constexpr auto lich_vmethod_object_##name = \
        static_cast<type>(&Interface::field)
MEMBER(get_type, Object, kind);
MEMBER(update, Object, advance);
MEMBER(collided, Object, contact);
INHERITED(selected, uint32_t (Object::*)(), selected);
INHERITED(select, void (Object::*)(bool), select);
INHERITED(connect_to, bool (Object::*)(Interface&, bool), connect);
INHERITED(disconnect, bool (Object::*)(Interface&, bool, bool), disconnect);
INHERITED(get_material_event, Interface& (Object::*)(Interface&, const Position&, int*), event);

extern "C" uint32_t step(Object*, Interface*, float, bool);
void compare(Object& actual, Object& expected, Interface& other) {
    assert(static_cast<void*>(&actual) != static_cast<void*>(static_cast<Interface*>(&actual)));
    for (int i = 0; i < 65536; ++i) {
        float x = i + .25f;
        bool pick = (i & 8) != 0;
        expected.select(pick);
        expected.advance(x);
        assert(expected.connect(other));
        assert(!expected.connect(other, true));
        assert(expected.disconnect(other));
        assert(!expected.disconnect(other, true));
        assert(expected.disconnect(other, true, true));
        Position pos{x, 7.f, -x};
        expected.contact(pos, x, other, &expected);
        assert(&expected.event(other, pos) == &other);
        assert(step(&actual, &other, x, pick) == (expected.kind() ^ expected.selected()));
        assert(actual.state == expected.state && actual.guard == 13);
    }
}
#include <cstdarg>
#include <cstring>
struct Inbox {
    virtual void receive(uint32_t tag, std::va_list args) = 0;
};
struct Delivery : Inbox {
    int received = 0;
    void* ptr = nullptr;
    double elapsed = 0;
    void receive(uint32_t tag, std::va_list args) override {
        assert(tag == 1 + unsigned(received % 3));
        ++received;
        if (tag == 2) ptr = va_arg(args, void*);
        if (tag == 3) elapsed = va_arg(args, double);
    }
};
extern "C" constexpr auto lich_vmethod_object_receive_object_message_va_list = &Inbox::receive;
extern "C" void notify_object(Inbox*, void*, double);
extern "C" void read_arguments(std::va_list, void**, double*);
extern "C" void deliver_variadic(void*, unsigned, ...)
    asm("_ZN6Object20ReceiveObjectMessageEN10OBJECT_MSG4TypeEz");

struct Arguments {
    void* ptr[12];
    double value[12];
};

extern "C" void compare_arguments(const Arguments* expected, unsigned count, std::va_list args) {
    assert(count == 12);
    Arguments decoded;
    std::va_list clone;
    va_copy(clone, args);
    read_arguments(clone, decoded.ptr, decoded.value);
    va_end(clone);
    for (unsigned i=0; i<count; ++i) {
        assert(decoded.ptr[i] == expected->ptr[i]);
        assert(va_arg(args, void*) == expected->ptr[i]);
        assert(decoded.value[i] == expected->value[i]);
        assert(va_arg(args, double) == expected->value[i]);
    }
}

void check_native_args(int count, ...) {
    std::va_list a, b;
    va_start(a, count);
    va_copy(b, a);
    void* ptr[12];
    double value[12];
    read_arguments(a, ptr, value);
    for (int i = 0; i < count; ++i) {
        assert(ptr[i] == va_arg(b, void*));
        double x = va_arg(b, double);
        assert(!std::memcmp(&value[i], &x, sizeof(x)));
    }
    va_end(b);
    va_end(a);
}

#include <functional>
#include <thread>
#include <array>
extern "C" bool inside_job();
// The comparison SDK owns std::function. The Rust marker never decodes it.
extern "C" void sdk_invoke(const void* p, int a, int b) {
    (*static_cast<const std::function<void(int,int)>*>(p))(a,b);
}
extern "C" void call_scoped(const void*, int, int);
static void worker() {
    std::array<int,24> bias{};
    int total=0;
    bias[20]=5;
    std::function<void(int,int)> heap = [bias,&total](int a, int b) {
        assert(inside_job());
        total+=b-a+bias[20];
    };
    std::function<void(int,int)> small = [&heap](int a,int b) {
        assert(inside_job());
        call_scoped(&heap,a,b);
        assert(inside_job());
    };
    for(int i=0;i<1024;++i){
        assert(!inside_job());
        call_scoped(&small,i,i+3);
        assert(!inside_job());
    }
    assert(total==1024*8);
}
#include <atomic>
#include <mutex>
extern "C" void shared_access(void*, void*, void*, void*, void*, void*, void*);
static void sync_test() {
    std::mutex mutex;
    std::recursive_mutex recursive;
    uint64_t count = 0;
    std::atomic<uint64_t> total{UINT64_MAX};
    std::atomic<int32_t> sequence{INT32_MAX - 1};
    std::atomic<uint8_t> mode{5};
    std::atomic<float> value{0};
    std::thread helper([&]{
        shared_access(&mutex, &count, &total, &recursive, &sequence, &mode, &value);
    });
    for (int i = 0; i < 65536; ++i) {
        std::lock_guard<std::mutex> guard(mutex);
        ++count;
        ++total;
    }
    helper.join();
    assert(count == 131072 && total == 131071);
    assert(sequence == INT32_MIN && mode == 9);
    assert(__builtin_signbit(value.load()));
    assert(recursive.try_lock());
    recursive.unlock();
    std::puts("Matched 131072 mixed-thread updates, deferred and recursive locks, CAS and wraparound");
}

#include <memory>
extern "C" void edit_target(void*, void*);
extern "C" void move_target(void*, void*, void*);
extern "C" void call_target(void*);
extern "C" void frame_target(void*, void*);
static void deferred_test() {
    using Id = std::function<int(int)>;
    using Void = std::function<void()>;
    using Draw = std::function<void(void*, unsigned, unsigned)>;
    int calls=0;
    auto live = std::make_shared<int>(42);
    for (int i=0; i<4096; ++i) {
        int ctx[]={3,9};
        Id first;
        edit_target(&first, ctx);
        ++ctx[1];
        Id copy=first;
        first=nullptr;
        assert(copy(30)==99);
        Id result,old=[live](int){return *live;};
        move_target(&result,&copy,&old);
        assert(!result && !copy && old(11)==42);
        assert(live.use_count()==1);
        Void f=[&calls,live]{++calls;assert(*live==42);};
        call_target(&f);
        assert(!f && live.use_count()==1);
        unsigned n=0;
        Draw frame;
        frame_target(&frame, &n);
        assert(n==32);
        Draw second=frame;
        frame=nullptr;
        second(&n,12,7);
        assert(n==84);
    }
    assert(calls==4096);
    std::puts("Verified copied and moved edit, frame and native heap callbacks");
}


#include <new>
#include <string>
#include <vector>
#include "../abi/value_method.h"

struct V2 { float x, y; };
struct V3 { float x, y, z; };
struct V4 { float x, y, z, w; };
struct Sanity { uint32_t kind; int id; uint32_t flags; };
struct Tracked {
    static int alive;
    int value;
    explicit Tracked(int x) : value(x) { ++alive; }
    Tracked(const Tracked& t) : Tracked(t.value) {}
    ~Tracked() { --alive; }
};
int Tracked::alive;
struct Values {
    V2 dimensions;
    V4 rgba;
    uint64_t tick;
    virtual std::vector<Tracked> events(int& id, bool mirror) const {
        std::vector<Tracked> output;
        for (int i = 0; i < (id & 7); ++i) output.emplace_back(mirror ? -i : i);
        id += 9;
        return output;
    }
    virtual V3 emitter() { return V3{0.125f, -1.5f, 3.25f}; }
    virtual bool inside(V2 p, V2 q) { return p.x + p.y == q.x - q.y; }
    virtual bool down(V2* p, uint64_t dt, V2 offset, V4& dest) {
        assert(dt == tick);
        dest = V4{p->x, p->y, offset.x, offset.y};
        return dt & 1;
    }
    virtual void setSize(V2 p) { dimensions=p; }
    virtual V2 size() { return dimensions; }
    virtual void setColor(V4 c) { rgba=c; }
    virtual V4 color() { return rgba; }
    virtual void update(uint64_t t, V2 origin, V4& state) {
        assert(origin.y==dimensions.y && state.w==rgba.w);
        tick=t;
    }
    virtual void render(V2 start, V2 clip, V2 extent) {
        dimensions.x += clip.x + extent.y;
        dimensions.y += start.y + clip.y + extent.x;
    }
    virtual V3 vertex(int n) { return V3{rgba.w, float(n), dimensions.y}; }
    virtual Sanity sanity() { return Sanity{47,-12,uint32_t(tick)}; }
    virtual unsigned char priority() { return 233; }
    virtual std::string name() { return tick&1?"s":std::to_string(tick); }
    virtual Tracked material(const V2& p, int* triangle) {
        assert(triangle==nullptr);
        return Tracked(int(p.x));
    }
};
struct Fixture: Prefix, Values {};
struct Concrete: Fixture {
    V4 color() override { return V4{rgba.w,rgba.x,rgba.y,rgba.z}; }
};
LICH_VALUE(set_size, Fixture, setSize, void, V2);
LICH_VALUE(size, Fixture, size, V2);
LICH_VALUE(set_color, Fixture, setColor, void, V4);
LICH_VALUE(color, Fixture, color, V4);
LICH_VALUE(update, Fixture, update, void, uint64_t, V2, V4&);
LICH_VALUE(render, Fixture, render, void, V2, V2, V2);
LICH_VALUE(vertex, Fixture, vertex, V3, int);
LICH_VALUE(sanity, Fixture, sanity, Sanity);
LICH_VALUE(priority, Fixture, priority, unsigned char);
LICH_VALUE(name, Fixture, name, std::string);
LICH_VALUE(element_type, Fixture, name, std::string);
LICH_VALUE(contains, Fixture, inside, bool, V2, V2);
LICH_VALUE(dispatch_press, Fixture, down, bool, V2*, uint64_t, V2, V4&);
LICH_VALUE(emitter_position, Fixture, emitter, V3);
using Events = std::vector<Tracked> (Fixture::*)(int&, bool) const;
extern "C" constexpr Events lich_vmethod_values_animation_events = lich_method::pointer<Fixture>(&Fixture::events);
extern "C" uint32_t widget_call(Fixture*, V2*, uint64_t, V4*, V3*, void*, void*, int*);
LICH_VALUE(material, Fixture, material, Tracked, const V2&, int*);
struct Output { V2 size; V4 color; V3 position; Sanity sanity; };
extern "C" unsigned char value_call(Fixture*,V2*,V4*,uint64_t,Output*,void*,void*);
static void compare_values() {
    Concrete rust, reference;
    for (int i=0; i<4096; ++i) {
        V2 p[3]={{float(i),-float(i)},{32, 1},{88, 12}};
        V4 rgba{0.5f,0.125f,-0.25f,float(i)};
        uint64_t tick=0xc550ac33e0000000ULL+i;
        Output observed;
        alignas(std::string) unsigned char label[sizeof(std::string)];
        alignas(Tracked) unsigned char object[sizeof(Tracked)];
        assert(value_call(&rust,p,&rgba,tick,&observed,label,object)==233);
        assert(rust.tick==tick && rust.guard==13 && Tracked::alive==1);
        reference.setSize(p[0]);
        reference.setColor(rgba);
        reference.update(tick,p[0],rgba);
        reference.render(p[0],p[1],p[2]);
        Output expected{reference.size(),reference.color(),reference.vertex(-12),reference.sanity()};
        assert(!std::memcmp(&observed,&expected,sizeof(Output)));
        auto* name=reinterpret_cast<std::string*>(label);
        auto* value=reinterpret_cast<Tracked*>(object);
        assert(*name==reference.name() && value->value==i);
        name->~basic_string();
        value->~Tracked();
        assert(!Tracked::alive);
        using List = std::vector<Tracked>;
        alignas(List) unsigned char items[sizeof(List)];
        int id = i;
        p[0] = V2{float(i), 5.f};
        p[1] = V2{float(i) + 7.f, i % 3 ? 2.f : 5.f};
        V4 hit, expected_hit;
        V3 source, expected_source = reference.emitter();
        auto flags = widget_call(&rust, p, tick, &hit, &source, items, label, &id);
        assert((flags & 1) == reference.down(p,tick,p[1],expected_hit));
        assert((flags >> 1) == reference.inside(p[0],p[1]));
        assert(!std::memcmp(&hit, &expected_hit, sizeof(hit)));
        assert(!std::memcmp(&source, &expected_source, sizeof(source)));
        assert(*name == reference.name() && rust.guard == 13);
        name->~basic_string();
        auto* events = reinterpret_cast<List*>(items);
        assert(id == i + 9 && events->size() == (i & 7));
        for (int k = 0; k < (i & 7); ++k)
            assert((*events)[k].value == (i & 1 ? -k : k));
        events->~List();
        assert(!Tracked::alive);
    }
    std::puts("Matched 4096 mixed register/owned output calls through secondary bases");
}

int main() {
    compare_values();
    deferred_test();
    sync_test();
    std::thread helper(worker);
    worker();
    helper.join();
    Delivery box;
    char buf[12];
    for (int i = 0; i < 4096; ++i) {
        double time = i * 0.125 - 3;
        void* p = i % 3 ? buf + i % 12 : nullptr;
        notify_object(&box, p, time);
        assert(box.ptr == p && box.elapsed == time);
        // Exhaust each register file at a different argument index.
#define ARG(n) static_cast<void*>(buf + n), time + n
        check_native_args(12, ARG(0), ARG(1), ARG(2), ARG(3), ARG(4), ARG(5),
                         ARG(6), ARG(7), ARG(8), ARG(9), ARG(10), ARG(11));
        Arguments expected;
        for (int n=0;n<12;n++) {
            expected.ptr[n] = buf+n;
            expected.value[n] = time+n;
        }
        deliver_variadic(&expected, 12, ARG(0), ARG(1), ARG(2), ARG(3), ARG(4), ARG(5),
                         ARG(6), ARG(7), ARG(8), ARG(9), ARG(10), ARG(11));
#undef ARG
    }
    assert(box.received == 12288);
    std::puts("Matched 12288 object deliveries and 98304 mixed arguments in each direction");
    Object a, b, other;
    Subclass c, d;
    compare(a, b, other);
    compare(c, d, other);
    std::puts("Matched 131072 virtual call sequences");
}
