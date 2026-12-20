"""Isolate Bullet's optional shuffled solve from worker and pool history."""

SOURCE = "Projects/bullet3-2.89/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.cpp"


def patch_pool(source: str) -> str:
    # Only the C++ reference in the comparison harness uses this change.
    marker = "\tThreadSolver* ts = getAndLockThreadSolver();\n"
    if source.count(marker) != 1:
        raise ValueError(f"Review solver pool checkout in {SOURCE}")
    return source.replace(marker, marker + """\
    // The pool lock protects the whole solve. Every independent group starts
    // with Bullet's default seed, regardless of who last held this solver.
    if ((info.m_solverMode & SOLVER_RANDMIZE_ORDER) &&
        ts->solver->getSolverType() == BT_SEQUENTIAL_IMPULSE_SOLVER)
        ts->solver->reset();
""")
