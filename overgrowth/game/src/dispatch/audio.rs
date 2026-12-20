//! SDK member signatures for audio. See the member constants in game/abi.
use crate::Ptr;

dispatch! {
    "audio";
    ambient_sound_set_volume[14](a0: f32);
    audio_emitter_get_pitch_multiplier[9]() -> f32;
    audio_emitter_is_transient[20]() -> bool;
    audio_emitter_get_volume[10]() -> f32;
    audio_emitter_set_occlusion_position[18](a0: Ptr);
    audio_emitter_set_pitch_multiplier[13](a0: f32);
    audio_emitter_set_position[17](a0: Ptr);
    audio_emitter_set_velocity[16](a0: Ptr);
    audio_emitter_set_volume[14](a0: f32);
    audio_emitter_set_volume_mult[15](a0: f32);
    audio_emitter_unsubscribe[11]();
    audio_streamer_required_buffers[22]() -> u64;
    audio_streamer_stop[23]();
    audio_streamer_update[21](a0: Ptr);
    base_loader_get_channels[4]() -> u64;
    base_loader_get_pcm_pos[8]() -> i64;
    base_loader_get_sample_count[3]() -> u64;
    base_loader_get_sample_rate[5]() -> i32;
    base_loader_is_at_end[7]() -> bool;
    base_loader_rewind[6]() -> i32;
    base_loader_set_pcm_pos[9](a0: i64);
    base_loader_stream_buffer_int16[2](a0: Ptr, a1: i32) -> i32;
    basic_link_get_audio_emitter[6]() -> Ptr;
    basic_link_stop[4]();
    basic_link_update[2](a0: f32, a1: u32);
    ogg_loader_get_channels[4]() -> u64;
    ogg_loader_get_sample_count[3]() -> u64;
    ogg_loader_get_sample_rate[5]() -> i32;
    ogg_loader_stream_buffer_int16[2](a0: Ptr, a1: i32) -> i32;
    played_interface_channels[7]() -> i32;
    played_interface_get_pcm_count[5]() -> i64;
    played_interface_get_pcm_pos[3]() -> i64;
    played_interface_sample_rate[6]() -> i32;
    played_interface_set_pcm_pos[4](a0: i64);
    played_interface_update[2](a0: Ptr);
    played_song_interface_get_gain[11]() -> f32;
    played_song_interface_is_at_end[9]() -> bool;
    played_song_interface_rewind[8]();
    played_song_interface_set_gain[10](a0: f32);
    soundtrack_set_volume[14](a0: f32);
    audio_emitter_get_direction[4](a0: Ptr);
    audio_emitter_get_position[3](a0: Ptr) -> bool;
    audio_emitter_get_velocity[5]() -> Ptr;
    audio_emitter_keep_playing[2]() -> bool;
    basic_link_is_transient[5]() -> bool;
    basic_link_update_position[3]();
    filter_apply[1](a0: Ptr, a1: Ptr);
    filter_load[0](a0: Ptr) -> bool;
}

pub(crate) unsafe fn filter_in_place(filter: Ptr, samples: Ptr) {
    unsafe { filter_apply(filter, samples, crate::NULL) }
}
