// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! MorphTarget and RiggedObject display-time sampling. Model storage lives
//! in Models. Finish all writes before borrowing the resulting channels.
use super::*;
use crate::{rig::morph, view::hash::Key};

#[derive(Copy, Clone)]
struct Stream {
    display: f32,
    modifier: f32,
}

pub(super) unsafe fn state(rig: Ptr, name: Ptr) -> Option<Ptr> {
    unsafe {
        Key::Text
            .pair(rig.add(RIGGED_OBJECT_INCOMING_NETWORK_MORPHS), name)
            .map(|pair| pair.add(PAIR_SECOND_5))
    }
}

unsafe fn read(p: Ptr, field: usize) -> f32 {
    unsafe { p.add(field).cast::<f32>().read() }
}

unsafe fn incoming(rig: Ptr, target: Ptr) -> Option<Stream> {
    unsafe {
        let packet = state(rig, target.add(MORPH_TARGET_NAME))?;
        Some(Stream {
            display: read(packet, MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT),
            modifier: read(packet, MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT),
        })
    }
}

unsafe fn model(ptr: Ptr, field: usize, lod: usize) -> Ptr {
    unsafe {
        let id = ptr.add(field).cast::<i32>().add(lod).read();
        ffi::models_get_model(ffi::models_instance(), id)
    }
}

unsafe fn blend<const N: usize>(out: Ptr, a: Ptr, b: Ptr, channel: usize, indices: Ptr, t: f32) {
    unsafe {
        let dst = view::elements::<4>(out.add(channel));
        let first = view::elements::<4>(a.add(channel));
        let last = view::elements::<4>(b.add(channel));
        // The final part can be its own next frame. Only an output that
        // aliases an input is invalid.
        if dst.first != first.first && dst.first != last.first {
            morph::blend::<N>(
                dst.write_slice(),
                first.read_slice(),
                last.read_slice(),
                view::elements::<4>(indices).read_slice(),
                t,
            );
        }
    }
}

unsafe fn sample(target: Ptr, lod: usize, t: f32, remote: Option<Stream>) {
    unsafe {
        let parts = view::elements::<496>(target.add(MORPH_TARGET_MORPH_TARGETS));
        let pose = morph::pose(
            read(target, MORPH_TARGET_OLD_WEIGHT),
            read(target, MORPH_TARGET_WEIGHT),
            t,
            parts.len() as i32,
            remote.map(|s| s.modifier),
        );
        target
            .add(MORPH_TARGET_DISP_WEIGHT)
            .cast::<f32>()
            .write(pose.display);
        if parts.is_empty() {
            return;
        }
        target
            .add(MORPH_TARGET_MOD_WEIGHT)
            .cast::<f32>()
            .write(pose.weight);
        let out = model(target, MORPH_TARGET_MODEL_ID, lod);
        let a = model(parts.get(pose.start as u64), MORPH_TARGET_MODEL_ID, lod);
        let b = model(parts.get(pose.end as u64), MORPH_TARGET_MODEL_ID, lod);
        blend::<3>(
            out,
            a,
            b,
            MODEL_VERTICES,
            target.add(MORPH_TARGET_MODIFIED_VERTS + lod * 24),
            pose.alpha,
        );
        blend::<2>(
            out,
            a,
            b,
            MODEL_TEX_COORDS,
            target.add(MORPH_TARGET_MODIFIED_TC + lod * 24),
            pose.alpha,
        );
    }
}

unsafe fn disabled() -> bool {
    unsafe {
        ffi::global_g_debug_runtime_disable_morph_target_pre_draw_camera()
            .cast::<bool>()
            .read()
    }
}

unsafe fn select(rig: Ptr, lod: usize) -> Vec<Ptr> {
    unsafe {
        let proxy = rig.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>().read();
        let mut interp = None;
        let mut active = Vec::new();
        let targets = view::elements::<496>(rig.add(RIGGED_OBJECT_MORPH_TARGETS));
        let skip = disabled();
        for i in 0..targets.len() {
            let target = targets.get(i);
            let weight = read(target, MORPH_TARGET_WEIGHT);
            let remote = if proxy {
                incoming(rig, target)
            } else {
                if !morph::active(
                    weight,
                    read(target, MORPH_TARGET_ANIM_WEIGHT),
                    read(target, MORPH_TARGET_SCRIPT_WEIGHT),
                    read(target, MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT),
                ) {
                    continue;
                }
                None
            };
            let display = target.add(MORPH_TARGET_DISP_WEIGHT).cast::<f32>();
            if remote.is_some_and(|s| s.display <= 0.0) {
                display.write(0.0);
                continue;
            }
            if !skip {
                let t = *interp.get_or_insert_with(|| {
                    ffi::timer_get_interp_weight_x(
                        ffi::global_game_timer(),
                        rigged_object_get_time_between_last_two_anim_updates(rig),
                        rigged_object_get_time_since_last_anim_update(rig),
                    )
                });
                sample(target, lod, t, remote);
            }
            if let Some(s) = remote {
                display.write(s.display);
            }
            // The original uses the current simulation weight to gate local
            // morphs, but the interpolated/received display weight on proxies.
            if (if proxy { display.read() } else { weight }) > 0.0 {
                active.push(target);
            }
        }
        active
    }
}

unsafe fn channel<'a>(values: Ptr, ids: Ptr) -> morph::Channel<'a> {
    unsafe {
        morph::Channel {
            values: view::elements::<4>(values).read_slice(),
            indices: view::elements::<4>(ids).read_slice(),
        }
    }
}

pub(super) unsafe fn apply(rig: Ptr, lod: usize) {
    unsafe {
        if lod >= 4 {
            return;
        }
        let body = model(rig, RIGGED_OBJECT_MODEL_ID, lod);
        let active = select(rig, lod);
        let uv = view::elements::<8>(body.add(MODEL_TEX_TRANSFORM_VEC));
        let positions = view::elements::<12>(body.add(MODEL_MORPH_TRANSFORM_VEC));
        let count = (view::elements::<4>(body.add(MODEL_VERTICES)).len() / 3)
            .min(uv.len())
            .min(positions.len()) as usize;
        if count == 0 {
            return;
        }
        let mut sources = Vec::with_capacity(active.len());
        for target in active {
            let src = model(target, MORPH_TARGET_MODEL_ID, lod);
            sources.push(morph::Source {
                uv: channel(
                    src.add(MODEL_TEX_COORDS),
                    target.add(MORPH_TARGET_MODIFIED_TC + lod * 24),
                ),
                position: channel(
                    src.add(MODEL_VERTICES),
                    target.add(MORPH_TARGET_MODIFIED_VERTS + lod * 24),
                ),
                weight: read(target, MORPH_TARGET_DISP_WEIGHT),
            });
        }
        let fur = rig.add(RIGGED_OBJECT_FUR_MODEL);
        let (offsets, ids) = if lod == 0 && !view::elements::<4>(fur.add(MODEL_FACES)).is_empty() {
            let output = view::elements::<12>(fur.add(MODEL_MORPH_TRANSFORM_VEC));
            let ids = view::elements::<4>(rig.add(RIGGED_OBJECT_FUR_BASE_VERTEX_IDS));
            let n = (view::elements::<4>(fur.add(MODEL_VERTICES)).len() / 3)
                .min(output.len())
                .min(ids.len()) as usize;
            (
                &mut output.write_slice::<[f32; 3]>()[..n],
                &ids.read_slice::<i32>()[..n],
            )
        } else {
            (&mut [][..], &[][..])
        };
        morph::accumulate(
            &mut uv.write_slice()[..count],
            &mut positions.write_slice()[..count],
            &sources,
            offsets,
            ids,
        );
    }
}
