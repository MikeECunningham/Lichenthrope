// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Inputs to pose evaluation. The blend map and skeleton parents are
//! borrowed. Each input owns its retargeting label until the sample ends.
use crate::{
    Ptr, text,
    view::{records::WORD, vector::Ops},
};
use std::ptr;

pub(crate) unsafe fn input(dst: Ptr, blend: Ptr, parents: Ptr) {
    unsafe {
        dst.cast::<Ptr>().write(blend);
        dst.add(8).cast::<Ptr>().write(parents);
        dst.add(16).cast::<bool>().write(false);
        text::empty(dst.add(24));
    }
}

pub(crate) unsafe fn hip(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 176);
        for offset in [0, 28, 56] {
            super::output::bone(dst.add(offset));
        }
    }
}
pub(crate) unsafe fn network(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 64);
        // Both interpolation endpoints use identity rotations.
        for w in [40, 56] {
            dst.add(w).cast::<f32>().write(1.);
        }
    }
}
pub(crate) unsafe fn copy_bone(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy(src, dst, 28);
    }
}
pub(crate) unsafe fn ik(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        WORD.assign(dst, src);
        text::assign(dst.add(24), src.add(24));
    }
    dst
}

pub(crate) unsafe fn iterators(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 16);
    }
}

// NormalizedAnimationEvent adds time and animation ID to AnimationEvent.
// Never copy a string's pointer into the short buffer of another event.
const MESSAGE: usize = 8;
const CLOCK: usize = 40;
pub(crate) unsafe fn event(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        ptr::copy(src, dst, 4);
        text::assign(dst.add(MESSAGE), src.add(MESSAGE));
    }
    dst
}
unsafe extern "C" fn new_event(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 48);
        text::empty(dst.add(MESSAGE));
    }
}
unsafe extern "C" fn drop_event(dst: Ptr) {
    unsafe {
        text::destroy(dst.add(MESSAGE));
    }
}
macro_rules! fields {
    ($op:ident,$text:path) => {
        unsafe extern "C" fn $op(dst: Ptr, src: Ptr) {
            unsafe {
                ptr::copy(src, dst, 4);
                $text(dst.add(MESSAGE), src.add(MESSAGE));
                ptr::copy(src.add(CLOCK), dst.add(CLOCK), 8);
            }
        }
    };
}
fields!(copy_event, text::copy);
fields!(take_event, text::move_to);
fields!(write_event, text::assign);
fields!(shift_event, text::replace);
pub(crate) const EVENTS: Ops = Ops::owned(48, new_event, drop_event, copy_event, take_event)
    .assignments(write_event, shift_event);

pub(crate) const ENVIRONMENT: Ops = Ops::initialized(312, empty_attachment);
unsafe extern "C" fn empty_attachment(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 312);
        // Each attachment has four bone references with an identity
        // transform after the bone index and connection count.
        for bone in 0..4 {
            let matrix = dst.add(20 + 72 * bone + 8).cast::<f32>();
            for i in 0..4 {
                matrix.add(5 * i).write(1.);
            }
        }
    }
}
