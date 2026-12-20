"""Keep the engine's Recast class storage and file access."""
from hashlib import sha256

SOURCE = "Source/AI/mesh_loader_obj.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "09e7c5ec2aaec4c247555d2b11cde878649b32d7e693d2b3b4ab881ddda09a2f":
        raise ValueError("Reconcile {} with nav_input.rs".format(SOURCE))
    return source[:source.index("void rcMeshLoaderObj::addVertex")] + """
#include <memory>
#include <vector>
extern "C" bool lich_nav_geometry(const char*,size_t,float,void*,
    void(*)(void*,const float*,int,const int*,const float*,int));
bool rcMeshLoaderObj::load(const string& filename) {
    std::unique_ptr<FILE,int(*)(FILE*)> file(my_fopen(filename.c_str(),"rb"),fclose);
    if (!file || fseek(file.get(),0,SEEK_END)) return false;
    const auto size=ftell(file.get());
    if (size<=0 || fseek(file.get(),0,SEEK_SET)) return false;
    std::vector<char> data(size);
    if (fread(data.data(),data.size(),1,file.get())!=1) return false;
    auto store=[](void *ptr, const float *v,int nv,const int *t,const float *n,int nt){
        auto& dest=*static_cast<rcMeshLoaderObj*>(ptr);
        delete[] dest.m_verts;
        delete[] dest.m_tris;
        delete[] dest.m_normals;
        dest.m_verts=new float[3*nv];
        dest.m_tris=new int[3*nt];
        dest.m_normals=new float[3*nt];
        if (nv) memcpy(dest.m_verts, v, 3*nv*sizeof(float));
        if (nt) {
            memcpy(dest.m_tris, t, 3*nt*sizeof(int));
            memcpy(dest.m_normals, n, 3*nt*sizeof(float));
        }
        dest.m_vertCount=nv;
        dest.m_triCount=nt;
    };
    if (!lich_nav_geometry(data.data(),data.size(),m_scale,this,store)) return false;
    m_filename=filename;
    return true;
}
""" + source[source.index("static float navCoordinate"):]
