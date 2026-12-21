// Compare the Rust callbacks against the original game headers, including
// by-value SSE aggregates, aliasing, reference return values and signed zero.
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/ivec2math.h>
#include <Math/enginemath.h>
#include <cassert>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <limits>
#include <random>
#include <type_traits>

extern "C" void *operation(int, size_t);
extern "C" bool divide_exception();
template <typename F>
F *get(int group, size_t n) { return reinterpret_cast<F *>(operation(group, n)); }

void same(float x, float y) {
    assert(!std::memcmp(&x, &y, sizeof(float)) || (std::isnan(x) && std::isnan(y)));
}
void same(ivec2 x, ivec2 y) { assert(x == y); }
template <typename V>
void same(V x, V y) {
    for (unsigned i = 0; i < sizeof(V) / sizeof(float); ++i) same(x[i], y[i]);
}

template <class V, class S>
void assignment(int g, V a, const V &b, S k) {
    using Pair = V &(V &, const V &);
    using Scale = V &(V &, S);
    V v = a;
    assert(&get<Pair>(g, 0)(v, b) == &v);
    same(v, operator+(a, b));
    v = a;
    assert(&get<Pair>(g, 1)(v, b) == &v);
    same(v, operator-(a, b));
    v = a;
    assert(&get<Pair>(g, 0)(v, v) == &v);
    same(v, operator+(a, a));
    v = a;
    assert(&get<Pair>(g, 1)(v, v) == &v);
    same(v, operator-(a, a));
    v = a;
    assert(&get<Scale>(g, 2)(v, k) == &v);
    same(v, a * k);
    v = a;
    assert(&get<Scale>(g, 3)(v, k) == &v);
    same(v, a / k);
}
template <class V>
void real(const V &a, const V &b, float k) {
    constexpr int g = sizeof(V) / sizeof(float);
    using R = const V &;
    assignment(g, a, b, k);
    assert(get<bool(R, R)>(g, 4)(a, b) == (a == b));
    assert(get<bool(R, R)>(g, 4)(a, a));
    same(get<V(R, R)>(g, 5)(a, b), a + b);
    same(get<V(R, R)>(g, 6)(a, b), a - b);
    same(get<V(R, float)>(g, 7)(a, k), a * k);
    same(get<V(float, R)>(g, 8)(k, a), k * a);
    same(get<V(R, float)>(g, 9)(a, k), a / k);
    same(get<float(R)>(g, 10)(a), length(a));
    same(get<float(R)>(g, 11)(a), length_squared(a));
    same(get<float(R, R)>(g, 12)(a, b), dot(a, b));
    same(get<float(R, R)>(g, 13)(a, b), distance(a, b));
    same(get<float(R, R)>(g, 14)(a, b), distance_squared(a, b));
    // Avoid the SDK's invalid vec2[2] read in the zero case.
    same(get<V(R)>(g, 15)(a), a == V(0.f) ? V(0.f) : normalize(a));
    same(get<V(R, R)>(g, 16)(a, b), reflect(a, b));
    same(get<V(V, V, float)>(g, 17)(a, b, k), mix<V>(a, b, k));
}
void integer(const ivec2 &a, const ivec2 &b, int k) {
    using R = const ivec2 &;
    assignment(0, a, b, k);
    same(get<ivec2(R, R)>(0, 4)(a, b), a + b);
    same(get<ivec2(R, R)>(0, 5)(a, b), a - b);
    same(get<ivec2(R, int)>(0, 6)(a, k), a * k);
    same(get<ivec2(R, int)>(0, 7)(a, k), a / k);
}

// Some script arguments start part way through an aligned word. Never
// materialize a C++ reference to those slots, even in the check itself.
template <typename T, size_t N>
void constructors(int group, const T (&src)[4], size_t offset) {
    constexpr size_t len = sizeof(T) * N;
    alignas(16) unsigned char space[len + 6];
    std::memset(space, 0xcd, sizeof(space));
    unsigned char *p = space + 1 + offset;
    const T identity[] = {0, 0, 0, 1};
    const T splat[] = {src[1], src[1], src[1], src[1]};
    auto check = [&](const T *value) {
        assert(!std::memcmp(p, value, len));
        assert(p[-1] == 0xcd && p[len] == 0xcd);
    };
    get<void(void *)>(group, 0)(p);
    check(identity);
    get<void(T, void *)>(group, 2)(src[1], p);
    check(splat);
    auto copy = get<void(const void *, void *)>(group, 1);
    copy(src, p);
    check(src);
    copy(p, p);
    check(src);
    std::memset(p, 0xcd, len);
    if (N == 2) get<void(T, T, void *)>(group, 3)(src[0], src[1], p);
    if (N == 3) get<void(T, T, T, void *)>(group, 3)(src[0], src[1], src[2], p);
    if (N == 4) get<void(T, T, T, T, void *)>(group, 3)(src[0], src[1], src[2], src[3], p);
    check(src);
    if (N == 4 && std::is_same<T, float>::value) {
        std::memset(p + 12, 0xcd, 4);
        get<void(const void *, float, void *)>(11, 0)(p, src[3], p);
        check(src);
    }
}

int main() {
    std::mt19937 rng(13030);
    auto scalar = [&]() {
        switch (rng() % 20) {
            case 0: return -0.f;
            case 1: return 0.f;
            case 2: return std::numeric_limits<float>::denorm_min();
            case 3: return 1e25f;
            default: return int32_t(rng()) / 67108864.f;
        }
    };
    using R = const vec3 &;
    const vec2 surrounded[] = {vec2(2.f), vec2(0.f), vec2(3.f)};
    real(surrounded[1], surrounded[2], -0.f);
    for (int i = 0; i < 65536; ++i) {
        const vec3 a(scalar(), scalar(), scalar()), b(scalar(), scalar(), scalar());
        const float k = scalar();
        const float floats[] = {a[0], a[1], a[2], k};
        int32_t ints[4];
        std::memcpy(ints, floats, sizeof(ints));
        constructors<float, 2>(5, floats, i % 4);
        constructors<float, 3>(6, floats, i % 4);
        constructors<float, 4>(7, floats, i % 4);
        constructors<int32_t, 2>(8, ints, i % 4);
        constructors<int32_t, 3>(9, ints, i % 4);
        constructors<int32_t, 4>(10, ints, i % 4);
        same(get<float(float)>(1, 0)(k), std::floor(k));
        same(get<float(float)>(1, 1)(k), std::ceil(k));
        same(get<float(float)>(1, 2)(k), std::abs(k));
        same(get<float(float)>(1, 3)(k), std::sqrt(k));
        real(a, b, k);
        real(vec2(a[0], a[1]), vec2(b[0], b[1]), k);
        same(get<vec3(R, R)>(4, 0)(a, b), a * b);
        same(get<float(R, R)>(4, 1)(a, b), xz_distance(a, b));
        same(get<float(R, R)>(4, 2)(a, b), xz_distance_squared(a, b));
        same(get<vec3(R, R)>(4, 3)(a, b), cross(a, b));
        vec4 x(a, scalar()), y(b, scalar()), wanted;
        for (int j = 0; j < 4; ++j) wanted[j] = x[j] * (1.f - k) + y[j] * k;
        same(get<vec4(vec4, vec4, float)>(4, 4)(x, y, k), wanted);
        const int divisor = int32_t(rng() % 601) - 300;
        integer(ivec2(rng(), rng()), ivec2(rng(), rng()), divisor ? divisor : 1);
    }
    assert(!divide_exception());
    ivec2 n(22, -3);
    same(get<ivec2(const ivec2 &, int)>(0, 7)(n, 0), n);
    assert(divide_exception());
    get<ivec2 &(ivec2 &, int)>(0, 3)(n, 0);
    assert(divide_exception());
    same(n, ivec2(22, -3));
    std::cout << "78 script math callbacks, 65536 cases and exception/alias/alignment checks passed.\n";
}
