// Standalone solver trace for impulse_regression.py. A serial dispatcher
// holds pair order fixed while the MT world runs island and constraint jobs.
#include <btBulletDynamicsCommon.h>
#include <BulletCollision/CollisionDispatch/btSimulationIslandManager.h>
#include <BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.h>
#include <BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h>
#include <LinearMath/btThreads.h>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <memory>
#include <vector>

static void record(float f) {
    if (!std::isfinite(f) || std::fwrite(&f, sizeof(f), 1, stdout) != 1) std::abort();
}

static void record(const btVector3& v) {
    for (int i = 0; i < 3; ++i) record(v[i]);
}

// Stress job order even when there is only one hardware worker available.
struct Reverse : btITaskScheduler {
    Reverse() : btITaskScheduler("reverse") {}
    int getMaxNumThreads() const override { return 1; }
    int getNumThreads() const override { return 1; }
    void setNumThreads(int) override {}
    void parallelFor(int begin, int end, int, const btIParallelForBody& op) override {
        for (int i = end; i > begin; --i) op.forLoop(i - 1, i);
    }
    btScalar parallelSum(int begin, int end, int, const btIParallelSumBody& op) override {
        btScalar value = 0.f;
        for (int i = end; i > begin; --i) value += op.sumLoop(i - 1, i);
        return value;
    }
};

enum Mode { TwoAxes = 1, Interleave = 2, Shuffle = 4, Platform = 16, LockX = 32, Gyro = 64 };

static void scene(bool large, int mode, bool perturb) {
    btDefaultCollisionConfiguration config;
    btCollisionDispatcher dispatcher(&config);
    btDbvtBroadphase broadphase;
    btSequentialImpulseConstraintSolverMt parallel;
    btConstraintSolverPoolMt pool(btGetTaskScheduler()->getNumThreads());
    btDiscreteDynamicsWorldMt world(&dispatcher, &broadphase, &pool, large ? &parallel : nullptr, &config);
    world.getSimulationIslandManager()->setSplitIslands(!large);
    world.setGravity(btVector3(0, -10, 0));
    auto& info = world.getSolverInfo();
    info.m_numIterations = 7;
    info.m_solverMode = SOLVER_SIMD | SOLVER_USE_WARMSTARTING;
    if (mode & TwoAxes) info.m_solverMode |= SOLVER_USE_2_FRICTION_DIRECTIONS;
    if (mode & Interleave) info.m_solverMode |= SOLVER_INTERLEAVE_CONTACT_AND_FRICTION_CONSTRAINTS;
    if (mode & Gyro) {
        info.m_maxGyroscopicForce=.05f;
        info.m_solverMode |= SOLVER_ENABLE_FRICTION_DIRECTION_CACHING |
            SOLVER_DISABLE_VELOCITY_DEPENDENT_FRICTION_DIRECTION;
    }
    if (mode & Shuffle) info.m_solverMode |= SOLVER_RANDMIZE_ORDER;
    info.m_splitImpulse = mode % 3 != 0;
    info.m_leastSquaresResidualThreshold = mode % 5 ? 0.f : 0.002f;

    btBoxShape floor(btVector3(60, .5f, 60)), box(btVector3(.4f, .4f, .4f));
    btRigidBody ground(0, nullptr, &floor);
    ground.setWorldTransform(btTransform(btQuaternion::getIdentity(), btVector3(0, -.5f, 0)));
    if (mode & Platform) {
        ground.setCollisionFlags(ground.getCollisionFlags() | btCollisionObject::CF_KINEMATIC_OBJECT);
        ground.setActivationState(DISABLE_DEACTIVATION);
    }
    world.addRigidBody(&ground);

    uint32_t seed = 14567081;
    auto random = [&] {
        seed = seed * 1664525u + 1013904223u;
        return float(seed >> 8) / 2097152.f - 4.f;
    };
    auto vector = [&] {
        const float x = random(), y = random(), z = random();
        return btVector3(x, y, z);
    };

    // 180 three-row joints cross the old 400-row feedback job boundary.
    constexpr int count = 540;
    std::vector<btJointFeedback> feedback(count / 3);
    std::vector<std::unique_ptr<btRigidBody>> bodies;
    std::vector<std::unique_ptr<btPoint2PointConstraint>> joints;
    std::vector<std::unique_ptr<char[]>> padding;
    for (int i = 0; i < count; ++i) {
        if (perturb) padding.emplace_back(new char[136 * (i % 13 + 1)]);
        const auto inertia = vector().absolute() + btVector3(.1f, .1f, .1f);
        auto* body = new btRigidBody(1.f + i * .1f, nullptr, &box, inertia);
        bodies.emplace_back(body);
        const btVector3 origin((i % 5 - 2) * .8f, (i % 15 / 5) * .786f + .36f,
                               random() * .021f + (i / 15 - 18) * 3.f);
        body->setWorldTransform(btTransform(btQuaternion(btVector3(0, 0, 1), random() * .025f), origin));
        body->setFriction(.75f);
        body->setRollingFriction(.045f);
        body->setSpinningFriction(.05f);
        body->setRestitution(.25f);
        if (mode & Gyro) {
            body->setFlags((i%8)<<1);
            if (i%2) body->setCollisionFlags(body->getCollisionFlags() | btCollisionObject::CF_HAS_FRICTION_ANCHOR);
        }
        body->setLinearVelocity(vector() * .3f);
        body->setAngularVelocity(vector() * .4f);
        body->applyCentralForce(vector());
        body->applyTorque(vector());
        if (i % 4 == 0) body->setAnisotropicFriction(btVector3(.7f, .2f, .4f), 3);
        if (i % 6 == 0) body->setContactStiffnessAndDamping(150.f, 2.f);
        if ((mode & LockX) && i % 7 == 0) body->setLinearFactor(btVector3(0, 1, 1));
        world.addRigidBody(body);
        if (i % 3 == 1) {
            auto* joint = new btPoint2PointConstraint(*bodies[i - 1], *body,
                                                        btVector3(.4f, 0, 0), btVector3(-.4f, 0, 0));
            joints.emplace_back(joint);
            joint->setJointFeedback(&feedback[i / 3]);
            if (i == 1) joint->setOverrideNumSolverIterations(10);
            if (i == 4) joint->setBreakingImpulseThreshold(3.f);
            world.addConstraint(joint, true);
        }
    }

    for (int step = 0; step < 13; ++step) {
        if (mode & Platform) {
            ground.setWorldTransform(btTransform(btQuaternion::getIdentity(), btVector3(step * .001f, -.5f, 0)));
        }
        world.stepSimulation(1.f / 120.f, 0, 1.f / 120.f);
        for (auto& body : bodies) {
            const auto& transform = body->getWorldTransform();
            record(transform.getOrigin());
            for (int axis = 0; axis < 3; ++axis) record(transform.getBasis()[axis]);
            record(body->getLinearVelocity());
            record(body->getAngularVelocity());
        }
        for (const auto& item : feedback) {
            record(item.m_appliedForceBodyA);
            record(item.m_appliedTorqueBodyB);
        }
        for (const auto& joint : joints) record(joint->internalGetAppliedImpulse());
        record(ground.getLinearVelocity());
        record(ground.getAngularVelocity());
        if (mode & Platform) record(ground.getUpdateRevisionInternal());
    }
    for (auto& joint : joints) world.removeConstraint(joint.get());
    for (auto& body : bodies) world.removeRigidBody(body.get());
    world.removeRigidBody(&ground);
}

int main(int argc, char** argv) {
    if (argc != 4) return 2;
    const int workers = std::atoi(argv[1]);
    Reverse reverse;
    auto* scheduler = workers ? btCreateDefaultTaskScheduler() : &reverse;
    if (!scheduler) return 3;
    btSetTaskScheduler(scheduler);
    if (workers) {
        scheduler->setNumThreads(workers);
        if (scheduler->getNumThreads() != workers) return 77;
    }
    btSequentialImpulseConstraintSolverMt::s_minimumContactManifoldsForBatching = 1;
    btSequentialImpulseConstraintSolverMt::s_minBatchSize = 2;
    scene(std::atoi(argv[2]) != 0, std::atoi(argv[3]), std::getenv("MALLOC_PERTURB_") != nullptr);
    btSetTaskScheduler(nullptr);
    if (workers) delete scheduler;
}
