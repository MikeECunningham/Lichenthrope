// SPDX-License-Identifier: Apache-2.0
// The test driver compiles both the original geometry and the Rust ABI shim
// in this translation unit. No level, assets, or graphical context required.
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <limits>

namespace {
unsigned sample = 0;
unsigned comparisons = 0;
unsigned state = 0x424f5845u;
uint32_t bits(float value) {
    uint32_t raw;
    std::memcpy(&raw, &value, sizeof(raw));
    return raw;
}
void require(bool ok, const char* field) {
    ++comparisons;
    if (ok) return;
    std::fprintf(stderr, "Mismatch in %s at case %u\n",field,sample);
    std::exit(1);
}
void same(float a, float b, const char* field) {
    if (bits(a) != bits(b))
        std::fprintf(stderr, "%s original %a converted %a\n",field,double(a),double(b));
    require(bits(a) == bits(b),field);
}
void same(const vec3& a, const vec3& b, const char* field) {
    for(int i=0;i<3;++i) same(a[i],b[i],field);
}
float random_number() {
    state=state*1664525u+1013904223u;
    return float(state>>8)*(1.f/8388608.f)-1.f;
}
vec3 random_vector(float scale) {
    vec3 v;
    for(float& x:v.entries) x=random_number()*scale;
    return v;
}
}
int main(int argc,char** argv) {
    const bool reference=argc>1 && std::strcmp(argv[1],"reference")==0;
    unsigned hits=0, misses=0, degeneracies=0, changed_angles=0;
    uint32_t max_ulp=0;
    constexpr unsigned count=40000;
    for (sample=0; sample<count; ++sample) {
        const float scale=sample%5==0 ? .001f : sample%5==1 ? 10000.f : 10.f;
        vec3 center=random_vector(scale);
        vec3 dims=random_vector(scale);
        if(sample%2) for(float& x:dims.entries) x=std::abs(x);
        if(sample%13==0) dims[sample%3]=0.f;
        if(sample%29==0) dims=0.f;
        original::Box a;
        converted::Box b;
        a.center=b.center=center; a.dims=b.dims=dims;
        original::Box a2=a;
        converted::Box b2=b;
        if(sample%3==0) a2.center[0]=b2.center[0]=0.f;
        if(sample%3==1) a2.dims[0]=b2.dims[0]=0.f;
        require((a==a2)==(b==b2),"box equality");
        vec3 start=center+random_vector(scale);
        vec3 end=center+random_vector(scale);
        vec3 c=random_vector(scale), d=random_vector(scale);
        switch(sample%12) {
            case 0: end=center; break;
            case 1: start=center; break;
            case 2: end=start; break;
            case 3: start=a.GetPlanePoint(sample%6); end=center; break;
            case 4: end=a.GetPoint(sample%8); break;
            case 5: c=start; d=end; break;
            case 6: c=d; break;
            case 7: end[0]=start[0]; end[1]=start[1]; break;
            case 8: start=vec3(0.f); break;
            case 9: c=vec3(-0.f); break;
            case 10: end=start+vec3(1.e-9f,1.e-5f,0.f); break;
            default: break;
        }
        vec3 p(-11.f), q(-12.f), bp=p, bq=q;
        const int line=a.lineCheck(start,end,&p,&q);
        require(line==b.lineCheck(start,end,&bp,&bq),"segment answer");
        if(line==1) ++hits; else ++misses;
        same(p,bp,"segment point");same(q,bq,"segment normal");
        float dist, bdist;
        require(a.GetNearestPointIndex(start,dist)==b.GetNearestPointIndex(start,bdist),"nearest corner");
        same(dist,bdist,"nearest distance");
        for(int i=0;i<8;++i) same(a.GetPoint(i),b.GetPoint(i),"corner");
        for(int i=0;i<6;++i) {
            same(a.GetPlaneNormal(i),b.GetPlaneNormal(i),"normal");
            same(a.GetPlaneTangent(i),b.GetPlaneTangent(i),"tangent");
            same(a.GetPlaneBitangent(i),b.GetPlaneBitangent(i),"bitangent");
            same(a.GetPlanePoint(i),b.GetPlanePoint(i),"plane origin");
            vec3 normal=a.GetPlaneNormal(i);
            normal[sample%3]+=sample%2 ? .01f : random_number()*.02f;
            require(a.GetHitFaceIndex(normal,start)==b.GetHitFaceIndex(normal,start),"normal tolerance");
            const float shrink=sample%4==0 ? 1.f : random_number()*1.5f;
            require(a.IsInFace(end,i,shrink)==b.IsInFace(end,i,shrink),"face projection");
            same(a.lineCheckFace(start,end,&p,&q,i),b.lineCheckFace(start,end,&bp,&bq,i),"face distance");
            same(p,bp,"face point");same(q,bq,"face normal");
        }
        const bool first=sample%7!=0, second=sample%11!=0;
        bool closest=original::LineLineIntersect(start,end,c,d,first?&p:nullptr,second?&q:nullptr);
        require(closest==converted::LineLineIntersect(start,end,c,d,first?&bp:nullptr,second?&bq:nullptr),"line pair");
        if(!closest) ++degeneracies;
        same(p,bp,"closest first"); same(q,bq,"closest second");
        same(original::RayPlaneIntersection(start,end,c,d),converted::RayPlaneIntersection(start,end,c,d),"ray plane");
        require(original::RayLineClosestPoint(start,end,c,d,first?&p:nullptr)==
                converted::RayLineClosestPoint(start,end,c,d,first?&bp:nullptr),"ray line");
        same(p,bp,"closest on line");
        float angle=original::GetAngleBetween(start,end);
        float converted_angle=converted::GetAngleBetween(start,end);
        uint32_t ulp=std::max(bits(angle),bits(converted_angle))-std::min(bits(angle),bits(converted_angle));
        if(ulp) ++changed_angles;
        max_ulp=std::max(max_ulp,ulp);
        // The pinned acos implementation rounds the f64 result to f32. The
        // native acosf may round one bit differently before degree conversion.
        require(ulp<=(reference?0u:2u),"angle");
    }
    require(hits && misses && degeneracies,"case coverage");
    std::printf("%s math, %u cases and %u scalar checks, %u hits, %u misses, %u degenerate lines, %u changed angles (max %u ULP)\n",
                argv[1],count,comparisons,hits,misses,degeneracies,changed_angles,max_ulp);
}
