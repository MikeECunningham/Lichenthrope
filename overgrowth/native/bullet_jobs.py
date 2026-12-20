"""Keep level simulation semantics independent of physics_jobs and core count."""
from hashlib import sha256

SOURCE = "Source/Physics/bullet_jobs.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "a388466a6e6af768aa023bd8fcf95311286de0f173e34bd6c8657b709592773c":
        raise ValueError(f"Review {SOURCE} against the deterministic scheduler")
    source = source.replace("bool enabled = true;", "").replace(
        "class JobsTaskScheduler", "bool enabled = true;\nclass JobsTaskScheduler", 1)
    source = source.replace("return installed && enabled && Jobs::WorkerCount() > 0;", "return installed;")
    source = source.replace("getNumThreads() const override { return Jobs::WorkerCount() + 1;",
                            "getNumThreads() const override { return enabled ? Jobs::WorkerCount() + 1 : 1;")
    source = source.replace("Jobs::ParallelFor(n, grainSize,", """if (!enabled || !Jobs::WorkerCount()) {
            body.forLoop(iBegin,iEnd);
            return;
        }
        Jobs::ParallelFor(n, grainSize,""")
    # btParallelSum uses the fixed range reducer, which calls parallelFor.
    start = source.index("    // Each chunk")
    end = source.index("\n};", start)
    return source[:start] + """
    btScalar parallelSum(int begin,int end,int grain,const btIParallelSumBody& body) override {
        return btParallelSum(begin,end,grain,body);
    }
""" + source[end:]
