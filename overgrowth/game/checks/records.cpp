// Compare game record operations with the original member initializers.
// The C++ mirror and the Rust-managed vector must never share an allocation.
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <string>
#include <utility>
#include <vector>
using PeerID = uint8_t;
using PlayerID = uint32_t;
using ObjectID = int32_t;
using GLuint = unsigned;
using GLenum = unsigned;
using GLint = int;
using GLboolean = uint8_t;
constexpr GLenum GL_FLOAT=0x1406;
constexpr GLboolean GL_FALSE=0;
#include "reference.h"
#include <cstdlib>
#include <cstring>
#include <Scripting/angelscript/asarglist.h>
void* og_malloc(size_t n, uint8_t) { return std::malloc(n); }
void og_free(void* p) { std::free(p); }

extern "C" void *method(size_t);
using Unary = void (*)(void *);
using Binary = void (*)(void *, void *);
using Assign = void *(*)(void *, void *);
template<typename T>
static T op(size_t slot) { return reinterpret_cast<T>(method(slot)); }

static void check(const PlayerState& a, const PlayerState& b) {
    assert(a.player_id == b.player_id && a.peer_id == b.peer_id);
    assert(a.local_index == b.local_index && a.team == b.team);
    assert(a.screen == b.screen && a.connected == b.connected && a.is_bot == b.is_bot);
    assert(a.playername == b.playername && a.playername.c_str() != b.playername.c_str());
    assert(a.object_id == b.object_id && a.ping == b.ping);
    assert(a.controller_id == b.controller_id && a.camera_id == b.camera_id);
}

#include <map>
using Bindings = std::map<std::string, uint8_t>;
extern "C" {
void lich_bind_init(void*);
void lich_bind_free(Bindings*);
void lich_bind_reset(Bindings*);
void lich_bind_assign(Bindings*, const Bindings*);
void lich_bind_insert(Bindings*, const char*, uint8_t);
void lich_bind_each(const Bindings*, void*, void (*)(void*, const char*, uint8_t));
}

static void bindings() {
    alignas(Bindings) unsigned char raw[sizeof(Bindings)];
    lich_bind_init(raw);
    auto action = reinterpret_cast<Bindings*>(raw);
    Bindings native, copy;
    for (size_t i=0; i<1024; ++i) {
        auto key=std::to_string((i*37)%511);
        if(i%3) key.insert(0, "network_input_action_");
        native.emplace(key, uint8_t(i));
        lich_bind_insert(action, key.c_str(), uint8_t(i));
        if (i%31==0) {
            lich_bind_assign(&copy, action);
            assert(copy==native);
        }
    }
    lich_bind_insert(action,"0",234);
    assert(action->at("0")==0);
    assert(*action==native);
    lich_bind_assign(action,action);
    auto it=native.cbegin();
    lich_bind_each(action,&it,[](void* ctx, const char* key, uint8_t id){
        auto& row=*static_cast<Bindings::const_iterator*>(ctx);
        assert(row->first==key && row->second==id);
        ++row;
    });
    assert(it==native.cend());
    lich_bind_reset(action);
    assert(action->empty());
    lich_bind_assign(action,&native);
    native.clear();
    assert(!action->empty());
    lich_bind_assign(&copy,&native);
    assert(copy.empty());
    // The SDK must also be able to remove nodes built by Rust, and conversely.
    action->erase("0");
    action->emplace("move right", 255);
    lich_bind_free(action);
}
#include <set>
using Contacts = std::map<int,std::set<int>>;
extern "C" bool check_contacts(Contacts*,const uint32_t*,size_t,bool);
static void contact_map() {
    Contacts target = {{42, {1,2,3}}};
    const Contacts src = {{-2, {-1,5,9}}, {0, {}}, {73, {4,6}}};
    const uint32_t saved[] = {3, uint32_t(-2),3,uint32_t(-1),5,9,0,0,73,2,4,6};
    const size_t n = sizeof(saved)/sizeof(*saved);
    const Contacts keep = target;
    for(size_t i=0;i<n;++i) {
        assert(!check_contacts(&target,saved,i,true));
        assert(target==keep);
    }
    const uint32_t duplicate[] = {2, 0,0, 0,0};
    const uint32_t repeated[] = {1, 0,2, 0,0};
    assert(!check_contacts(&target,duplicate,5,true));
    assert(!check_contacts(&target,repeated,5,true));
    assert(target==keep);
    assert(check_contacts(&target,saved,n,true));
    assert(target==src && check_contacts(&target,saved,n,false));
    target.clear();
    for(int i=0;i<1024;++i) target[i]={-i, i};
    assert(check_contacts(&target,saved,n,true));
    assert(target==src);
}
extern "C" void editor_op(uint32_t, void*, void* = nullptr, uint64_t = 0);

static void same_entity(const EntityDescription& a, const EntityDescription& b) {
    assert(a.children.size()==b.children.size());
    assert(a.children.capacity()==b.children.capacity());
    assert(a.fields.size()==b.fields.size());
    assert(a.fields.capacity()==b.fields.capacity());
    for(size_t i=0;i<a.fields.size();++i) {
        auto &x=a.fields[i], &y=b.fields[i];
        assert(x.type==y.type && x.data==y.data && x.data.capacity()==y.data.capacity());
        if(!x.data.empty()) assert(x.data.data()!=y.data.data());
    }
    for(size_t i=0;i<a.children.size();++i)
        same_entity(a.children[i],b.children[i]);
}
static void edits() {
    using Entity=EntityDescription;
    Entity original;
    alignas(Entity) unsigned char storage[sizeof(Entity)], buffer[sizeof(Entity)];
    auto rust=reinterpret_cast<Entity*>(storage);
    auto saved=reinterpret_cast<Entity*>(buffer);
    editor_op(0, rust);
    for(int i=0;i<4096;++i) {
        Entity e;
        e.fields.resize((i*7)%9);
        for (auto& f:e.fields) {
            f.type=i+4;
            f.data.assign((i*51)%130,char(i));
        }
        e.children.resize(i%4);
        for(auto& child:e.children) child.fields=e.fields;
        original.children.push_back(e);
        editor_op(5,rust,&e);
        if(!e.fields.empty()) e.fields[0].data.clear();
        if(i%3==0) {
            original.children.push_back(original.children.back());
            editor_op(5,rust,&rust->children.back());
        }
        if(i%5==0 && original.children.size()>1) {
            original.children.erase(original.children.begin()+1);
            editor_op(8,rust,&rust->children[1]);
        }
        if(i%7==0) {
            auto count=(i*23)%17;
            original.children.resize(count);
            editor_op(6,rust,nullptr,count);
        }
        original.fields.resize(i%13);
        editor_op(7,rust,nullptr,i%13);
        Entity clone(original);
        editor_op(2,saved,rust);
        if(!rust->children.empty()) {
            rust->children.front().fields.clear();
            original.children.front().fields.clear();
        }
        same_entity(clone,*saved);
        same_entity(original,*rust);
        if(i%2==0) {
            original=clone;
            editor_op(3,rust,saved);
        } else {
            original=std::move(clone);
            editor_op(4,rust,saved);
        }
        editor_op(1,saved);
        editor_op(3,rust,rust);
        same_entity(original,*rust);
    }
    editor_op(1,rust);
}
int main() {
    edits();
    contact_map();
    bindings();
    alignas(PlayerState) unsigned char storage[sizeof(PlayerState)];
    auto a = reinterpret_cast<PlayerState*>(storage);
    op<Unary>(0)(a);
    check(*a, PlayerState());
    *a = PlayerState();
    op<Unary>(5)(a);
    using Players = std::vector<PlayerState>;
    alignas(Players) unsigned char rows[sizeof(Players)];
    auto roster = new (rows) Players();
    for (unsigned i = 0; i < 512; ++i) {
        PlayerState src;
        src.player_id = 700 + i;
        src.peer_id = i % 7;
        src.screen = 1 + i % 4;
        src.team = 1 + i % 6;
        src.local_index = i % 4;
        src.object_id = 3300 + i;
        src.ping = 1200 - i;
        src.connected = i % 2;
        src.is_bot = i % 3 == 0;
        src.camera_id = 120 - i;
        src.controller_id = i;
        src.playername = std::string(i % 89, 'q') + std::to_string(i);
        auto original = src;
        op<Binary>(1)(a,&src);
        check(*a,src);
        op<Binary>(7)(roster,a);
        check(roster->back(),*a);
        op<Unary>(5)(a);
        op<Binary>(2)(a,&src);
        check(*a,original);
        assert(src.playername.empty());
        src.playername = std::string((i * 7) % 113, 'e');
        assert(op<Assign>(3)(a,&src)==a);
        check(*a,src);
        assert(op<Assign>(4)(a,&original)==a);
        assert(original.playername.empty());
        check(*a,roster->back());
        op<Unary>(5)(a);
        op<Unary>(8)(roster);
        check(roster->back(),PlayerState());
    }
    for (unsigned i=0; i<512; ++i)
        assert((*roster)[2*i].playername==std::string(i%89,'q')+std::to_string(i));
    op<Unary>(6)(roster);

    alignas(VertexLayout) unsigned char gl[sizeof(VertexLayout)];
    auto layout = new (gl) VertexLayout();
    for (unsigned i=0; i<512; ++i) {
        alignas(VertexLayout::Attrib) unsigned char att[sizeof(VertexLayout::Attrib)];
        auto attribute = reinterpret_cast<VertexLayout::Attrib*>(att);
        op<Unary>(9)(attribute);
        assert(attribute->name.empty() && !attribute->offset && !attribute->normalized);
        attribute->name = std::string(i % 83,'a');
        attribute->offset = i;
        op<Binary>(11)(&layout->attribs,attribute);
        attribute->~Attrib();
        alignas(VertexLayout::Vao) unsigned char buf[sizeof(VertexLayout::Vao)];
        auto vao = reinterpret_cast<VertexLayout::Vao*>(buf);
        op<Unary>(10)(vao);
        assert(!vao->vao && vao->locations.empty() && !vao->enabled);
        vao->vao = i;
        vao->locations.assign(i % 67, i);
        vao->enabled = i * 5;
        op<Binary>(12)(&layout->vaos,vao);
        vao->~Vao();
        layout->divisors.push_back(i);
        layout->program_vao.emplace_back(i, i);
    }
    assert(layout->Count()==512);
    for (unsigned i=0; i<512; ++i) {
        assert(layout->attribs[i].name==std::string(i%83,'a') && layout->attribs[i].offset==i);
        const auto& v = layout->vaos[i];
        assert(v.vao==i && v.enabled==i*5 && v.locations==std::vector<int>(i%67,i));
    }
    op<Unary>(13)(layout);
    alignas(ASArglist) unsigned char buffer[sizeof(ASArglist)];
    auto args = reinterpret_cast<ASArglist*>(buffer);
    op<Unary>(14)(args);
    std::string name(117, 'f');
    for (unsigned cycle = 0; cycle < 3; ++cycle) {
        ASArglist native;
        void* first = nullptr;
        for (unsigned i = 0; i < 150; ++i) {
            int n = -int(i);
            bool flag = i % 2;
            float value = i * .75f;
            op<Binary>(17)(args,&n); native.Add(n);
            op<Binary>(18)(args,&i); native.Add(i);
            op<Binary>(19)(args,&flag); native.Add(flag);
            op<Binary>(20)(args,&value); native.Add(value);
            op<Binary>(21)(args,&name); native.AddObject(&name);
            op<Binary>(22)(args,&name); native.AddAddress(&name);
            op<Binary>(23)(args,&name); native.AddString(&name);
            if (i == 0) {
                args->args[0].strData = name;
                args->args[0].jsonData.getRoot()["n"] = 79;
                first = args->args[0].data;
            }
            assert(first==args->args[0].data);
        }
        assert(op<unsigned (*)(void*)>(24)(args) == native.size());
        assert(args->args[0].strData==name);
        assert(args->args[0].jsonData.getRoot()["n"].asInt()==79);
        for (unsigned i = 0; i < native.size(); ++i) {
            const auto& x = native[i];
            const auto& y = *op<ASArg* (*)(void*, int)>(25)(args,i);
            assert(x.type==y.type && &y==&(*args)[i]);
            if (i%7 < 4) assert(std::memcmp(x.data,y.data,i%7==2?1:4)==0);
            else assert(x.data==y.data);
        }
        // Alternate ownership of cleanup with the unmodified SDK.
        if (cycle==0) args->clear();
        else if (cycle==1) op<Unary>(15)(args);
    }
    op<Unary>(16)(args);
    std::puts("Matched 4096 map edits, input bindings, player, vertex and script records across growth and copies.");
}
