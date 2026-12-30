//! Sound/ambient_sound from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ambient_sound.cpp
//      Developer: Wolfire Games LLC
//    Description:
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

use crate::{Ptr, view};

const AMBIENT_SOUND_M_VOLUME: usize = 64;
const AMBIENT_SOUND_M_PITCH: usize = 68;
const AMBIENT_SOUND_M_VELOCITY: usize = 72;
const SOUND_PRIORITY_MAX: u32 = 0u32;
// ambientSound::ambientSound

pub(crate) unsafe fn initialize_ambient_sound_ambient_sound(this: Ptr, volume: f32) {
    unsafe {
        emitter::init(this, VIRTUALS);
        this.add(AMBIENT_SOUND_M_VELOCITY).write_bytes(0, 12);
        *this.add(AMBIENT_SOUND_M_VOLUME).cast::<f32>() = volume;
        *this.add(AMBIENT_SOUND_M_PITCH).cast::<f32>() = 1.0f64 as f32;
    }
}

// ambientSound::KeepPlaying
pub(crate) unsafe extern "C" fn ambient_sound_keep_playing(_this: Ptr) -> bool {
    true
}

// ambientSound::GetPosition
pub(crate) unsafe extern "C" fn ambient_sound_get_position(_this: Ptr, _p: Ptr) -> bool {
    true
}

// ambientSound::GetPosition
pub(crate) unsafe extern "C" fn ambient_sound_get_position_2(
    _this: Ptr,
) -> crate::view::Components<3> {
    view::Components::splat(0.0)
}

// ambientSound::GetDirection
pub(crate) unsafe extern "C" fn ambient_sound_get_direction(_this: Ptr, p: Ptr) {
    unsafe {
        *p.wrapping_add(0).cast::<f32>() = 0.0f32;
        *p.wrapping_add(4).cast::<f32>() = 0.0f32;
        *p.wrapping_add(4).cast::<f32>() = 0.0f32;
    }
}

// ambientSound::GetVelocity
pub(crate) unsafe extern "C" fn ambient_sound_get_velocity(this: Ptr) -> Ptr {
    unsafe { this.add(AMBIENT_SOUND_M_VELOCITY) }
}

// ambientSound::GetPitchMultiplier
pub(crate) unsafe extern "C" fn ambient_sound_get_pitch_multiplier(this: Ptr) -> f32 {
    unsafe { *this.add(AMBIENT_SOUND_M_PITCH).cast::<f32>() }
}

// ambientSound::GetVolume
pub(crate) unsafe extern "C" fn ambient_sound_get_volume(this: Ptr) -> f32 {
    unsafe { *this.add(AMBIENT_SOUND_M_VOLUME).cast::<f32>() }
}

// ambientSound::GetPriority
pub(crate) unsafe extern "C" fn ambient_sound_get_priority(_this: Ptr) -> u8 {
    SOUND_PRIORITY_MAX as u8
}

// ambientSound::SetVolume
pub(crate) unsafe extern "C" fn ambient_sound_set_volume(this: Ptr, volume: f32) {
    unsafe {
        *this.add(AMBIENT_SOUND_M_VOLUME).cast::<f32>() = volume;
    }
}

// ambientSound::SetPitch
pub(crate) unsafe extern "C" fn ambient_sound_set_pitch(this: Ptr, pitch: f32) {
    unsafe {
        *this.add(AMBIENT_SOUND_M_PITCH).cast::<f32>() = pitch;
    }
}

// ambientSound::GetOcclusionPosition
pub(crate) unsafe extern "C" fn ambient_sound_get_occlusion_position(
    _this: Ptr,
) -> crate::view::Components<3> {
    view::Components::splat(0.0)
}

use super::al_audio::{audio_emitter_unsubscribe, emitter};
crate::class::derived_class!("12ambientSound", crate::sound::al_audio::emitter::INFO;
    emitter::release,delete,ambient_sound_keep_playing,ambient_sound_get_position,ambient_sound_get_direction,
    ambient_sound_get_velocity,ambient_sound_get_position_2,ambient_sound_get_occlusion_position,
    emitter::zero,ambient_sound_get_pitch_multiplier,ambient_sound_get_volume,audio_emitter_unsubscribe,
    ambient_sound_get_priority,emitter::ignore_scalar,ambient_sound_set_volume,emitter::ignore_scalar,
    emitter::ignore_position,emitter::ignore_position,emitter::ignore_position,emitter::set_flags,persistent);

unsafe extern "C" fn persistent(_: Ptr) -> bool {
    false
}
pub(crate) unsafe extern "C" fn delete(p: Ptr) {
    if !p.is_null() {
        unsafe {
            emitter::release(p);
            crate::view::allocations::delete_scalar::<88>(p)
        }
    }
}
