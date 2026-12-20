// The reference path constructs Bullet shapes through the SDK. The direct
// path goes through the Rust calls used by the engine. Include live borrowed
// subobjects and destructors, not just shape tags.
#include <btBulletDynamicsCommon.h>
#include <BulletCollision/CollisionShapes/btTriangleShape.h>
#include <BulletCollision/CollisionShapes/btShapeHull.h>
#include <BulletCollision/Gimpact/btGImpactShape.h>
#include <cassert>
#include <memory>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <random>

extern "C" void create_shapes(btVector3*, float*, btStridingMeshInterface*, btTriangleShape*, btCollisionShape**);
extern "C" btShapeHull* sample_shape(btConvexShape*, const btVector3**, const unsigned**);
extern "C" void drop_sample(btShapeHull*);
extern "C" void mix_rotation(btQuaternion*, const btQuaternion*, const btQuaternion*, float);

static_assert(sizeof(btBoxShape)==80 && sizeof(btMultiSphereShape)==168);
static_assert(sizeof(btSphereShape)==72 && sizeof(btStaticPlaneShape)==104);
static_assert(sizeof(btCompoundShape)==128 && sizeof(btConvexHullShape)==152);
static_assert(sizeof(btConvexTriangleMeshShape)==128 && sizeof(btBvhTriangleMeshShape)==104);
static_assert(sizeof(btScaledBvhTriangleMeshShape)==56 && sizeof(btShapeHull)==80);

static void compare_shape(btCollisionShape* a, btCollisionShape* b) {
    assert(a->getShapeType()==b->getShapeType());
    assert(a->getMargin()==b->getMargin());
    assert(a->getLocalScaling()==b->getLocalScaling());
    btVector3 la, lb, ha, hb;
    for (int i=0; i<=23; ++i) {
        btTransform x(btQuaternion(btVector3(3,-1,6).normalized(), i*.319f), btVector3(3,4.f-i,i*.5f-5));
        a->getAabb(x,la,ha);
        b->getAabb(x,lb,hb);
        assert(std::memcmp(&la,&lb,12)==0 && std::memcmp(&ha,&hb,12)==0);
    }
}

static_assert(sizeof(btDefaultMotionState)==208 && sizeof(btTriangleIndexVertexArray)==104);
static_assert(sizeof(btGImpactMeshShape)==224 && sizeof(btGImpactMeshShapePart)==280);
extern "C" btMotionState* make_motion(btTransform*);
extern "C" btGImpactMeshShape* make_dynamic(int*, btVector3*, btTriangleIndexVertexArray**);
extern "C" void refit(btGImpactMeshShape*);

static void check_mesh(btTriangleIndexVertexArray& mesh, int* cells, btVector3* pts) {
    btGImpactMeshShape expected(&mesh);
    expected.updateBound();
    btTriangleIndexVertexArray* interface = nullptr;
    auto* actual = make_dynamic(cells,pts,&interface);
    assert(actual->getMeshInterface()==interface);
    assert(actual->getMeshPartCount()==expected.getMeshPartCount());
    for (int i=0;i<7;++i) {
        compare_shape(actual,&expected);
        compare_shape(actual->getMeshPart(0),expected.getMeshPart(0));
        pts[1].setY(3.f+float(i));
        for (auto* p : {actual,&expected}) {
            p->setLocalScaling(btVector3(.5f+i*.33f, .97f, .8f));
            p->setMargin(.0125f*i);
            p->postUpdate();
        }
        expected.updateBound();
        refit(actual);
        refit(actual);
    }
    delete actual;
    delete interface;
}

static void same_transform(const btTransform& a, const btTransform& b) {
    for (int i=0;i<3;++i) assert(std::memcmp(&a.getBasis()[i],&b.getBasis()[i],12)==0);
    assert(std::memcmp(&a.getOrigin(),&b.getOrigin(),12)==0);
}
static void check_motion() {
    btVector3 axis=btVector3(.5f,1,3).normalized();
    btTransform start(btQuaternion(axis,.3f),btVector3(7,8,1));
    std::unique_ptr<btMotionState> holder(make_motion(&start));
    auto* actual=dynamic_cast<btDefaultMotionState*>(holder.get());
    assert(actual && !actual->m_userPointer);
    btDefaultMotionState reference(start);
    same_transform(actual->m_startWorldTrans,start);
    for (int i=0;i<256;i++) {
        btTransform a,b;
        holder->getWorldTransform(a);
        reference.getWorldTransform(b);
        same_transform(a,b);
        auto transform=btTransform(btQuaternion(axis,i*.03125f),btVector3(.31f*i,.012f*i,5));
        reference.m_centerOfMassOffset=actual->m_centerOfMassOffset=transform.inverse();
        holder->setWorldTransform(transform);
        reference.setWorldTransform(transform);
        same_transform(actual->m_graphicsWorldTrans,reference.m_graphicsWorldTrans);
        actual->m_graphicsWorldTrans=reference.m_graphicsWorldTrans=start;
    }
}

void check_shapes() {
    btVector3 pts[] = {{1,2,3},{-3,-3,2},{4,-1,.5f},{0,0,-4}};
    float radii[] = {.5f,.27f,.31f,.15f};
    int cells[] = {0,1,2,2,3,0,1,0,3,3,2,1};
    btTriangleIndexVertexArray mesh(4,cells,3*sizeof(int),4,&pts[0][0],sizeof(btVector3));
    btTriangleShape tri(pts[0],pts[1],pts[2]);
    btBoxShape box(pts[0]);
    btMultiSphereShape multi(pts,radii,4);
    btSphereShape ball(.7f);
    btStaticPlaneShape ground(pts[0],-.2f);
    btCompoundShape compound;
    btConvexHullShape hull;
    for (auto& v : pts) hull.addPoint(v);
    btConvexTriangleMeshShape convex(&mesh);
    btBvhTriangleMeshShape bvh(&mesh,true);
    btScaledBvhTriangleMeshShape scaled(&bvh,pts[0]);
    btCollisionShape* reference[] = {&box,&multi,&ball,&ground,&compound,&hull,&convex,&bvh,&scaled};
    btCollisionShape* shapes[9] = {};
    create_shapes(pts,radii,&mesh,&tri,shapes);
    for (int i=0;i<9;++i) compare_shape(shapes[i],reference[i]);
    btShapeHull expected(&hull);
    assert(expected.buildHull(.04f));
    const btVector3* vertices;
    const unsigned* indices;
    auto* sample = sample_shape(static_cast<btConvexShape*>(shapes[5]),&vertices,&indices);
    assert(vertices==sample->getVertexPointer() && indices==sample->getIndexPointer());
    assert(sample->numVertices()==expected.numVertices() && sample->numIndices()==expected.numIndices());
    for (int i=0;i<sample->numVertices();++i)
        assert(std::memcmp(vertices+i,expected.getVertexPointer()+i,12)==0);
    assert(std::memcmp(indices,expected.getIndexPointer(),4*sample->numIndices())==0);
    drop_sample(sample);
    drop_sample(nullptr);
    for (int i=8;i>=0;--i) delete shapes[i];

    check_mesh(mesh,cells,pts);
    check_motion();
    std::puts("Matched moving mesh refits and 256 center-of-mass offset changes");

    // The game uses the pinned portable transcendental functions. The stock
    // SDK uses host sinf and acosf, so compare interpolation to a tight error
    // bound. Identical, opposite and degenerate inputs must match bit-for-bit.
    std::mt19937 rng(163);
    auto value = [&](){return float(int(rng()%2001)-1000)/1000.f;};
    float largest=0.f;
    for (int i=0;i<65536;++i) {
        btQuaternion a(value(),value(),value(),value()), b(value(),value(),value(),value()), result;
        if (i%11==0) b=a;
        if (i%11==1) b=-a;
        if (i%11==2) b=btQuaternion(0,0,0,0);
        float t = .5f+value();
        mix_rotation(&result,&a,&b,t);
        auto reference = a.slerp(b,t);
        for (int n=0;n<4;++n) {
            assert(std::isfinite(result[n]));
            largest = std::max(largest,std::abs(result[n]-reference[n]));
        }
        if (i%11<=2) assert(std::memcmp(&result,&reference,16)==0);
    }
    std::printf("Matched 9 shapes and hull geometry. Largest quaternion difference %.9g\n",largest);
    assert(largest<=0.000002f);
}
