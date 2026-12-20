// Call Rust from the same class and value signatures the scripts use.
#include <Math/vec4.h>
#include <cassert>
#include <cstdint>
#include <cstring>
#include <new>
#include <random>
#include <string>
#include "reference.h"

extern "C" void initialize_size_policy_size_policy(SizePolicy *p) { new (p) SizePolicy(); }
extern "C" void initialize_size_policy_size_policy_2(SizePolicy *p, float size) { new (p) SizePolicy(size); }
extern "C" void *style_fn(size_t);
extern vec4 HexColor(const std::string &);
extern int64_t parseInt(std::string, unsigned);
template <typename F> F *op(int slot) { return reinterpret_cast<F *>(style_fn(slot)); }

static void check(const FontSetup &a, const FontSetup &b) {
    assert(a.fontName == b.fontName);
    assert(a.size == b.size && a.shadowed == b.shadowed && a.rotation == b.rotation);
    assert(!memcmp(&a.color, &b.color, sizeof(vec4)));
}

int main() {
    using Font = FontSetup;
    using Box = SizePolicy;
    static_assert(sizeof(Font) == 64 && sizeof(Box) == 24, "IMUI storage");
    alignas(Font) unsigned char one[sizeof(Font)], two[sizeof(Font)];
    alignas(Box) unsigned char temp[sizeof(Box)];
    auto *a = reinterpret_cast<Font *>(one);
    auto *b = reinterpret_cast<Font *>(two);
    auto *box = reinterpret_cast<Box *>(temp);
    std::mt19937 rng(5033);
    op<void(Font *)>(0)(a);
    check(*a, Font());
    op<void(Font *)>(4)(a);
    auto *created = op<Font *()>(5)();
    check(*created, Font());
    op<void(Font *)>(6)(created);
    op<void(Font *)>(6)(nullptr);
    const char charset[] = "01A23456f789bcDEF+-\0x!";
    for (int i = 0; i < 65536; ++i) {
        std::string input;
        for (int j = 0; j < i % 29; ++j) input.push_back(charset[rng() % sizeof(charset)]);
        unsigned base = (i % 3) == 0 ? 10 : 16;
        assert(parseInt(input, base) == reference_parse(input, base));
        auto spec = "#" + input.substr(0, i % 2 ? 3 : 6);
        auto native = reference_color(spec), script = HexColor(spec);
        assert(!memcmp(&native, &script, sizeof(vec4)));

        std::string name(i % 130, char(i));
        Font expected(name, i, native, i % 2);
        op<void(Font *, const std::string &, int, vec4, bool)>(1)(a, name, i, script, i % 2);
        a->rotation = expected.rotation = i / 9.f;
        op<void(Font *, const Font &)>(2)(b, *a);
        check(*a, expected);
        check(*b, expected);
        a->fontName += " 2";
        auto assign = op<const Font &(Font *, const Font &)>(3);
        assert(&assign(a, *b) == a && &assign(a, *a) == a);
        op<void(Font *)>(4)(b);
        check(*a, expected);
        op<void(Font *)>(4)(a);

        Box source(float(i) / 100);
        source.errorOnOverflow = i % 2;
        source.expansionPolicy = ExpansionPolicy(i % 3);
        op<void(Box *, const Box &)>(7)(box, source);
        assert(!memcmp(static_cast<const void *>(box), static_cast<const void *>(&source), sizeof(void *)));
        assert(box->defaultSize == source.defaultSize && box->errorOnOverflow == source.errorOnOverflow);
        Box target;
        assert(&op<const Box &(Box *, const Box &)>(8)(&target, *box) == &target);
        assert(target.maxSize == source.maxSize && target.expansionPolicy == source.expansionPolicy);
        op<void(Box *)>(9)(box);
    }
    std::cout << "Matched 65536 font, color, number and SizePolicy cases.\n";
}
