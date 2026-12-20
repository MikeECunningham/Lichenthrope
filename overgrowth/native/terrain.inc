#include <cstddef>
#include <climits>
extern "C" {
void lich_terrain_vertices(float*,size_t,const void*,float(*)(const void*,int,int));
void lich_terrain_faces(unsigned*,size_t);
void lich_terrain_texture(const float*,size_t,float,float*,float*);
void lich_terrain_doubles(unsigned*,size_t,const vec3*,size_t);
float lich_terrain_alpha(const float*);
void lich_terrain_patches(const float*,size_t,const unsigned*,size_t,const float*,const float*,void*,
                          void(*)(void*,size_t,bool,const int*,size_t));
void lich_terrain_uv(const float*,size_t,const float*,size_t,const unsigned*,const float*,float*);
int lich_terrain_material(const float*);
}
namespace {
struct TerrainBins {
    std::vector<int> regular[6][6],edge[6][6];
};
void receive_patch(void* ctx,size_t i,bool edge,const int* data,size_t n) {
    auto& bins=*static_cast<TerrainBins*>(ctx);
    (edge?bins.edge:bins.regular)[i/6][i%6].assign(data,data+n);
}
float terrain_height(const void* ctx,int x,int z) {
    return static_cast<const HeightmapImage*>(ctx)->GetHeight(x,z);
}
size_t grid_width(const HeightmapImage& map) {
    const int size=map.width();
    if(size<=0 || size>INT_MAX/6/size) return 0;
    return size_t(size);
}
}
void Terrain::CalculateHighResVertices(Model& model) {
    const auto n=grid_width(heightmap_);
    model.vertices.resize(3*n*n);
    lich_terrain_vertices(model.vertices.data(),n,&heightmap_,terrain_height);
}
void Terrain::CalculateHighResFaces(Model& model) {
    const auto n=grid_width(heightmap_);
    model.faces.resize(n>0 ? 6*(n-1)*(n-1) : 0);
    lich_terrain_faces(model.faces.data(),n);
}
void TextureTerrainModel(Model& model,float size) {
    model.tex_coords.resize(model.vertices.size());
    model.tex_coords2.resize(model.vertices.size());
    lich_terrain_texture(model.vertices.data(),model.vertices.size()/3,size,model.tex_coords.data(),model.tex_coords2.data());
}
void RemoveDoubledTriangles(Model* m) {
    lich_terrain_doubles(m->faces.data(),m->faces.size()/3,m->face_normals.data(),m->face_normals.size());
}
