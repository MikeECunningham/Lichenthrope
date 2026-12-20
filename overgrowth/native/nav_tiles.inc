// Detour owns its tile storage. Rust validates the source before allocation,
// then calls back in stream order to preserve link order and salt values.
#include <vector>
static_assert(sizeof(dtNavMeshParams)==28 && sizeof(dtTileRef)==4 && sizeof(dtMeshHeader)==100 &&
              DT_NAVMESH_VERSION==7 && sizeof(dtPoly)==32 && sizeof(dtLink)==12 &&
              sizeof(dtPolyDetail)==12 && sizeof(dtBVNode)==16 && sizeof(dtOffMeshConnection)==36,
              "Review nav_tiles.rs against the new Detour tile layout");
struct LichTileGrid {int width,height,tiles,polys;};
extern "C" {
dtNavMesh* lich_tiles_read(const char*,size_t,dtNavMesh*(*)(const char*),
                          bool(*)(dtNavMesh*,unsigned,const unsigned char*,int),void(*)(dtNavMesh*));
bool lich_tiles_write(const dtNavMesh*,const dtNavMeshParams*,int,
    const unsigned char*(*)(const dtNavMesh*,int,unsigned*,int*),FILE*,bool(*)(FILE*,const unsigned char*,size_t));
LichTileGrid lich_tile_grid(const float*,const float*,float,float);
void lich_tile_bounds(const float*,const float*,float,int,int,float*,float*);
void lich_tile_pos(const float*,const float*,float,int*,int*);
}
bool TileMesh::saveAll(const char* path, const dtNavMesh* mesh) {
    if (!mesh) return false;
    FILE *fp=my_fopen(path,"wb");
    if (!fp) return false;
    auto get=[](const dtNavMesh* m,int i,unsigned* id,int* size)->const unsigned char*{
        const auto* tile=m->getTile(i);
        if (!tile || !tile->header || !tile->dataSize) return nullptr;
        *id=m->getTileRef(tile);
        *size=tile->dataSize;
        return tile->data;
    };
    auto put=[](FILE* out,const unsigned char* data,size_t n){return fwrite(data,1,n,out)==n;};
    bool ok=lich_tiles_write(mesh,mesh->getParams(),mesh->getMaxTiles(),get,fp,put);
    return fclose(fp)==0 && ok;
}

dtNavMesh* TileMesh::loadAllMem(const char* bytes,size_t length) {
    auto init=[](const char* p)->dtNavMesh*{
        dtNavMeshParams params;
        memcpy(&params,p,sizeof(params));
        auto* mesh=dtAllocNavMesh();
        if (mesh && dtStatusFailed(mesh->init(&params))) {dtFreeNavMesh(mesh);return nullptr;}
        return mesh;
    };
    auto add=[](dtNavMesh* mesh,unsigned id,const unsigned char* payload,int n){
        auto* data=static_cast<unsigned char*>(dtAlloc(n,DT_ALLOC_PERM));
        if (!data) return false;
        memcpy(data,payload,n);
        if (dtStatusFailed(mesh->addTile(data,n,DT_TILE_FREE_DATA,id,nullptr))) {
            dtFree(data);
            return false;
        }
        return true;
    };
    return lich_tiles_read(bytes,length,init,add,dtFreeNavMesh);
}

dtNavMesh* TileMesh::loadAll(const char* path) {
    FILE *fp=my_fopen(path,"rb");
    if (!fp) return nullptr;
    if (fseek(fp,0,SEEK_END)) {fclose(fp);return nullptr;}
    long len=ftell(fp);
    if (len<=0 || fseek(fp,0,SEEK_SET)) {fclose(fp);return nullptr;}
    std::vector<char> data(len);
    auto count=fread(data.data(),1,data.size(),fp);
    fclose(fp);
    return count==data.size()?loadAllMem(data.data(),data.size()):nullptr;
}
