// Exercise the Linux C++ ABI, including register returns, from original headers.
#include <Math/enginemath.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <Utility/pcg_basic.h>
#include <Threading/rand.h>
#include <Physics/physics.h>
#include <Utility/serialize.h>
#include <cstdio>
#include <random>
#include <type_traits>
int log2(unsigned);
static_assert(std::is_trivially_copy_constructible<vec3>::value &&
              sizeof(vec2)==8&&sizeof(vec3)==12&&sizeof(vec4)==16&&sizeof(quaternion)==16);
template<class T> void emit(const T& x){ std::fwrite(&x,sizeof(x),1,stdout); }
int main(){
    std::mt19937 gen(892);
    auto v=[&]{return (int(gen()%200001)-100000)*.001f;};
    pcg32_random_t stream;
    pcg32_srandom_r(&stream,0xdeadbeef,0xfacefeed);
    rand_ts_seed(3651432);
    pcg32_srandom(444,55);
    std::srand(34);
    for(int i=0;i<8192;i++){
        vec3 a(v(),v(),v()),b(v(),v(),v());
        if(!(i%17))b=vec3(0.f);
        if(!(i%41))b=a;
        const vec2 p(a[0],a[1]),q(b[0],b[1]);
        Physics::Instance()->Update();
        emit(Physics::Instance()->GetWind(a,b[0],b[1]));
        char data[9]; uint32_t result=712;
        emit(flags_to_string(data,gen()));emit(data);
        if(i%5==0) data[i%8]=char(i);
        emit(string_flags_to_uint32(&result,data));emit(result);
        emit(to_hex(uint8_t(i)));emit(from_hex(char(i)));
        emit(length(p));emit(components_min2(p,q));emit(components_max2(p,q));
        emit(length(a));emit(xz_length(a));emit(normalize(b));emit(length(vec4(a,17.f)));
        vec3 x,y;
        PlaneSpace(normalize(a),x,y);emit(x);emit(y);
        emit(RangedRandomInt(-500,449));emit(RangedRandomFloat(a[0],b[0]));
        emit(Range(b[0],-5.f,3.f));emit(YAxisRotationFromVector(b));
        emit(doRotation(a,b[0],b[1],b[2]));emit(doRotationRadian(a,b[0],b[1],b[2]));
        emit(AngleAxisRotation(a,normalize(b),a[1]));
        emit(AngleAxisRotationRadian(a,normalize(b),a[1]));
        quaternion r;
        GetRotationBetweenVectors(a,b,r);
        emit(r);
        emit(log2(unsigned(i)));emit(popcount(uint64_t(gen())<<32|i));
        emit(pcg32_random());emit(pcg32_boundedrand_r(&stream,13));emit(stream.state);emit(rand_ts());
    }
}
