// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Foreign interface for the original reader/writer comparison only.
use crate::blend::clip_file::{self as clip, Error, Writer};
use crate::movement::{BoneTransform, Vec3};
use std::{borrow::Cow, ffi::c_void, slice};
type Matrix = [f32; 16];
#[repr(C)]
pub(crate) struct View<T> {
    data: *const T,
    len: usize,
}

impl<T> View<T> {
    pub(crate) fn as_slice(&self) -> &[T] {
        if self.len == 0 {
            &[]
        } else {
            // SAFETY: views are created only by the engine's adapter from
            // live vectors that remain fixed for the duration of the call.
            unsafe { slice::from_raw_parts(self.data, self.len) }
        }
    }
}

fn view<T>(values: &[T]) -> View<T> {
    View {
        data: values.as_ptr(),
        len: values.len(),
    }
}

#[repr(C)]
struct Event {
    name: View<u8>,
    bone: i32,
}
#[repr(C)]
struct Key {
    name: View<u8>,
    weight: f32,
}
#[repr(C)]
struct Ik {
    name: View<u8>,
    path: View<i32>,
}

#[repr(C)]
pub struct Frame {
    time: i32,
    rotation: f32,
    center: Vec3,
    mobility: *const Matrix,
    bones: View<BoneTransform>,
    inverse: View<BoneTransform>,
    weights: View<f32>,
    items: View<BoneTransform>,
    ids: View<i32>,
    relative: View<f32>,
    events: View<Event>,
    ik: View<Ik>,
    uses_ik: View<u8>,
    shapes: View<Key>,
    status: View<Key>,
}

unsafe fn live_frame(f: &Frame) -> clip::Frame<'_> {
    fn keys(keys: &View<Key>) -> Vec<clip::Key<'_>> {
        keys.as_slice()
            .iter()
            .map(|k| clip::Key {
                name: k.name.as_slice(),
                weight: k.weight,
            })
            .collect()
    }
    clip::Frame {
        time: f.time,
        rotation: f.rotation,
        center: f.center,
        mobility: unsafe { f.mobility.as_ref() },
        bones: f.bones.as_slice(),
        inverse: f.inverse.as_slice(),
        weights: f.weights.as_slice(),
        items: f.items.as_slice(),
        ids: f.ids.as_slice(),
        relative: f.relative.as_slice(),
        events: f
            .events
            .as_slice()
            .iter()
            .map(|e| clip::Event {
                name: e.name.as_slice(),
                bone: e.bone,
            })
            .collect(),
        ik: f
            .ik
            .as_slice()
            .iter()
            .map(|i| clip::Ik {
                name: i.name.as_slice(),
                path: Cow::Borrowed(i.path.as_slice()),
            })
            .collect(),
        uses_ik: f.uses_ik.as_slice(),
        shapes: keys(&f.shapes),
        status: keys(&f.status),
    }
}

fn emit(f: &clip::Frame, ctx: *mut c_void, append: extern "C" fn(*mut c_void, &Frame)) {
    let events = f
        .events
        .iter()
        .map(|e| Event {
            name: view(e.name),
            bone: e.bone,
        })
        .collect::<Vec<_>>();
    let ik =
        f.ik.iter()
            .map(|i| Ik {
                name: view(i.name),
                path: view(&i.path),
            })
            .collect::<Vec<_>>();
    let make = |keys: &[clip::Key]| {
        keys.iter()
            .map(|k| Key {
                name: view(k.name),
                weight: k.weight,
            })
            .collect::<Vec<_>>()
    };
    let shapes = make(&f.shapes);
    let status = make(&f.status);
    append(
        ctx,
        &Frame {
            time: f.time,
            rotation: f.rotation,
            center: f.center,
            mobility: f.mobility.map_or(std::ptr::null(), std::ptr::from_ref),
            bones: view(f.bones),
            inverse: view(f.inverse),
            weights: view(f.weights),
            items: view(f.items),
            ids: view(f.ids),
            relative: view(f.relative),
            uses_ik: view(f.uses_ik),
            events: view(&events),
            ik: view(&ik),
            shapes: view(&shapes),
            status: view(&status),
        },
    )
}
/// # Safety
/// The byte buffer remains valid through all append callbacks. Append must
/// copy the supplied vectors and strings synchronously into native storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_clip_file(
    data: *const u8,
    len: usize,
    ctx: *mut c_void,
    append: extern "C" fn(*mut c_void, &Frame),
    length: &mut i32,
    looping: &mut bool,
    consumed: &mut usize,
) -> i32 {
    if len == 0 {
        return Error::Corrupt as i32;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    match clip::decode(bytes, |frame| emit(frame, ctx, append)) {
        Ok((ms, repeat, read)) => {
            *length = ms;
            *looping = repeat;
            *consumed = read;
            0
        }
        Err(e) => e as i32,
    }
}

/// # Safety
/// All frame vectors, labels, paths and optional mobility storage remain valid
/// until return. Write consumes the byte slice synchronously without retaining it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_clip_write(
    file: *mut c_void,
    write: extern "C" fn(*mut c_void, *const u8, usize) -> bool,
    length: i32,
    looping: bool,
    frames: usize,
    frame: Option<&Frame>,
) -> bool {
    let mut writer = Writer::default();
    let status = match frame {
        None => writer.header(length, looping, frames),
        Some(raw) => writer.frame(&unsafe { live_frame(raw) }),
    };
    status.is_ok() && write(file, writer.0.as_ptr(), writer.0.len())
}
