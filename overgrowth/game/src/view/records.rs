//! Element policies for common SDK records. These values live in engine
//! vectors, including in the map editor, multiplayer builds and saves.
//! Assign in declaration order and destroy fields in reverse order. In
//! particular, a copied map must not share child or field buffers.
pub(crate) mod animation;
pub(crate) mod assets;
pub(crate) mod attachments;
pub(crate) mod connections;
pub(crate) mod containers;
#[path = "records/devices.rs"]
pub(crate) mod devices;
pub(crate) mod editor;
pub(crate) mod effects;
pub(crate) mod geometry;
pub(crate) mod live;
pub(crate) mod model;
#[path = "records/online.rs"]
pub(crate) mod online;
#[path = "records/saved.rs"]
pub(crate) mod saved;
pub(crate) mod sound;
use super::element::Ops;
use crate::online::peer;
use crate::{Ptr, text};

pub(crate) const PEERS: Ops = Ops {
    shift: Some(peer::shift),
    ..Ops::copying(peer::SIZE, peer::init, peer::destroy, peer::copy)
};

pub(crate) const BYTE: Ops = Ops::plain(1);
pub(crate) const SHORT: Ops = Ops::plain(2);
pub(crate) const WORD: Ops = Ops::plain(4);
pub(crate) const WIDE: Ops = Ops::plain(8);
pub(crate) const PAIR_WORDS: Ops = Ops::plain(16);
pub(crate) const DOUBLE_POINT: Ops = Ops::plain(24);
pub(crate) const SAMPLER_PAIR: Ops = Ops::plain(40);
pub(crate) const GL_MATRIX: Ops = Ops::plain(64);
pub(crate) const POSITION: Ops = Ops::plain(12);
pub(crate) const VECTOR4: Ops = Ops {
    init: Some(vector4),
    ..Ops::plain(16)
};
pub(crate) const MATRIX: Ops = Ops {
    init: Some(matrix),
    ..Ops::plain(64)
};
pub(crate) const TEXT: Ops = Ops {
    assign: Some(assign_text),
    shift: Some(move_text),
    ..Ops::owned(32, text::empty, text::destroy, text::copy, text::move_to)
};

unsafe extern "C" fn assign_text(dst: Ptr, src: Ptr) {
    unsafe {
        text::assign(dst, src);
    }
}
unsafe extern "C" fn move_text(dst: Ptr, src: Ptr) {
    unsafe {
        text::replace(dst, src);
    }
}

unsafe extern "C" fn vector4(dst: Ptr) {
    unsafe { dst.cast::<[f32; 4]>().write([0., 0., 0., 1.]) }
}
pub(crate) unsafe extern "C" fn matrix(dst: Ptr) {
    unsafe {
        dst.cast::<[f32; 16]>()
            .write(std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 }));
    }
}

mod entity;
pub(crate) use entity::{ENTITY, FIELD, assign, copy, init, release};

pub(crate) const TEXT_PAIRS: Ops = Ops {
    assign: Some(assign_pair),
    shift: Some(shift_pair),
    ..Ops::owned(
        64,
        empty_pair,
        super::pair::dispose::<super::pair::Text, super::pair::Text>,
        copy_pair,
        take_pair,
    )
};
unsafe extern "C" fn empty_pair(dst: Ptr) {
    unsafe {
        text::empty(dst);
        text::empty(dst.add(32));
    }
}
unsafe extern "C" fn copy_pair(dst: Ptr, src: Ptr) {
    unsafe {
        text::copy(dst, src);
        text::copy(dst.add(32), src.add(32));
    }
}
unsafe extern "C" fn take_pair(dst: Ptr, src: Ptr) {
    unsafe {
        text::move_to(dst, src);
        text::move_to(dst.add(32), src.add(32));
    }
}
unsafe extern "C" fn assign_pair(dst: Ptr, src: Ptr) {
    unsafe {
        text::assign(dst, src);
        text::assign(dst.add(32), src.add(32));
    }
}
unsafe extern "C" fn shift_pair(dst: Ptr, src: Ptr) {
    unsafe {
        text::replace(dst, src);
        text::replace(dst.add(32), src.add(32));
    }
}

pub(crate) unsafe extern "C" fn assign_error(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { super::strings::Record::new(112, &[8, 40, 72]).assign(dst, src) }
}
pub(crate) unsafe extern "C" fn assign_weapon(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            text::replace(dst, src);
            dst.add(32)
                .cast::<u32>()
                .write(src.add(32).cast::<u32>().read());
        }
    }
    dst
}

use super::nodes::{Array as FieldArray, record};
record!(Hull,72,{points:FieldArray<12>,vertices:FieldArray<12>,faces:FieldArray<4>});
