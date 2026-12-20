// The query borrows Detour storage. Traversal, filtering and projection
// are Rust operations including queries that span several tiles.
#include "../game/abi/detour_layout.h"
struct LichGraph {
    const dtNavMesh* mesh;
    int budget;
    unsigned short include,exclude;
    float costs[DT_MAX_AREAS];
};
static_assert(sizeof(LichGraph)==272,"Review navigation_detour.rs layout");

extern "C" {
dtStatus lich_detour_path(const LichGraph*,dtPolyRef,dtPolyRef,const float*,const float*,dtPolyRef*,int*);
dtStatus lich_detour_straight(const LichGraph*,const float*,const float*,const dtPolyRef*,int,LichPath*);
dtStatus lich_detour_cast(const LichGraph*,dtPolyRef,const float*,const float*,float*,float*,dtPolyRef*,int*);

static LichGraph LichGraphView(const NavContext* c) {
    auto* pool=c->query->getNodePool();
    LichGraph graph{c->mesh,pool ? pool->getMaxNodes() : 0,
        c->filter.getIncludeFlags(),c->filter.getExcludeFlags(),{}};
    for(int i=0;i<DT_MAX_AREAS;++i) graph.costs[i]=c->filter.getAreaCost(i);
    return graph;
}
static dtStatus LichCorridor(const NavContext *c, dtPolyRef from, dtPolyRef to,
                             const float *start, const float *end, dtPolyRef *polys, int *count) {
    const auto graph=LichGraphView(c);
    return lich_detour_path(&graph,from,to,start,end,polys,count);
}
static dtStatus LichStraight(const NavContext *c, const float *start, const float *end,
                             const dtPolyRef *polys, int count, LichPath *result) {
    const auto graph=LichGraphView(c);
    return lich_detour_straight(&graph,start,end,polys,count,result);
}
static dtStatus LichCast(const NavContext *c, dtPolyRef from, const float *start, const float *end,
                         float *t, float *normal, dtPolyRef *polys, int *count) {
    const auto graph=LichGraphView(c);
    return lich_detour_cast(&graph,from,start,end,t,normal,polys,count);
}
}

extern "C" {
dtStatus lich_detour_height(const LichGraph*,dtPolyRef,const float*,float*);
dtStatus lich_detour_closest(const LichGraph*,dtPolyRef,const float*,float*);
dtStatus lich_detour_nearest(const LichGraph*,const float*,const float*,dtPolyRef*);

static dtStatus LichHeight(const NavContext *c,dtPolyRef id,const float* p,float* out) {
    const auto graph=LichGraphView(c);
    return lich_detour_height(&graph,id,p,out);
}
static dtStatus LichClosest(const NavContext *c,dtPolyRef id,const float* p,float* out) {
    const auto graph=LichGraphView(c);
    return lich_detour_closest(&graph,id,p,out);
}
static dtStatus LichNearest(const NavContext* c,const float* point,const float* extents,dtPolyRef* out) {
    const auto graph=LichGraphView(c);
    return lich_detour_nearest(&graph,point,extents,out);
}
}
