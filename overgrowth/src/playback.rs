// Copyright 2022 Wolfire Games LLC. Apache-2.0.
//! Playback descriptors shared by the audio thread and network receiver.
//! The caller owns storage and destruction. Never move a live inline string.
use crate::EngineText as Text;
type Const = *const std::ffi::c_void;
use std::{ffi::c_void, ptr::addr_of_mut};

type Point = [f32; 3];
#[repr(C)]
struct Filter {
    path: Text,
    wet: f32,
    kind: i32,
}
#[repr(C)]
pub(crate) struct Sound {
    pub position: Point,
    occlusion: Point,
    pitch: f32,
    pub volume: f32,
    multiplier: f32,
    max_gain: f32,
    distance: f32,
    pub looping: bool,
    pub flags: u8,
    priority: u8,
    pub path: Text,
    creator: i32,
    filter: Filter,
    after: u32,
}
#[repr(C)]
pub(crate) struct Group {
    position: Point,
    occlusion: Point,
    pub gain: f32,
    max_gain: f32,
    multiplier: f32,
    pitch: f32,
    path: Text,
    last: i32,
    specific: Text,
    prefix: Text,
    creator: i32,
    pub flags: u8,
    pub priority: u8,
    filter: Filter,
    volume: f32,
    distance: f32,
    after: u32,
    variants: i32,
}
const _: () = assert!(size_of::<Sound>() == 136 && size_of::<Group>() == 208);

unsafe extern "C" {
    #[link_name = "_ZNK10SoundGroup7GetPathB5cxx11Ev"]
    fn path(out: *mut Text, asset: Const) -> *mut Text;
    #[link_name = "_ZNK10SoundGroup14GetMaxDistanceEv"]
    fn distance(asset: Const) -> f32;
    #[link_name = "_ZNK10SoundGroup14GetNumVariantsEv"]
    fn count(asset: Const) -> i32;
    #[link_name = "_ZNK10SoundGroup8GetDelayEv"]
    fn delay(asset: Const) -> f32;
    #[link_name = "_ZNK10SoundGroup9GetVolumeEv"]
    fn volume(asset: Const) -> f32;
    #[link_name = "_Z15SDL_TS_GetTicksv"]
    fn now() -> u32;
    fn pcg32_random_r(seed: *mut c_void) -> u32;
}

#[unsafe(export_name = "_ZN13SoundPlayInfoC1Ev")]
unsafe extern "C" fn sound(dest: *mut Sound) {
    // All scalar zero defaults are valid. Construct each nontrivial member
    // before borrowing the completed descriptor or calling back into the host.
    unsafe {
        dest.write_bytes(0, 1);
        Text::create(addr_of_mut!((*dest).path), b"");
        Text::create(addr_of_mut!((*dest).filter.path), b"");
        let s = &mut *dest;
        s.pitch = 1.;
        s.volume = 1.;
        s.multiplier = 1.;
        s.max_gain = 1.;
        s.distance = 30.;
        s.priority = 3;
        s.creator = -1;
    }
}
#[unsafe(export_name = "_ZN13SoundPlayInfoC2Ev")]
unsafe extern "C" fn sound_base(dest: *mut Sound) {
    unsafe { sound(dest) }
}

fn stem(name: &[u8]) -> &[u8] {
    name.len().checked_sub(4).map_or(name, |n| &name[..n])
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfoC1ERK10SoundGroupRK4vec3")]
unsafe extern "C" fn group(dest: *mut Group, asset: Const, pos: &Point) {
    unsafe {
        dest.write_bytes(0, 1);
        path(addr_of_mut!((*dest).path), asset);
        Text::create(addr_of_mut!((*dest).specific), b"");
        Text::create(addr_of_mut!((*dest).filter.path), b"");
        Text::create(addr_of_mut!((*dest).prefix), stem((*dest).path.bytes()));
        let s = &mut *dest;
        s.position = *pos;
        s.occlusion = *pos;
        s.gain = 1.;
        s.max_gain = 1.;
        s.multiplier = 1.;
        s.pitch = 1.;
        s.creator = -1;
        s.priority = 4;
        // The original leaves this uninitialized until the first draw.
        s.last = -1;
        s.variants = count(asset);
        s.volume = volume(asset);
        s.distance = distance(asset);
        // Legacy delay truncates to whole seconds before converting to ms.
        s.after = now().wrapping_add(1000u32.wrapping_mul(delay(asset) as i32 as u32));
    }
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfoC2ERK10SoundGroupRK4vec3")]
unsafe extern "C" fn group_base(dest: *mut Group, asset: Const, pos: &Point) {
    unsafe { group(dest, asset, pos) }
}

#[unsafe(export_name = "_ZN18SoundGroupPlayInfo14SetNumVariantsEi")]
extern "C" fn set_count(s: &mut Group, n: i32) {
    s.variants = n
}
#[unsafe(export_name = "_ZNK18SoundGroupPlayInfo7GetPathB5cxx11Ev")]
extern "C" fn get_path(s: &Group) -> &Text {
    &s.path
}

fn choose(previous: i32, count: i32, draw: impl FnOnce() -> u32) -> i32 {
    if count <= 0 {
        return 0;
    }
    let i = (draw() % count as u32) as i32;
    if previous == i { (i + 1) % count } else { i }
}
#[unsafe(export_name = "_ZN18SoundGroupPlayInfo26GetARandomOrderedSoundPathB5cxx11EP19pcg_state_setseq_64")]
unsafe extern "C" fn choose_path(out: *mut Text, s: &mut Group, rng: *mut c_void) -> *mut Text {
    s.last = choose(s.last, s.variants, || unsafe { pcg32_random_r(rng) });
    let mut name = s
        .prefix
        .bytes()
        .split(|b| *b == 0)
        .next()
        .unwrap_or_default()
        .to_vec();
    name.extend(format!("_{}.wav", s.last + 1).as_bytes());
    name.truncate(2047);
    unsafe { Text::create(out, &name) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn avoids_immediate_repeats_without_consuming_a_second_draw() {
        assert_eq!(choose(3, 4, || 7), 0);
        assert_eq!(choose(-1, 4, || 0), 0);
        assert_eq!(choose(0, 1, || 1), 0);
        assert_eq!(choose(0, 0, || panic!()), 0);
        assert_eq!(stem(b"abc"), b"abc");
        assert_eq!(stem(b"footstep.xml"), b"footstep");
    }
}
