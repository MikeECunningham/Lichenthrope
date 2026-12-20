#include <cstddef>
static_assert(sizeof(vec3)==3*sizeof(float) && alignof(vec3)==alignof(float) &&
              sizeof(unsigned)==4 && offsetof(vec3,entries)==0, "Check mesh.rs layout");

namespace {
struct BorrowedMesh {
    const float* positions; size_t count;
    const unsigned* faces; size_t triangles;
    const float* tex; size_t uv_count;
};
BorrowedMesh borrow_model(const Model& m) {
    return {m.vertices.data(),m.vertices.size()/3,m.faces.data(),m.faces.size()/3,
            m.tex_coords.data(),m.tex_coords.size()/2};
}
}

extern "C" {
float lich_mesh_measure(const BorrowedMesh*,bool);
void lich_mesh_bounds(float*,size_t,bool,float*,float*,float*);
float lich_mesh_radius(const float*,size_t,const float*);
void lich_mesh_normals(const BorrowedMesh*,vec3*,float*,bool);
void lich_mesh_tangents(const BorrowedMesh*,const float*,size_t,float*,float*);
int lich_mesh_hit(const BorrowedMesh*,const vec3*,size_t,const float*,float,const float*,const float*,float*,float*);
size_t lich_mesh_compact(unsigned*,size_t);
void lich_mesh_back_to_front(unsigned*,size_t,const float*,size_t,const float*);
}

float StaticCalcTexelDensity(const std::vector<float>& vertices, const std::vector<float>& uv,
                             const std::vector<unsigned>& faces) {
    BorrowedMesh m{vertices.data(),vertices.size()/3,faces.data(),faces.size()/3,uv.data(),uv.size()/2};
    return lich_mesh_measure(&m,true);
}
float StaticCalcAverageTriangleEdge(const std::vector<unsigned>& faces,const std::vector<float>& vertices) {
    BorrowedMesh m{vertices.data(),vertices.size()/3,faces.data(),faces.size()/3,nullptr,0};
    return lich_mesh_measure(&m,false);
}
void Model::calcBoundingBox() {
    lich_mesh_bounds(vertices.data(),vertices.size()/3,false,min_coords.entries,max_coords.entries,center_coords.entries);
}
void Model::CenterModel() {
    lich_mesh_bounds(vertices.data(),vertices.size()/3,true,min_coords.entries,max_coords.entries,center_coords.entries);
}
void Model::calcBoundingSphere() {
    bounding_sphere_origin=center_coords;
    bounding_sphere_radius=lich_mesh_radius(vertices.data(),vertices.size()/3,center_coords.entries);
}
void Model::calcFaceNormals() {
    face_normals.resize(faces.size()/3);
    auto m=borrow_model(*this);
    lich_mesh_normals(&m,face_normals.data(),nullptr,false);
}
void Model::calcNormals() {
    face_normals.resize(faces.size()/3);
    normals.resize(vertices.size());
    auto m=borrow_model(*this);
    lich_mesh_normals(&m,face_normals.data(),normals.data(),true);
}
void Model::calcTangents() {
    tangents.resize(vertices.size());
    bitangents.resize(vertices.size());
    auto m=borrow_model(*this);
    lich_mesh_tangents(&m,normals.data(),normals.size()/3,tangents.data(),bitangents.data());
}
int Model::lineCheck(const vec3& a,const vec3& b,vec3* p,vec3* n,bool) const {
    auto m=borrow_model(*this);
    vec3 hit,surface;
    int index=lich_mesh_hit(&m,face_normals.data(),face_normals.size(),bounding_sphere_origin.entries,
                            bounding_sphere_radius,a.entries,b.entries,hit.entries,surface.entries);
    if(index>=0) {
        if(p) *p=hit;
        if(n) *n=surface;
    }
    return index;
}
void Model::RemoveDegenerateTriangles() {
    const size_t total=faces.size()/3;
    const size_t kept=lich_mesh_compact(faces.data(),total);
    faces.resize(3*kept);
    LOGI << "Removed " << total-kept << " degenerate triangles." << std::endl;
}
void Model::SortTrianglesBackToFront(const vec3& camera) {
    lich_mesh_back_to_front(faces.data(),faces.size()/3,vertices.data(),vertices.size()/3,camera.entries);
}
