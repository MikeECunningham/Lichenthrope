// C++ UniformRandomBitGenerator facade. Keep libstdc++'s original choice
// of distributions and shuffling algorithm. Each engine owns its Rust state.
#include <random>
#include <cstdint>
#include <mutex>
struct LichTwister {
    uint32_t words[624], next;
};
extern "C" {
bool lich_seed_domain(size_t, uint32_t*);
void lich_mt_init(LichTwister*, uint32_t);
uint32_t lich_mt_draw(LichTwister*);
size_t lich_deal(const double*,size_t,double,bool,LichTwister*,size_t*);
size_t lich_reward_winner(uint32_t,LichTwister*);
bool lich_reward_roll(int,LichTwister*);
}
namespace {
class LichGameRandom {
    LichTwister state{};
    std::mutex lock;
public:
    using result_type = std::mt19937::result_type;
    static constexpr result_type min() { return std::mt19937::min(); }
    static constexpr result_type max() { return std::mt19937::max(); }
    explicit LichGameRandom(size_t domain) {
        uint32_t seed = 0;
        if (!lich_seed_domain(domain, &seed)) seed = std::random_device{}();
        lich_mt_init(&state, seed);
    }
    template<typename F> auto use(F fn) {
        std::lock_guard<std::mutex> guard(lock);
        return fn(&state);
    }
    result_type operator()() {
        std::lock_guard<std::mutex> guard(lock);
        return lich_mt_draw(&state);
    }
};
}
