// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Animation asset cache. A decode commits by swapping only after every
//! frame and the enclosing stream cursor have validated. The editor borrows
//! the same storage for export. File formats live in blend/clip_file.rs.
use super::*;
use crate::blend::clip_file::{self as clip, Error, Writer};
use crate::movement::affine::IDENTITY;
use crate::text;
use crate::view::vector::collect_copy as data;
use crate::view::{owners, vector};
use std::borrow::Cow;

// All embedded buffers are independently allocated. There are no inline
// strings in Keyframe itself. Moving the vector headers does not move their
// children. Only the active owner calls release, never a relocated header.
unsafe extern "C" fn release(frames: Ptr) {
    unsafe {
        let keys = view::elements::<376>(frames);
        for i in 0..keys.len() {
            let key = keys.get(i);
            for (offset, label) in [
                (KEYFRAME_EVENTS, ANIMATION_EVENT_EVENT_STRING),
                (KEYFRAME_STATUS_KEYS, STATUS_KEY_LABEL),
                (KEYFRAME_SHAPE_KEYS, SHAPE_KEY_LABEL),
            ] {
                let track = key.add(offset);
                let entries = view::elements::<40>(track);
                for j in 0..entries.len() {
                    text::destroy(entries.get(j).add(label));
                }
                owners::free(track);
            }
            let ik = view::elements::<56>(key.add(KEYFRAME_IK_BONES));
            for j in 0..ik.len() {
                text::destroy(ik.get(j).add(IK_BONE_LABEL));
                owners::free(ik.get(j).add(IK_BONE_BONE_PATH));
            }
            owners::free(key.add(KEYFRAME_IK_BONES));
            for offset in [
                KEYFRAME_WEAPON_RELATIVE_WEIGHT,
                KEYFRAME_WEAPON_RELATIVE_ID,
                KEYFRAME_WEAPON_MATS,
                KEYFRAME_WEIGHTS,
            ] {
                owners::free(key.add(offset));
            }
            vector::bits::free(key.add(KEYFRAME_USES_IK));
            owners::free(key.add(KEYFRAME_INVERT_BONE_MATS));
            owners::free(key.add(KEYFRAME_BONE_MATS));
        }
        owners::free(frames);
    }
}

unsafe fn label(dst: Ptr, name: &[u8]) {
    unsafe { text::from_bytes(dst, name.as_ptr().cast_mut(), name.len() as u64) }
}

unsafe fn append(frames: Ptr, f: &clip::Frame<'_>) {
    unsafe {
        vector::Ops::plain(376).construct(frames, |k| {
            zero_bytes(k, 376);
            k.add(KEYFRAME_TIME).cast::<i32>().write(f.time);
            k.add(KEYFRAME_ROTATION).cast::<f32>().write(f.rotation);
            k.add(KEYFRAME_CENTER_OFFSET).cast::<Vec3>().write(f.center);
            k.add(KEYFRAME_USE_MOBILITY)
                .cast::<bool>()
                .write(f.mobility.is_some());
            k.add(KEYFRAME_MOBILITY_MAT)
                .cast::<[f32; 16]>()
                .write(f.mobility.copied().unwrap_or(IDENTITY));
            data::<28, _>(k.add(KEYFRAME_BONE_MATS), f.bones);
            data::<28, _>(k.add(KEYFRAME_INVERT_BONE_MATS), f.inverse);
            data::<4, _>(k.add(KEYFRAME_WEIGHTS), f.weights);
            data::<28, _>(k.add(KEYFRAME_WEAPON_MATS), f.items);
            data::<4, _>(k.add(KEYFRAME_WEAPON_RELATIVE_ID), f.ids);
            data::<4, _>(k.add(KEYFRAME_WEAPON_RELATIVE_WEIGHT), f.relative);
            if !f.uses_ik.is_empty() {
                let begin = f.uses_ik.as_ptr().cast_mut();
                vector::bits::from_bytes(
                    k.add(KEYFRAME_USES_IK),
                    begin,
                    begin.add(f.uses_ik.len()),
                );
            }
            vector::collect::<40, _>(k.add(KEYFRAME_EVENTS), &f.events, |dst, e| {
                dst.add(ANIMATION_EVENT_WHICH_BONE)
                    .cast::<i32>()
                    .write(e.bone);
                label(dst.add(ANIMATION_EVENT_EVENT_STRING), e.name);
            });
            vector::collect::<56, _>(k.add(KEYFRAME_IK_BONES), &f.ik, |dst, chain| {
                data::<4, _>(dst.add(IK_BONE_BONE_PATH), &chain.path);
                label(dst.add(IK_BONE_LABEL), chain.name);
            });
            for (track, weights, names, keys) in [
                (
                    KEYFRAME_SHAPE_KEYS,
                    SHAPE_KEY_WEIGHT,
                    SHAPE_KEY_LABEL,
                    &f.shapes,
                ),
                (
                    KEYFRAME_STATUS_KEYS,
                    STATUS_KEY_WEIGHT,
                    STATUS_KEY_LABEL,
                    &f.status,
                ),
            ] {
                vector::collect::<40, _>(k.add(track), keys, |dst, entry| {
                    dst.add(weights).cast::<f32>().write(entry.weight);
                    label(dst.add(names), entry.name);
                });
            }
        });
    }
}

const CORRUPT: i32 = 5;
const INCOMPATIBLE_VERSION: i32 = 9;

unsafe fn import(asset: Ptr, bytes: &[u8], finish: impl FnOnce(usize) -> bool) -> i32 {
    unsafe {
        let storage = std::pin::pin!(Storage::<24>::new(Some(release)));
        let pending = storage.zeroed();
        let decoded = clip::decode(bytes, |frame| append(pending, frame));
        let (duration, looping, consumed) = match decoded {
            Ok(header) => header,
            Err(Error::Version) => return INCOMPATIBLE_VERSION,
            Err(Error::FrameCount) => {
                *asset.add(ANIMATION_SUB_ERROR).cast::<i32>() = 1;
                return CORRUPT;
            }
            Err(Error::Corrupt) => return CORRUPT,
        };
        if consumed < bytes.len() && !finish(consumed) {
            return CORRUPT;
        }
        *asset.add(ANIMATION_LENGTH).cast::<i32>() = duration;
        *asset.add(ANIMATION_LOOPING).cast::<bool>() = looping;
        vector::swap(asset.add(ANIMATION_KEYFRAMES), pending);
        0
    }
}

pub(crate) unsafe extern "C" fn animation_read_from_file(this: Ptr, file: Ptr) -> i32 {
    unsafe {
        let _scope = crate::graphics::frame_timers::zone(c"Animation::ReadFromFile");
        let start = ffi::ftell(file);
        if start < 0 || ffi::fseek(file, 0, 2) != 0 {
            return CORRUPT;
        }
        let end = ffi::ftell(file);
        if end <= start || ffi::fseek(file, start, 0) != 0 {
            return CORRUPT;
        }
        let n = (end - start) as usize;
        let mut bytes = Vec::new();
        if bytes.try_reserve_exact(n).is_err() {
            return CORRUPT;
        }
        if ffi::fread(bytes.as_mut_ptr(), 1, n as u64, file) != n as u64 {
            return CORRUPT;
        }
        // fread initialized exactly n bytes, including any cache trailer.
        bytes.set_len(n);
        import(this, &bytes, |used| {
            ffi::fseek(file, start + used as i64, 0) == 0
        })
    }
}

unsafe fn export_frame<'a>(key: Ptr) -> clip::Frame<'a> {
    unsafe {
        let frame = frame_view(key);
        let events = view::elements::<40>(key.add(KEYFRAME_EVENTS));
        let chains = view::elements::<56>(key.add(KEYFRAME_IK_BONES));
        let keys = |offset, weight, name| {
            let track = view::elements::<40>(key.add(offset));
            (0..track.len())
                .map(|i| {
                    let item = track.get(i);
                    clip::Key {
                        name: text::bytes(item.add(name)),
                        weight: *item.add(weight).cast::<f32>(),
                    }
                })
                .collect()
        };
        clip::Frame {
            time: *key.add(KEYFRAME_TIME).cast::<i32>(),
            rotation: frame.rotation,
            center: frame.center,
            mobility: (*key.add(KEYFRAME_USE_MOBILITY).cast::<bool>())
                .then(|| &*key.add(KEYFRAME_MOBILITY_MAT).cast()),
            bones: frame.bones,
            weights: frame.physics,
            // Derived fields are recomputed when loading.
            inverse: &[],
            uses_ik: &[],
            items: view::elements::<28>(key.add(KEYFRAME_WEAPON_MATS)).read_slice(),
            ids: view::elements::<4>(key.add(KEYFRAME_WEAPON_RELATIVE_ID)).read_slice(),
            relative: view::elements::<4>(key.add(KEYFRAME_WEAPON_RELATIVE_WEIGHT)).read_slice(),
            events: (0..events.len())
                .map(|i| {
                    let event = events.get(i);
                    clip::Event {
                        bone: *event.add(ANIMATION_EVENT_WHICH_BONE).cast::<i32>(),
                        name: text::bytes(event.add(ANIMATION_EVENT_EVENT_STRING)),
                    }
                })
                .collect(),
            ik: (0..chains.len())
                .map(|i| {
                    let chain = chains.get(i);
                    clip::Ik {
                        name: text::bytes(chain.add(IK_BONE_LABEL)),
                        path: Cow::Borrowed(
                            view::elements::<4>(chain.add(IK_BONE_BONE_PATH)).read_slice(),
                        ),
                    }
                })
                .collect(),
            shapes: keys(KEYFRAME_SHAPE_KEYS, SHAPE_KEY_WEIGHT, SHAPE_KEY_LABEL),
            status: keys(KEYFRAME_STATUS_KEYS, STATUS_KEY_WEIGHT, STATUS_KEY_LABEL),
        }
    }
}

unsafe fn export(asset: Ptr, mut write: impl FnMut(&[u8]) -> bool) -> bool {
    unsafe {
        let frames = view::elements::<376>(asset.add(ANIMATION_KEYFRAMES));
        let mut writer = Writer::default();
        if writer
            .header(
                *asset.add(ANIMATION_LENGTH).cast::<i32>(),
                *asset.add(ANIMATION_LOOPING).cast::<bool>(),
                frames.len() as usize,
            )
            .is_err()
            || !write(&writer.0)
        {
            return false;
        }
        for i in 0..frames.len() {
            writer.0.clear();
            if writer.frame(&export_frame(frames.get(i))).is_err() || !write(&writer.0) {
                return false;
            }
        }
        true
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    use super::*;
    crate::diagnostics::suite!(
        "Clip cache",
        preserves_pending_asset_on_truncation_and_failed_seek,
        exports_labels_paths_motion_and_stops_at_first_write_error,
    );

    fn clip(frames: usize) -> Vec<u8> {
        let mut writer = Writer::default();
        writer.header(1000, true, frames).unwrap();
        for i in 0..frames {
            let transforms = [BoneTransform::IDENTITY; 3];
            writer
                .frame(&clip::Frame {
                    time: (i * 50) as i32,
                    rotation: i as f32 * 0.125,
                    center: Vec3(i as f32, 0., 0.),
                    mobility: (i % 2 == 0).then_some(&IDENTITY),
                    bones: &transforms,
                    inverse: &[],
                    weights: &[0., 0.5, 1.0],
                    items: &transforms[..1],
                    ids: &[2],
                    relative: &[0.5],
                    events: vec![
                        clip::Event {
                            bone: 1,
                            name: b"step",
                        },
                        clip::Event {
                            bone: 2,
                            name: b"a longer event label than inline string storage",
                        },
                    ],
                    ik: vec![clip::Ik {
                        name: b"left_leg",
                        path: Cow::Borrowed(&[2, 0]),
                    }],
                    uses_ik: &[],
                    shapes: vec![clip::Key {
                        name: b"ears",
                        weight: 0.25,
                    }],
                    status: vec![clip::Key {
                        name: b"longer string than local storage",
                        weight: -1.0,
                    }],
                })
                .unwrap();
        }
        writer.0
    }

    unsafe extern "C" fn drop_asset(asset: Ptr) {
        unsafe { release(asset.add(ANIMATION_KEYFRAMES)) }
    }
    #[cfg_attr(test, test)]
    fn preserves_pending_asset_on_truncation_and_failed_seek() {
        unsafe {
            let memory = std::pin::pin!(Storage::<96>::new(Some(drop_asset)));
            let asset = memory.zeroed();
            assert_eq!(import(asset, &clip(2), |_| unreachable!()), 0);
            let owner = asset.add(ANIMATION_KEYFRAMES);
            let live = view::elements::<376>(owner);
            assert_eq!(live.len(), 2);
            let mut data = clip(11);
            assert_eq!(import(asset, &data[..data.len() - 1], |_| false), CORRUPT);
            let used = data.len();
            data.extend_from_slice(b"metadata");
            assert_eq!(
                import(asset, &data, |n| {
                    assert_eq!(n, used);
                    false
                }),
                CORRUPT
            );
            assert_eq!(view::elements::<376>(owner).first, live.first);
            assert_eq!(export_frame(live.back()).time, 50);
            assert_eq!(import(asset, &data, |n| n == used), 0);
            assert_eq!(view::elements::<376>(owner).len(), 11);
        }
    }

    #[cfg_attr(test, test)]
    fn exports_labels_paths_motion_and_stops_at_first_write_error() {
        unsafe {
            let memory = std::pin::pin!(Storage::<96>::new(Some(drop_asset)));
            let asset = memory.zeroed();
            assert_eq!(import(asset, &clip(7), |_| false), 0);
            let mut writes = 0;
            assert!(!export(asset, |_| {
                writes += 1;
                writes < 3
            }));
            assert_eq!(writes, 3);
            let mut bytes = Vec::new();
            assert!(export(asset, |data| {
                bytes.extend_from_slice(data);
                true
            }));
            let mut index = 0;
            assert_eq!(
                clip::decode(&bytes, |frame| {
                    assert_eq!(frame.time, index * 50);
                    assert_eq!(frame.rotation, index as f32 * 0.125);
                    assert_eq!(frame.center, Vec3(index as f32, 0., 0.));
                    assert_eq!(frame.mobility.is_some(), index % 2 == 0);
                    assert_eq!(frame.bones.len(), 3);
                    assert_eq!(frame.events[0].name, b"step");
                    assert_eq!(
                        frame.events[1].name,
                        b"a longer event label than inline string storage"
                    );
                    assert_eq!(frame.events[1].bone, 2);
                    assert_eq!(frame.ik[0].name, b"left_leg");
                    assert_eq!(&frame.ik[0].path[..], &[2, 0]);
                    assert_eq!(frame.uses_ik, &[1, 0, 1]);
                    assert_eq!(frame.shapes[0].weight, 0.25);
                    assert_eq!(frame.status[0].name, b"longer string than local storage");
                    assert_eq!(frame.ids, &[2]);
                    assert_eq!(frame.relative, &[0.5]);
                    assert_eq!(frame.weights, &[0., 0.5, 1.]);
                    index += 1;
                }),
                Ok((1000, true, bytes.len()))
            );
            assert_eq!(index, 7);
        }
    }
}
