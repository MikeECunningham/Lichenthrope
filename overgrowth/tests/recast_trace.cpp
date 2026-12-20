// Bake comparison driver. Uses a fixed sequence of surfaces with seams,
// floating platforms, sloping ramps, stair steps and obstructed interiors.
#include <Recast.h>
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
#include <numeric>
using V=std::array<float,3>;
using Values=std::vector<unsigned>;
struct Source {
    int width,depth,height,climb,radius;
    float size,rise,slope;
    V low,high;
    const V *vertices;
    int count,scenario;
};
extern "C" void bake_trace(const Source*);
static std::vector<Values> reference;
static int trial,seen;
static size_t words;
static void check(bool ok,const char* name){
    if(ok)return;
    std::fprintf(stderr,"Recast %s failed at scene %d\n",name,trial);
    std::exit(1);
}
extern "C" void inspect(int stage,const unsigned* data,size_t size){
    check(stage==seen++ && size_t(stage)<reference.size(),"stage order");
    const auto& expected=reference[stage];
    size_t i=0;
    while(i<expected.size() && i<size && expected[i]==data[i])++i;
    if(i!=expected.size() || i!=size){
        std::fprintf(stderr,"scene %d stage %d word %zu expected %x of %zu got %x of %zu\n",
            trial,stage,i,i<expected.size()?expected[i]:0,expected.size(),i<size?data[i]:0,size);
        std::exit(1);
    }
    words+=size;
}
void spans(const rcHeightfield& s){
    Values out;
    for(int i=0;i<s.width*s.height;++i){
        auto k=out.size();out.push_back(0);
        for(auto* p=s.spans[i];p;p=p->next){
            out[k]++;
            out.push_back(p->smin|(p->smax<<13)|(unsigned(p->area)<<26));
        }
    }
    reference.push_back(std::move(out));
}
void floors(const rcCompactHeightfield& f){
    Values out={unsigned(f.spanCount),f.maxDistance,f.maxRegions,unsigned(f.borderSize)};
    for(int i=0;i<f.width*f.height;++i){
        out.push_back(f.cells[i].index|(unsigned(f.cells[i].count)<<24));
    }
    for(int i=0;i<f.spanCount;++i){
        out.push_back(f.spans[i].y|(unsigned(f.spans[i].reg)<<16));
        out.push_back(f.spans[i].con|(unsigned(f.spans[i].h)<<24));
        out.push_back(f.areas[i]);
        out.push_back(f.dist?f.dist[i]:0);
    }
    reference.push_back(std::move(out));
}

static void terrain(Source& p,std::vector<V>& verts){
    unsigned seed=unsigned(trial%4096)*157431+376107;
    auto rnd=[&](unsigned n){
        seed=seed*1664525+1013904223;
        return int((seed>>8)%n);
    };
    p.width=12+rnd(31);p.depth=12+rnd(27);
    p.size=trial%2?.35f:.125f;
    p.rise=trial%3?.05f:.125f;
    p.height=2+rnd(6);p.climb=rnd(5);p.radius=rnd(4);
    p.low={-14.38f,-1.f,-11.f};
    p.high={p.low[0]+p.width*p.size,12.f,p.low[2]+p.depth*p.size};
    auto v=[&](float x,float y,float z){
        return V{p.low[0]+x*p.size,p.low[1]+p.rise*y,p.low[2]+z*p.size};
    };
    auto floor=[&](int x,int z,int w,int d,int level,int slope){
        V a=v(x,level,z),b=v(x,level,z+d),c=v(x+w,level+slope,z+d),e=v(x+w,level+slope,z);
        verts.insert(verts.end(),{a,b,c,a,c,e});
    };
    floor(-2,-2,p.width+4,p.depth+4,4,0);
    if(trial%8!=0){
        for(int z=0;z<p.depth;z+=4) floor(2,z,8,4,8+z,0);
        floor(11,3,8,15,4,13);
        for(int k=0;k<12;++k){
            int x=rnd(p.width),z=rnd(p.depth);
            // Spell out both prior argument evaluation orders. Otherwise
            // the two compilers silently compare different scene sets.
            int w,d,h,s;
            if(trial<4096){s=rnd(3);h=5+rnd(45);d=3+rnd(8);w=2+rnd(8);}
            else {w=2+rnd(8);d=3+rnd(8);h=5+rnd(45);s=rnd(3);}
            floor(x,z,w,d,h,s);
        }
    }
    if(trial%4==1||trial%4==2) {
        for(int i=0;i<26;++i) {
            int x=rnd(p.width),z=rnd(p.depth);
            for(int j=0;j<3;++j){
                int a,b,c;
                if(trial<4096){c=z+rnd(24)-10;b=rnd(80);a=x+rnd(16)-8;}
                else{a=x+rnd(16)-8;b=rnd(80);c=z+rnd(24)-10;}
                verts.push_back(v(a,b,c));
            }
        }
    }
    verts.insert(verts.end(),3,v(2,12,3));
    p.vertices=verts.data();p.count=int(verts.size()/3);
}
void run(){
    reference.clear();
    seen=0;
    Source p{};
    p.scenario=trial;
    std::vector<V> verts;
    terrain(p,verts);
    rcContext ctx(false);
    rcHeightfield s;
    check(rcCreateHeightfield(&ctx,s,p.width,p.depth,p.low.data(),p.high.data(),p.size,p.rise),"solid");
    std::vector<int> indices(verts.size());
    std::iota(indices.begin(),indices.end(),0);
    std::vector<unsigned char> areas(p.count);
    const float angle=25.f+float(trial%52);
    p.slope=std::cos(angle/180.f*RC_PI);
    rcMarkWalkableTriangles(&ctx,angle,p.vertices->data(),int(verts.size()),indices.data(),p.count,areas.data());
    reference.emplace_back(areas.begin(),areas.end());
    check(rcRasterizeTriangles(&ctx,p.vertices->data(),int(verts.size()),indices.data(),areas.data(),p.count,s,p.climb),"raster");
    spans(s);
    rcFilterLowHangingWalkableObstacles(&ctx,p.climb,s);spans(s);
    rcFilterLedgeSpans(&ctx,p.height,p.climb,s);spans(s);
    rcFilterWalkableLowHeightSpans(&ctx,p.height,s);spans(s);
    auto* field=rcAllocCompactHeightfield();
    check(field && rcBuildCompactHeightfield(&ctx,p.height,p.climb,s,*field),"compact");
    floors(*field);
    check(rcErodeWalkableArea(&ctx,p.radius,*field),"erosion");
    floors(*field);
    float volume[]={3,0,4,4,0,14,12,0,17,17,0,9,15,0,1};
    for(int i=0;i<15;i+=3){
        volume[i]=p.low[0]+volume[i]*p.size;
        volume[i+2]=p.low[2]+volume[i+2]*p.size;
    }
    rcMarkConvexPolyArea(&ctx,volume,5,-1.f,1.75f,trial%3==0?0:5,*field);
    floors(*field);
    check(rcBuildDistanceField(&ctx,*field),"distance field");
    floors(*field);
    const int border=trial%4,minimum=trial%16,merge=(trial*27)%96;
    check(rcBuildRegionsMonotone(&ctx,*field,border,minimum,merge),"monotone");
    floors(*field);
    check(rcBuildRegions(&ctx,*field,border,minimum,merge),"watershed");
    floors(*field);

    const float error=0.4f*(trial%6);
    const int maxedge=(trial*7)%14+trial%4;
    auto* outlines=rcAllocContourSet();
    check(outlines && rcBuildContours(&ctx,*field,error,maxedge,*outlines),"contours");
    {
        Values out={unsigned(outlines->nconts),unsigned(outlines->width),unsigned(outlines->height)};
        for(int i=0;i<outlines->nconts;++i){
            const auto& c=outlines->conts[i];
            out.insert(out.end(),{c.reg,c.area,unsigned(c.nverts),unsigned(c.nrverts)});
            for(int j=0;j<c.nverts*4;++j)out.push_back(c.verts[j]);
            for(int j=0;j<c.nrverts*4;++j)out.push_back(c.rverts[j]);
        }
        reference.push_back(std::move(out));
    }

    const int nvp=3+trial/4%4;
    auto* mesh=rcAllocPolyMesh();
    check(mesh && rcBuildPolyMesh(&ctx,*outlines,nvp,*mesh),"poly mesh");
    {
        Values out={unsigned(mesh->nverts),unsigned(mesh->npolys)};
        for(int i=0;i<mesh->nverts*3;++i)out.push_back(mesh->verts[i]);
        for(int i=0;i<mesh->npolys;++i){
            out.insert(out.end(),{mesh->regs[i],mesh->areas[i]});
            for(int j=0;j<nvp*2;++j)out.push_back(mesh->polys[i*nvp*2+j]);
        }
        reference.push_back(std::move(out));
    }

    const float spacing=p.size*(1+trial%7),accuracy=p.rise*float(trial%5)*0.5f;
    auto* detail=rcAllocPolyMeshDetail();
    check(detail && rcBuildPolyMeshDetail(&ctx,*mesh,*field,spacing,accuracy,*detail),"elevations");
    {
        Values out={unsigned(detail->nmeshes),unsigned(detail->nverts),unsigned(detail->ntris)};
        for(int i=0;i<detail->nmeshes*4;++i)out.push_back(detail->meshes[i]);
        for(int i=0;i<detail->nverts*3;++i){
            unsigned word;
            std::memcpy(&word,&detail->verts[i],sizeof(word));
            out.push_back(word);
        }
        for(int i=0;i<detail->ntris*4;++i)out.push_back(detail->tris[i]);
        reference.push_back(std::move(out));
    }
    bake_trace(&p);
    rcFreePolyMeshDetail(detail);
    rcFreePolyMesh(mesh);
    rcFreeContourSet(outlines);
    check(size_t(seen)==reference.size(),"missed stage");
    rcFreeCompactHeightfield(field);
}
int main(){
    for(trial=0;trial<8192;++trial)run();
    std::printf("%d scenes, %d stages and %zu intermediate values matched Recast\n",trial,seen,words);
}
