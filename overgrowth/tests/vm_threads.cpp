// Check cold publication separately from the original SDK, whose contract
// requires asPrepareMultithread on one thread before starting any workers.
#include "as_thread.h"
#include <cstdio>
#include <cstdlib>
#include <vector>
#include <thread>
#include <pthread.h>

static void check(bool ok) {
    if (!ok) std::abort();
}

static int cleanup_active() {
    check(asGetActiveContext() != nullptr);
    return asThreadCleanup();
}

int main(int argc, char **) {
    check(asGetThreadManager() == nullptr);
    auto *engine = asCreateScriptEngine();
    check(engine->RegisterGlobalFunction("int cleanup()", asFUNCTION(cleanup_active), asCALL_CDECL) >= 0);
    auto *mod = engine->GetModule("thread", asGM_ALWAYS_CREATE);
    check(mod->AddScriptSection("s", "int run() { return cleanup(); }") >= 0);
    check(mod->Build() >= 0);
    auto *ctx = engine->CreateContext();
    check(ctx->Prepare(mod->GetFunctionByName("run")) >= 0);
    check(ctx->Execute() == asEXECUTION_FINISHED);
    check(int(ctx->GetReturnDWord()) == asCONTEXT_ACTIVE);
    ctx->Release();
    engine->ShutDownAndRelease();
    check(asGetThreadManager() == nullptr);

    constexpr int workers = 8;
    constexpr int epochs = 100;
    pthread_barrier_t barrier;
    check(!pthread_barrier_init(&barrier, nullptr, workers));
    asIThreadManager *managers[workers];
    asCThreadLocalData *locals[workers];
    int count = 0;
    const bool cold = argc > 1;
    if (!cold) check(asPrepareMultithread() == 0);
    std::vector<std::thread> threads;
    for (int id = 0; id < workers; ++id) {
        threads.emplace_back([&, id] {
            for (int i = 0; i < epochs; ++i) {
                if (cold) check(asGetThreadManager() == nullptr);
                pthread_barrier_wait(&barrier);
                check(asPrepareMultithread() == 0);
                managers[id] = asGetThreadManager();
                locals[id] = asCThreadManager::GetLocalData();
                check(locals[id] && managers[id]);
                check(asPrepareMultithread(managers[id]) == asINVALID_ARG);
                asAcquireExclusiveLock();
                ++count;
                asReleaseExclusiveLock();
                pthread_barrier_wait(&barrier);
                asAcquireSharedLock();
                check(count == workers * (i + 1));
                asReleaseSharedLock();
                for (int j = 0; j < workers; ++j) {
                    check(managers[id] == managers[j]);
                    if (id != j) check(locals[id] != locals[j]);
                }
                check(locals[id] == asCThreadManager::GetLocalData());
                pthread_barrier_wait(&barrier);
                check(asThreadCleanup() == 0);
                check(asThreadCleanup() == 0);
                asUnprepareMultithread();
                pthread_barrier_wait(&barrier);
            }
        });
    }
    for (auto &t: threads) t.join();
    if (!cold) asUnprepareMultithread();
    check(asGetThreadManager() == nullptr);
    check(!pthread_barrier_destroy(&barrier));
    std::printf("protected active context, %d thread lifetimes\n", count);
}
