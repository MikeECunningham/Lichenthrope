// Drive the original public API in both binaries. Test a vector returned
// by value, optional storage, aliased endpoints and miss outputs as well
// as all three versions of triangle/triangle contact.
#include <Internal/collisiondetection.h>
#include <Math/vec3math.h>
#include <cstdint>
#include <cstdio>
#include <cstring>

extern int planeBoxOverlap(float *, float, float *);
extern bool LineIntersection2D(const vec3 &, const vec3 &, const vec3 &, const vec3 &);

static uint32_t seed = 1779033703;
static float coord() {
    seed = 1664525u * seed + 1013904223u;
    return (int(seed >> 10) - 2097152) / 65536.f;
}

static vec3 point() {
    float x = coord(), y = coord(), z = coord();
    return vec3(x, y, z);
}

static int index_;
static void word(uint32_t u) { std::printf(" %08x", u); }
static void number(float x) {
    uint32_t bits;
    std::memcpy(&bits, &x, sizeof x);
    word(bits);
}
static void vector(const vec3 &p) { number(p.x()); number(p.y()); number(p.z()); }
static void event(const char *name, int value) {
    std::printf("\n%d %s", index_, name);
    word(value);
}

int main() {
    static_assert(sizeof(vec3) == 12, "vec3 layout");
    for (index_ = 0; index_ < 4096; ++index_) {
        vec3 a = point(), b = point(), c = point();
        vec3 d = point(), e = point(), f = point();
        vec3 p = point(), q = point(), h(-99), k(-99);
        vec3 lo(-11), hi(11);
        // Include exact edge, coplanar, reversed and separated cases.
        if (index_ % 8 == 0) {
            a = vec3(0); b = vec3(4,0,0); c = vec3(0,0,4);
            d = vec3(2,0,2); e = d + b; f = d + c;
            p = d + vec3(0,2,0); q = d - vec3(0,2,0);
        }
        const auto n = normalize(cross(b - a, c - a));
        float dist = -99.f;
        event("distance", DistancePointLine(p,a,b,&dist,&h)); number(dist); vector(h);
        event("sphere", sphere_line_intersection(p,q,a,7.f,&h)); vector(h);
        event("sphere-only", sphere_line_intersection(p,q,a,7.f));
        event("inside", inTriangle(p,n,a,b,c));
        event("weights", 0); vector(barycentric(p,n,a,b,c));
        event("plane", LineFacet(p,q,a,b,c,&h,n)); vector(h);
        event("one-sided", LineFacetNoBackface(q,p,a,b,c,&k,n)); vector(k);
        vec3 alias = p;
        event("facet", LineFacet(alias,q,a,b,c,&alias)); vector(alias);
        event("box", lineBox(p,q,lo,hi,&dist)); number(dist);
        vec3 normal = n;
        event("plane-box", planeBoxOverlap(&normal.x(),dist,&hi.x()));
        event("tri-box", triBoxOverlap(lo,hi,a,b,c));
        auto A=&a.x(), B=&b.x(), C=&c.x(), D=&d.x(), E=&e.x(), F=&f.x();
        event("triangles",tri_tri_intersect(A,B,C,D,E,F));
        event("no-division",NoDivTriTriIsect(A,B,C,D,E,F));
        int parallel = -1;
        event("segment",tri_tri_intersect_with_isectline(A,B,C,D,E,F,&parallel,&h.x(),&k.x()));
        word(parallel); vector(h); vector(k);
        vec3 *tri[] = {&a,&b,&c};
        event("point2d",PointInTriangle(p,tri));
        event("line2d",LineIntersection2D(static_cast<const vec3 &>(a),b,c,d));
        event("square2d",LineSquareIntersection2D(lo,hi,p,q));
        event("triangle2d",TriangleSquareIntersection2D(lo,hi,tri));
    }
    std::puts("");
}
