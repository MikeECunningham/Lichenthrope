// SPDX-License-Identifier: Apache-2.0
// Only the reference header, not the translated game, is linked here.
#include <Internal/config.h>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <iomanip>
#include <random>

extern "C" void extract(const char*, size_t, int*, float*, double*);
extern "C" size_t display(float, char*);

static size_t total;
static void check(const std::string& text) {
    const StringVariant expected(text);
    int i;
    float f;
    double d;
    extract(text.data(), text.size(), &i, &f, &d);
    const auto ff = expected.toNumber<float>();
    const auto dd = expected.toNumber<double>();
    if (i != expected.toNumber<int>() || (i == 1) != expected.toNumber<bool>() ||
        memcmp(&f, &ff, sizeof(f)) || memcmp(&d, &dd, sizeof(d))) {
        std::cerr << "Settings conversion mismatch for " << std::quoted(text) << " "
                  << i << " " << f << " " << d << " vs " << expected.toNumber<int>()
                  << " " << ff << " " << dd << std::endl;
        std::exit(1);
    }
    ++total;
}

int main() {
    std::mt19937 random(109877);
    for (auto s : {"true", "false", " yes", "yes", "true ", "yes!", "1e+",
                   "1e+x", "10.e4", "0x10", "2.5", "1e-500", "+1", "-03",
                   "inf", "-nan", "-2147483648", "2147483648", "1e999",
                   "1.17549435082228750796873653722224568e-38", "\v1"}) check(s);
    check(std::string("1\0.2", 4));
    for (int trial = 0; trial < 100000; ++trial) {
        const uint32_t bits = random();
        float value;
        memcpy(&value, &bits, sizeof(value));
        char buffer[32];
        const std::string actual(buffer, display(value, buffer));
        const auto expected = StringVariant(value).str();
        if (expected != actual) {
            std::cerr << "Formatting 0x" << std::hex << bits << " produced "
                      << actual << " vs " << expected << std::endl;
            return 1;
        }
        check(expected);
        check(std::to_string(static_cast<int>(bits)) + " ticks");
        std::string noise;
        constexpr char symbols[] = "00.00-2389eE+14567+\t\n ,/p\xff";
        for (unsigned length = random() % 39; length; --length)
            noise += symbols[random() % sizeof(symbols)];
        check(noise);
    }
    std::cout << "Settings matched " << total << " prefixes and 100000 bit patterns.\n";
}
