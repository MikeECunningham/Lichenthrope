// Exercise the game's real BulletWorld entry points on the same C++
// SlideCollisionInfo vectors, tree nodes and triangle objects as Overdone.
#include <Physics/bulletworld.h>
#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <BulletCollision/CollisionShapes/btTriangleShape.h>
#include <BulletCollision/CollisionShapes/btScaledBvhTriangleMeshShape.h>
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstring>

#ifdef ORIGINAL
#include "fixture.inc"
#include "control.inc"
#else
#include <Objects/object.h>
#include "../abi/method.h"
// This isolated world borrows a DBVT. Only destroy its own members.
// contacts.py keeps this destructor local to the test object, separate
// from the game's scene shutdown code and its graphics/logging imports.
BulletWorld::~BulletWorld() = default;
LICH_SLOT(object, get_type, Object, &Object::GetType, lich_method::Field::word);
extern "C" bool lich_physics_bulletworld_rust_custom_material_combiner_callback(
    btManifoldPoint *, const btCollisionObjectWrapper *, int, int,
    const btCollisionObjectWrapper *, int, int);
static bool CustomMaterialCombinerCallback(btManifoldPoint &p, const btCollisionObjectWrapper *a,
       int i, int j, const btCollisionObjectWrapper *b, int k, int l) {
    return lich_physics_bulletworld_rust_custom_material_combiner_callback(&p,a,i,j,b,k,l);
}
#endif

static uint32_t seed = 1761852395;
static float sample() {
    seed = 1664525u * seed + 1013904223u;
    return (int(seed >> 10) - 2097152) / 65536.f;
}
static vec3 point() {
    float x=sample(), y=sample(), z=sample();
    return vec3(x,y,z);
}
static void word(float value) {
    uint32_t bits;
    std::memcpy(&bits,&value,sizeof(value));
    std::printf(" %08x",bits);
}
static void triple(const vec3 &value) {
    for (int i=0; i<3; ++i) word(value[i]);
    std::puts("");
}

int main() {
    auto *world = new BulletWorld;
    btDbvtBroadphase broadphase;
    btCollisionObject obj[2];
    const btVector3 r(1,2,3);
    // One indexed triangle, with padding after every vertex and face.
    int indices[] = {2,0,1,-1};
    float positions[] = {1,0,0,0, 0,1,0,0, 0,0,0,0};
    btTriangleIndexVertexArray source(1, indices, 16, 3, positions, 16);
    btBvhTriangleMeshShape mesh(&source, false);
    btScaledBvhTriangleMeshShape mirrored(&mesh,btVector3(-0.5f,1.5f,0.25f));
    for (int i=0; i<128; ++i) {
        const vec3 p=point();
        const btVector3 c(p.x(),p.y(),p.z());
        broadphase.m_sets[i % 2].insert(btDbvtVolume::FromCR(c,0.15f+float(i%8)*0.5f),nullptr);
    }
    for (int pass=0; pass<4096; ++pass) {
        const vec3 origin=point(), target=point();
        const vec3 scale=point()*0.03125f;
        const float radius=0.1f+std::abs(sample())*0.125f;
        SlideCollisionInfo info;
        // Some intersections have exactly equal, opposed or nearly coplanar faces.
        for(int i=0;i<(pass%83);++i) {
            SlideCollisionContact contact{vec3(0.f),vec3(0.f),vec3(0.f),-1,-1};
            contact.point=(pass%5==0)?origin:origin+point()*0.125f;
            contact.normal=(pass%3==0)?vec3(i%2==0?1.f:-1.f,0.f,0.f):normalize(point());
            info.contacts.push_back(contact);
        }
        std::printf("%d sphere",pass);
        triple(world->ApplySphereSlide(origin,radius,info));
        std::printf("%d scaled",pass);
        triple(world->ApplyScaledSphereSlide(origin,radius,scale,info));
        world->broadphase_interface_ = pass%13==0 ? nullptr : &broadphase;
        std::printf("%d ray %d %d\n",pass,world->RayMayHit(origin,target),world->RayMayHit(origin,origin));
        btTransform transform;
        transform.setIdentity();
        transform.getBasis().setEulerZYX(origin[0],origin[1],origin[2]);
        const btVector3 v(origin.x(),origin.y(),origin.z());
        const btVector3 w(target.x(),target.y(),target.z());
        btTriangleShape triangle(btVector3(0,0,0),v,w+r);
        obj[0].setFriction(sample());
        obj[1].setFriction(sample());
        obj[0].setRestitution(sample());
        obj[1].setRestitution(sample());
        const btCollisionObjectWrapper a(nullptr,&triangle,&obj[0],transform,0,0);
        const btCollisionObjectWrapper b(nullptr,&triangle,&obj[1],transform,0,0);
        btManifoldPoint contact;
        bool ok = CustomMaterialCombinerCallback(contact,&a,0,0,&b,0,0);
        std::printf("%d material %d",pass,ok);
        word(contact.m_combinedFriction);
        word(contact.m_combinedRestitution);
        for (int i=0;i<3;++i) word(contact.m_normalWorldOnB[i]);
        std::puts("");
        const btVector3 direction(target.x(),target.y(),target.z());
        contact.m_positionWorldOnB=v;
        contact.m_normalWorldOnB=direction;
        ContactSlideCallback plane;
        plane.single_sided=(pass%3)!=0;
        auto result=plane.addSingleResult(contact,&a,0,0,&b,0,pass);
        std::printf("%d point",pass);
        word(result);
        const auto &front=plane.collision_info.contacts.at(0);
        for(int i=0;i<3;++i) word(front.point[i]);
        triple(front.normal);

        btCollisionWorld::LocalShapeInfo tri{0,0};
        obj[1].setWorldTransform(transform);
        if (pass%2==0) obj[1].setCollisionShape(&mesh);
        else obj[1].setCollisionShape(&mirrored);
        SweptSlideCallback sweep;
        sweep.single_sided=(pass%5)!=0;
        sweep.start_pos=v;
        sweep.end_pos=r;
        sweep.m_closestHitFraction=0.875f;
        sweep.true_closest_hit_fraction=0.75f;
        float fraction=static_cast<float>(pass%101)*0.01f;
        btCollisionWorld::LocalConvexResult query(&obj[1],&tri,direction,v,fraction);
        result=sweep.addSingleResult(query,(pass%4)==1);
        std::printf("%d sweep",pass);
        word(result);
        word(sweep.m_closestHitFraction);
        word(sweep.true_closest_hit_fraction);
        const auto &row=sweep.collision_info.contacts.at(0);
        for(int i=0;i<3;++i) word(row.point[i]);
        triple(row.normal);

        SimpleRayResultCallback ray;
        SimpleRayTriResultCallback feature;
        tri.m_triangleIndex=pass-1;
        btCollisionWorld::LocalRayResult hit(&obj[1],&tri,direction,fraction);
        std::printf("%d rayResult",pass);
        word(ray.addSingleResult(hit,pass%2==0));
        word(feature.addSingleResult(hit,pass%2==1));
        for(int i=0;i<3;++i) word(ray.m_hit_normal[i]);
        std::printf(" %d",feature.m_tri);
        triple(feature.m_hit_normal);
    }
    // The test world borrows the stack-owned broadphase. No renderer,
    // scene, or engine shutdown path runs in this isolated driver.
    world->broadphase_interface_=nullptr;
    delete world;
}
