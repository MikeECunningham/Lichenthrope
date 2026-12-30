// Copyright 2022 Wolfire Games LLC. Apache-2.0.
//! Playback descriptors shared by the audio thread and network receiver.
//! The caller owns storage and destruction. Never move a live inline string.
use crate::EngineText as Text;
use crate::Ptr;
use std::ptr::addr_of_mut;

type Point = [f32; 3];
#[repr(C)]
struct Filter<T> {
    path: T,
    wet: f32,
    kind: i32,
}
#[repr(C)]
pub(crate) struct Sound<T = Text> {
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
    pub path: T,
    creator: i32,
    filter: Filter<T>,
    after: u32,
}
#[repr(C)]
pub(crate) struct Group<T = Text> {
    position: Point,
    occlusion: Point,
    pub gain: f32,
    max_gain: f32,
    multiplier: f32,
    pitch: f32,
    pub(crate) path: T,
    last: i32,
    specific: T,
    prefix: T,
    creator: i32,
    pub flags: u8,
    pub priority: u8,
    filter: Filter<T>,
    volume: f32,
    distance: f32,
    after: u32,
    variants: i32,
}
const _: () = assert!(size_of::<Sound>() == 136 && size_of::<Group>() == 208);

#[cfg(lich_client)]
#[path = "playback/queue.rs"]
mod queue;
#[cfg(lich_client)]
pub(crate) use queue::ClipName;

use crate::asset::asset::soundgroup::sound_group_get_delay as delay;
use crate::asset::asset::soundgroup::sound_group_get_max_distance as distance;
use crate::asset::asset::soundgroup::sound_group_get_num_variants as count;
use crate::asset::asset::soundgroup::sound_group_get_path as path;
use crate::asset::asset::soundgroup::sound_group_get_volume as volume;
use crate::host_time::ticks as now;
#[cfg(lich_client)]
unsafe fn draw(seed: Ptr) -> u32 {
    unsafe { (&mut *seed.cast::<crate::pcg::Stream>()).next() }
}
#[cfg(not(lich_client))]
#[path = "../tests/support/playback.rs"]
mod reference;
#[cfg(not(lich_client))]
use reference::draw;

pub(crate) unsafe fn sound(storage: Ptr) {
    let dest = storage.cast::<Sound>();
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
fn stem(name: &[u8]) -> &[u8] {
    name.len().checked_sub(4).map_or(name, |n| &name[..n])
}
pub(crate) unsafe fn group(storage: Ptr, asset: Ptr, position: Ptr) {
    let dest = storage.cast::<Group>();
    let pos = unsafe { position.cast::<Point>().read_unaligned() };
    unsafe {
        dest.write_bytes(0, 1);
        path(addr_of_mut!((*dest).path).cast(), asset);
        Text::create(addr_of_mut!((*dest).specific), b"");
        Text::create(addr_of_mut!((*dest).filter.path), b"");
        Text::create(addr_of_mut!((*dest).prefix), stem((*dest).path.bytes()));
        let s = &mut *dest;
        s.position = pos;
        s.occlusion = pos;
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
pub(crate) unsafe fn get_path(s: Ptr) -> Ptr {
    unsafe { addr_of_mut!((*s.cast::<Group>()).path).cast() }
}

fn choose(previous: i32, count: i32, draw: impl FnOnce() -> u32) -> i32 {
    if count <= 0 {
        return 0;
    }
    let i = (draw() % count as u32) as i32;
    if previous == i { (i + 1) % count } else { i }
}
pub(crate) unsafe fn choose_path(out: Ptr, group: Ptr, rng: Ptr) {
    let s = unsafe { &mut *group.cast::<Group>() };
    s.last = choose(s.last, s.variants, || unsafe { draw(rng) });
    let mut name = s
        .prefix
        .bytes()
        .split(|b| *b == 0)
        .next()
        .unwrap_or_default()
        .to_vec();
    name.extend(format!("_{}.wav", s.last + 1).as_bytes());
    name.truncate(2047);
    unsafe {
        Text::create(out.cast(), &name);
    }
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

    fn name(bytes: &[u8]) -> ClipName {
        ClipName::from_slice(bytes)
    }

    #[test]
    fn clip_and_filter_survive_source_destruction_and_a_thread_handoff() {
        let clip = Sound {
            position: [-1., 0., 4.],
            occlusion: [5., 6., 7.],
            pitch: 0.6,
            volume: 0.8,
            multiplier: 0.7,
            max_gain: 0.9,
            distance: 14.5,
            looping: true,
            flags: 4,
            priority: 2,
            path: name(b"footstep.wav"),
            creator: -99,
            filter: Filter {
                path: name(&[0xfe; 200]),
                wet: 0.5,
                kind: 1,
            },
            after: 132,
        };
        let mut owned = None;
        clip.with_clip(|data| {
            // SAFETY: the descriptor is alive for this callback.
            owned = Some(unsafe { &*data.cast::<Sound>() }.snapshot());
        });
        drop(clip);
        std::thread::spawn(move || {
            owned.unwrap().with_clip(|data| {
                let decoded = unsafe { &*data.cast::<Sound>() };
                assert_eq!(decoded.path.bytes(), b"footstep.wav");
                assert_eq!(decoded.filter.path.bytes(), &[0xfe; 200]);
                assert_eq!(decoded.position, [-1., 0., 4.]);
                assert_eq!(decoded.occlusion, [5., 6., 7.]);
                assert!(decoded.looping);
                assert_eq!(decoded.priority, 2);
                assert_eq!(decoded.creator, -99);
                assert_eq!(decoded.pitch, 0.6);
                assert_eq!(decoded.filter.kind, 1);
                assert_eq!(decoded.after, 132);
            })
        })
        .join()
        .unwrap();
    }

    #[test]
    fn group_keeps_specific_path_variant_and_play_deadline() {
        let group = Group {
            position: [0.; 3],
            occlusion: [1.; 3],
            gain: 2.,
            max_gain: 1.,
            multiplier: 0.8,
            pitch: -0.25,
            path: name(b"Data/Sounds/example.xml"),
            last: 3,
            specific: name(&[b'w'; 91]),
            prefix: name(b"example"),
            creator: 40,
            flags: 1,
            priority: 3,
            filter: Filter {
                path: name(b"filter\0.wav"),
                wet: 0.25,
                kind: 1,
            },
            volume: 0.8,
            distance: 81.,
            after: 0xfffffefe,
            variants: 12,
        };
        let mut owned = None;
        group.with_group(|data| {
            owned = Some(unsafe { &*data.cast::<Group>() }.snapshot());
        });
        drop(group);
        let mut list = vec![owned.unwrap()];
        list.reserve(128);
        list[0].with_group(|data| {
            let decoded = unsafe { &*data.cast::<Group>() };
            assert_eq!(decoded.path.bytes(), b"Data/Sounds/example.xml");
            assert_eq!(decoded.prefix.bytes(), b"example");
            assert_eq!(decoded.specific.bytes(), &[b'w'; 91]);
            assert_eq!(decoded.filter.path.bytes(), b"filter\0.wav");
            assert_eq!(decoded.last, 3);
            assert_eq!(decoded.variants, 12);
            assert_eq!(decoded.after, 0xfffffefe);
            assert_eq!(decoded.pitch, -0.25);
            assert_eq!(decoded.distance, 81.);
        });
    }
}
