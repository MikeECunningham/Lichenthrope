// Source/Online/clock_sync.cpp, Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0
#include <cstddef>
namespace {
struct ClockSample { double rtt, offset; };
struct ClockWindow {
    ClockSample samples[ClockSync::kMaxSamples]{};
    size_t count = 0;
    template<class Queue>
    explicit ClockWindow(const Queue& queue) {
        for (const auto& s : queue) samples[count++] = {s.rtt, s.offset};
    }
};
static_assert(ClockSync::kMaxSamples == 16, "Review clock_sync.rs window size");
extern "C" {
    double lich_online_clock_ms();
    int lich_sync_sample(double, double, double, size_t, ClockSample*);
    double lich_sync_min_rtt(const ClockWindow*);
    double lich_sync_rtt(const ClockWindow*);
    double lich_sync_offset(const ClockWindow*);
}
}  // namespace

double OnlineClockMs() { return lich_online_clock_ms(); }

void ClockSync::AddSample(double t0, double t1, double t2) {
    ClockSample sample;
    int discard = lich_sync_sample(t0, t1, t2, samples_.size(), &sample);
    if (discard < 0) return;
    samples_.push_back({sample.rtt, sample.offset});
    while (discard-- > 0) samples_.pop_front();
}
double ClockSync::MinRtt() const {
    const ClockWindow window(samples_);
    return lich_sync_min_rtt(&window);
}
double ClockSync::Rtt() const {
    const ClockWindow window(samples_);
    return lich_sync_rtt(&window);
}
double ClockSync::Offset() const {
    const ClockWindow window(samples_);
    return lich_sync_offset(&window);
}
