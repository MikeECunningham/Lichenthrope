// Floating-point state belongs to the OS thread, including on workers
// borrowed from other subsystems. Set it before calling any Rust code.
#include <cfenv>
#include <cstdlib>
namespace {
struct BulletFpScope final {
    std::fenv_t saved;
    BulletFpScope() {
        if (std::fegetenv(&saved) || std::fesetenv(FE_DFL_ENV)) std::abort();
    }
    ~BulletFpScope() { if (std::fesetenv(&saved)) std::abort(); }
    BulletFpScope(const BulletFpScope&) = delete;
    BulletFpScope& operator=(const BulletFpScope&) = delete;
};
}
