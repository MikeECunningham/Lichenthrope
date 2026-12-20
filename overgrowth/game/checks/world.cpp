// Both runs use the Rust solver. Compare SDK caller behavior with direct
// calls from the game crate, including ordered contacts, casts and teardown.
#include <btBulletDynamicsCommon.h>
#include <BulletCollision/CollisionDispatch/btCollisionDispatcherMt.h>
#include <BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h>
#include <LinearMath/btThreads.h>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <memory>
#include <vector>

using Ray = btCollisionWorld::ClosestRayResultCallback;
using Cast = btCollisionWorld::ClosestConvexResultCallback;
extern "C" void make_scene(void**, bool, int);
extern "C" void configure_scene(btDiscreteDynamicsWorld*, btITaskScheduler*, btVector3*,
                                btDispatcher*, btBroadphaseInterface*, int, btConstraintSolver*);
extern "C" void attach(btDiscreteDynamicsWorld*, void*, bool, bool);
extern "C" int advance(btDiscreteDynamicsWorld*, btTransform*, btTransform*, Cast*, Ray*, btConvexShape*);
extern "C" void shutdown_world(btDiscreteDynamicsWorld*);

extern "C" btTypedConstraint* make_joint(int, btRigidBody*, btRigidBody*, btTransform*, btTransform*,
                                          btVector3*, btVector3*, btVector3*, btVector3*);
extern "C" void check_joint(btTypedConstraint*, unsigned, btRigidBody*, btRigidBody*,
                            btTransform*, btTransform*, void**, int, btVector3*, btVector3*, btVector3*);

static btTypedConstraint* constraint(bool direct, int kind, btRigidBody& a, btRigidBody& b) {
    auto x = btTransform::getIdentity(), y = x;
    x.setOrigin(btVector3(.5f,0,0));
    y.setOrigin(btVector3(-.5f,0,0));
    btVector3 u(0,1,0), v(0,1,0);
    if (kind == 4) v = b.getWorldTransform() * y.getOrigin();
    btVector3 lo(-.1f,-.13f,-6.58f), hi(.22f,6.61f,.47f);
    if (direct) return make_joint(kind,&a,&b,&x,&y,&u,&v,&lo,&hi);
    if (kind == 0) return new btPoint2PointConstraint(a,b,x.getOrigin(),y.getOrigin());
    if (kind == 1) {
        auto* h = new btHingeConstraint(a,b,x.getOrigin(),y.getOrigin(),u,v);
        h->setLimit(-.38f,.77f);
        return h;
    }
    if (kind == 4) {
        auto* p = new btPoint2PointConstraint(b,y.getOrigin());
        p->setPivotB(v);
        return p;
    }
    auto* six = kind == 2 ? new btGeneric6DofConstraint(a,b,x,y,true)
                          : new btGeneric6DofConstraint(a,x,false);
    six->setLinearLowerLimit(lo);
    six->setLinearUpperLimit(hi);
    six->setAngularLowerLimit(lo);
    six->setAngularUpperLimit(hi);
    return six;
}

using Trace = std::vector<uint32_t>;
static int id(const btCollisionObject* object) {
    return object ? object->getUserIndex() : -1;
}
static Trace run(bool direct, int threads, bool multi) {
    Trace out;
    auto scalar = [&](float value) {
        uint32_t bits;
        std::memcpy(&bits, &value, sizeof(value));
        out.push_back(bits);
    };
    auto vector = [&](const btVector3& v) { for (int i=0; i<3; ++i) scalar(v[i]); };
    std::unique_ptr<btDefaultCollisionConfiguration> config;
    std::unique_ptr<btDbvtBroadphase> broad;
    std::unique_ptr<btCollisionDispatcher> dispatch;
    std::unique_ptr<btConstraintSolver> solver;
    std::unique_ptr<btDiscreteDynamicsWorld> w;
    if (direct) {
        void* objects[5] = {};
        make_scene(objects,multi,threads);
        config.reset(static_cast<btDefaultCollisionConfiguration*>(objects[0]));
        broad.reset(static_cast<btDbvtBroadphase*>(objects[1]));
        dispatch.reset(static_cast<btCollisionDispatcher*>(objects[2]));
        solver.reset(static_cast<btConstraintSolver*>(objects[3]));
        w.reset(static_cast<btDiscreteDynamicsWorld*>(objects[4]));
        assert(w->getDispatcher()==dispatch.get() && w->getConstraintSolver()==solver.get());
    } else {
        config.reset(new btDefaultCollisionConfiguration());
        broad.reset(new btDbvtBroadphase());
        if (multi) {
            dispatch.reset(new btCollisionDispatcherMt(config.get(),8));
            auto* pool = new btConstraintSolverPoolMt(threads);
            solver.reset(pool);
            w.reset(new btDiscreteDynamicsWorldMt(dispatch.get(),broad.get(),pool,nullptr,config.get()));
        } else {
            dispatch.reset(new btCollisionDispatcher(config.get()));
            solver.reset(new btSequentialImpulseConstraintSolver());
            w.reset(new btDiscreteDynamicsWorld(dispatch.get(),broad.get(),solver.get(),config.get()));
        }
    }
    auto& broadphase=*broad;
    auto* dispatcher = w->getDispatcher();
    w->getDispatchInfo().m_deterministicOverlappingPairs = true;
    btVector3 gravity(0.f, -9.8f, 0.f);
    if (direct) configure_scene(w.get(),btGetTaskScheduler(),&gravity,dispatcher,
                                &broadphase,threads,w->getConstraintSolver());
    else {
        w->setForceUpdateAllAabbs(false);
        w->setGravity(gravity);
    }
    btBoxShape floor(btVector3(50, 0.5f, 50));
    btBoxShape cube(btVector3(0.35f,0.35f,0.35f));
    btSphereShape sphere(0.17f);
    btVector3 inertia;
    cube.calculateLocalInertia(1.f, inertia);
    std::vector<std::unique_ptr<btRigidBody>> bodies;
    for (int i=0; i<=48; ++i) {
        auto* shape = i ? &cube : &floor;
        auto* body = new btRigidBody(i ? 1.f : 0.f, nullptr, shape, i ? inertia : btVector3(0,0,0));
        bodies.emplace_back(body);
        body->setUserIndex(i);
        btTransform t = btTransform::getIdentity();
        if (!i) t.setOrigin(btVector3(0,-0.5f,0));
        else t.setOrigin(btVector3(((i-1)%6)-2.5f, 1.5f+((i-1)/24)*1.2f, ((i-1)/6)%4-1.5f));
        body->setWorldTransform(t);
        if (direct) attach(w.get(),body,false,true);
        else w->addRigidBody(body,1,-1);
    }
    std::unique_ptr<btTypedConstraint> joint;
    auto detach = [&]() {
        if (direct) attach(w.get(),joint.get(),true,false);
        else w->removeConstraint(joint.get());
        joint.reset();
    };
    int hits=0, contacts=0;
    for (int t=0; t<480; ++t) {
        int kind=t/96;
        if (t%96==0) {
            if (joint) detach();
            joint.reset(constraint(direct,kind,*bodies[1],*bodies[2]));
            if (direct) attach(w.get(),joint.get(),true,true);
            else w->addConstraint(joint.get(),true);
        }
        auto verify = [&](btTransform* x=nullptr, btTransform* y=nullptr, void** motors=nullptr,
                          btVector3* axis=nullptr, btVector3* low=nullptr, btVector3* high=nullptr) {
            check_joint(joint.get(),joint->getConstraintType(),&joint->getRigidBodyA(),
                        &joint->getRigidBodyB(),x,y,motors,t%3,axis,low,high);
        };
        if (kind == 1) {
            auto* h = static_cast<btHingeConstraint*>(joint.get());
            scalar(h->getLowerLimit());
            scalar(h->getUpperLimit());
            if (direct) verify(&h->getAFrame());
        } else if (kind == 2 || kind == 3) {
            auto* six = static_cast<btGeneric6DofConstraint*>(joint.get());
            btVector3 axis, lo, hi;
            lo.setW(17);
            hi.setW(-3);
            if (direct) {
                void* motors[] = {six->getTranslationalLimitMotor(),six->getRotationalLimitMotor(t%3)};
                verify(&six->getFrameOffsetA(),&six->getFrameOffsetB(),motors,&axis,&lo,&hi);
            } else {
                axis = six->getAxis(t%3);
                six->getAngularLowerLimit(lo);
                six->getAngularUpperLimit(hi);
            }
            vector(axis);
            vector(lo);
            vector(hi);
            assert(lo.w()==17 && hi.w()==-3);
        } else if (direct) verify();
        if (t%61==0) {
            auto& b = *bodies[(t+9)%48+1];
            b.activate();
            b.applyCentralImpulse(btVector3(.05f,1.5f,.15f));
        }
        btTransform a = btTransform::getIdentity(), b = a;
        a.setOrigin(btVector3(float(t%17)/5-1.6f, 7, 0.5f));
        b.setOrigin(btVector3(.5f, -2, .5f));
        Ray ray(a.getOrigin(),b.getOrigin());
        Cast cast(a.getOrigin(),b.getOrigin());
        int steps = 0;
        if (direct) steps = advance(w.get(), &a, &b, &cast, &ray, &sphere);
        else {
            w->updateAabbs();
            w->rayTest(a.getOrigin(), b.getOrigin(), ray);
            w->convexSweepTest(&sphere,a,b,cast);
            steps = w->stepSimulation(1.f/120,1,1.f/120);
        }
        assert(steps == 1);
        hits += ray.hasHit() && cast.hasHit();
        out.push_back(id(ray.m_collisionObject));
        scalar(ray.m_closestHitFraction);
        out.push_back(id(cast.m_hitCollisionObject));
        scalar(cast.m_closestHitFraction);
        out.push_back(dispatcher->getNumManifolds());
        for (int i=0; i<dispatcher->getNumManifolds(); ++i) {
            auto* m = dispatcher->getManifoldByIndexInternal(i);
            out.push_back(id(m->getBody0()));
            out.push_back(id(m->getBody1()));
            out.push_back(m->getNumContacts());
            for (int j=0; j<m->getNumContacts(); ++j) {
                ++contacts;
                auto& p = m->getContactPoint(j);
                scalar(p.getDistance());
                scalar(p.getAppliedImpulse());
                vector(p.getPositionWorldOnA());
                vector(p.getPositionWorldOnB());
            }
        }
        for (auto& body : bodies) {
            vector(body->getWorldTransform().getOrigin());
            for (int row=0; row<3; ++row) vector(body->getWorldTransform().getBasis()[row]);
            vector(body->getLinearVelocity());
            vector(body->getAngularVelocity());
            out.push_back(body->getActivationState());
        }
    }
    assert(hits == 480 && contacts > 1000);
    detach();
    for (auto& body : bodies) {
        if (direct) attach(w.get(),body.get(),false,false);
        else w->removeRigidBody(body.get());
    }
    if (direct) shutdown_world(w.get());
    else {
        broadphase.resetPool(dispatcher);
        w->getConstraintSolver()->reset();
    }
    return out;
}

void check_worlds() {
    Trace first;
    for (int threads : {1,2,4}) {
        auto* jobs = threads == 1 ? btGetSequentialTaskScheduler() : btCreateDefaultTaskScheduler();
        btSetTaskScheduler(jobs);
        jobs->setNumThreads(threads);
        if (threads == 1) {
            const auto ordinary = run(false, threads, false);
            assert(run(true, threads, false) == ordinary);
            std::printf("Matched %zu ordinary world values\n", ordinary.size());
        }
        const auto expected = run(false,threads,true);
        const auto actual = run(true,threads,true);
        assert(actual == expected);
        std::printf("Matched %zu ordered parallel world values on %d thread%s\n",
                    actual.size(), threads, threads == 1 ? "" : "s");
        if (first.empty()) first = actual;
        if (first != actual) {
            std::size_t i=0;
            while (i < actual.size() && i < first.size() && actual[i] == first[i]) ++i;
            std::fprintf(stderr, "Worker mismatch at %zu (lengths %zu/%zu)\n", i, first.size(), actual.size());
            std::abort();
        }
        btSetTaskScheduler(btGetSequentialTaskScheduler());
        if (threads != 1) delete jobs;
    }
}
