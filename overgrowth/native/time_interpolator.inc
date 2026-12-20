static_assert(sizeof(Timestamps) == 16 && alignof(Timestamps) == alignof(void*) &&
              sizeof(TimeInterpolator) == 48 &&
              offsetof(TimeInterpolator, virtual_host_walltime) == 16 &&
              offsetof(TimeInterpolator, host_walltime_offset_shift_vel) == 44,
              "TimeInterpolator layout changed");
extern "C" {
    void lich_timestamps_release(Timestamps*);
    void lich_timestamps_reserve(Timestamps*, int);
    void lich_timestamps_push(Timestamps*, float);
    void lich_timestamps_pop(Timestamps*);
    int lich_time_interpolate(TimeInterpolator*, float, float, int, float);
}

Timestamps::Timestamps() : timestamps(nullptr), timestamp_size(0), timestamp_count(0) { SetSize(16); }
Timestamps::~Timestamps() { lich_timestamps_release(this); }
void Timestamps::Clear() { timestamp_count = 0; }
void Timestamps::PushValue(float value) { lich_timestamps_push(this, value); }
void Timestamps::Pop() { lich_timestamps_pop(this); }
void Timestamps::SetSize(int size) { lich_timestamps_reserve(this, size); }
int Timestamps::size() { return timestamp_count; }
float Timestamps::from_begin(int offset) { return timestamps[offset]; }
float Timestamps::from_end(int offset) { return timestamps[timestamp_count - 1 - offset]; }

float TimeInterpolator::offset_shift_coefficient_factor = 5.0f;
int TimeInterpolator::target_window_size = 5;

int TimeInterpolator::Update() {
    int action = lich_time_interpolate(this, timestamps.size() > 1 ? game_timer.GetWallTime() : 0.f,
                                       game_timer.timestep, target_window_size, offset_shift_coefficient_factor);
    if (action == 4) {
        LOGE << "Cannot interpolate identical timestamps" << std::endl;
        return 3;
    }
    if (action == 1) LOGI << "Resetting host_walltime_offset to: " << host_walltime_offset << std::endl;
    return action;
}
