// Test executable only. Rename both public symbols from the reference source
// so its constructor and vtable cannot be satisfied by the Rust definitions.
#include <atomic>
#include <cstdio>
#include <new>
#define btSequentialImpulseConstraintSolver LichReferenceSolver
#define gNumSplitImpulseRecoveries lich_test_split_count
#include "BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.cpp"
#undef btSequentialImpulseConstraintSolver
#undef gNumSplitImpulseRecoveries

struct Probe final : LichReferenceSolver {
    btScalar solveGroup(btCollisionObject **bodies, int nb, btPersistentManifold **pairs,
                        int np, btTypedConstraint **joints, int nj, const btContactSolverInfo &info,
                        btIDebugDraw *draw, btDispatcher *dispatcher) override {
        // Count active contacts on an articulated body. A linked but unused
        // solver or an empty broadphase pair must not pass this comparison.
        if (nj > 1) {
            static std::atomic<unsigned> flight{0}, touching{0};
            int contacts = 0;
            for (int i = 0; i < np; ++i)
                contacts += pairs[i]->getNumContacts();
            auto &count = contacts ? touching : flight;
            if (count.fetch_add(1, std::memory_order_relaxed) == 0)
                std::fprintf(stderr, "Reference solver %s: %d bodies, %d constraints, %d contacts\n",
                             contacts ? "touching" : "flight", nb, nj, contacts);
        }
        return LichReferenceSolver::solveGroup(bodies, nb, pairs, np, joints, nj, info, draw, dispatcher);
    }
};

static_assert(sizeof(Probe) == 408, "solver layout changed");
extern "C" void lich_differential_solver(void *storage) {
    ::new (storage) Probe();
}
