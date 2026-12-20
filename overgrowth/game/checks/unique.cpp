// Exercise reset with a reentrant deleter that checks its owner's state.
#include <cassert>
#include <cstdio>
#include <cstdint>
#include <memory>

struct Value;
using Plain = std::unique_ptr<Value>;
using Deleter = void(*)(Value*);
using Custom = std::unique_ptr<Value, Deleter>;
using File = std::unique_ptr<Value, int(*)(Value*)>;
extern "C" {
void init_custom(void*, Value*, void*);
void retire_file(File*);
void retire_custom(Custom*);
void replace_custom(Custom*, Value*);
void construct(Plain*, Value*);
void transfer(Plain*, Plain*);
void reset(Plain*, Value*);
void retire(Plain*);
Value* release(Plain*);
}
static Plain* plain;
static Custom* custom;
static Value* visible;
static int allocated, released, closed;

struct Value {
    Value() { ++allocated; }
    ~Value() {
        if (plain) assert(plain->get() == visible);
        if (custom) assert(custom->get() == visible);
        ++released;
    }
};
extern "C" void dispose(Value* p) { delete p; }
static int close_value(Value* p) { ++closed; delete p; return -1; }

template<class T>
struct Storage {
    alignas(T) uint8_t bytes[sizeof(T)];
    T* ptr() { return reinterpret_cast<T*>(bytes); }
};

int main() {
    Storage<Plain> store[2];
    Storage<Custom> callbacks;
    Storage<File> file;
    Plain *a = store[0].ptr(), *b = store[1].ptr();
    Custom *c = callbacks.ptr();
    auto drop = dispose;
    auto close = close_value;
    construct(a, nullptr);
    new (b) Plain;
    init_custom(c, nullptr, &drop);
    assert(c->get_deleter() == drop);
    for (int i = 0; i < 32768; ++i) {
        plain = a;
        visible = i % 7 ? new Value : nullptr;
        if (i % 2) reset(a, visible);
        else a->reset(visible);
        transfer(a, a);
        assert(a->get() == visible);
        plain = b;
        if (i % 3) transfer(b, a);
        else *b = std::move(*a);
        assert(!*a && b->get() == visible);
        plain = nullptr;
        auto value = release(b);
        assert(!*b && value == visible);
        custom = c;
        if (i % 5) replace_custom(c, value);
        else c->reset(value);
        assert(c->get() == visible);
        custom = nullptr;
        reset(b, new Value);
        init_custom(file.ptr(), new Value, &close);
        if (i & 1) retire_file(file.ptr());
        else file.ptr()->~File();
    }
    plain = b;
    visible = b->get();
    retire(b);
    plain = nullptr;
    a->~Plain();
    custom = c;
    visible = c->get();
    retire_custom(c);
    assert(closed == 32768 && released == allocated);
    std::printf("unique owners matched on %d allocations, %d closes\n", allocated, closed);
}
