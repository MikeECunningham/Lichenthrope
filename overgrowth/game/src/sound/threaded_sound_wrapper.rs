//! Sound/threaded_sound_wrapper from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: threaded_sound_wrapper.cpp
//      Developer: Wolfire Games LLC
//         Author: Max Danielsson
//    Description: Wrapper around the entire sound system, allowing all sound to be run
//                  in a separate thread. This is done using a message queue structure and a
//                  synchronized data structure for immediate reads.
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/threaded_sound_wrapper.rs"]
mod ffi;
pub(crate) mod bridge;
pub(crate) mod handles;
mod queue;
use crate::{AssetPath, Ptr, Storage, c_text, playback, text, view};
use queue::{Command, INBOX, Label};

const THREADED_SOUND_THREAD: usize = 0;
const THREADED_SOUND_INITIALIZED: usize = 8;

// Open the device on the mixer thread. Producers can already be posting
// volume changes. They are delivered in FIFO order after discovery.
unsafe fn open_sound(preferred: std::ffi::CString) -> Ptr {
    unsafe {
        ffi::name_current_thread(c_text(c"Sound thread").cast());
        let sound = ffi::new_sound(preferred.as_ptr().cast_mut().cast());
        let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let used = name.create(|p| {
            ffi::sound_get_used_device(p, sound);
        });
        let list = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let devices = list.create(|p| {
            ffi::sound_get_available_devices(p, sound);
        });
        let c_string = |p| std::ffi::CStr::from_ptr(view::characters(p).first.cast()).to_owned();
        bridge::set_devices(bridge::Devices {
            available: view::elements::<32>(devices).iter().map(c_string).collect(),
            used: c_string(used),
        });
        sound
    }
}

// The old mixer entry points take a terminated name. Keep the first NUL
// boundary and the layer gain API's 31-byte maximum, including non-UTF8 names.
unsafe fn label(src: Ptr, limit: usize) -> Label {
    let bytes = unsafe { text::bytes(src) };
    let end = bytes.len().min(limit);
    Label::from_slice(bytes[..end].split(|b| *b == 0).next().unwrap_or_default())
}

fn with_name(bytes: Label, apply: impl FnOnce(Ptr)) {
    let text = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    // SAFETY: the name is constructed in its final address for the duration
    // of the synchronous call, then released while the storage is pinned.
    apply(unsafe {
        text.create(|dst| {
            crate::EngineText::create(dst.cast(), &bytes);
        })
    });
}

fn threaded_sound_loop(preferred: std::ffi::CString) {
    let _audio = crate::job::presentation(true);
    unsafe {
        let sound = open_sound(preferred);
        let mut snapshot = bridge::Snapshot::default();
        let mut pending = std::collections::VecDeque::new();
        // Create can be earlier in the same batch. Resolve the handle at the
        // point of use and keep the local copy alive until the call returns.
        let mut handles = handles::Mixer::default();
        loop {
            let start_time = ffi::sdl_ts_get_ticks();
            while let Some(cmd) = INBOX.next(&mut pending) {
                match cmd {
                    Command::Dispose => {
                        INBOX.return_pending(&mut pending);
                        handles.retain(|_| false);
                        ffi::sound_dispose(sound);
                        ffi::delete_sound(sound);
                        return;
                    }
                    Command::Timestep(step) => ffi::sound_update_game_timestep(sound, step),
                    Command::Timescale(scale) => ffi::sound_update_game_timescale(sound, scale),
                    Command::Whoosh(amount, pitch) => {
                        ffi::sound_set_air_whoosh(sound, amount, pitch)
                    }
                    Command::Listener(pos, vel, facing, up) => {
                        ffi::sound_update_listener(sound, pos, vel, facing, up)
                    }
                    Command::Create(id) => {
                        let handle = ffi::sound_create_handle(sound);
                        handles.assign(id, handle);
                    }
                    Command::Play(id, clip) => clip.with_clip(|data| {
                        crate::sound::sound::sound_play(
                            sound,
                            std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                            data,
                        );
                    }),
                    Command::Group(id, group) => group.with_group(|data| {
                        ffi::sound_play_group(
                            sound,
                            std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                            data,
                        );
                    }),
                    Command::Position(id, mut pos) => ffi::sound_set_position(
                        sound,
                        std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                        (&raw mut pos).cast(),
                    ),
                    Command::Translate(id, mut offset) => ffi::sound_translate_position(
                        sound,
                        std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                        (&raw mut offset).cast(),
                    ),
                    Command::Velocity(id, mut vel) => ffi::sound_set_velocity(
                        sound,
                        std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                        (&raw mut vel).cast(),
                    ),
                    Command::Pitch(id, v) => ffi::sound_set_pitch(
                        sound,
                        std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                        v,
                    ),
                    Command::Volume(id, v) => ffi::sound_set_volume(
                        sound,
                        std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                        v,
                    ),
                    Command::Stop(id) => {
                        ffi::sound_stop(sound, std::ptr::from_mut(&mut handles.resolve(id)).cast())
                    }
                    Command::AddMusic(mut path) => {
                        ffi::sound_add_music(sound, (&raw mut *path).cast())
                    }
                    Command::RemoveMusic(mut path) => {
                        ffi::sound_remove_music(sound, (&raw mut *path).cast())
                    }
                    Command::QueueSegment(name) => {
                        with_name(name, |s| ffi::sound_queue_segment(sound, s))
                    }
                    Command::TransitionToSegment(name) => {
                        with_name(name, |s| ffi::sound_transition_to_segment(sound, s))
                    }
                    Command::TransitionToSong(name) => {
                        with_name(name, |s| ffi::sound_transition_to_song(sound, s))
                    }
                    Command::SetSegment(name) => {
                        with_name(name, |s| ffi::sound_set_segment(sound, s))
                    }
                    Command::SetLayerGain(name, v) => {
                        with_name(name, |s| ffi::sound_set_layer_gain(sound, s, v))
                    }
                    Command::SetSong(name) => with_name(name, |s| ffi::sound_set_song(sound, s)),
                    Command::Ambient(name) => {
                        with_name(name, |s| ffi::sound_add_ambient_triangle(sound, s))
                    }
                    Command::ClearTransient => ffi::sound_clear_transient(sound),
                    Command::MusicVolume(v) => ffi::sound_set_music_volume(sound, v),
                    Command::MasterVolume(v) => ffi::sound_set_master_volume(sound, v),
                    Command::Occlusion(id, mut pos) => ffi::sound_set_occlusion_position(
                        sound,
                        std::ptr::from_mut(&mut handles.resolve(id)).cast(),
                        (&raw mut pos).cast(),
                    ),
                    Command::Load(name) => {
                        with_name(name, |s| ffi::sound_load_sound_file(sound, s))
                    }
                    Command::Limit(val) => ffi::sound_enable_layered_soundtrack_limiter(sound, val),
                }
            }
            ffi::sound_update(sound);
            handles.retain(|mut id| ffi::sound_is_handle_valid(sound, (&raw mut id).cast()));
            super::sound::observe(sound, &mut snapshot);
            bridge::publish(&mut snapshot);
            let duration = ffi::sdl_ts_get_ticks().wrapping_sub(start_time);
            if duration < 16 {
                std::thread::sleep(std::time::Duration::from_millis(u64::from(16 - duration)));
            } else {
                std::thread::yield_now();
            }
        }
    }
}

// ThreadedSound::ThreadedSound
pub(crate) unsafe extern "C" fn initialize_threaded_sound_threaded_sound(this: Ptr) {
    unsafe {
        ffi::init_thread(this.add(THREADED_SOUND_THREAD));
        *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() = false;
    }
}

// ThreadedSound::Initialize
pub(crate) unsafe extern "C" fn threaded_sound_initialize(this: Ptr, preferred_device: Ptr) {
    unsafe {
        let device = std::ffi::CStr::from_ptr(preferred_device.cast()).to_owned();
        if crate::workers::AUDIO.start(move || threaded_sound_loop(device)) {
            *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() = true;
        }
    }
}

// ThreadedSound::~ThreadedSound
pub(crate) unsafe extern "C" fn destroy_threaded_sound_threaded_sound(this: Ptr) {
    unsafe {
        ffi::threaded_sound_dispose(this);
    }
}

// ThreadedSound::Update

// Because this function is called every frame, it's a perfect candidate for
// dealing with return messages from the sound system into the main program thread.
pub(crate) unsafe extern "C" fn threaded_sound_update(_this: Ptr) {
    {}
}

// ThreadedSound::UpdateGameTimestep
pub(crate) extern "C" fn threaded_sound_update_game_timestep(_this: Ptr, timestep: f32) {
    INBOX.send(Command::Timestep(timestep));
}

// ThreadedSound::UpdateGameTimescale
pub(crate) extern "C" fn threaded_sound_update_game_timescale(_this: Ptr, time_scale: f32) {
    INBOX.send(Command::Timescale(time_scale));
}

// ThreadedSound::setAirWhoosh
pub(crate) extern "C" fn threaded_sound_set_air_whoosh(_this: Ptr, amount: f32, pitch: f32) {
    INBOX.send(Command::Whoosh(amount, pitch));
}

// ThreadedSound::updateListener
pub(crate) extern "C" fn threaded_sound_update_listener(
    _this: Ptr,
    pos: crate::view::Components<3>,
    vel: crate::view::Components<3>,
    facing: crate::view::Components<3>,
    up: crate::view::Components<3>,
) {
    INBOX.send(Command::Listener(pos, vel, facing, up));
}

// ThreadedSound::CreateHandle
pub(crate) unsafe extern "C" fn threaded_sound_create_handle(_this: Ptr, ident: Ptr) -> u64 {
    unsafe {
        let mut tag = [0; 8];
        ffi::strscpy(tag.as_mut_ptr(), ident, tag.len() as u64);
        let id = handles::create(tag);
        INBOX.send(Command::Create(id));
        id
    }
}

// ThreadedSound::Play
pub(crate) unsafe extern "C" fn threaded_sound_play(_this: Ptr, handle: Ptr, spi: Ptr) {
    unsafe {
        let id = handle.cast::<u64>().read();
        let clip = (&*spi.cast::<playback::Sound>()).snapshot();
        handles::describe(id, &clip.path, "Play");
        INBOX.send(Command::Play(id, clip));
    }
}

// ThreadedSound::PlayGroup
pub(crate) unsafe extern "C" fn threaded_sound_play_group(_this: Ptr, handle: Ptr, sgpi: Ptr) {
    unsafe {
        let id = handle.cast::<u64>().read();
        let clip = (&*sgpi.cast::<playback::Group>()).snapshot();
        handles::describe(id, &clip.path, "Group");
        INBOX.send(Command::Group(id, clip));
    }
}

pub(crate) unsafe extern "C" fn threaded_sound_set_position(_this: Ptr, handle: Ptr, new_pos: Ptr) {
    unsafe {
        INBOX.send(Command::Position(
            handle.cast::<u64>().read(),
            view::Components::load(new_pos),
        ));
    }
}

// ThreadedSound::TranslatePosition
pub(crate) unsafe extern "C" fn threaded_sound_translate_position(
    _this: Ptr,
    handle: Ptr,
    trans: Ptr,
) {
    unsafe {
        INBOX.send(Command::Translate(
            handle.cast::<u64>().read(),
            view::Components::load(trans),
        ));
    }
}

// ThreadedSound::SetVelocity
pub(crate) unsafe extern "C" fn threaded_sound_set_velocity(_this: Ptr, handle: Ptr, new_vel: Ptr) {
    unsafe {
        INBOX.send(Command::Velocity(
            handle.cast::<u64>().read(),
            view::Components::load(new_vel),
        ));
    }
}

// ThreadedSound::SetPitch
pub(crate) unsafe extern "C" fn threaded_sound_set_pitch(_this: Ptr, handle: Ptr, pitch: f32) {
    unsafe {
        INBOX.send(Command::Pitch(handle.cast::<u64>().read(), pitch));
    }
}

// ThreadedSound::SetVolume
pub(crate) unsafe extern "C" fn threaded_sound_set_volume(_this: Ptr, handle: Ptr, volume: f32) {
    unsafe {
        INBOX.send(Command::Volume(handle.cast::<u64>().read(), volume));
    }
}

// ThreadedSound::Stop
pub(crate) unsafe extern "C" fn threaded_sound_stop(_this: Ptr, handle: Ptr) {
    unsafe {
        INBOX.send(Command::Stop(handle.cast::<u64>().read()));
    }
}

// ThreadedSound::IsHandleValid
pub(crate) unsafe extern "C" fn threaded_sound_is_handle_valid(_this: Ptr, handle: Ptr) -> bool {
    unsafe { handles::exists(handle.cast::<u64>().read()) }
}

// ThreadedSound::AddMusic
pub(crate) unsafe extern "C" fn threaded_sound_add_music(_this: Ptr, path: Ptr) {
    unsafe {
        INBOX.send(Command::AddMusic(Box::new(
            (&*path.cast::<AssetPath>()).clone(),
        )));
    }
}

// ThreadedSound::RemoveMusic
pub(crate) unsafe extern "C" fn threaded_sound_remove_music(_this: Ptr, path: Ptr) {
    unsafe {
        INBOX.send(Command::RemoveMusic(Box::new(
            (&*path.cast::<AssetPath>()).clone(),
        )));
    }
}

// ThreadedSound::QueueSegment
pub(crate) unsafe extern "C" fn threaded_sound_queue_segment(_this: Ptr, string: Ptr) {
    unsafe {
        INBOX.send(Command::QueueSegment(label(string, usize::MAX)));
    }
}

// ThreadedSound::TransitionToSegment
pub(crate) unsafe extern "C" fn threaded_sound_transition_to_segment(_this: Ptr, string: Ptr) {
    unsafe {
        INBOX.send(Command::TransitionToSegment(label(string, usize::MAX)));
    }
}

// ThreadedSound::TransitionToSong
pub(crate) unsafe extern "C" fn threaded_sound_transition_to_song(_this: Ptr, string: Ptr) {
    unsafe {
        INBOX.send(Command::TransitionToSong(label(string, usize::MAX)));
    }
}

// ThreadedSound::SetSegment
pub(crate) unsafe extern "C" fn threaded_sound_set_segment(_this: Ptr, string: Ptr) {
    unsafe {
        INBOX.send(Command::SetSegment(label(string, usize::MAX)));
    }
}

// ThreadedSound::SetLayerGain
pub(crate) unsafe extern "C" fn threaded_sound_set_layer_gain(_this: Ptr, string: Ptr, v: f32) {
    set_layer_gain(unsafe { text::bytes(string) }, v);
}

pub(crate) fn set_layer_gain(name: &[u8], value: f32) {
    let bytes = &name[..name.len().min(31)];
    let layer = bytes.split(|b| *b == 0).next().unwrap_or_default();
    INBOX.send(Command::SetLayerGain(Label::from_slice(layer), value));
}

// ThreadedSound::SetSong
pub(crate) unsafe extern "C" fn threaded_sound_set_song(_this: Ptr, string: Ptr) {
    unsafe {
        INBOX.send(Command::SetSong(label(string, usize::MAX)));
    }
}

// ThreadedSound::AddAmbientTriangle
pub(crate) unsafe extern "C" fn threaded_sound_add_ambient_triangle(_this: Ptr, path: Ptr) {
    unsafe {
        INBOX.send(Command::Ambient(label(path, usize::MAX)));
    }
}

// ThreadedSound::ClearTransient
pub(crate) extern "C" fn threaded_sound_clear_transient(_this: Ptr) {
    INBOX.send(Command::ClearTransient);
}

// ThreadedSound::Dispose
pub(crate) unsafe extern "C" fn threaded_sound_dispose(this: Ptr) {
    unsafe {
        if *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() {
            INBOX.send(Command::Dispose);
            crate::workers::AUDIO.join();
            *this.add(THREADED_SOUND_INITIALIZED).cast::<bool>() = false;
        }
    }
}

// ThreadedSound::SetMusicVolume
pub(crate) extern "C" fn threaded_sound_set_music_volume(_this: Ptr, val: f32) {
    INBOX.send(Command::MusicVolume(val));
}

// ThreadedSound::SetMasterVolume
pub(crate) extern "C" fn threaded_sound_set_master_volume(_this: Ptr, val: f32) {
    INBOX.send(Command::MasterVolume(val));
}

// ThreadedSound::SetOcclusionPosition
pub(crate) unsafe extern "C" fn threaded_sound_set_occlusion_position(
    _this: Ptr,
    handle: Ptr,
    new_pos: Ptr,
) {
    unsafe {
        INBOX.send(Command::Occlusion(
            handle.cast::<u64>().read(),
            view::Components::load(new_pos),
        ));
    }
}

// ThreadedSound::LoadSoundFile
pub(crate) unsafe extern "C" fn threaded_sound_load_sound_file(_this: Ptr, path: Ptr) {
    unsafe {
        INBOX.send(Command::Load(label(path, usize::MAX)));
    }
}

// ThreadedSound::EnableLayeredSoundtrackLimiter
pub(crate) extern "C" fn threaded_sound_enable_layered_soundtrack_limiter(_this: Ptr, val: bool) {
    INBOX.send(Command::Limit(val));
}
