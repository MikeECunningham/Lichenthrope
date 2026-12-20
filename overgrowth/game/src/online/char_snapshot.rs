//! Online/char_snapshot from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

//! SDK entry points only. Compression, clock recovery and the rolling
//! playback buffer are implemented directly in `crate::snapshot`.

use crate::{
    Ptr,
    movement::{Quaternion, Vec3},
    snapshot::{self, Bone, Link, buffer::Buffer, frame},
};

// vec3 is returned in registers. quaternion has a nontrivial copy
// constructor and its return storage is passed as the first parameter.
#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(
        export_name = "_ZN12CharSnapshot17PredictFromParentERKNS_8BoneLinkERK10quaternionRK4vec3S5_"
    )
)]
pub(crate) extern "C" fn char_snapshot_predict_from_parent(
    link: &Link,
    rotation: &Quaternion,
    position: &Vec3,
    child: &Quaternion,
) -> Vec3 {
    snapshot::predict(
        link,
        &Bone {
            translation: *position,
            rotation: *rotation,
            ..Bone::default()
        },
        *child,
    )
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot8PackQuatERK10quaternion")
)]
pub(crate) unsafe extern "C" fn char_snapshot_pack_quat(q: Ptr) -> u32 {
    unsafe { snapshot::pack(&*q.cast()) }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot10UnpackQuatEj")
)]
pub(crate) unsafe extern "C" fn char_snapshot_unpack_quat(output: Ptr, packed: u32) -> Ptr {
    unsafe {
        output.cast::<Quaternion>().write(snapshot::unpack(packed));
        output
    }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot5WriteERSt6vectorIhSaIhEERKNS_5FrameEPKNS_3RigEPiPS2_")
)]
pub(crate) unsafe extern "C" fn char_snapshot_write(
    out_value: Ptr,
    f: Ptr,
    rig: Ptr,
    positions_sent: Ptr,
    without_vitals: Ptr,
) {
    unsafe {
        let count = frame::encode(f, rig, out_value, without_vitals);
        if !positions_sent.is_null() && count >= 0 {
            positions_sent.cast::<i32>().write(count)
        }
    }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot4ReadEPKhmRmRNS_5FrameE")
)]
pub(crate) unsafe extern "C" fn char_snapshot_read(
    data: Ptr,
    size: u64,
    offset: Ptr,
    f: Ptr,
) -> bool {
    unsafe { frame::decode(data, size as usize, &mut *offset.cast(), f) }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot7ResolveERNS_5FrameERKNS_3RigE")
)]
pub(crate) unsafe extern "C" fn char_snapshot_resolve(f: Ptr, rig: Ptr) -> bool {
    unsafe { frame::reconstruct(f, rig) }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot6FiniteERKNS_5FrameE")
)]
pub(crate) unsafe extern "C" fn char_snapshot_finite(f: Ptr) -> bool {
    unsafe { snapshot::finite(&frame::borrow(f)) }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot10SameVitalsERKNS_6VitalsES2_")
)]
pub(crate) unsafe extern "C" fn char_snapshot_same_vitals(v: Ptr, w: Ptr) -> bool {
    unsafe { snapshot::same_vitals(&*v.cast(), &*w.cast()) }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot7SimilarERKNS_5FrameES2_ff")
)]
pub(crate) unsafe extern "C" fn char_snapshot_similar(
    a: Ptr,
    b: Ptr,
    pos_tol: f32,
    rot_tol: f32,
) -> bool {
    unsafe { snapshot::similar(&frame::borrow(a), &frame::borrow(b), pos_tol, rot_tol) }
}

#[cfg_attr(
    lich_snapshot_fixture,
    unsafe(export_name = "_ZN12CharSnapshot4HashEPKhm")
)]
pub(crate) unsafe extern "C" fn char_snapshot_hash(data: Ptr, size: u64) -> u64 {
    if size == 0 {
        return snapshot::hash(&[]);
    }
    unsafe { snapshot::hash(std::slice::from_raw_parts(data, size as usize)) }
}

#[cfg_attr(lich_snapshot_fixture, unsafe(export_name = "probe_interval_ms"))]
pub(crate) unsafe extern "C" fn buffer_interval_ms(this: Ptr) -> f64 {
    unsafe { (*this.cast::<Buffer>()).interval() }
}

pub(crate) unsafe extern "C" fn buffer_target(this: Ptr) -> f64 {
    unsafe { (*this.cast::<Buffer>()).target() }
}

#[cfg_attr(lich_snapshot_fixture, unsafe(export_name = "probe_delay_ms"))]
pub(crate) unsafe extern "C" fn buffer_delay_ms(this: Ptr) -> f64 {
    unsafe { (*this.cast::<Buffer>()).delay() }
}

#[cfg_attr(lich_snapshot_fixture, unsafe(export_name = "probe_position_at"))]
pub(crate) unsafe extern "C" fn buffer_position_at(
    this: Ptr,
    source_ms: u32,
    out_value: Ptr,
) -> bool {
    unsafe {
        let Some(point) = (*this.cast::<Buffer>()).position(source_ms) else {
            return false;
        };
        out_value.cast::<Vec3>().write(point);
        true
    }
}

#[cfg_attr(lich_snapshot_fixture, unsafe(export_name = "probe_source_time_range"))]
pub(crate) unsafe extern "C" fn buffer_source_time_range(
    this: Ptr,
    oldest: Ptr,
    newest: Ptr,
) -> bool {
    unsafe {
        let Some((a, b)) = (*this.cast::<Buffer>()).range() else {
            return false;
        };
        oldest.cast::<u32>().write(a);
        newest.cast::<u32>().write(b);
        true
    }
}

#[cfg_attr(lich_snapshot_fixture, unsafe(export_name = "probe_clear"))]
pub(crate) unsafe extern "C" fn buffer_clear(this: Ptr) {
    unsafe { (*this.cast::<Buffer>()).clear() }
}

#[cfg_attr(lich_snapshot_fixture, unsafe(export_name = "probe_size"))]
pub(crate) unsafe extern "C" fn buffer_size(this: Ptr) -> i32 {
    unsafe { (*this.cast::<Buffer>()).frames() as i32 }
}

// A C++ reference driver supplies packet layouts, never queue storage. Test
// method names are deliberately separate from the normal Rust entry points.
#[cfg(lich_snapshot_fixture)]
mod comparison {
    use super::*;

    #[unsafe(no_mangle)]
    extern "C" fn probe_new() -> *mut Buffer {
        Box::into_raw(Box::new(Buffer::default()))
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn probe_drop(queue: *mut Buffer) {
        drop(unsafe { Box::from_raw(queue) });
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn probe_push(queue: &mut Buffer, source: Ptr, arrival: f64) {
        queue.push(&unsafe { frame::borrow(source) }, arrival);
    }
    #[unsafe(no_mangle)]
    unsafe extern "C" fn probe_sample(queue: &mut Buffer, now: f64, output: Ptr) -> bool {
        let mut scratch = [Bone::default(); snapshot::MAX_BONES];
        let Some(pose) = queue.sample(now, &mut scratch) else {
            return false;
        };
        unsafe { frame::publish(output, &pose) };
        true
    }
    #[unsafe(no_mangle)]
    extern "C" fn probe_time(queue: &Buffer) -> f64 {
        queue.source_ms()
    }
    #[unsafe(no_mangle)]
    extern "C" fn probe_extrapolating(queue: &Buffer) -> bool {
        queue.extrapolating()
    }
}
