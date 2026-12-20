// Reference fixture. No GLM code from this file ships in the client.
#include <glm/glm.hpp>
#include <glm/gtc/matrix_transform.hpp>
#include <glm/gtc/type_ptr.hpp>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

extern "C" void test_glm(unsigned, void*, const void*, const void*, const void*);
using namespace glm;
static uint32_t word = 0x693d;
static unsigned long long total;
static float sample() {
    word ^= word << 13; word ^= word >> 17; word ^= word << 5;
    return float(int(word % 200001) - 100000) / 3701.f;
}
static uint32_t bits(float x) {
    uint32_t v;
    std::memcpy(&v, &x, 4);
    return v;
}
int main() {
    static_assert(sizeof(mat4)==64 && sizeof(vec3)==12 && sizeof(vec4)==16, "glm layout");
    for(unsigned i=0;i<50000;i++) {
        mat4 a,b;
        for(int j=0;j<4;j++)for(int k=0;k<4;k++) {
            a[j][k] = sample();
            b[j][k] = sample();
        }
        if((i%41)==0) a=mat4(i%2 ? 1.f : -0.f);
        if((i%79)==0) b=mat4(1.f);
        vec3 p(a[0]), q(b[0]);
        float x[]={0.125f+std::abs(sample())*6.f,1.f+std::abs(sample())*.05f,
                   -1.f-std::abs(sample()),0.1f+std::abs(sample()),
                   .01f+std::abs(sample())*.01f,30.f+std::abs(sample())*50.f};
        auto check=[&](unsigned op,auto expected) {
            float values[16];
            std::memcpy(values,&expected,sizeof(expected));
            for(int in_place=0;in_place<2;in_place++) {
                mat4 left=a;
                float separate[16];
                float* out=in_place ? value_ptr(left) : separate;
                test_glm(op,out,&left,&b,x);
                for(unsigned j=0;j<sizeof(expected)/4;j++){
                    if(bits(out[j])!=bits(values[j])) {
                        std::fprintf(stderr,"GLM op %u, trial %u, lane %u: %08x expected %08x\n",
                            op,i,j,bits(out[j]),bits(values[j]));
                        std::exit(1);
                    }
                    total++;
                }
            }
        };
        check(0,mat4()); check(1,mat4(x[0])); check(2,a*b); check(3,a*b[0]);
        check(4,scale(a,q)); check(5,translate(a,q)); check(6,rotate(a,x[0],q));
        check(7,ortho(x[0],x[1],x[2],x[3]));
        check(8,ortho(x[0],x[1],x[2],x[3],x[4],x[5]));
        check(9,perspective(x[0],x[1],x[4],x[5]));
        mat4 reverse(1.f);reverse[2][2]=-.5f;reverse[3][2]=.5f;
        check(10,reverse*a);check(11,vec2(a[0]) != vec2(b[0]) ? 1.f : 0.f);check(12,dot(p,q));
        check(13,dot(a[0],b[0]));check(14,cross(p,q));check(15,length(p));
        if(p!=vec3(0.f)) check(16,normalize(p));
        check(17,p-q);check(18,a+b);check(19,a+b);check(20,make_mat4(value_ptr(a)));
        check(21,vec4(x[0],x[1],x[2],x[3]));check(22,vec4());check(23,vec3(x[0],x[1],x[2]));
    }
    std::printf("GLM 0.9.4.2 matched %llu float bit patterns\n",total);
}
