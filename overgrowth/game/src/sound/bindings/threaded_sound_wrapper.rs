// Imports for Sound/threaded_sound_wrapper. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::sound::sound::sound_dispose as sound_dispose;
pub(super) use crate::sound::sound::sound_update_game_timestep as sound_update_game_timestep;
pub(super) use crate::sound::sound::sound_update_game_timescale as sound_update_game_timescale;
pub(super) use crate::sound::sound::sound_set_air_whoosh as sound_set_air_whoosh;
pub(super) use crate::sound::sound::sound_play_group as sound_play_group;
pub(super) use crate::sound::sound::sound_create_handle as sound_create_handle;
pub(super) use crate::sound::sound::sound_set_position as sound_set_position;
pub(super) use crate::sound::sound::sound_translate_position as sound_translate_position;
pub(super) use crate::sound::sound::sound_set_velocity as sound_set_velocity;
pub(super) use crate::sound::sound::sound_set_pitch as sound_set_pitch;
pub(super) use crate::sound::sound::sound_set_volume as sound_set_volume;
pub(super) use crate::sound::sound::sound_stop as sound_stop;
pub(super) use crate::sound::sound::sound_add_music as sound_add_music;
pub(super) use crate::sound::sound::sound_remove_music as sound_remove_music;
pub(super) use crate::sound::sound::sound_queue_segment as sound_queue_segment;
pub(super) use crate::sound::sound::sound_transition_to_segment as sound_transition_to_segment;
pub(super) use crate::sound::sound::sound_transition_to_song as sound_transition_to_song;
pub(super) use crate::sound::sound::sound_set_segment as sound_set_segment;
pub(super) use crate::sound::sound::sound_set_layer_gain as sound_set_layer_gain;
pub(super) use crate::sound::sound::sound_set_song as sound_set_song;
pub(super) use crate::sound::sound::sound_add_ambient_triangle as sound_add_ambient_triangle;
pub(super) use crate::sound::sound::sound_clear_transient as sound_clear_transient;
pub(super) use crate::sound::sound::sound_set_music_volume as sound_set_music_volume;
pub(super) use crate::sound::sound::sound_set_master_volume as sound_set_master_volume;
pub(super) use crate::sound::sound::sound_set_occlusion_position as sound_set_occlusion_position;
pub(super) use crate::sound::sound::sound_load_sound_file as sound_load_sound_file;
pub(super) use crate::sound::sound::sound_enable_layered_soundtrack_limiter as sound_enable_layered_soundtrack_limiter;
pub(super) use crate::sound::sound::sound_update as sound_update;
pub(super) use crate::sound::sound::sound_is_handle_valid as sound_is_handle_valid;
pub(super) use crate::sound::threaded_sound_wrapper::threaded_sound_dispose as threaded_sound_dispose;

pub(super) use crate::sdk::drop_vector as drop_vector;
pub(super) use crate::sound::sound::sound_get_used_device as sound_get_used_device;
pub(super) use crate::sound::sound::sound_get_available_devices as sound_get_available_devices;
pub(super) use crate::host_time::ticks as sdl_ts_get_ticks;
pub(super) use crate::host_time::name as name_current_thread;

pub(super) use crate::sound::sound::sound_update_listener as sound_update_listener;
pub(super) use crate::runtime::c_string::copy_terminated as strscpy;
pub(super) use crate::view::factory::sound as new_sound;
pub(super) use crate::view::initial::thread as init_thread;

pub(super) use crate::sound::sound::delete as delete_sound;
