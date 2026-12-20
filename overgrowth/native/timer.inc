// Copyright 2022 Wolfire Games LLC. Apache-2.0. Timer ABI for Lichenthrope.
#include <cstddef>
static_assert(sizeof(TimedSlowMotionLayer) == 12 &&
              offsetof(TimedSlowMotionLayer, start_time) == 4 &&
              offsetof(TimedSlowMotionLayer, target_time_scale) == 8, "Timer layer ABI");
extern "C" {
uint32_t lich_clock_seed(uint32_t);
uint32_t lich_sim_millis(uint32_t);
int lich_steps(uint32_t, uint32_t*, double*, float*, int, float);
void lich_frame_sample(uint64_t*, uint64_t);
uint64_t lich_frame_span(const uint64_t*, int);
float lich_frame_average(const uint64_t*);
float lich_interp(float, int, int);
float lich_render_time(float, float, float, bool, float);
size_t lich_timer_tick(uint32_t, uint64_t*, float*, float, float*, float, TimedSlowMotionLayer*, size_t);
TimedSlowMotionLayer lich_slow_layer(uint32_t, float, float, float);
}
void Timer::UpdateWallTime() {
    wall_ticks = SDL_TS_GetTicks();
    wall_time = wall_ticks / 1000.0f;
}
void Timer::Update() {
    timed_slow_motion_layers.resize(lich_timer_tick(
        lich_sim_millis(SDL_TS_GetTicks()), &frame_count, &game_time, timestep, &time_scale,
        target_time_scale, timed_slow_motion_layers.data(), timed_slow_motion_layers.size()));
}
float Timer::GetInterpWeight() { return timestep_error; }
float Timer::GetInterpWeightX(int num, int progress) { return lich_interp(timestep_error, num, progress); }
float Timer::GetRenderTime() {
    return lich_render_time(game_time, timestep_error, timestep, render_time_frozen, frozen_render_time);
}
float Timer::GetAverageFrameTime() { return lich_frame_average(frame); }
void Timer::SetStepFrequency(int sims) {
    simulations_per_second = sims;
    last_tick = SDL_TS_GetTicks();
    substep_millis = 0.0;
    timestep_error = 0.0f;
    timestep = 1.0f / sims;
    srand(lich_clock_seed(last_tick));
}
int Timer::GetStepsNeeded(uint32_t tick) {
    return lich_steps(tick, &last_tick, &substep_millis, &timestep_error, simulations_per_second, time_scale);
}
void Timer::ReportFrameForFPSCount() {
    static_assert(NUM_AVERAGED_FRAMES == 30, "Reconcile timer.rs window");
    lich_frame_sample(frame, GetPrecisionTime());
}
int Timer::GetFramesPerSecond() {
    uint64_t ns = ToNanoseconds(lich_frame_span(frame, 0));
    return ns ? int(1000 * NUM_AVERAGED_FRAMES / (ns * 0.000001)) : 0;
}
float Timer::GetFrameTime() { return (ToNanoseconds(lich_frame_span(frame, 0)) * 0.000001f) / NUM_AVERAGED_FRAMES; }
float Timer::GetSlowestFrameTime() { return ToNanoseconds(lich_frame_span(frame, 1)) * 0.000001f; }
float Timer::GetFastestFrameTime() { return ToNanoseconds(lich_frame_span(frame, -1)) * 0.000001f; }
float Timer::GetWallTime() { return wall_time; }
uint32_t Timer::GetWallTicks() { return wall_ticks; }
void Timer::CancelTimedSlowMotion() {
    timed_slow_motion_layers.clear();
    time_scale = target_time_scale;
}
void Timer::AddTimedSlowMotionLayer(float target, float duration, float delay) {
    timed_slow_motion_layers.push_back(lich_slow_layer(lich_sim_millis(SDL_TS_GetTicks()), target, duration, delay));
}
