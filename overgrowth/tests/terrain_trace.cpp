// Use the original implementation bodies with in-memory asset storage.
#include <Internal/collisiondetection.h>
#include <Math/vec3math.h>
#include <Math/vec2.h>
#include <Math/enginemath.h>
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <map>
#include <set>
#include <random>
#include <vector>
#include <iostream>
using std::min;
using std::max;
#define LOGW std::cerr
#include <Graphics/heightmap.h>
// The trace only models the fields used by the stock snippets. Keep its
// symbols distinct from the real game classes in the linked Rust library.
#define Model TerrainTraceModel
#define Models TerrainTraceModels
#define Terrain TerrainTraceWorld
#define GetAlpha TerrainTraceAlpha
struct Model {
    std::vector<float> vertices,tex_coords,tex_coords2;
    std::vector<unsigned> faces;
    std::vector<vec3> face_normals;
    vec3 min_coords = vec3(-512.f), max_coords = vec3(512.f);
    void CopyFacesFromModel(const Model&,const std::vector<int>& ids){
        faces.assign(ids.begin(),ids.end());
        vertices.resize(ids.size());
    }
    void calcBoundingBox(){}
    int lineCheckNoBackface(const vec3&,const vec3&,vec3*)const{return -1;}
};
struct Models {
    Model m;
    static Models* Instance(){static Models self;return &self;}
    Model& GetModel(int){return m;}
};
struct Terrain {
    HeightmapImage heightmap_;
    std::vector<Model> terrain_patches,edge_terrain_patches;
    int model_id=0;
    void CalculateHighResVertices(Model&);
    void CalculateHighResFaces(Model&);
    void CalculatePatches();
    vec2 GetUVAtPoint(const vec3&,int*)const;
};
static const float kUniformScale=2.f,kVerticalScale=.1f;
#include "impl.inc"
template<class T> void emit(const T& x){std::fwrite(&x,sizeof(T),1,stdout);}
template<class T> void emit(const std::vector<T>& v){emit(v.size());std::fwrite(v.data(),sizeof(T),v.size(),stdout);}
int main(){
    std::mt19937 gen(50);
    auto scalar=[&](){return (int(gen()%20001)-10000)*.06666f;};
    for(int i=0;i<128;++i){
        Terrain t;
        Model& m=Models::Instance()->m;
        m=Model{};
        auto& h=t.heightmap_;
        int n=2+gen()%47;
        h.width_=h.depth_=n;
        for(int j=0;j<n*n;++j)h.height_data_.push_back(scalar());
        for(int j=0;j<128;++j){
            emit(h.GetHeight(int(gen()%(n*2))-1,int(gen()%(n*2))-1));
            emit(h.GetHeightXZ((gen()%(n*130))*.01f-1,(gen()%(n*130))*.01f-1));
        }
        t.CalculateHighResVertices(m);
        t.CalculateHighResFaces(m);
        TextureTerrainModel(m,float(n));emit(m.vertices);emit(m.faces);emit(m.tex_coords);emit(m.tex_coords2);
        for(int j=0;j<128;j++){
            int index=(gen()%(m.faces.size()/3));
            vec3 p(scalar(),scalar(),scalar());
            emit(GetAlpha(p));emit(t.GetUVAtPoint(p,&index));
        }
        t.CalculatePatches();
        for(auto patches:{&t.terrain_patches,&t.edge_terrain_patches}){
            emit(patches->size());
            for(auto& patch:*patches)emit(patch.faces);
        }
        for(int j=0;j<10;++j){
            unsigned index=(gen()%(m.faces.size()/3))*3;
            unsigned a=m.faces[index],b=m.faces[index+1],c=m.faces[index+2];
            m.faces.insert(m.faces.end(),{b,c,a});
        }
        for(size_t j=0;j<m.faces.size()/3;++j)m.face_normals.emplace_back(0,scalar(),0);
        RemoveDoubledTriangles(&m);emit(m.faces);
    }
}
