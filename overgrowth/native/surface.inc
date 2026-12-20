#include <cstddef>
struct LichSurface { int edge,tri,last; vec3 position; };
struct LichStep { float fraction; int vertex; };
static_assert(sizeof(MSWTriInfo)==28 && offsetof(MSWTriInfo,edge_length)==12 &&
              offsetof(MSWTriInfo,edge_swapped)==24 && sizeof(LichSurface)==24 &&
              sizeof(WalkLine)==28 && offsetof(WalkLine,start)==4 && offsetof(WalkLine,end)==16,
              "Review surface.rs layout");
extern "C" {
void lich_surface_attach(const float*,size_t,const unsigned*,size_t,MSWTriInfo*);
void lich_surface_bary(const float*,const float*,const float*,const float*,float*);
LichStep lich_surface_move(const MSWTriInfo*,size_t,LichSurface*,const vec3*,const vec3*,float,WalkLine*);
}
MSWTriInfo::MSWTriInfo():neighbors{-1,-1,-1},edge_length{},edge_swapped{} {}
SurfaceWalker::SurfaceWalker():on_edge(-1),tri(-1),last_tri(-1),delay(0.f) {}
SWresults::SWresults():dist_moved(0),at_point(-1) {}
vec3 bary_coords(const vec2& p,const vec2& a,const vec2& b,const vec2& c){
    vec3 result;
    lich_surface_bary(p.entries,a.entries,b.entries,c.entries,result.entries);
    return result;
}
void ModelSurfaceWalker::AttachTo(const std::vector<float>& vertices,const std::vector<unsigned>& faces){
    tri_info.resize(faces.size()/3);
    lich_surface_attach(vertices.data(),vertices.size()/3,faces.data(),tri_info.size(),tri_info.data());
}
int ModelSurfaceWalker::GetNeighbor(int tri,int neighbor){
    if(size_t(tri)>=tri_info.size() || unsigned(neighbor)>=3) return -1;
    return tri_info[tri].neighbors[neighbor];
}
SWresults ModelSurfaceWalker::Move(SurfaceWalker& sw,vec3* points,const vec3& dir,float dist,std::vector<WalkLine>* trace){
    LichSurface local{sw.on_edge,sw.tri,sw.last_tri,sw.pos};
    WalkLine line{0,vec3(0.f),vec3(0.f)};
    auto step=lich_surface_move(tri_info.data(),tri_info.size(),&local,points,&dir,dist,&line);
    if(trace && line.tri>=0) trace->push_back(line);
    sw.on_edge=local.edge;sw.tri=local.tri;sw.last_tri=local.last;sw.pos=local.position;
    SWresults out;
    out.dist_moved=step.fraction;out.at_point=step.vertex;
    return out;
}
