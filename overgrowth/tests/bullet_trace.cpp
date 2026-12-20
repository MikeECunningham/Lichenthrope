// Reference driver, compiled once and linked against each backend by physics.py with identical CMake flags.
// Record explicit values, never object addresses, allocator bytes or padding.
#include <btBulletDynamicsCommon.h>
#include <cstring>
#include <BulletCollision/CollisionShapes/btOptimizedBvh.h>
#include <BulletCollision/CollisionDispatch/btCompoundCompoundCollisionAlgorithm.h>
#include <BulletDynamics/ConstraintSolver/btBatchedConstraints.h>
#include <BulletCollision/CollisionShapes/btConvexPolyhedron.h>
#include <BulletCollision/NarrowPhaseCollision/btContinuousConvexCollision.h>
#include <BulletCollision/CollisionDispatch/btCollisionDispatcherMt.h>
#include <BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h>
#include <BulletDynamics/Dynamics/btActionInterface.h>
#include <LinearMath/btThreads.h>
#include <BulletCollision/NarrowPhaseCollision/btGjkPairDetector.h>
#include <BulletCollision/NarrowPhaseCollision/btGjkEpaPenetrationDepthSolver.h>
#include <BulletCollision/NarrowPhaseCollision/btPointCollector.h>
#include <BulletCollision/CollisionShapes/btConvex2dShape.h>
#include <BulletCollision/CollisionShapes/btShapeHull.h>
#include <BulletCollision/Gimpact/btGImpactCollisionAlgorithm.h>
#include <LinearMath/btPoolAllocator.h>
#include <BulletCollision/CollisionDispatch/btEmptyCollisionAlgorithm.h>
#include <LinearMath/btQuickprof.h>
#include <typeinfo>
#include <cfenv>
#if defined(__SSE__)
#include <xmmintrin.h>
#endif
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <memory>
#include <vector>

static void value(float x) {
    if (!std::isfinite(x)) std::abort();
    if (std::fwrite(&x, sizeof(x), 1, stdout) != 1) std::abort();
}
static void vector3(const btVector3& v) {
    value(v.x()); value(v.y()); value(v.z());
}
static void transform(const btTransform& t) {
    vector3(t.getOrigin());
    for (int i = 0; i < 3; ++i) vector3(t.getBasis()[i]);
}
static void before(btDynamicsWorld*, btScalar dt) { value(-23); value(dt); }
static void after(btDynamicsWorld*, btScalar dt) { value(-29); value(dt); }
// Include coincident centres, shallow contacts, large world offsets,
// two-dimensional pairs, and a variety of smooth and faceted shapes.
static void pairs() {
    // Check both dispatch tables without recording any process addresses.
    btDefaultCollisionConfiguration cfg;
    std::vector<btCollisionAlgorithmCreateFunc*> factories;
    for (int a=0;a<MAX_BROADPHASE_COLLISION_TYPES;++a) {
        for (int b=0;b<MAX_BROADPHASE_COLLISION_TYPES;++b) {
            for (auto* f : {cfg.getCollisionAlgorithmCreateFunc(a,b), cfg.getClosestPointsAlgorithmCreateFunc(a,b)}) {
                if (!f) std::abort();
                size_t i=0;
                while (i<factories.size() && factories[i]!=f) ++i;
                if (i==factories.size()) factories.push_back(f);
                value(i);
                value(f->m_swapped);
            }
        }
    }
    uint32_t seed=724753;
    auto f=[&]() {
        seed=seed*1664525u+1013904223u;
        return float(seed >> 8)/8388608.f-1.f;
    };
    auto vec=[&]() {
        const float x=f(),y=f(),z=f();
        return btVector3(x,y,z);
    };
    btCapsuleShape capsule(0.21f,0.81f);
    btBoxShape box(btVector3(0.38f,0.49f,0.23f));
    btSphereShape sphere(0.42f);
    btCylinderShape cylinder(btVector3(0.26f,0.54f,0.26f));
    btConvexHullShape hull;
    for (int i=0;i<16;++i) hull.addPoint(vec()*0.45f);
    btVector3 centers[]={btVector3(0,0.3f,0),btVector3(0,-0.2f,0)};
    float radii[]={0.25f,0.41f};
    btMultiSphereShape multi(centers,radii,2);
    btConvex2dShape flatBox(&box),flatBall(&sphere);
    btConvexShape *shapes[]={&capsule,&box,&sphere,&cylinder,&hull,&multi};
    btGjkEpaPenetrationDepthSolver depth;
    for (int i=0;i<30000;++i) {
        value(i);
        btConvexShape *a=shapes[(i/6)%6],*b=shapes[i%6];
        if (i%29==0) { a=&flatBox; b=&flatBall; }
        btVoronoiSimplexSolver simplex;
        btGjkPairDetector detector(a,b,&simplex,i%17 ? &depth : nullptr);
        detector.m_catchDegeneracies=i%11!=0;
        detector.setIgnoreMargin(i%13==0);
        btGjkPairDetector::ClosestPointInput in;
        const auto offset=vec()*(i%7 ? 2.f : 10000.f);
        // Preserve the reference stream explicitly. Function argument
        // evaluation order differs between GCC and Clang.
        const float angleA=f()*3.f;
        const auto axisA=vec();
        const auto shift=vec()*(i%19 ? 1.35f : 0.f);
        const float angleB=f()*3.f;
        const auto axisB=vec();
        in.m_transformA=btTransform(btQuaternion(axisA,angleA),offset);
        in.m_transformB=btTransform(btQuaternion(axisB,angleB),offset+shift);
        if (i%5==0) in.m_maximumDistanceSquared=0.0025f;
        btPointCollector result;
        detector.getClosestPoints(in,result,nullptr);
        value(detector.m_lastUsedMethod); value(detector.m_curIter); value(detector.m_degenerateSimplex);
        vector3(detector.getCachedSeparatingAxis()); value(detector.getCachedSeparatingDistance());
        value(result.m_hasResult);
        if (result.m_hasResult) {
            vector3(result.m_normalOnBInWorld); vector3(result.m_pointInWorld); value(result.m_distance);
        }
    }
}

// Deliberately dirty the floating point environment outside Bullet. A step
// and every worker slice must reset it and restore the caller on return.
struct RoundingProbe {
    std::fenv_t backup;
    RoundingProbe() {
        std::fegetenv(&backup);
        std::fesetround(FE_DOWNWARD);
#ifdef __SSE__
        _mm_setcsr(_mm_getcsr() | 0x8040); // FTZ and DAZ
#endif
    }
    ~RoundingProbe() {
        if (std::fegetround()!=FE_DOWNWARD) std::abort();
#ifdef __SSE__
        if ((_mm_getcsr() & 0x8040)!=0x8040) std::abort();
#endif
        std::fesetenv(&backup);
    }
};

static void probes(btCollisionWorld& world,int tick,btConvexShape* shape) {
    // Sweep in both directions. Periodically test a ray parallel to two axes.
    const float x=(float(tick%41)-20.f)*0.17f;
    btVector3 from(x,8,1), to(tick%3 ? -x : x,-1,tick%3 ? -1 : 1);
    if (tick%2) btSwap(from,to);
    btCollisionWorld::AllHitsRayResultCallback ray(from,to);
    if (std::getenv("LICH_TRACE_DIRTY")) {
        RoundingProbe probe;
        world.rayTest(from,to,ray);
    } else world.rayTest(from,to,ray);
    value(ray.m_hitFractions.size());
    for (int i=0;i<ray.m_hitFractions.size();++i) {
        value(ray.m_collisionObjects[i]->getUserIndex());
        vector3(ray.m_hitNormalWorld[i]); vector3(ray.m_hitPointWorld[i]);
        value(ray.m_hitFractions[i]);
    }
    btCollisionWorld::ClosestConvexResultCallback hit(from,to);
    btTransform a,b;
    a.setIdentity(); b.setIdentity(); a.setOrigin(from); b.setOrigin(to);
    if (tick%7==0) b.setRotation(btQuaternion(btVector3(1,0,0),0.6f));
    if (std::getenv("LICH_TRACE_DIRTY")) {
        RoundingProbe probe;
        world.convexSweepTest(shape,a,b,hit,0.02f);
    } else world.convexSweepTest(shape,a,b,hit,0.02f);
    value(hit.hasHit());
    if (hit.hasHit()) {
        value(hit.m_hitCollisionObject->getUserIndex());
        vector3(hit.m_hitNormalWorld); vector3(hit.m_hitPointWorld);
        value(hit.m_closestHitFraction);
    }
}

struct RecordedContacts : btCollisionWorld::ContactResultCallback {
    int count=0;
    btScalar addSingleResult(btManifoldPoint& m, const btCollisionObjectWrapper* a,int,int,
                             const btCollisionObjectWrapper* b,int,int) override {
        ++count;
        value(a->getCollisionObject()->getUserIndex());
        value(b->getCollisionObject()->getUserIndex());
        vector3(m.m_localPointA); vector3(m.m_localPointB);
        vector3(m.m_positionWorldOnA); vector3(m.m_positionWorldOnB);
        vector3(m.m_normalWorldOnB); value(m.getDistance());
        return 0;
    }
};

// Scene probes use a transient object for overlaps. This exercises the
// bridged results separately from the persistent simulation contacts.
static void queries() {
    btDefaultCollisionConfiguration cfg;
    cfg.setConvexConvexMultipointIterations(3,3);
    btCollisionDispatcher dispatcher(&cfg);
    btDbvtBroadphase broadphase;
    btCollisionWorld world(&dispatcher,&broadphase,&cfg);
    btTriangleMesh mesh;
    mesh.addTriangle(btVector3(-5,0,-5),btVector3(-5,0,5),btVector3(5,0.8f,5));
    mesh.addTriangle(btVector3(-5,0,-5),btVector3(5,0.8f,5),btVector3(5,0.8f,-5));
    btBvhTriangleMeshShape ramp(&mesh,true);
    btScaledBvhTriangleMeshShape scaled(&ramp,btVector3(-0.72f,1.1f,1.27f));
    btStaticPlaneShape floor(btVector3(0,1,0),0.f);
    btCapsuleShape capsule(0.21f,0.58f);
    btConvexHullShape hull, second;
    for(int i=0;i<8;++i) {
        btVector3 v((i&1)?0.81f:-0.91f,(i&2)?0.43f:-0.33f,(i&4)?0.38f:-0.38f);
        hull.addPoint(v);
        second.addPoint(v*0.71f);
    }
    for (auto* shape : {&hull,&second}) {
        if (!shape->initializePolyhedralFeatures()) std::abort();
        btShapeHull surface(shape);
        if (!surface.buildHull(shape->getMargin())) std::abort();
        value(surface.numVertices()); value(surface.numIndices());
        for (int j=0;j<surface.numVertices();++j) vector3(surface.getVertexPointer()[j]);
        for (int j=0;j<surface.numIndices();++j) value(surface.getIndexPointer()[j]);
    }
    btCollisionShape* targets[]={&scaled,&floor,&ramp,&hull};
    for (auto* shape : targets) {
        btCollisionObject target, sensor;
        target.setCollisionShape(shape);
        target.setUserIndex(7);
        target.setWorldTransform(btTransform(btQuaternion(btVector3(1,3,2),0.28f),btVector3(0.23f,0.11f,0.05f)));
        world.addCollisionObject(&target);
        sensor.setUserIndex(9);
        RecordedContacts cb;
        for(int i=0;i<350;++i) {
            // Cover SAT with both separated and intersecting polyhedra.
            world.getDispatchInfo().m_enableSatConvex=i%2;
            btConvexShape* test=&capsule;
            if(i%3==0) test=&second;
            sensor.setCollisionShape(test);
            float x=(i%55-27)*0.047f;
            btVector3 p(x,0.31f+(i%9)*0.05f,(i%17-8)*0.05f);
            sensor.setWorldTransform(btTransform(btQuaternion(btVector3(1,4,3),i*0.02f),p));
            cb.m_closestDistanceThreshold=i%4 ? 0.f : 0.13f;
            world.contactTest(&sensor,cb);
            world.contactPairTest(&sensor,&target,cb);
            world.contactPairTest(&target,&sensor,cb);
            probes(world,i,test);
            const auto from=p+btVector3(0,2,0),to=p-btVector3(0,2,0);
            btCollisionWorld::ClosestRayResultCallback ray(from,to);
            ray.m_flags=8;
            world.rayTest(from,to,ray);
            value(ray.m_closestHitFraction);
            if (ray.hasHit()) vector3(ray.m_hitNormalWorld);
        }
        if (!cb.count) std::abort();
        value(cb.count);
        world.removeCollisionObject(&target);
    }
}

// The stock GImpact registration populates the simulation table only.
// Exercise that setup first, then explicitly register the same factory for
// direct triangle-pair queries in both test executables.
// Mixed graphics buffers exercise a different path from the BVH query.
// Include stride padding, reversed scaling, ties and queries that miss.
static void meshBuffers() {
    struct Collect : btTriangleCallback {
        int count=0;
        void processTriangle(btVector3* tri,int part,int face) override {
            ++count;
            value(part); value(face);
            for (int i=0;i<3;++i) vector3(tri[i]);
        }
    } collector;
    struct Triangles final : btTriangleMeshShape {
        explicit Triangles(btStridingMeshInterface* mesh):btTriangleMeshShape(mesh){}
    };
    constexpr int n=29;
    float f[n][4];
    double d[n][4];
    unsigned char u8[n][4];
    unsigned short u16[n][4];
    int u32[n][4];
    for (int i=0;i<n;++i) for(int j=0;j<4;++j) {
        f[i][j]=d[i][j]=((i*13+j*19)%37-17)/7.1;
        u8[i][j]=u16[i][j]=u32[i][j]=(i+j*j+3)%n;
    }
    btTriangleIndexVertexArray data;
    for (int j=0;j<6;++j) {
        btIndexedMesh mesh;
        mesh.m_numTriangles=mesh.m_numVertices=n;
        mesh.m_vertexType=(j&1)?PHY_FLOAT:PHY_DOUBLE;
        mesh.m_vertexStride=(j&1)?sizeof(f[0]):sizeof(d[0]);
        mesh.m_vertexBase=(j&1)?(unsigned char*)f:(unsigned char*)d;
        mesh.m_triangleIndexBase=j<2?(unsigned char*)u32:j<4?(unsigned char*)u16:(unsigned char*)u8;
        mesh.m_triangleIndexStride=j<2?sizeof(u32[0]):j<4?sizeof(u16[0]):sizeof(u8[0]);
        data.addIndexedMesh(mesh,j<2?PHY_INTEGER:j<4?PHY_SHORT:PHY_UCHAR);
    }
    Triangles mesh(&data);
    for(int i=0;i<81;++i) {
        mesh.setLocalScaling(btVector3(-1.1f,0.37f,1.f+i*.09f));
        btVector3 lo,hi;
        data.calculateAabbBruteForce(lo,hi); vector3(lo); vector3(hi);
        btVector3 axis((i%7)-2.f,1.3f,i%5-1.2f);
        mesh.getAabb(btTransform(btQuaternion(axis,i*.17f),axis),lo,hi);
        vector3(lo); vector3(hi);
        vector3(mesh.localGetSupportingVertex(axis));
        lo=axis-btVector3(.83f,.65f,.17f);
        hi=axis+btVector3(.91f,1.1f,.99f);
        mesh.processAllTriangles(&collector,lo,hi);
        btStaticPlaneShape plane(axis,i*.27f);
        plane.processAllTriangles(&collector,lo,hi);
        value(collector.count);
    }
}

// GImpact uses a wider multiply than the static mesh callback for double
// buffers. Check every node of both tree formats as the surface deforms.
template<class Tree> static void traceGimpactTree(const Tree& tree) {
    value(tree.getNodeCount());
    for (int i=0;i<tree.getNodeCount();++i) {
        btAABB bounds;
        tree.getNodeBound(i,bounds);
        vector3(bounds.m_min); vector3(bounds.m_max);
        value(tree.isLeafNode(i)?tree.getNodeData(i):-1);
    }
    btAlignedObjectArray<int> hits;
    btAABB region;
    region.m_min.setValue(-.1f,-.3f,-.5f);
    region.m_max.setValue(.3f,.3f,.7f);
    tree.boxQuery(region,hits);
    value(hits.size());
    for (int i=0;i<hits.size();++i) value(hits[i]);
}
static void gimpactTrees() {
    constexpr int n=43;
    double xyz[n][5]{};
    unsigned short indices[n][4]{};
    for(int i=0;i<n;++i) {
        xyz[i][0]=(i%6-3)*.1;
        xyz[i][1]=(i%17-9)*.125;
        xyz[i][2]=(i%19-8)*.13;
        indices[i][0]=i;
        indices[i][1]=(i+5)%n;
        indices[i][2]=(i+7)%n;
    }
    btTriangleIndexVertexArray mesh;
    btIndexedMesh data;
    data.m_numTriangles=data.m_numVertices=n;
    data.m_vertexType=PHY_DOUBLE;
    data.m_vertexStride=sizeof(xyz[0]);
    data.m_vertexBase=reinterpret_cast<unsigned char*>(xyz);
    data.m_triangleIndexBase=reinterpret_cast<unsigned char*>(indices);
    data.m_triangleIndexStride=sizeof(indices[0]);
    mesh.addIndexedMesh(data,PHY_SHORT);
    btGImpactMeshShapePart part(&mesh,0);
    part.setLocalScaling(btVector3(1.1f,-.3f,.6f));
    part.setMargin(.017f);
    part.lockChildShapes();
    auto* manager=part.getTrimeshPrimitiveManager();
    btGImpactBvh full(manager);
    for(int k=0;k<32;++k) {
        xyz[(k*7)%n][0]+=.11;
        xyz[(k*5)%n][1]-=.03;
        part.postUpdate();
        part.updateBound();
        if (!k) full.buildSet(); else full.update();
        traceGimpactTree(full);
        traceGimpactTree(*part.getBoxSet());
        btVector3 inertia;
        part.calculateLocalInertia(.35f,inertia);
        vector3(inertia);
        value(manager->m_lock_count);
    }
    part.unlockChildShapes();
    // Derived managers may override the box even on a triangle mesh.
    struct Offset : btGImpactMeshShapePart::TrimeshPrimitiveManager {
        void get_primitive_box(int id,btAABB& out) const override {
            TrimeshPrimitiveManager::get_primitive_box(id,out);
            out.m_max[2]+=.125f;
        }
    } shifted;
    shifted.m_meshInterface=&mesh;
    shifted.lock();
    btGImpactQuantizedBvh custom(&shifted);
    custom.buildSet();
    traceGimpactTree(custom);
    shifted.unlock();
}

static void dynamicMeshes() {
    btGImpactCollisionAlgorithm::CreateFunc factory;
    btDefaultCollisionConfiguration cfg;
    btCollisionDispatcher dispatcher(&cfg);
    btGImpactCollisionAlgorithm::registerAlgorithm(&dispatcher);
    btDbvtBroadphase broadphase;
    btCollisionWorld world(&dispatcher,&broadphase,&cfg);
    btTriangleMesh sheets[2];
    for (int i=0;i<2;++i) {
        auto vertex=[i](float x,float z) {
            x=(x-2)*0.45f; z=(z-2)*0.54f;
            float y=0.2f*x*z+0.06f*x;
            return i ? btVector3(x,z,y) : btVector3(x,y,z);
        };
        for (int x=0;x<4;++x) for (int z=0;z<4;++z) {
            sheets[i].addTriangle(vertex(x,z),vertex(x,z+1),vertex(x+1,z+1));
            sheets[i].addTriangle(vertex(x,z),vertex(x+1,z+1),vertex(x+1,z));
        }
    }
    btGImpactMeshShape a(&sheets[0]),b(&sheets[1]);
    a.updateBound();
    b.updateBound();
    btCollisionObject ob[2];
    ob[0].setCollisionShape(&a); ob[1].setCollisionShape(&b);
    for (int i=0;i<2;++i) {
        ob[i].setWorldTransform(btTransform::getIdentity());
        ob[i].setUserIndex(i);
        ob[i].setCollisionFlags(0);
        world.addCollisionObject(&ob[i]);
    }
    struct MeshPairs : RecordedContacts {
        btScalar addSingleResult(btManifoldPoint& m,const btCollisionObjectWrapper* a,int partA,int indexA,
                                 const btCollisionObjectWrapper* b,int partB,int indexB) override {
            value(partA); value(indexA); value(partB); value(indexB);
            return RecordedContacts::addSingleResult(m,a,partA,indexA,b,partB,indexB);
        }
    } contacts;
    world.contactPairTest(&ob[1],&ob[0],contacts);
    value(contacts.count);
    dispatcher.registerClosestPointsCreateFunc(GIMPACT_SHAPE_PROXYTYPE,GIMPACT_SHAPE_PROXYTYPE,&factory);
    struct MeshHits : btTriangleCallback {
        int n=0;
        void processTriangle(btVector3* triangle,int part,int index) override {
            ++n; value(part); value(index);
            for(int j=0;j<3;++j) vector3(triangle[j]);
        }
    } hits;
    btBoxShape box(btVector3(.42f,.23f,.38f));
    btGImpactCompoundShape limbs;
    limbs.addChildShape(btTransform(btQuaternion(btVector3(1,2,0),.29f),btVector3(2,1,3)),&box);
    limbs.addChildShape(btTransform(btQuaternion(btVector3(2,3,1),.52f),btVector3(-1,-2,3)),&box);
    btVector3 inertia;
    limbs.calculateLocalInertia(4.23f,inertia); vector3(inertia);
    int total=0;
    for (int i=0;i<128;++i) {
        auto transform=btTransform(btQuaternion(btVector3(2,-3,1),.013f*i),
                                   btVector3((i%13-6)*.17f,.017f*(i%11),.003f*(i-32)));
        ob[1].setWorldTransform(transform);
        if (i%16==0) {
            a.setLocalScaling(btVector3(1.f-.001f*i,1.f+.002f*i,.91f));
            a.updateBound();
            a.calculateLocalInertia(1.37f,inertia); vector3(inertia);
            auto* tree=a.getMeshPart(0)->getBoxSet();
            value(tree->getNodeCount());
            for (int j=0;j<tree->getNodeCount();++j) {
                btAABB bounds;
                tree->getNodeBound(j,bounds);
                vector3(bounds.m_min); vector3(bounds.m_max);
                value(tree->isLeafNode(j) ? tree->getNodeData(j) : -1);
            }
        }
        btVector3 p=transform.getOrigin(),e(.24f,.23f,.28f);
        a.processAllTriangles(&hits,p-e,p+e);
        a.processAllTrianglesRay(&hits,p+btVector3(.2f,1,.1f),p-btVector3(.1f,1,.05f));
        value(hits.n);
        world.contactPairTest(&ob[i%2],&ob[1-i%2],contacts);
        value(contacts.count);
        world.performDiscreteCollisionDetection();
        value(dispatcher.getNumManifolds());
        for(int j=0;j<dispatcher.getNumManifolds();++j) {
            auto* m=dispatcher.getManifoldByIndexInternal(j);
            value(m->getNumContacts());
            for(int k=0;k<m->getNumContacts();++k) {
                ++total;
                const auto& c=m->getContactPoint(k);
                value(c.m_partId0); value(c.m_index0);
                value(c.m_partId1); value(c.m_index1);
                vector3(c.m_normalWorldOnB); vector3(c.m_positionWorldOnB);
                value(c.getDistance());
            }
        }
    }
    if (!total || !contacts.count || !hits.n) std::abort();
    for(auto& obj:ob) world.removeCollisionObject(&obj);
    if (dispatcher.getNumManifolds()) std::abort();

    btStaticPlaneShape floor(btVector3(0,1,0),0.f);
    btSphereShape ball(.37f);
    btBvhTriangleMeshShape staticMesh(&sheets[1],true);
    btCompoundShape group;
    group.addChildShape(btTransform::getIdentity(),&box);
    group.addChildShape(btTransform(btQuaternion::getIdentity(),btVector3(.6f,.1f,0)),&ball);
    btCollisionShape* others[]={&box,&ball,&floor,&staticMesh,&group};
    for (auto* other:others) {
        other->setMargin(.03f);
        ob[1].setCollisionShape(other);
        for (int direction=0;direction<2;++direction) {
            auto* left=&ob[direction];
            auto* right=&ob[1-direction];
            ob[1].setWorldTransform(btTransform::getIdentity());
            world.addCollisionObject(left);
            world.addCollisionObject(right);
            for (int i=0;i<24;++i) {
                ob[1].setWorldTransform(btTransform(btQuaternion(btVector3(1,2,4),.012f*i),
                                                    btVector3(.05f*i-.5f,.012f*i-.13f,0)));
                world.performDiscreteCollisionDetection();
                value(dispatcher.getNumManifolds());
                for (int j=0;j<dispatcher.getNumManifolds();++j) {
                    auto* m=dispatcher.getManifoldByIndexInternal(j);
                    value(m->getNumContacts());
                    for(int k=0;k<m->getNumContacts();++k) {
                        const auto& c=m->getContactPoint(k);
                        vector3(c.m_normalWorldOnB); vector3(c.m_positionWorldOnB);
                        value(c.getDistance());
                    }
                }
            }
            world.removeCollisionObject(left);
            world.removeCollisionObject(right);
            if (dispatcher.getNumManifolds()) std::abort();
        }
    }
}

struct Backwards final : btITaskScheduler {
    Backwards():btITaskScheduler("backwards") {}
    int getMaxNumThreads() const override {return 1;}
    int getNumThreads() const override {return 1;}
    void setNumThreads(int) override {}
    void parallelFor(int a,int b,int grain,const btIParallelForBody& task) override {
        while (b>a) {
            RoundingProbe probe;
            const int first=std::max(a,b-std::max(1,grain));
            task.forLoop(first,b);
            b=first;
        }
    }
    btScalar parallelSum(int,int,int,const btIParallelSumBody&) override {std::abort();}
};

static void scenario(bool parallel, int mode) {
    const bool ccd=mode==10;
    const bool shuffled=mode==11;
    const bool limbs=mode==14;
    if (ccd || shuffled || limbs) mode=6;
    std::vector<std::unique_ptr<char[]>> padding;
    const bool dirty=std::getenv("LICH_TRACE_DIRTY")!=nullptr;
    const bool fallback=mode==5;
    if (fallback) mode=4;
    btDefaultCollisionConfiguration cfg;
    btCollisionDispatcher dispatcher(&cfg);
    btCollisionDispatcherMt mtDispatcher(&cfg, 16);
    btDbvtBroadphase broadphase;
    btSequentialImpulseConstraintSolver solver;
    btConstraintSolverPoolMt pool(btGetTaskScheduler()->getNumThreads());
    std::unique_ptr<btDiscreteDynamicsWorld> world;
    if (parallel) world.reset(new btDiscreteDynamicsWorldMt(&mtDispatcher, &broadphase, &pool, nullptr, &cfg));
    else world.reset(new btDiscreteDynamicsWorld(&dispatcher, &broadphase, &solver, &cfg));
    world->setGravity(btVector3(0,-9.8f,0));
    if (mode==23) {
        auto& s=world->getSolverInfo();
        s.m_maxGyroscopicForce=.05f;
        s.m_solverMode |= SOLVER_USE_2_FRICTION_DIRECTIONS | SOLVER_ENABLE_FRICTION_DIRECTION_CACHING |
            SOLVER_DISABLE_VELOCITY_DEPENDENT_FRICTION_DIRECTION;
    }
    if (mode==7) {
        world->getDispatchInfo().m_deterministicOverlappingPairs=true;
        world->getSolverInfo().m_minimumSolverBatchSize=1;
        world->setApplySpeculativeContactRestitution(true);
    }
    world->setForceUpdateAllAabbs(false);
    if (mode==4) broadphase.m_deferedcollide=true;
    world->setInternalTickCallback(before, nullptr, true);
    world->setInternalTickCallback(after);
    world->setLatencyMotionStateInterpolation(mode!=1);
    world->setSynchronizeAllMotionStates(mode==2);
    if (mode==1 || shuffled) {
        world->getSolverInfo().m_solverMode |= SOLVER_RANDMIZE_ORDER | SOLVER_USE_2_FRICTION_DIRECTIONS;
        world->getSolverInfo().m_splitImpulse = true;
    }
    if (mode==2) {
        world->getSolverInfo().m_solverMode |= SOLVER_INTERLEAVE_CONTACT_AND_FRICTION_CONSTRAINTS;
        world->getSolverInfo().m_splitImpulse = false;
    }
    btBoxShape ground(btVector3(30,0.5f,30)), box(btVector3(0.29f,0.22f,0.31f));
    btSphereShape ball(0.27f);
    btCapsuleShape capsule(0.18f,0.5f);
    // Overgrowth assembles each skeleton body from several child shapes.
    // Include both the tree-backed form and the linear fallback.
    btCompoundShape compound(true), flat(false);
    for (auto* c : {&compound,&flat}) {
        btTransform offset;
        offset.setIdentity();
        c->addChildShape(offset,&capsule);
        offset.setOrigin(btVector3(0.1f,0.32f,-0.03f));
        c->addChildShape(offset,&ball);
        offset.setOrigin(btVector3(-0.11f,-0.24f,0.08f));
        offset.setRotation(btQuaternion(btVector3(0,0,1),0.35f));
        c->addChildShape(offset,&box);
    }
    btTriangleMesh mesh;
    mesh.addTriangle(btVector3(-5,0,-5),btVector3(-5,0,5),btVector3(5,0.8f,5));
    mesh.addTriangle(btVector3(-5,0,-5),btVector3(5,0.8f,5),btVector3(5,0.8f,-5));
    btBvhTriangleMeshShape ramp(&mesh,true);
    std::vector<std::unique_ptr<btDefaultMotionState>> motion;
    std::vector<std::unique_ptr<btRigidBody>> bodies;
    std::vector<std::unique_ptr<btTypedConstraint>> joints;
    auto add = [&](btCollisionShape* shape, float mass, btVector3 pos) {
        btTransform t; t.setIdentity(); t.setOrigin(pos);
        btVector3 inertia(0,0,0);
        if (mass) shape->calculateLocalInertia(mass,inertia);
        motion.emplace_back(new btDefaultMotionState(t));
        bodies.emplace_back(new btRigidBody(mass,motion.back().get(),shape,inertia));
        btRigidBody* b = bodies.back().get();
        b->setUserIndex((int)bodies.size());
        b->setFriction(0.64f);
        b->setRestitution(0.12f);
        b->setDamping(0.07f,0.08f);
        world->addRigidBody(b);
        return b;
    };
    add(&ground,0,btVector3(0,-0.5f,0));
    if (mode==1 || mode==4 || limbs) add(&ramp,0,btVector3(0,0.01f,0));
    btRigidBody* platform = add(&box,0,btVector3(2,0.3f,0));
    platform->setCollisionFlags(platform->getCollisionFlags() | btCollisionObject::CF_KINEMATIC_OBJECT);
    platform->setActivationState(DISABLE_DEACTIVATION);
    btRigidBody* last = nullptr;
    int count = mode==6 ? 300 : mode==2 ? 64 : 15;
    for (int i=0; i<count; ++i) {
        const int col = i%8;
        const int row = i/8;
        const bool chain = i<5 || limbs;
        btCollisionShape* shape = chain ? static_cast<btCollisionShape*>(&capsule) :
            (i%3 ? static_cast<btCollisionShape*>(&ball) : static_cast<btCollisionShape*>(&box));
        if (mode==4 && (chain||i%4)) shape=((parallel&&!fallback)||i%4) ? &compound : &flat;
        btVector3 pos = chain ? btVector3(-3+0.68f*i,4.f,0) :
            btVector3((col-4)*0.97f,1.2f+0.78f*row, i%4 ? 0.12f : 1.2f);
        if (limbs) {
            // Sixty five-body chains with mixed joints. Some share a
            // platform or dynamic contacts and others solve independently.
            int group=i/5;
            pos=btVector3((group%5-2)*3.65f+0.68f*(i%5-2),
                          0.75f+(group/30)*1.02f+0.03f*(i%3),(group/5%6-3)*1.14f);
            if (i%5==2) shape=&box;
            if (i%5==0) last=nullptr;
        }
        if (mode==6 && !chain) {
            pos=btVector3((i%20-10)*1.27f,0.45f+(i/100)*0.51f,((i/20)%5-2)*1.18f);
            shape=i%2 ? (btCollisionShape*)&capsule : (btCollisionShape*)&ball;
        }
        if (dirty) padding.emplace_back(new char[17+(i%31)*300]);
        auto b=add(shape,1+0.125f*(i%7),pos);
        b->setLinearVelocity(btVector3((i%3-1)*0.21f,0,0.03f*(mode==6?i%11:i)));
        b->setAngularVelocity(btVector3(0.14f*(mode==6?i%13:i),0.08f,0.3f));
        if ((i==5 && mode!=6) || (ccd && i>4 && i%3)) {
            b->setCcdMotionThreshold(0.12f);
            b->setCcdSweptSphereRadius(0.18f);
            b->setLinearVelocity(btVector3(0,-115,0));
        }
        if (mode==23) {
            // Combine all eight gyro masks. The explicit force multiplies
            // by inverse inertia before either implicit impulse is added.
            b->setFlags((i%8)<<1);
            b->setRollingFriction(.12f);
            b->setSpinningFriction(.08f);
            b->setAnisotropicFriction(btVector3(.5f,.2f,.81f),3);
            if (i%2) b->setCollisionFlags(b->getCollisionFlags() | btCollisionObject::CF_HAS_FRICTION_ANCHOR);
        }
        if (i==6) b->setRollingFriction(0.19f);
        if (chain && last) {
            const btVector3 a(0.34f,0,0), z(-0.34f,0,0), axis(0,0,1);
            if(i%5==2) {
                auto* hinge = new btHingeConstraint(*last,*b,a,z,axis,axis);
                hinge->setLimit(-0.52f,0.61f);
                joints.emplace_back(hinge);
            } else if(i%5==3) {
                btTransform u,v; u.setIdentity(); v.setIdentity(); u.setOrigin(a); v.setOrigin(z);
                auto* link = new btGeneric6DofConstraint(*last,*b,u,v,true);
                link->setAngularLowerLimit(btVector3(-0.4f,-0.3f,-0.7f));
                link->setAngularUpperLimit(btVector3(0.4f,0.3f,0.7f));
                joints.emplace_back(link);
            } else joints.emplace_back(new btPoint2PointConstraint(*last,*b,a,z));
            world->addConstraint(joints.back().get(),true);
        }
        last=b;
    }
    for (int tick=0; tick<(mode==6 ? 120 : 480); ++tick) {
        value(tick);
        if (tick==24 || tick==390) {
            last->activate(true);
            last->applyImpulse(btVector3(-1.12f,3.8f,0.9f),btVector3(0.04f,0,0.21f));
        }
        if (limbs && tick%11==0) {
            auto& link=*joints[(tick*13)%joints.size()];
            link.setEnabled(!link.isEnabled());
            link.getRigidBodyA().activate(true);
            link.getRigidBodyB().activate(true);
        }
        if (tick==202) world->setGravity(btVector3(0.05f,-9.82f,0));
        if (tick==240) world->setGravity(btVector3(0,-9.8f,0));
        if (tick==190) world->removeConstraint(joints.back().get());
        btTransform p=platform->getWorldTransform();
        p.setOrigin(btVector3(2,0.3f+0.001f*(tick%80),0));
        platform->getMotionState()->setWorldTransform(p);
        const float dt = 1.0f/120.f;
        if (!mode || mode==4 || mode==6) {
            if (dirty) {
                RoundingProbe probe;
                value(world->stepSimulation(1.0f,1,dt));
            } else value(world->stepSimulation(1.0f,1,dt));
        }
        // Exercise Overgrowth's GetCollisions report and its tiny fixed
        // interval, interleaved with ordinary ticks and a zero-step frame.
        if (mode==7) value(world->stepSimulation(tick%23==0 ? 0.f : 1.f,1,tick%13 ? dt : .000001f));
        if (mode==1) value(world->stepSimulation(tick%7 ? dt*0.55f : dt*4.1f,3,dt));
        if (mode==2) value(world->stepSimulation(tick%91 ? dt : 0.0f,0,dt));
        probes(*world,tick,tick%2 ? (btConvexShape*)&capsule : (btConvexShape*)&ball);
        for (size_t i=0; i<bodies.size(); ++i) {
            auto& b=*bodies[i];
            transform(b.getWorldTransform());
            transform(motion[i]->m_graphicsWorldTrans);
            vector3(b.getLinearVelocity()); vector3(b.getAngularVelocity());
            value(b.getActivationState()); value(b.getDeactivationTime());
            value(b.getIslandTag()); value(b.getHitFraction());
        }
        auto* d=world->getDispatcher();
        value(d->getNumManifolds());
        for(int j=0;j<d->getNumManifolds();++j) {
            const auto* m=d->getManifoldByIndexInternal(j);
            if (fallback && m->m_index1a!=j) std::abort();
            value(m->getBody0()->getUserIndex()); value(m->getBody1()->getUserIndex());
            value(m->getNumContacts());
            for (int k=0;k<m->getNumContacts();++k) {
                const auto& c=m->getContactPoint(k);
                vector3(c.m_normalWorldOnB); vector3(c.m_positionWorldOnB);
                value(c.getDistance()); value(c.getAppliedImpulse()); value(c.getLifeTime());
            }
        }
    }
    for (size_t i=0; i+1<joints.size(); ++i) world->removeConstraint(joints[i].get());
    for (auto& b:bodies) world->removeRigidBody(b.get());
    if (world->getDispatcher()->getNumManifolds()) std::abort();
    world.reset();
}

// Invalid registrations are a port-only guard. A stale, in-range index
// used to remove a different proxy than the pointer passed to the world.
static void registry() {
    btDefaultCollisionConfiguration cfg;
    btCollisionDispatcher dispatcher(&cfg);
    btDbvtBroadphase first,second;
    btSequentialImpulseConstraintSolver solver;
    btDiscreteDynamicsWorld a(&dispatcher,&first,&solver,&cfg);
    btDiscreteDynamicsWorld b(&dispatcher,&second,&solver,&cfg);
    btSphereShape shape(0.2f);
    btRigidBody x(1.f,nullptr,&shape), y(1.f,nullptr,&shape), z(1.f,nullptr,&shape);
    a.addRigidBody(&x);
    a.addRigidBody(&y);
    a.addRigidBody(&z);
    a.addRigidBody(&x);
    auto* proxy=y.getBroadphaseHandle();
    b.removeRigidBody(&y);
    if (!proxy || y.getBroadphaseHandle()!=proxy || a.getNumCollisionObjects()!=3) std::abort();
    y.setWorldArrayIndex(0);
    a.removeRigidBody(&y);
    if (a.getNumCollisionObjects()!=2 || y.getBroadphaseHandle() || y.getWorldArrayIndex()!=-1 ||
        a.getCollisionObjectArray()[0]!=&x || a.getCollisionObjectArray()[1]!=&z ||
        x.getWorldArrayIndex()!=0 || z.getWorldArrayIndex()!=1) std::abort();
    a.removeRigidBody(&y);
    b.addRigidBody(&y,8,17);
    if (b.getNumCollisionObjects()!=1 || y.getWorldArrayIndex()!=0 ||
        y.getBroadphaseHandle()->m_collisionFilterGroup!=8 ||
        y.getBroadphaseHandle()->m_collisionFilterMask!=17) std::abort();
    b.refreshBroadphaseProxy(&y);
    if (b.getNumCollisionObjects()!=1 || y.getWorldArrayIndex()!=0 ||
        y.getBroadphaseHandle()->m_collisionFilterGroup!=8 ||
        y.getBroadphaseHandle()->m_collisionFilterMask!=17) std::abort();
    // Two separate joints on the same bodies each suppress collision.
    // Re-adding one reference must not leave a stale exclusion on removal.
    btVector3 pivot(0,0,0);
    btPoint2PointConstraint firstJoint(x,z,pivot,pivot), secondJoint(x,z,pivot,pivot);
    a.addConstraint(&firstJoint,true);
    a.addConstraint(&secondJoint,true);
    x.addConstraintRef(&firstJoint);
    if (x.getNumConstraintRefs()!=2 || x.checkCollideWith(&z)) std::abort();
    a.removeConstraint(&firstJoint);
    if (x.getNumConstraintRefs()!=1 || x.checkCollideWith(&z) || z.checkCollideWith(&x)) std::abort();
    a.removeConstraint(&secondJoint);
    if (x.getNumConstraintRefs() || z.getNumConstraintRefs() ||
        !x.checkCollideWith(&z) || !z.checkCollideWith(&x)) std::abort();
    a.removeRigidBody(&x);
    a.removeRigidBody(&z);
    b.removeRigidBody(&y);
    if (a.getNumCollisionObjects() || b.getNumCollisionObjects()) std::abort();
    struct Action : btActionInterface {
        int calls=0;
        btActionInterface* next=nullptr;
        void updateAction(btCollisionWorld* w,btScalar dt) override {
            if (dt!=.125f) std::abort();
            ++calls;
            if (next) {
                static_cast<btDiscreteDynamicsWorld*>(w)->addAction(next);
                next=nullptr;
            }
        }
        void debugDraw(btIDebugDraw*) override {}
    } parent,child;
    parent.next=&child;
    a.addAction(&parent);
    a.stepSimulation(.125f,0,.125f);
    a.removeAction(&parent);
    a.stepSimulation(.125f,0,.125f);
    a.removeAction(&child);
    if (parent.calls!=1 || child.calls!=2) std::abort();
    {
        btCollisionWorld transient(&dispatcher,&second,&cfg);
        transient.addCollisionObject(&y);
    }
    if (y.getBroadphaseHandle()) std::abort();

    {
        // Sorted pair caches keep duplicates until the broadphase
        // prunes them. Destroying a proxy must flush all its live pairs.
        btSortedOverlappingPairCache sorted;
        btDbvtBroadphase bp(&sorted);
        const btVector3 lo(-1,-1,-1),hi(1,1,1);
        auto* p=bp.createProxy(lo,hi,0,&x,1,-1,&dispatcher);
        auto* q=bp.createProxy(lo,hi,0,&y,1,-1,&dispatcher);
        auto* r=bp.createProxy(lo,hi,0,&z,1,-1,&dispatcher);
        sorted.addOverlappingPair(q,p);
        sorted.addOverlappingPair(p,q);
        if (sorted.getNumOverlappingPairs()!=5) std::abort();
        bp.performDeferredRemoval(&dispatcher);
        if (sorted.getNumOverlappingPairs()!=3 || !sorted.findPair(q,p)) std::abort();
        bp.setAabbForceUpdate(r,hi*5,hi*7,&dispatcher);
        bp.performDeferredRemoval(&dispatcher);
        if (sorted.getNumOverlappingPairs()!=1 || sorted.findPair(q,r)) std::abort();
        btVector3 a,b;
        bp.getBroadphaseAabb(a,b);
        if (a!=lo || b!=hi*7) std::abort();
        bp.destroyProxy(q,&dispatcher);
        bp.destroyProxy(p,&dispatcher);
        bp.destroyProxy(r,&dispatcher);
        if (sorted.getNumOverlappingPairs()) std::abort();
        bp.getBroadphaseAabb(a,b);
        if (a.length2()!=0 || b.length2()!=0) std::abort();

        // Nondeferred removal handles a partially occupied array.
        struct Direct : btSortedOverlappingPairCache { Direct() { m_hasDeferredRemoval=false; } } direct;
        btBroadphaseProxy proxies[4];
        for(int i=0;i<4;++i) {
            proxies[i].m_uniqueId=i+1;
            proxies[i].m_collisionFilterGroup=1;
            proxies[i].m_collisionFilterMask=-1;
        }
        for(int i=1;i<4;++i) direct.addOverlappingPair(proxies,proxies+i);
        direct.removeOverlappingPair(proxies,proxies+1,&dispatcher);
        if (direct.getNumOverlappingPairs()!=2 || !direct.findPair(proxies+3,proxies)) std::abort();
        direct.removeOverlappingPairsContainingProxy(proxies,&dispatcher);
        if (direct.getNumOverlappingPairs()!=0) std::abort();
    }
    // Exercise both pools, including exhaustion, disabled manifold
    // fallback and a custom algorithm larger than the configured stride.
    {
        btDefaultCollisionConstructionInfo limits;
        limits.m_defaultMaxPersistentManifoldPoolSize=1;
        limits.m_defaultMaxCollisionAlgorithmPoolSize=1;
        btDefaultCollisionConfiguration small(limits);
        btCollisionDispatcher d(&small);
        auto* manifolds=small.getPersistentManifoldPool();
        auto* algorithms=small.getCollisionAlgorithmPool();
        auto* p=d.getNewManifold(&x,&z);
        auto* q=d.getNewManifold(&x,&y);
        d.setDispatcherFlags(d.getDispatcherFlags()|btCollisionDispatcher::CD_DISABLE_CONTACTPOOL_DYNAMIC_ALLOCATION);
        if (!p || !q || !manifolds->validPtr(p) || manifolds->validPtr(q) ||
            d.getNewManifold(&y,&z) || d.getNumManifolds()!=2) std::abort();
        d.releaseManifold(p);
        d.releaseManifold(q);
        auto* big=d.allocateCollisionAlgorithm(65536);
        auto* one=d.allocateCollisionAlgorithm(16);
        auto* two=d.allocateCollisionAlgorithm(16);
        if (!big || !one || !two || algorithms->validPtr(big) ||
            !algorithms->validPtr(one) || algorithms->validPtr(two)) std::abort();
        d.freeCollisionAlgorithm(big);
        d.freeCollisionAlgorithm(one);
        d.freeCollisionAlgorithm(two);
        if (algorithms->getFreeCount()!=1 || manifolds->getFreeCount()!=1) std::abort();
    }
    int indices[]={2,0,1};
    float vertices[9]{};
    btTriangleIndexVertexArray mesh(1,indices,12,3,vertices,12);
    unsigned char *vv,*ii;
    PHY_ScalarType vt,it;
    int nv,nf,vs,is;
    mesh.getLockedVertexIndexBase(&vv,nv,vt,vs,&ii,is,nf,it);
    if (vv!=reinterpret_cast<unsigned char*>(vertices) || ii!=reinterpret_cast<unsigned char*>(indices) ||
        vs!=12 || is!=12 || nv!=3 || nf!=1 || vt!=PHY_FLOAT || it!=PHY_INTEGER) std::abort();
    mesh.unLockVertexBase(0);
    mesh.getLockedVertexIndexBase(&vv,nv,vt,vs,&ii,is,nf,it,-1);
    if (vv || ii || nv || nf) std::abort();
    if (mesh.hasPremadeAabb()) std::abort();
    btVector3 lo(-2,-3,-4),hi(5,6,7),xmin,xmax;
    mesh.setPremadeAabb(lo,hi);
    mesh.getPremadeAabb(&xmin,&xmax);
    if (!mesh.hasPremadeAabb() || xmin!=lo || xmax!=hi) std::abort();

}

// These inputs are invalid for the unmodified release build. Exercise
// the port's failure paths without ever running them against the control.
static void emptyFeaturesAndTree() {
    // A bad face should neither leave a dangling leaf nor renumber valid
    // triangle ids. A repaired stream needs to rebuild on the next refit.
    int ids[]={0,1,-2,0,1,2};
    float vertices[]={0,1,2,3,4,5,6,7,8};
    btTriangleIndexVertexArray mesh(2,ids,12,3,vertices,12);
    btGImpactMeshShapePart part(&mesh,0);
    part.updateBound();
    const auto* tree=part.getBoxSet();
    if (tree->getNodeCount()!=1 || tree->getNodeData(0)!=1) std::abort();
    ids[2]=2; part.postUpdate(); part.updateBound();
    if (tree->getNodeCount()!=3) std::abort();
    ids[2]=ids[5]=3; part.postUpdate(); part.updateBound();
    if (tree->getNodeCount()!=0 || part.getLocalBox().m_min.length2()!=0 ||
        part.getLocalBox().m_max.length2()!=0) std::abort();
    {
        btGImpactCollisionAlgorithm::CreateFunc factory;
        btDefaultCollisionConfiguration cfg;
        btCollisionDispatcher dispatcher(&cfg);
        dispatcher.registerClosestPointsCreateFunc(GIMPACT_SHAPE_PROXYTYPE,BOX_SHAPE_PROXYTYPE,&factory);
        btDbvtBroadphase broadphase;
        btCollisionWorld world(&dispatcher,&broadphase,&cfg);
        btCollisionObject surface,object;
        btBoxShape box(btVector3(1,1,1));
        surface.setCollisionShape(&part);
        object.setCollisionShape(&box);
        RecordedContacts contacts;
        world.contactPairTest(&surface,&object,contacts);
        if (contacts.count) std::abort();
    }
    btConvexHullShape hull;
    if (hull.initializePolyhedralFeatures() || hull.getConvexPolyhedron()) std::abort();
    for (int i=0;i<6;++i) hull.addPoint(btVector3(float(i),0,0));
    if (hull.initializePolyhedralFeatures() || hull.getConvexPolyhedron()) std::abort();
    btDbvt source,destination;
    source.optimizeTopDown(1);
    if (btDbvt::countLeaves(source.m_root)!=0 || btDbvt::maxdepth(source.m_root)!=0) std::abort();
    for(int i=0;i<12;++i) {
        source.insert(btDbvtVolume::FromCE(btVector3(1,1,1),btVector3(1,1,1)),reinterpret_cast<void*>(size_t(i+1)));
    }
    source.optimizeTopDown(1);
    source.clone(destination);
    destination.clone(destination);
    source.clear();
    if (source.m_leaves || !source.empty() || destination.m_leaves!=12 || btDbvt::countLeaves(destination.m_root)!=12)
        std::abort();
    source.clone(destination);
    if (!destination.empty() || destination.m_leaves!=0) std::abort();
}

static void collapsedCone() {
    btDefaultCollisionConfiguration cfg;
    btCollisionDispatcher dispatcher(&cfg);
    btDbvtBroadphase broadphase;
    btSequentialImpulseConstraintSolver solver;
    btDiscreteDynamicsWorld world(&dispatcher,&broadphase,&solver,&cfg);
    btSphereShape shape(.22f);
    btRigidBody body(1.f,nullptr,&shape,btVector3(.1f,.2f,.3f));
    world.addRigidBody(&body);
    btConeTwistConstraint joint(body,btTransform::getIdentity());
    joint.setFixThresh(0);
    world.addConstraint(&joint);
    for (int i=0;i<3;++i) {
        joint.setLimit(i==1?.4f:0.f, i==2?.3f:0.f,.25f);
        body.setWorldTransform(btTransform(btQuaternion(btVector3(1,2,3),.93f)));
        body.setAngularVelocity(btVector3(.1f,.2f,.3f));
        for (int j=0;j<12;++j) {
            world.stepSimulation(1.f,1,1.f/120);
            transform(body.getWorldTransform());
            vector3(body.getAngularVelocity());
        }
    }
    world.removeConstraint(&joint);
    world.removeRigidBody(&body);
}

// Match face topology and projected bounds directly. A contact-only trace
// can miss a reordered face that wins a tie only for an oblique projection.
static void featureCasts() {
    btConvexHullShape shape;
    for (int i=0;i<8;++i) {
        auto x=i&1 ? .87f : -.72f;
        auto y=i&2 ? .54f : -.68f;
        auto z=i&4 ? .9f : -.45f;
        shape.addPoint(btVector3(x+y*.18f,y+z*.15f,z+x*.11f));
    }
    shape.addPoint(btVector3(0,.76f,0));
    shape.addPoint(btVector3(0,.01f,0));
    for (int shift: {0,1,0}) {
        if (!shape.initializePolyhedralFeatures(shift)) std::abort();
        const auto &h=*shape.getConvexPolyhedron();
        value(h.m_vertices.size());
        for (int i=0;i<h.m_vertices.size();++i) vector3(h.m_vertices[i]);
        value(h.m_faces.size());
        for (int i=0;i<h.m_faces.size();++i) {
            const auto &f=h.m_faces[i];
            value(f.m_indices.size());
            for(int j=0;j<f.m_indices.size();++j) value(f.m_indices[j]);
            for(auto x:f.m_plane) value(x);
        }
        vector3(h.m_localCenter);
        vector3(h.m_extents);
        value(h.m_radius);
    }

    btCapsuleShape capsule(.27f,.81f);
    btVoronoiSimplexSolver simplex;
    btGjkEpaPenetrationDepthSolver depth;
    btContinuousConvexCollision cast(&shape,&capsule,&simplex,&depth);
    int hits=0;
    for (int i=0;i<256;++i) {
        float x=(i%19)*.19f-1.65f;
        float turn=(i%13)*.2f;
        btTransform a0(btQuaternion(btVector3(1,2,3),turn),btVector3(x,4,-1));
        btTransform a1(btQuaternion(btVector3(-1,2,2),1.3f-turn),btVector3(x,-3,0));
        btTransform b0(btQuaternion(btVector3(2,-1,1),.72f),btVector3(0,0,1));
        btTransform b1(btQuaternion(btVector3(1,2,3),turn+.5f),btVector3(-x*.2f,1,-2));
        btConvexCast::CastResult result;
        result.m_allowedPenetration=.002f*(i%4);
        bool hit=cast.calcTimeOfImpact(a0,a1,b0,b1,result);
        value(hit);
        if(hit) {
            ++hits;
            value(result.m_fraction);
            vector3(result.m_normal);
            vector3(result.m_hitPoint);
        }
    }
    if (!hits || hits==256) std::abort();
}

// Inspect the schedule itself, including repeated joint rows, merges across
// empty cells, equal-sized batches, both grid modes and the serial cutoff.
static void batchLayout() {
    using Grid=btBatchedConstraints;
    btSphereShape shape(.2f);
    btRigidBody dynamic(1,nullptr,&shape,btVector3(1,1,1));
    btAlignedObjectArray<btSolverBody> bodies;
    btConstraintArray rows;
    btAlignedObjectArray<char> scratch;
    Grid grid;
    for (int i=0;i<=768;++i) {
        auto &body=bodies.expand();
        body.m_originalBody=i ? &dynamic : nullptr;
        body.m_invMass=i ? btVector3(1,1,1) : btVector3(0,0,0);
        auto pose=btTransform::getIdentity();
        pose.setOrigin(btVector3((i%24)*.96f,(i/24%4)*1.11f,(i/96)*.72f));
        body.setWorldTransform(pose);
    }
    for(int n:{0,1,32,89,507,767}) {
        rows.resizeNoInitialize(0);
        for(int i=1;i<=n;++i) {
            for(int j=0;j<=i%4;++j) {
                auto &row=rows.expandNonInitializing();
                row.m_solverBodyIdA=i;
                row.m_solverBodyIdB=(i%24==23 || i%5==1) ? 0 : i+1;
            }
        }
        for(auto method:{Grid::BATCHING_METHOD_SPATIAL_GRID_2D,Grid::BATCHING_METHOD_SPATIAL_GRID_3D}) {
            for(int minimum:{2,7,16}) {
                grid.setup(&rows,bodies,method,minimum,4*minimum,&scratch);
                if (!grid.validate(&rows,bodies)) std::abort();
                value(grid.m_phases.size());
                for(int i=0;i<grid.m_phases.size();++i) {
                    value(grid.m_phases[i].begin);value(grid.m_phases[i].end);
                    value(grid.m_phaseOrder[i]);value(grid.m_phaseGrainSize[i]);
                }
                value(grid.m_batches.size());
                for(int i=0;i<grid.m_batches.size();++i) {
                    value(grid.m_batches[i].begin);value(grid.m_batches[i].end);
                }
                value(grid.m_constraintIndices.size());
                for(int i=0;i<grid.m_constraintIndices.size();++i) value(grid.m_constraintIndices[i]);
            }
        }
    }
}

// Rebuilds operate on proxy identities. Compare topology and traversal
// ordinals without including process-specific addresses from either pool.
static void rebuilds() {
    struct Writer final:btDbvt::IWriter {
        void Prepare(const btDbvtNode*,int count) override {value(count);}
        void WriteNode(const btDbvtNode *node,int id,int parent,int a,int b) override {
            value(id);value(parent);value(a);value(b);
            vector3(node->volume.Mins());vector3(node->volume.Maxs());
        }
        void WriteLeaf(const btDbvtNode *node,int id,int parent) override {
            value(id);value(parent);value(node->dataAsInt);
        }
    } writer;
    struct Copy final:btDbvt::IClone {
        void CloneLeaf(btDbvtNode *leaf) override {value(leaf->dataAsInt);}
    } copy;
    auto dump=[&](const btDbvt &tree) {
        value(btDbvt::maxdepth(tree.m_root));
        value(btDbvt::countLeaves(tree.m_root));
        btAlignedObjectArray<const btDbvtNode*> leaves;
        btDbvt::extractLeaves(tree.m_root,leaves);
        for (int i=0;i<leaves.size();++i) value(leaves[i]->dataAsInt);
        tree.write(&writer);
    };
    for(int n:{1,4,27,65}) {
        btDbvt tree;
        for (int i=0;i<n;++i) {
            btVector3 p=i<11 ? btVector3(0,0,0) : btVector3(i%7,i%5,i%4);
            tree.insert(btDbvtVolume::FromCE(p,btVector3(.125f,.25f,.375f)),reinterpret_cast<void*>(size_t(i+1)));
        }
        dump(tree);
        tree.optimizeTopDown(3);
        dump(tree);
        tree.optimizeBottomUp();
        dump(tree);
        tree.optimizeTopDown(8);
        dump(tree);
        btDbvt cloned;
        tree.clone(cloned,&copy);
        dump(cloned);
    }
}

// Exercise every motor mask, both row orders, per-axis defaults and the
// public legacy impulse methods. Preserve padding around the active fields.
static void sixAxes() {
    btBoxShape shape(btVector3(.3f,.45f,.2f));
    for (int mask=0;mask<64;++mask) for (int flags=0;flags<8;++flags) {
        btRigidBody a((mask&1)?1.f:0.f,nullptr,&shape,btVector3(.25f,.3f,.4f));
        btRigidBody b(.5f,nullptr,&shape,btVector3(.1f,.35f,.6f));
        btTransform x(btQuaternion(btVector3(1,2,3),.33f),btVector3(.13f,.25f,.21f));
        btTransform y(btQuaternion(btVector3(1,3,2),-.47f),btVector3(.01f,.4f,.13f));
        a.setCenterOfMassTransform(x);
        b.setCenterOfMassTransform(y);
        a.setLinearVelocity(btVector3(.5f,.3f,-.1f));
        b.setLinearVelocity(btVector3(-.2f,-.5f,.2f));
        a.setAngularVelocity(btVector3(.03f,-.04f,.06f));
        b.setAngularVelocity(btVector3(.18f,-.24f,.24f));
        btGeneric6DofConstraint link(a,b,y,x,mask&4);
        link.setUseFrameOffset(flags&1);
        auto *linear=link.getTranslationalLimitMotor();
        for (int i=0;i<3;++i) {
            auto *angular=link.getRotationalLimitMotor(i);
            angular->m_enableMotor=(mask>>i)&1;
            angular->m_loLimit=flags&2?-.01f:1.f;
            angular->m_hiLimit=flags&2?.01f:-1.f;
            angular->m_targetVelocity=.13f*i-.2f;
            angular->m_bounce=.6f;
            linear->m_enableMotor[i]=(mask>>(i+3))&1;
            linear->m_lowerLimit[i]=flags&4?-.02f:1.f;
            linear->m_upperLimit[i]=flags&4?.03f:-1.f;
            linear->m_targetVelocity[i]=.24f-.19f*i;
            linear->m_maxMotorForce[i]=17.f+i;
        }
        for (int i=0;i<6;++i) for (int j=2;j<=4;++j) if ((mask+i+j)%3) {
            link.setParam(j,.003f*(j+i+1),i);
            value(link.getParam(j,i));
        }
        for (int direct=0;direct<=1;++direct) {
            btTypedConstraint::btConstraintInfo1 count{};
            if (direct) link.getInfo1NonVirtual(&count); else link.getInfo1(&count);
            value(count.m_numConstraintRows);value(count.nub);
            float rows[20*6]={};
            for (int i=0;i<6;++i) rows[i*20+17]=.0005f;
            btTypedConstraint::btConstraintInfo2 info={120.f,.23f,rows,rows+4,rows+8,rows+12,20,
                rows+16,rows+17,rows+18,rows+19,8,.8f};
            if (direct) link.getInfo2NonVirtual(&info,x,y,a.getLinearVelocity(),b.getLinearVelocity(),
                a.getAngularVelocity(),b.getAngularVelocity());
            else link.getInfo2(&info);
            for (auto v : rows) value(v);
            for (int i=0;i<3;++i) {
                auto* motor=link.getRotationalLimitMotor(i);
                value(motor->m_currentLimit);value(motor->m_currentLimitError);
                value(motor->m_currentPosition);value(motor->m_stopCFM);
                value(motor->m_normalCFM);value(motor->m_stopERP);
            }
        }
        for (int i=0;i<3;++i) {
            btVector3 axis=link.getAxis(i);
            value(link.getRotationalLimitMotor(i)->solveAngularLimits(.01f,axis,.4f,&a,&b));
            value(linear->solveLinearAxis(.01f,.4f,a,x.getOrigin(),b,y.getOrigin(),i,axis,btVector3(.3f,.2f,.1f)));
            vector3(a.getAngularVelocity());vector3(b.getAngularVelocity());
            vector3(a.getLinearVelocity());vector3(b.getLinearVelocity());
        }
    }
}

static void childQueries() {
    btDefaultCollisionConfiguration cfg;
    btCollisionDispatcher dispatcher(&cfg);
    btDbvtBroadphase broadphase;
    btCollisionWorld world(&dispatcher,&broadphase,&cfg);
    btBoxShape box(btVector3(.26f,.24f,.3f));
    btSphereShape sphere(.27f);
    btCompoundShape first(true),second(true),linear(false);
    for (auto* compound : {&first,&second,&linear}) for(int i=0;i<6;++i) {
        btCollisionShape* shape=&box;
        if (i%2) shape=&sphere;
        compound->addChildShape(btTransform(btQuaternion(btVector3(1,3,1),i*.15f),
            btVector3(.36f*(i-2),.22f*(i%3),.1f*(i%2))),shape);
    }
    gCompoundChildShapePairCallback=[](const btCollisionShape* a,const btCollisionShape* b) {
        value(1);value(a->getShapeType());value(b->getShapeType());
        return a!=b;
    };
    gCompoundCompoundChildShapePairCallback=[](const btCollisionShape* a,const btCollisionShape* b) {
        value(2);value(a->getShapeType());value(b->getShapeType());
        return a==b;
    };
    btCollisionObject a,b;
    a.setUserIndex(1);b.setUserIndex(2);
    a.setCollisionShape(&first);
    a.setWorldTransform(btTransform(btQuaternion(btVector3(2,3,1),.27f),btVector3(.1f,.15f,.1f)));
    btCollisionShape* targets[]={&second,&first,&sphere,&linear};
    for (auto* target : targets) {
        b.setCollisionShape(target);
        for (int i=0;i<48;++i) {
            b.setWorldTransform(btTransform(btQuaternion(btVector3(1,3,2),-.13f*i),
                btVector3((i-24)*.09f,.11f,.13f)));
            RecordedContacts contacts;
            contacts.m_closestDistanceThreshold=i%2?.17f:0.f;
            world.contactPairTest(&a,&b,contacts);
            world.contactPairTest(&b,&a,contacts);
            value(contacts.count);
        }
    }
    gCompoundChildShapePairCallback=nullptr;
    gCompoundCompoundChildShapePairCallback=nullptr;
    if (dispatcher.getNumManifolds()) std::abort();
}

// Exercise direct ABI definitions, including callbacks into the application.
// This records no addresses, elapsed times or other process-dependent bytes.
static void checkDirectInterfaces() {
    static int allocations, releases, entered, left;
    btAlignedAllocSetCustom(
        [](size_t bytes)->void* { ++allocations; return std::malloc(bytes); },
        [](void* p) { ++releases; std::free(p); });
    {
        btUnionFind uf;
        uf.reset(5);
        uf.unite(1,3);
        uf.allocate(18);
        if (uf.find(1)!=3 || uf.getNumElements()!=18) std::abort();
        uf.reset(2);
        if (uf.find(1)!=1 || uf.getElement(1).m_sz!=1) std::abort();
    }
    btAlignedAllocSetCustom(nullptr,nullptr);
    if (allocations!=2 || releases!=2) std::abort();
    auto* start=btGetCurrentEnterProfileZoneFunc();
    auto* stop=btGetCurrentLeaveProfileZoneFunc();
    btSetCustomEnterProfileZoneFunc([](const char* s) { if (s[0]=='z') ++entered; });
    btSetCustomLeaveProfileZoneFunc([] { ++left; });
    { CProfileSample sample("zone"); }
    btSetCustomEnterProfileZoneFunc(start);
    btSetCustomLeaveProfileZoneFunc(stop);
    if (entered!=1 || left!=1) std::abort();
    btClock a;
    btClock b(a);
    b.reset();
    a=b;
    a=a;
    (void)a.getTimeSeconds();
    (void)b.getTimeNanoseconds();

    btCollisionAlgorithmConstructionInfo ci;
    btCollisionAlgorithm* algorithm=new btEmptyAlgorithm(ci);
    btDispatcherInfo info;
    btManifoldArray manifolds;
    if (typeid(*algorithm)!=typeid(btEmptyAlgorithm) ||
        !dynamic_cast<btEmptyAlgorithm*>(algorithm)) std::abort();
    algorithm->processCollision(nullptr,nullptr,info,nullptr);
    algorithm->getAllContactManifolds(manifolds);
    if (manifolds.size() || algorithm->calculateTimeOfImpact(nullptr,nullptr,info,nullptr)!=1)
        std::abort();
    delete algorithm;
}

// Exercise both layouts of the in-place serializer on a tree large enough
// to split into subtrees. Compare ordered callbacks before and after each
// restore, not pointer fields in btAlignedObjectArray or struct padding.
static void treeRoundTrip() {
    struct Hits final : btNodeOverlapCallback {
        std::vector<int> hits;
        void processNode(int part,int id) override { hits.push_back(part); hits.push_back(id); }
    };
    std::vector<btVector3> vertices;
    std::vector<int> indices;
    for(int i=0;i<277;++i) {
        const float x=(i%19)*.24f-2.f,z=(i/19)*.27f-2.f,y=((i*7)%11)*.2f;
        vertices.emplace_back(x,y,z);vertices.emplace_back(x+.21f,y+.13f,z);
        vertices.emplace_back(x+.08f,y-.09f,z+.25f);
        for(int k=0;k<3;++k) indices.push_back(i*3+k);
    }
    btTriangleIndexVertexArray mesh(277,indices.data(),3*sizeof(int),vertices.size(),
        &vertices[0][0],sizeof(btVector3));
    const btVector3 low(-4,-4,-4),high(4,4,4);
    auto queries=[&](btQuantizedBvh& tree){
        Hits cb;
        for(int i=0;i<21;++i) {
            btVector3 a(float(i%5)-2.f,-1.f,float(i%3)-1.f);
            btVector3 b=a+btVector3(1.2f,3.5f,.6f);
            tree.reportAabbOverlappingNodex(&cb,a,b);
            cb.hits.push_back(-3);
            tree.reportRayOverlappingNodex(&cb,b,a);
            cb.hits.push_back(-2);
            tree.reportBoxCastOverlappingNodex(&cb,a,b,low*.03f,high*.03f);
            cb.hits.push_back(-1);
        }
        return cb.hits;
    };
    for(bool packed:{false,true}) {
        btOptimizedBvh tree;
        tree.build(&mesh,packed,low,high);
        auto bytes=tree.calculateSerializeBufferSize();
        value(bytes);
        for(int mode=0;mode<(packed?3:1);++mode) {
            tree.setTraversalMode(static_cast<btQuantizedBvh::btTraversalMode>(mode));
            const auto original=queries(tree);
            if(original.size()<100) std::abort();
            for(bool swap:{false,true}) {
                void* buffer=btAlignedAlloc(bytes,16);
                std::memset(buffer,0,bytes);
                if(!tree.serializeInPlace(buffer,bytes,swap)) std::abort();
                auto* loaded=btQuantizedBvh::deSerializeInPlace(buffer,bytes,swap);
                if(!loaded) std::abort();
                const auto restored=queries(*loaded);
                if(original!=restored) std::abort();
                value(restored.size());
                for(int id:restored) value(id);
                loaded->~btQuantizedBvh();
                btAlignedFree(buffer);
            }
        }
    }
}

int main(int argc,char** argv) {
    checkDirectInterfaces();
    if(argc<3 || argc>4) return 1;
    btSetTaskScheduler(btGetSequentialTaskScheduler());
    const int mode=std::atoi(argv[2]);
    if (argc==4 || mode==6) {
        int threads=argc==4 ? std::atoi(argv[3]) : 4;
        Backwards reverse;
        auto* scheduler=threads>1 ? btCreateDefaultTaskScheduler() :
            (threads<0 ? &reverse : btGetSequentialTaskScheduler());
        if (!scheduler) return 2;
        btSetTaskScheduler(scheduler);
        scheduler->setNumThreads(std::abs(threads));
        if (scheduler->getNumThreads()!=std::abs(threads)) return 3;
        if (mode==12) {
            struct Sum : btIParallelSumBody {
                btScalar sumLoop(int a, int b) const override {
                    btScalar result=0;
                    for (int i=a;i<b;++i) result+=i%3==0 ? 1.e10f : i%3==1 ? -1.e10f : .25f;
                    return result;
                }
            } sum;
            for (int grain=1;grain<=128;++grain) value(btParallelSum(7,10240,grain,sum));
        } else scenario(true,mode);
        btSetTaskScheduler(btGetSequentialTaskScheduler());
        if (threads>1) delete scheduler;
        return 0;
    }
    if (std::atoi(argv[2])==3) { pairs(); return 0; }
    if (std::atoi(argv[2])==8) { queries(); return 0; }
    if (mode==13) {meshBuffers();return 0;}
    if (mode==15) {registry();return 0;}
    if (mode==25) {treeRoundTrip();return 0;}
    if (mode==24) {gimpactTrees();return 0;}
    if (mode==21) {sixAxes();return 0;}
    if (mode==22) {childQueries();return 0;}
    if (mode==20) {emptyFeaturesAndTree();return 0;}
    if (mode==19) {rebuilds();return 0;}
    if (mode==17) {featureCasts();return 0;}
    if (mode==18) {batchLayout();return 0;}
    if (mode==16) {collapsedCone();return 0;}
    if (std::atoi(argv[2])==9) { dynamicMeshes(); return 0; }
    scenario(std::atoi(argv[1]) != 0,std::atoi(argv[2]));
    return 0;
}
