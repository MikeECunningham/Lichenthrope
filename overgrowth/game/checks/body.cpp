// Differential reference for game-visible Bullet 2.89 fields.
#include <btBulletDynamicsCommon.h>
#include <array>
#include <cassert>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>

using Info = btRigidBody::btRigidBodyConstructionInfo;
extern "C" btRigidBody* make(void*, btCollisionShape*, const btVector3*);
extern "C" void destroy(btRigidBody*);
extern "C" void change_shape(btCollisionObject*, btCollisionShape*);
extern "C" int step(btRigidBody*, const btQuaternion*, const btVector3*, const btVector3*,
                    const btVector3*, const float*, btQuaternion*, btMatrix3x3*, btVector3*, int);
struct Tracking : btCollisionObject {
    int calls = 0;
    void setCollisionShape(btCollisionShape* s) override {
        ++calls;
        btCollisionObject::setCollisionShape(s);
    }
};

extern "C" void* fill(void*, void*, int);
extern "C" void check_contact(btDispatcher*, btPersistentManifold*, btCollisionObject*,
                                btCollisionObject*, int, btManifoldPoint*, const btVector3*, const btVector3*);

template<size_t N>
static void grow() {
    using Entry = std::array<unsigned char, N>;
    btAlignedObjectArray<Entry> records;
    Entry seed{};
    for (int i=0; i<8192; ++i) {
        for (size_t j=0; j<N; ++j) seed[j] = (113*i + 17*j) & 255;
        if (i & 1) {
            records.push_back(seed);
        } else {
            void* result = fill(&records, &seed, N);
            assert(result == &records[i]);
        }
        assert(records.size() == i+1);
    }
    // The incoming item refers to the storage freed by the next reserve.
    assert(records.capacity() == records.size());
    void* copy = fill(&records, &records[50], N);
    assert(copy == &records[8192] && records[50] == records[8192]);
    for (int i=0; i<8192; ++i) {
        for (size_t j=0; j<N; ++j) assert(records[i][j] == ((113*i + 17*j) & 255));
    }
}

static void check_cache(btCollisionObject* a, btCollisionObject* b) {
    btDefaultCollisionConfiguration config;
    btCollisionDispatcher dispatch(&config);
    auto* m = dispatch.getNewManifold(a, b);
    for (int i=0; i<4; ++i) {
        btVector3 p(i, 0, 0);
        btManifoldPoint value(p, p, btVector3(0, 1, 0), -0.001f);
        assert(m->addManifoldPoint(value) == i);
        auto& point = m->getContactPoint(i);
        point.m_lifeTime = 93-i;
        point.m_appliedImpulse = float(i+1);
        check_contact(&dispatch, m, a, b, i, &point,
                      &point.getPositionWorldOnA(), &point.getPositionWorldOnB());
    }
    dispatch.releaseManifold(m);
    assert(!dispatch.getNumManifolds());
}

static int sample;
template<class T>
void check(const T& actual, const T& reference, const char* label) {
    if (std::memcmp(&actual, &reference, sizeof(T))) {
        std::fprintf(stderr, "Sample %d differs in %s\n", sample, label);
        std::abort();
    }
}
void check_surfaces();
void check_shapes();
void check_worlds();
int main() {
    btBoxShape box(btVector3(1, 1, 1));
    Tracking tracking;
    change_shape(&tracking, &box);
    assert(tracking.calls == 1 && tracking.getCollisionShape() == &box);
    btVector3 inertia(0.25f,1.75f,3.f);
    alignas(Info) unsigned char storage[sizeof(Info)];
    btRigidBody* actual = make(storage, &box, &inertia);
    btRigidBody expected(Info(3.5f, nullptr, &box, inertia));
    std::mt19937 random(1243);
    auto number = [&]() { return float(int(random() % 8193) - 4096) / 711.f; };
    auto vector = [&]() { return btVector3{number(), number(), number()}; };
    for (sample = 0; sample < 65536; ++sample) {
        if (sample % 17 == 0) {
            const auto l = vector(), a = vector();
            for (auto* b : {actual, &expected}) {
                b->setLinearFactor(l);
                b->setAngularFactor(a);
                b->clearForces();
                b->forceActivationState(ISLAND_SLEEPING);
            }
        }
        btQuaternion q{number(), number(), number(), number()};
        if (sample < 4) {
            q.setValue(0, 0, 0, 0);
            q[sample] = 1;
        }
        auto p = vector(), v = vector(), w = vector();
        float gl[16];
        for (auto& n : gl) n = number();
        btQuaternion observed;
        btMatrix3x3 inv;
        btVector3 column;
        const int state = step(actual, &q, &p, &v, &w, gl, &observed, &inv, &column, sample);
        expected.setWorldTransform(btTransform(q, p));
        const auto& world = expected.getWorldTransform();
        check(observed, world.getRotation(), "rotation");
        check(inv, world.getBasis().inverse(), "inverse");
        check(column, inv.getColumn(sample % 3), "column");
        btTransform previous;
        previous.setFromOpenGLMatrix(gl);
        expected.setInterpolationWorldTransform(previous);
        expected.setLinearVelocity(v);
        expected.setAngularVelocity(w);
        expected.setAngularVelocity(expected.getAngularVelocity());
        expected.applyForce(v, p);
        expected.applyTorque(w);
        expected.activate(sample % 3 != 0);
        expected.setCcdSweptSphereRadius(1.f / 11);
        expected.setCcdMotionThreshold(0.23f);
        expected.setFriction(0.4f);
        expected.setRestitution(0.75f);
        expected.setSleepingThresholds(0.6f, 0.9f);
        expected.setCollisionFlags(expected.getCollisionFlags() | 8);
        expected.setUserPointer(&column);
        assert(state == expected.getActivationState());
#define SAME(name) check(actual->get##name(), expected.get##name(), #name)
        SAME(UpdateRevisionInternal);
        SAME(WorldTransform);
        SAME(InterpolationWorldTransform);
        SAME(LinearVelocity);
        SAME(AngularVelocity);
        SAME(InvMass);
        SAME(InvInertiaTensorWorld);
        SAME(TotalForce);
        SAME(TotalTorque);
        SAME(CcdMotionThreshold);
        SAME(CcdSweptSphereRadius);
        SAME(Friction);
        SAME(Restitution);
        SAME(LinearSleepingThreshold);
        SAME(AngularSleepingThreshold);
        SAME(CollisionFlags);
        SAME(UserPointer);
    }
    grow<16>();
    grow<32>();
    grow<40>();
    check_cache(&expected, actual);
    destroy(actual);
    destroy(nullptr);
    check_shapes();
    check_surfaces();
    check_worlds();
    std::puts("Matched 65536 body sequences, 24579 array insertions and a four-point contact cache");
}
