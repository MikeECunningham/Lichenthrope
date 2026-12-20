// Compare the Rust edge map's virtual serializer with the SDK's inline
// version, including token allocation sequence and chunk payloads.
#include <btBulletDynamicsCommon.h>
#include <BulletSoftBody/btSoftBody.h>
#include <LinearMath/btSerializer.h>
#include <array>
#include <cassert>
#include <cstdio>
#include <cstring>
#include <map>
#include <string>
#include <vector>
using Bytes=std::vector<unsigned char>;
struct Capture : btSerializer {
    btChunk scratch{};
    std::vector<Bytes> payloads;
    std::vector<std::string> names;
    std::map<void*,void*> pointers;
    const unsigned char* getBufferPointer() const override {return nullptr;}
    int getCurrentBufferSize() const override {return 0;}
    btChunk* allocate(size_t size,int count) override {
        payloads.emplace_back(size*count);
        scratch.m_oldPtr=payloads.back().data();
        return &scratch;
    }
    void finalizeChunk(btChunk* p,const char* name,int code,void* old) override {
        assert(p==&scratch && code==BT_ARRAY_CODE && pointers.count(old));
        names.emplace_back(name);
    }
    void* findPointer(void* old) override {return pointers.at(old);}
    void* getUniquePointer(void* old) override {
        return pointers.emplace(old,reinterpret_cast<void*>(pointers.size()+1)).first->second;
    }
    void startSerialization() override {}
    void finishSerialization() override {}
    const char* findNameForPointer(const void*) const override {return nullptr;}
    void registerNameForPointer(const void*,const char*) override {}
    void serializeName(const char*) override {}
    int getSerializationFlags() const override {return 0;}
    void setSerializationFlags(int) override {}
    int getNumChunks() const override {return int(payloads.size());}
    const btChunk* getChunk(int) const override {return nullptr;}
};
extern "C" btTriangleInfoMap* edge_map();
extern "C" void destroy(void*);
extern "C" void soft_config(void*,void*,bool);

static_assert(sizeof(btTriangleInfoMapData)==72 && sizeof(btTriangleInfoMap)==160);
static_assert(sizeof(btSoftBodyWorldInfo)==128 && sizeof(btSparseSdf<3>::Cell)==296);

static void check_map(int count) {
    auto* actual=edge_map();
    btTriangleInfoMap expected;
    assert(actual->m_maxEdgeAngleThreshold==expected.m_maxEdgeAngleThreshold);
    for (int i=0;i<count;++i) {
        btTriangleInfo v;
        v.m_flags=i*27;
        v.m_edgeV1V2Angle=float(i)/57.f;
        for (auto* p:{actual,&expected}) p->insert(btHashInt(i*313),v);
    }
    assert(actual->calculateSerializeBufferSize()==sizeof(btTriangleInfoMapData));
    btTriangleInfoMapData a{},b{};
    Capture x,y;
    auto* result=actual->serialize(&a,&x);
    auto* reference=expected.btTriangleInfoMap::serialize(&b,&y);
    assert(std::strcmp(result,reference)==0);
    assert(!std::memcmp(&a,&b,sizeof(a)));
    assert(x.names==y.names && x.payloads==y.payloads);
    destroy(actual);
}

void check_surfaces() {
    for (int i : {0,1,3,128,1025}) check_map(i);
    alignas(btSoftBodyWorldInfo) unsigned char storage[sizeof(btSoftBodyWorldInfo)]{};
    auto& world=*reinterpret_cast<btSoftBodyWorldInfo*>(storage);
    auto& grid=world.m_sparsesdf;
    soft_config(&world,&grid,true);
    btSoftBodyWorldInfo expected;
    assert(world.air_density==expected.air_density && world.m_gravity==expected.m_gravity);
    assert(world.m_maxDisplacement==expected.m_maxDisplacement);
    for (int i=0;i<2;++i) {
        assert(grid.cells.size()==2383 && grid.voxelsz==.25f && grid.m_defaultVoxelsz==.25f);
        assert(grid.ncells==0 && grid.nqueries==1 && grid.nprobes==1 && grid.m_clampCells==262144);
        for (int j=0;j<grid.cells.size();++j) assert(!grid.cells[j]);
        for (int j=0;j<5;++j) {
            auto* cell=new btSparseSdf<3>::Cell{};
            cell->next=grid.cells[197];
            grid.cells[197]=cell;
        }
        soft_config(&world,&grid,false);
    }
    world.~btSoftBodyWorldInfo();
    std::puts("Matched 5 serialized edge maps and sparse grid resets");
}
