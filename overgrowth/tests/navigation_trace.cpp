// Headless comparison against Overdone's Detour. Geometry is generated here
// to cover tiles, blocked passages, weighted areas and one-way jump links.
#include <DetourNavMesh.h>
#include <DetourAlloc.h>
#include <DetourNavMeshBuilder.h>
#include <DetourNavMeshQuery.h>
#include <DetourNode.h>
#include <algorithm>
#include <cfloat>
#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

extern "C" bool lich_tiles_build(const dtNavMeshCreateParams*,unsigned char**,int*);

namespace {
constexpr int kLichMaxPolys=256;
struct LichPath {
    float points[kLichMaxPolys][3];
    unsigned char flags[kLichMaxPolys];
    int count,flag_count;
};
struct NavContext {
    dtNavMeshQuery* query;
    const dtNavMesh* mesh;
    dtQueryFilter filter;
};
#include "../native/navigation_detour.inc"

void require(bool success,const char* stage,int test=0) {
    if (!success) {
        std::fprintf(stderr,"%s failed at case %d\n",stage,test);
        std::exit(1);
    }
}

#include "navigation_query.inc"

int generated=0;
void compare_data(dtNavMeshCreateParams& p,const unsigned char *data,int size){
    unsigned char *built=nullptr;
    int length=0;
    require(lich_tiles_build(&p,&built,&length) && size==length,"Rust builder",generated);
    require(!std::memcmp(data,built,size),"DNAV bytes",generated);
    dtFree(built);
    ++generated;
}

void tile(dtNavMesh& mesh,int tx,int tz,int width,int depth,bool tree,int layer=0,std::vector<unsigned char>* sample=nullptr) {
    std::vector<unsigned short> vertices,polys,flags;
    std::vector<unsigned char> areas;
    const int stride=width+1;
    // Different subdivisions on adjacent tiles create partial links.
    const int dx=16/width,dz=16/depth;
    for(int z=0;z<=depth;++z) for(int x=0;x<=width;++x) {
        vertices.push_back(dx*x);
        vertices.push_back(2+(x%4==1 && z%3==1 ? 1:0));
        vertices.push_back(dz*z);
    }
    for(int z=0;z<depth;++z) for(int x=0;x<width;++x) {
        int i=z*stride+x,j=z*width+x;
        for(int v:{i,i+stride,i+stride+1,i+1}) polys.push_back(v);
        for(int v:{x ? j-1 : 0x8000,
                   z+1<depth ? j+width : 0x8001,
                   x+1<width ? j+1 : 0x8002,
                   z ? j-width : 0x8003}) polys.push_back(v);
        flags.push_back(x==width/2 && z!=1 ? 2 : 1);
        areas.push_back((x+z)%3);
    }
    dtNavMeshCreateParams p{};
    p.verts=vertices.data();p.vertCount=vertices.size()/3;
    p.polys=polys.data();p.polyCount=flags.size();p.nvp=4;
    p.polyFlags=flags.data();p.polyAreas=areas.data();
    p.tileX=tx;p.tileY=tz;p.buildBvTree=tree;p.tileLayer=layer;
    const float y=layer*3.f;
    p.cs=.5f;p.ch=.5f;
    p.walkableHeight=1.8f;p.walkableClimb=.5f;p.walkableRadius=.3f;
    p.bmin[0]=tx*8.f;p.bmin[1]=y-1;p.bmin[2]=tz*8.f;
    p.bmax[0]=p.bmin[0]+8;p.bmax[1]=y+2;p.bmax[2]=p.bmin[2]+8;
    float jumps[]={p.bmin[0]+2.5f,y,p.bmin[2]+6.5f,p.bmin[0]+6.5f,y,p.bmin[2]+6.5f};
    float radius=.4f;
    unsigned short enabled=4;
    unsigned char area=0,mode=tz?DT_OFFMESH_CON_BIDIR:0;
    p.offMeshConCount=1;p.offMeshConVerts=jumps;p.offMeshConRad=&radius;
    p.offMeshConFlags=&enabled;p.offMeshConAreas=&area;p.offMeshConDir=&mode;
    if(sample) {
        // Vary both external and internal jump endpoints and direction.
        jumps[3]+=8*(tx%3);
        jumps[5]+=8*(tz%3);
        enabled=1;
    }
    unsigned char* data=nullptr;
    int size=0;
    require(dtCreateNavMeshData(&p,&data,&size),"tile creation");
    compare_data(p,data,size);
    if(sample){ sample->assign(data,data+size);dtFree(data);return; }
    require(dtStatusSucceed(mesh.addTile(data,size,DT_TILE_FREE_DATA,0,nullptr)),"tile insertion");
}
}

void routes(bool tree) {
    dtNavMesh mesh;
    dtNavMeshParams p{};
    p.maxTiles=4;p.maxPolys=1024;p.tileWidth=8;p.tileHeight=8;
    require(dtStatusSucceed(mesh.init(&p)),"mesh initialization");
    for(int x=0;x<2;++x) for(int z=0;z<2;++z)
        tile(mesh,x,z,z ? 16:8,x ? 16:8,tree);
    int paths=0,jumps=0,partial=0,exhausted=0,blocked=0;
    unsigned state=123456;
    auto random=[&](){
        state=state*1664525u+1013904223u;
        return (state>>8)/16777216.f;
    };
    for(int budget:{8,64,1024}) {
        dtNavMeshQuery query;
        require(dtStatusSucceed(query.init(&mesh,budget)),"query initialization");
        NavContext c{&query,&mesh,dtQueryFilter{}};
        Inspector inspector(&mesh,budget);
        for (int i=0;i<3000;++i) {
            float a[]={random()*16,random()-.5f,random()*16};
            float b[]={random()*16,random()-.5f,random()*16};
            if(i%11==0){a[0]=2.5f;a[2]=6.5f;b[0]=6.5f;b[2]=6.5f;}
            if(i%29==0) std::copy_n(a,3,b);
            if(i%31==0) a[0]=8;
            if(i%37==0) b[2]=8;
            float half[]={2,4,2};
            c.filter.setIncludeFlags(i%3==0 ? 1:7);
            c.filter.setExcludeFlags(i%5==0 ? 0:2);
            c.filter.setAreaCost(1,i%2 ? 3.25f:1.f);
            dtPolyRef from=0,to=0;
            query.findNearestPoly(a,half,&c.filter,&from,nullptr);
            query.findNearestPoly(b,half,&c.filter,&to,nullptr);
            dtPolyRef first=0,last=0;
            require(dtStatusSucceed(LichNearest(&c,a,half,&first)) &&
                    dtStatusSucceed(LichNearest(&c,b,half,&last)) &&
                    first==from && last==to && from && to,"nearest",paths);
            dtPolyRef expected[256]{},actual[256]{},refs[256]{};
            int n=0,m=0;
            auto ref=query.findPath(from,to,a,b,&c.filter,expected,&n,256);
            auto rust=LichCorridor(&c,from,to,a,b,actual,&m);
            require(ref==rust && n==m && !std::memcmp(expected,actual,n*sizeof(dtPolyRef)),"corridor",paths);
            for(int k=0;k<n;k++) {
                float u[3]{},v[3]{},h=0,r=0;
                bool over=false;
                require(query.closestPointOnPoly(expected[k],a,u,&over)==LichClosest(&c,actual[k],a,v) &&
                        !std::memcmp(u,v,sizeof u),"closest",paths);
                require(query.getPolyHeight(expected[k],a,&h)==LichHeight(&c,actual[k],a,&r) &&
                        !std::memcmp(&h,&r,sizeof h),"height",paths);
            }
            inspector.check(c,from,to,a,b,expected,n,paths);
            if (rust&DT_PARTIAL_RESULT) ++partial;
            if (rust&DT_OUT_OF_NODES) ++exhausted;
            LichPath x{},y{};
            ref=query.findStraightPath(a,b,expected,n,x.points[0],x.flags,refs,&x.count,256);
            rust=LichStraight(&c,a,b,actual,m,&y);
            require(ref==rust && x.count==y.count && !std::memcmp(x.points,y.points,x.count*12)
                && !std::memcmp(x.flags,y.flags,x.count),"funnel",paths);
            for(int j=0;j<x.count;++j) if(x.flags[j]==DT_STRAIGHTPATH_OFFMESH_CONNECTION) ++jumps;
            float hit[4]{},other[4]{};
            ref=query.raycast(from,a,b,&c.filter,hit,hit+1,expected,&n,256);
            rust=LichCast(&c,from,a,b,other,other+1,actual,&m);
            require(ref==rust && !std::memcmp(hit,other,sizeof(hit)) && n==m &&
                !std::memcmp(expected,actual,n*sizeof(dtPolyRef)),"ray",paths);
            if(hit[0]<=1) ++blocked;
            ++paths;
        }
    }
    require(jumps && partial && exhausted && blocked,"coverage");
    std::printf("%d nearest, projection, height, corridor, sliced path, funnel and ray cases matched. %d jump points, %d partial routes, "
                "%d exhausted searches, %d blocked rays\n",paths,jumps,partial,exhausted,blocked);
}

// Negative coordinates, tile seams, hash collisions and floors at a
// shared (x,z). Include searches wider than the sparse scan threshold.
void layers() {
    dtNavMesh mesh;
    dtNavMeshParams p{};
    p.maxTiles=64;p.maxPolys=512;p.tileWidth=8;p.tileHeight=8;
    require(dtStatusSucceed(mesh.init(&p)),"stacked mesh");
    for(int i=0;i<35;++i) tile(mesh,-1,-1,8,8,i%2,i);
    tile(mesh,0,-1,16,8,true);
    tile(mesh,-2,-1,8,16,false);
    tile(mesh,86,63,16,8,true);
    tile(mesh,-85,-63,8,8,false);
    dtNavMeshQuery query;
    require(dtStatusSucceed(query.init(&mesh,128)),"stacked query");
    NavContext c{&query,&mesh,dtQueryFilter{}};
    int n=0, matches=0;
    for(float y=-3;y<=108;y+=1.5f) {
        for(float x:{-16.f,-8.f,-6.125f,-.25f,0.f,.5f,7.75f}) {
            for(float r:{.001f,.4f,1.f,8.f}) {
                float pt[]={x,y,-4.f},extent[]={r,r,r};
                dtPolyRef expected=0,actual=1;
                c.filter.setExcludeFlags(n%2==0?0:2);
                auto status=query.findNearestPoly(pt,extent,&c.filter,&expected,nullptr);
                require(LichNearest(&c,pt,extent,&actual)==status && expected==actual,"stack",n);
                matches+=actual!=0;
                ++n;
            }
        }
    }
    require(matches && matches<n,"empty search coverage");
    for(float x:{-800.f,-5.f,0.f,18.f,625.f,715.f}) {
        float pt[]={x,1.f,x*.75f},extent[]={1050,128,1050};
        dtPolyRef expected=0,actual=1;
        auto status=query.findNearestPoly(pt,extent,&c.filter,&expected,nullptr);
        require(LichNearest(&c,pt,extent,&actual)==status && expected==actual && actual,"sparse scan",n++);
    }
    const auto* victim=mesh.getTileAt(-2,-1,0);
    const auto ref=mesh.getTileRef(victim);
    dtPolyRef old=mesh.getPolyRefBase(victim);
    float pt[]={-14.f,0,-3},out[3]{};
    require(dtStatusSucceed(LichClosest(&c,old,pt,out)),"live lookup");
    Inspector inspector(&mesh,128);
    dtPolyRef destination=mesh.getPolyRefBase(mesh.getTileAt(0,-1,0));
    float goal[]={1.f,0,-3};
    require(dtStatusInProgress(lich_query_start(inspector.state,old,destination,pt,goal,&c.filter)),"live search");
    require(dtStatusSucceed(mesh.removeTile(ref,nullptr,nullptr)),"remove");
    require(dtStatusFailed(lich_query_advance(inspector.state,1,nullptr)),"invalidated search");
    require(dtStatusFailed(LichClosest(&c,old,pt,out)),"removed lookup");
    tile(mesh,-2,-1,8,16,true);
    auto fresh=mesh.getPolyRefBase(mesh.getTileAt(-2,-1,0));
    require(mesh.decodePolyIdTile(old)==mesh.decodePolyIdTile(fresh) && old!=fresh,"generation");
    require(dtStatusFailed(LichClosest(&c,old,pt,out)) &&
            dtStatusSucceed(LichClosest(&c,fresh,pt,out)),"reused lookup");
    std::printf("%d stacked / sparse searches matched, stale tile references rejected\n",n);
}

#include "navigation_tiles.inc"

int main() {
    storage();
    routes(false);
    routes(true);
    layers();
    detailed();
    std::printf("%d generated DNAV buffers byte-identical\n",generated);
}
