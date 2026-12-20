// Compile with the original Model methods or the generated C++ adapter.
#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <Internal/collisiondetection.h>
#include <cstdint>
#include <random>
#include <vector>
#include <algorithm>
#include <iostream>
#define LOGI if(false) std::cerr
struct Model {
    std::vector<float> vertices, normals, tangents, bitangents, tex_coords, tex_coords2;
    std::vector<vec3> face_normals;
    std::vector<unsigned> faces;
    vec3 min_coords,max_coords,center_coords,bounding_sphere_origin;
    float bounding_sphere_radius;
    void calcBoundingBox();
    void calcBoundingSphere();
    void CenterModel();
    void calcFaceNormals();
    void calcNormals();
    void calcTangents();
    void RemoveDegenerateTriangles();
    void SortTrianglesBackToFront(const vec3&);
    int lineCheck(const vec3&,const vec3&,vec3*,vec3*,bool) const;
};
#include "implementation.inc"
template<class T> void emit(const T& x){std::fwrite(&x,sizeof(T),1,stdout);}
template<class T> void emit(const std::vector<T>& v){std::fwrite(v.data(),sizeof(T),v.size(),stdout);}
int main(){
    std::mt19937 gen(413);
    auto v=[&](){return (int(gen()%200001)-100000)*.0002f;};
    for(int i=0;i<2048;i++){
        Model m;
        const int size=3+gen()%96;
        const int triangles=1+gen()%128;
        for(int j=0;j<size*3;++j)m.vertices.push_back(v());
        for(int j=0;j<size*2;++j)m.tex_coords.push_back(i%5?v():0.f);
        for(int j=0;j<triangles*3;++j)m.faces.push_back(gen()%size);
        m.calcBoundingBox();
        emit(m.min_coords); emit(m.max_coords); emit(m.center_coords);
        if(i%2)m.CenterModel();
        m.calcBoundingSphere();
        emit(m.bounding_sphere_origin); emit(m.bounding_sphere_radius); emit(m.vertices);
        emit(StaticCalcAverageTriangleEdge(m.faces,m.vertices));
        emit(StaticCalcTexelDensity(m.vertices,m.tex_coords,m.faces));
        m.calcFaceNormals();emit(m.face_normals);
        m.calcNormals();emit(m.face_normals);emit(m.normals);
        m.calcTangents();emit(m.tangents);emit(m.bitangents);
        for(int k=0;k<16;k++){
            vec3 a(v(),v(),v()),b(v(),v(),v()),point(55.f),n(12.f);
            emit(m.lineCheck(a,b,&point,&n,k%2));emit(point);emit(n);
        }
        m.RemoveDegenerateTriangles();emit(m.faces);
        // The old unstable sort does not define a tie-break for coincident faces.
        // Compare the sequence of depth scores, with index stability tested in Rust.
        vec3 camera(v(),v(),v());
        m.SortTrianglesBackToFront(camera);
        for(size_t j=0;j<m.faces.size();j+=3){
            vec3 c;
            for(int k=0;k<3;k++) c[k]=(m.vertices[3*m.faces[j]+k]+m.vertices[3*m.faces[j+1]+k]+m.vertices[3*m.faces[j+2]+k])/3.f;
            emit(distance_squared(c,camera));
        }
    }
}
