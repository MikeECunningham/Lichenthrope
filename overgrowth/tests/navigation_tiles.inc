// Compare the mutable Rust tile store with the upstream library linked to
// the same executable. Includes allocation order, reuse, cross-tile links,
// free-list contents and the bytes serialized to a game checkpoint.
extern "C" {
void *lich_tiles_new();
void lich_tiles_free(void*);
dtStatus lich_tiles_init(void*,const dtNavMeshParams*);
const dtNavMeshParams *lich_tiles_params(const void*);
int lich_tiles_capacity(const void*);
const dtMeshTile *lich_tiles_get(const void*,int);
dtTileRef lich_tiles_ref(const void*,const dtMeshTile*);
dtTileRef lich_tiles_at(const void*,int,int,int);
dtStatus lich_tiles_add(void*,unsigned char*,int,int,dtTileRef,dtTileRef*);
dtStatus lich_tiles_remove(void*,dtTileRef,unsigned char**,int*);
}

static void compare_tiles(const dtNavMesh& original,void* copy,int step) {
    require(lich_tiles_capacity(copy)==original.getMaxTiles(),"tile count",step);
    for(int i=0;i<original.getMaxTiles();++i){
        const auto* expected=original.getTile(i);
        const auto* actual=lich_tiles_get(copy,i);
        require(actual && bool(actual->header)==bool(expected->header) &&
            expected->salt==actual->salt && expected->flags==actual->flags &&
            expected->linksFreeList==actual->linksFreeList,"tile state",step);
        if(!expected->header) continue;
        const auto& h=*expected->header;
        require(original.getTileRef(expected)==lich_tiles_ref(copy,actual) &&
            original.getTileRefAt(h.x,h.y,h.layer)==lich_tiles_at(copy,h.x,h.y,h.layer),"tile refs",step);
        require(expected->dataSize==actual->dataSize,"tile size",step);
        if(std::memcmp(expected->data,actual->data,expected->dataSize)){
            for(int j=0;j<expected->dataSize;++j) if(expected->data[j]!=actual->data[j]){
                std::fprintf(stderr,"tile %d at %d %d %d byte %d expected %d got %d\n",
                    i,h.x,h.y,h.layer,j,expected->data[j],actual->data[j]);
                break;
            }
            require(false,"tile payload",step);
        }
    }
}

void storage() {
    dtNavMesh mesh;
    dtNavMeshParams p{};
    p.maxTiles=23;p.maxPolys=768;p.tileWidth=8;p.tileHeight=8;
    void *heap=lich_tiles_new();
    require(heap && dtStatusSucceed(mesh.init(&p)) && dtStatusSucceed(lich_tiles_init(heap,&p)),"mesh pair");
    require(!std::memcmp(&p,lich_tiles_params(heap),sizeof(p)),"params");
    unsigned seed=0xc102031u;
    auto draw=[&](unsigned n){
        seed=1664525*seed+1013904223;
        return (seed>>8)%n;
    };
    struct Source {int x,z,layer;dtTileRef previous;std::vector<unsigned char> bytes;};
    std::vector<Source> choices;
    for(int x=-2;x<=2;++x) for(int z=-2;z<=2;++z) for(int l=0;l<=1;++l){
        choices.push_back({x,z,l,0,{}});
        tile(mesh,x,z,draw(2)?8:16,draw(2)?8:16,draw(2)!=0,l,&choices.back().bytes);
    }
    int inserted=0,removed=0,restored=0,failed=0;
    for(int n=0;n<1400;++n){
        auto& value=choices[draw(choices.size())];
        const auto ref=mesh.getTileRefAt(value.x,value.z,value.layer);
        if(ref && draw(5)) {
            unsigned char *a=nullptr,*b=nullptr;
            int m=0,k=0;
            auto expected=mesh.removeTile(ref,&a,&m);
            auto actual=lich_tiles_remove(heap,ref,&b,&k);
            require(expected==actual && dtStatusSucceed(actual) && m==k &&
                (m==0 ? (!a&&!b) : (a&&b&&!std::memcmp(a,b,m))),"remove",n);
            dtFree(a);dtFree(b);
            require(dtStatusFailed(lich_tiles_remove(heap,ref,nullptr,nullptr)),"stale removal",n);
            value.previous=ref;
            ++removed;
        } else {
            const auto bytes=value.bytes.size();
            auto alloc=[&](){
                auto* block=static_cast<unsigned char*>(dtAlloc(bytes,DT_ALLOC_PERM));
                std::memcpy(block,value.bytes.data(),bytes);
                return block;
            };
            auto *a=alloc(),*b=alloc();
            const int flags=draw(2)?DT_TILE_FREE_DATA:0;
            const dtTileRef last=draw(2)?value.previous:0;
            dtTileRef u=0,v=0;
            auto expected=mesh.addTile(a,bytes,flags,last,&u);
            auto actual=lich_tiles_add(heap,b,bytes,flags,last,&v);
            require(expected==actual && u==v,"adding",n);
            if(dtStatusFailed(expected)){
                dtFree(a);dtFree(b);++failed;
            } else {
                restored+=last!=0;
                ++inserted;
            }
        }
        compare_tiles(mesh,heap,n);
    }
    for(const auto& value:choices){
        auto ref=mesh.getTileRefAt(value.x,value.z,value.layer);
        if(!ref) continue;
        unsigned char *a=nullptr,*b=nullptr;
        mesh.removeTile(ref,&a,nullptr);
        lich_tiles_remove(heap,ref,&b,nullptr);
        dtFree(a);dtFree(b);
    }
    compare_tiles(mesh,heap,1400);
    auto& sample=choices.front().bytes;
    require(dtStatusFailed(lich_tiles_add(heap,sample.data(),sample.size()-1,0,0,nullptr)),"truncated");
    compare_tiles(mesh,heap,1401);
    lich_tiles_free(heap);
    require(inserted && removed && restored && failed,"slot and reference coverage");
    std::printf("%d inserts, %d removals, %d reference restores, %d refused tiles matched byte for byte\n",
        inserted,removed,restored,failed);
}

// Real map tiles carry the detailed surface, not just a flat polygon fan.
// Mix triangles and quads, extra vertices, long tied runs, non-square cells,
// and incoming / outgoing / completely out-of-range jump connections.
static void detailed(){
    for(int n=1;n<=112;++n){
        dtNavMeshCreateParams p{};
        p.nvp=6;p.cs=.17f;p.ch=.025f;
        p.tileX=n-60;p.tileY=n+14;p.tileLayer=n%5;p.userId=4825+n;
        p.bmin[0]=-16;p.bmin[1]=-2;p.bmin[2]=-3;
        p.bmax[0]=15;p.bmax[1]=6;p.bmax[2]=19;
        p.walkableHeight=2;p.walkableClimb=.4f;p.walkableRadius=.1f;
        std::vector<unsigned short> vertices,polys,flags;
        std::vector<unsigned char> areas,faces;
        std::vector<unsigned> detail;
        std::vector<float> points;
        for(int i=0;i<n;++i) {
            int x=2*(i%11),z=3*(i/11),y=(i*17)%22;
            int side=i%2==0 ? 4:3;
            unsigned first=vertices.size()/3;
            detail.push_back(points.size()/3); detail.push_back(side+1);
            detail.push_back(faces.size()/4); detail.push_back(side);
            for(int j=0;j<side;++j){
                polys.push_back(first+j);
                int coords[]={x+(j>=2?2:0),y+(j==2),z+((j==1||j==2)?3:0)};
                for(int k=0;k<3;++k){
                    vertices.push_back(coords[k]);
                    points.push_back(p.bmin[k]+(k==1?p.ch:p.cs)*coords[k]);
                }
                faces.push_back(j);faces.push_back((j+1)%side);
                faces.push_back(side);faces.push_back(1);
            }
            points.push_back(p.bmin[0]+p.cs*(x+1));
            points.push_back(p.bmin[1]+p.ch*(y+2));
            points.push_back(p.bmin[2]+p.cs*(z+1));
            for(int j=side;j<p.nvp*2;++j)polys.push_back(0xffff);
            flags.push_back((i%3)+1);areas.push_back((i*5)%64);
        }
        p.verts=vertices.data();p.vertCount=vertices.size()/3;
        p.polys=polys.data();p.polyCount=n;
        p.polyAreas=areas.data();p.polyFlags=flags.data();
        p.detailMeshes=detail.data();p.detailVerts=points.data();
        p.detailVertsCount=points.size()/3;
        p.detailTris=faces.data();p.detailTriCount=faces.size()/4;
        float ends[12][6]{};
        float radii[12]{};
        unsigned short enabled[12]{};
        unsigned char area[12]{},both[12]{};
        unsigned ids[12]{};
        for(int j=0;j<12;++j){
            ends[j][0]=j==11?17.f:-15.f; ends[j][1]=j==10?6.f:-2.f;
            ends[j][2]=1;ends[j][3]=(j%3-1)*25.f;
            ends[j][4]=-1.75f;ends[j][5]=(j/3-1)*22.f;
            radii[j]=.25f;enabled[j]=1;area[j]=17;
            both[j]=j%2;ids[j]=100+j;
        }
        p.offMeshConCount=n%13;p.offMeshConVerts=ends[0];
        p.offMeshConRad=radii;p.offMeshConFlags=enabled;
        p.offMeshConAreas=area;p.offMeshConDir=both;p.offMeshConUserID=ids;
        for(bool bv:{false,true}){
            p.buildBvTree=bv;
            unsigned char* data=nullptr;int size=0;
            require(dtCreateNavMeshData(&p,&data,&size),"detail tile",n);
            compare_data(p,data,size);
            dtFree(data);
        }
    }
}
